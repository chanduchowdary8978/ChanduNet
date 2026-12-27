//! DNS intelligence: provider benchmarks, observed lookups, flush and reversible configuration.
//! Core deliberately keeps no DNS cache of its own and never proxies system lookups.
use crate::{config::Config, database::Db, now, platform::{etw::DnsEvent, system}};
use hickory_resolver::{
    config::{NameServerConfig, ResolverConfig},
    name_server::TokioConnectionProvider,
    proto::xfer::Protocol,
    Resolver,
};
use rusqlite::params;
use std::{
    net::{IpAddr, SocketAddr},
    time::{Duration, Instant},
};

const TEST_DOMAINS: [&str; 4] = ["example.com", "microsoft.com", "wikipedia.org", "cloudflare.com"];

pub struct Provider {
    pub name: &'static str,
    pub servers: &'static [&'static str],
    pub doh_name: &'static str,
}

pub const PROVIDERS: [Provider; 3] = [
    Provider { name: "Cloudflare", servers: &["1.1.1.1", "1.0.0.1"], doh_name: "cloudflare-dns.com" },
    Provider { name: "Google Public DNS", servers: &["8.8.8.8", "8.8.4.4"], doh_name: "dns.google" },
    Provider { name: "Quad9", servers: &["9.9.9.9", "149.112.112.112"], doh_name: "dns.quad9.net" },
];

/// Configured system resolvers, as read from the network adapters.
pub fn system_servers() -> Vec<IpAddr> {
    let mut servers: Vec<IpAddr> = hickory_resolver::system_conf::read_system_conf()
        .map(|(c, _)| c.name_servers().iter().map(|n| n.socket_addr.ip()).collect())
        .unwrap_or_default();
    servers.dedup();
    servers.retain(|ip| !matches!(ip, IpAddr::V6(v) if v.segments()[0] == 0xfec0));
    servers.truncate(8);
    servers
}

pub fn provider_name(servers: &[IpAddr]) -> &'static str {
    let Some(first) = servers.first().map(|s| s.to_string()) else { return "Unknown" };
    PROVIDERS
        .iter()
        .find(|p| p.servers.contains(&first.as_str()))
        .map(|p| p.name)
        .unwrap_or("System / network default")
}

struct Target {
    label: String,
    server: IpAddr,
    protocol: Protocol,
    tls_name: Option<String>,
}

fn targets(config: &Config) -> Vec<Target> {
    let udp = |label: String, server| Target { label, server, protocol: Protocol::Udp, tls_name: None };
    let mut out = Vec::new();
    if let Some(&s) = system_servers().first() {
        out.push(udp(format!("System default ({s})"), s));
    }
    for p in &PROVIDERS {
        let Ok(server) = p.servers[0].parse() else { continue };
        out.push(udp(p.name.to_string(), server));
        out.push(Target {
            label: format!("{} (DoH)", p.name),
            server,
            protocol: Protocol::Https,
            tls_name: Some(p.doh_name.to_string()),
        });
    }
    for s in config.custom_dns.iter().filter_map(|s| s.parse().ok()) {
        out.push(udp(format!("Custom {s}"), s));
    }
    out
}

pub struct Probe {
    pub provider: String,
    pub domain: &'static str,
    pub outcome: &'static str,
    pub latency_ms: Option<f64>,
}

/// Resolves a small fixed set of names against each provider with caching disabled.
/// Runs only when the user asks. Measures lookup time, not bandwidth.
pub async fn benchmark(config: Config) -> Vec<Probe> {
    let mut results = Vec::new();
    for target in targets(&config) {
        let port = if target.protocol == Protocol::Https { 443 } else { 53 };
        let mut server = NameServerConfig::new(SocketAddr::new(target.server, port), target.protocol);
        server.tls_dns_name = target.tls_name.clone();
        let resolver_config = ResolverConfig::from_parts(None, Vec::new(), vec![server]);
        let mut builder = Resolver::builder_with_config(resolver_config, TokioConnectionProvider::default());
        let options = builder.options_mut();
        options.cache_size = 0;
        options.attempts = 1;
        options.timeout = Duration::from_secs(3);
        let resolver = builder.build();
        for domain in TEST_DOMAINS {
            let start = Instant::now();
            let result = tokio::time::timeout(Duration::from_secs(4), resolver.ipv4_lookup(format!("{domain}."))).await;
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            let (outcome, latency_ms) = match result {
                Ok(Ok(_)) => ("ok", Some(elapsed)),
                Ok(Err(e)) if e.to_string().contains("timed out") => ("timeout", None),
                Ok(Err(_)) => ("failed", None),
                Err(_) => ("timeout", None),
            };
            results.push(Probe { provider: target.label.clone(), domain, outcome, latency_ms });
        }
    }
    results
}

pub fn store_probes(db: &Db, probes: &[Probe]) -> rusqlite::Result<()> {
    let tx = db.conn.unchecked_transaction()?;
    for p in probes {
        db.conn
            .prepare_cached(
                "INSERT INTO dns_queries(ts,name,qtype,outcome,latency_ms,source,provider)
                 VALUES(?1,?2,1,?3,?4,'benchmark',?5)",
            )?
            .execute(params![now(), p.domain, p.outcome, p.latency_ms, p.provider])?;
    }
    tx.commit()
}

fn outcome(status: u32) -> &'static str {
    match status {
        0 => "ok",
        9003 => "nxdomain",
        9501 => "no_records",
        1460 => "timeout",
        _ => "failed",
    }
}

/// Persists lookups observed through ETW.
pub fn store_observed(db: &Db, config: &Config, events: Vec<DnsEvent>) -> rusqlite::Result<()> {
    if events.is_empty() {
        return Ok(());
    }
    let tx = db.conn.unchecked_transaction()?;
    let hour = now() / 3600 * 3600;
    let (mut lookups, mut sent) = (0i64, 0i64);
    for e in events {
        lookups += 1;
        sent += i64::from(e.sent_to_server);
        if !config.dns_history {
            continue;
        }
        let Some(host) = crate::browser::clean_host(&e.name) else { continue };
        let name = if config.store_full_hostnames { host } else { crate::browser::registrable(&host) };
        db.conn
            .prepare_cached(
                "INSERT INTO dns_queries(ts,name,qtype,outcome,latency_ms,source) VALUES(?1,?2,?3,?4,?5,?6)",
            )?
            .execute(params![
                now(),
                name,
                e.qtype,
                outcome(e.status),
                e.latency_ms,
                if e.sent_to_server { "server" } else { "local" }
            ])?;
    }
    db.conn.execute(
        "INSERT INTO dns_cache_statistics VALUES(?1,?2,?3)
         ON CONFLICT(hour) DO UPDATE SET lookups=lookups+?2, sent_to_server=sent_to_server+?3",
        params![hour, lookups, sent],
    )?;
    tx.commit()
}

/// Clears the Windows resolver cache. Blocking.
pub fn flush_cache() -> Result<(), String> {
    run_hidden("ipconfig.exe", &["/flushdns".into()])
}

/// Runs scripts/dns.ps1 elevated. Windows shows a UAC prompt, which is the user's consent.
/// The script backs up the current settings first and refuses on VPN or domain machines. Blocking.
pub fn configure_system(servers: Option<(&[String], bool)>) -> Result<(), String> {
    let script = system::install_dir().join("scripts").join("dns.ps1");
    let script = script.to_str().ok_or("invalid install path")?.replace('\'', "''");
    let mut arguments = format!("-NoProfile -ExecutionPolicy Bypass -File \"{script}\"");
    match servers {
        Some((servers, doh)) => {
            let valid = (1..=4).contains(&servers.len()) && servers.iter().all(|s| s.parse::<IpAddr>().is_ok());
            if !valid {
                return Err("provide 1-4 IP addresses".into());
            }
            arguments.push_str(&format!(" -Action Apply -Servers {}", servers.join(",")));
            if doh {
                arguments.push_str(" -Doh");
            }
        }
        None => arguments.push_str(" -Action Restore"),
    }
    let command = format!(
        "$p = Start-Process powershell.exe -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ArgumentList '{arguments}'; exit $p.ExitCode"
    );
    run_hidden("powershell.exe", &["-NoProfile".into(), "-Command".into(), command]).map_err(|code| {
        match code.as_str() {
            "exit 2" => "Refused: a VPN connection is active. Disconnect it first.".into(),
            "exit 3" => "Refused: this PC is domain joined; its DNS is managed by your organisation.".into(),
            "exit 4" => "No backup exists, so there is nothing to restore.".into(),
            _ => "DNS change was cancelled or failed.".into(),
        }
    })
}

fn run_hidden(program: &str, args: &[String]) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    // Absolute paths prevent a planted executable from being picked up.
    let path = if program == "powershell.exe" {
        format!(r"{root}\System32\WindowsPowerShell\v1.0\{program}")
    } else {
        format!(r"{root}\System32\{program}")
    };
    let status = std::process::Command::new(path)
        .args(args)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("exit {}", status.code().unwrap_or(-1)))
    }
}
