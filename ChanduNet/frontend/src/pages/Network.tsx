// DNS Intelligence, Network Quality, Connections, Data Usage and History.
import { useState } from "react";
import { Chart } from "../charts/Charts";
import { Card, ExportButton, Note, Stat, Table } from "../components/ui";
import { usePoll } from "../hooks/usePoll";
import { bytes, core, duration, ms, Row, speed, time } from "../services/core";

export function Dns() {
  const { data, refresh } = usePoll("dns", {}, 5000);
  const [busy, setBusy] = useState("");
  const [message, setMessage] = useState("");
  const [provider, setProvider] = useState("Cloudflare");
  const [doh, setDoh] = useState(false);
  if (!data) return <Note>Loading…</Note>;

  const choices: Row[] = [...data.available, ...(data.custom.length ? [{ name: "Custom", servers: data.custom }] : [])];
  const run = async (label: string, cmd: string, args: Row = {}) => {
    setBusy(label);
    setMessage("");
    try {
      await core(cmd, args);
      setMessage(`${label}: done`);
    } catch (e) {
      setMessage(`${label}: ${e}`);
    }
    setBusy("");
    refresh();
  };
  const cache = data.cache ?? {};
  const local = Math.max(0, (cache.lookups ?? 0) - (cache.sent_to_server ?? 0));

  return (
    <div className="space-y-4">
      <Note>DNS lookup time is separate from latency and download speed. Changing resolvers does not add bandwidth. This build can benchmark resolvers and manage Windows DNS settings, but system lookup history and cache statistics are unavailable while schema-aware ETW parsing is disabled. ChanduNet does not run a transparent DNS cache or proxy.</Note>
      <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
        <Stat label="Current provider" value={data.provider} hint={data.servers.join(", ")} />
        <Stat label="Lookups, 24 h" value={data.observing ? cache.lookups : "-"} />
        <Stat label="No upstream query observed, 24 h" value={data.observing && cache.lookups ? `${Math.round((local / cache.lookups) * 100)}%` : "-"}
          hint="Inference only; not a direct DNS cache-hit measurement" />
        <Stat label="Failures and timeouts, 24 h" value={cache.failures ?? 0} />
      </div>
      {!data.observing && <Note>System DNS lookup history is unavailable in this build. This is an implementation limitation, not a permissions setting.</Note>}

      <Card title="Provider comparison (last 24 hours)"
        actions={<button className="btn" disabled={!!busy} onClick={() => run("Benchmark", "dns_benchmark")}>{busy === "Benchmark" ? "Measuring…" : "Run benchmark"}</button>}>
        <Table rows={data.benchmarks} columns={[
          { key: "provider", label: "Provider" },
          { key: "avg_ms", label: "Average", numeric: true, render: (r) => ms(r.avg_ms) },
          { key: "min_ms", label: "Best", numeric: true, render: (r) => ms(r.min_ms) },
          { key: "probes", label: "Probes", numeric: true },
          { key: "failures", label: "Failures", numeric: true },
          { key: "timeouts", label: "Timeouts", numeric: true },
          { key: "last_run", label: "Last run", render: (r) => time(r.last_run) },
        ]} />
        <p className="mt-2 text-xs text-muted">A benchmark queries four well-known names at each listed provider.</p>
      </Card>

      <Card title="Configuration">
        <div className="flex flex-wrap items-center gap-3">
          <select className="field" value={provider} onChange={(e) => setProvider(e.target.value)} aria-label="Provider">
            {choices.map((c) => <option key={c.name}>{c.name}</option>)}
          </select>
          <label className="flex items-center gap-1"><input type="checkbox" checked={doh} onChange={(e) => setDoh(e.target.checked)} /> Use DNS-over-HTTPS</label>
          <button className="btn" disabled={!!busy} onClick={() => {
            const servers = choices.find((c) => c.name === provider)!.servers;
            if (confirm(`Change the DNS servers of your active adapters to ${servers.join(", ")}? Current settings are backed up.`))
              run("Apply", "dns_apply", { servers, doh });
          }}>Apply…</button>
          <button className="btn" disabled={!!busy} onClick={() => run("Restore", "dns_restore")}>Restore previous / system default</button>
          <button className="btn" disabled={!!busy} onClick={() => run("Flush cache", "dns_flush")}>Flush Windows DNS cache</button>
        </div>
        <p className="mt-2 text-muted">{message || "Applying or restoring shows a Windows administrator prompt."}</p>
      </Card>

      <Card title="Resolution history (system events unavailable; benchmark records are separate)">
        <Table rows={data.history} sort="ts" columns={[
          { key: "ts", label: "Time", render: (r) => time(r.ts) },
          { key: "name", label: "Domain" },
          { key: "qtype", label: "Type", numeric: true },
          { key: "outcome", label: "Outcome" },
          { key: "source", label: "Answered by" },
          { key: "latency_ms", label: "Time taken", numeric: true, render: (r) => ms(r.latency_ms) },
        ]} />
      </Card>
    </div>
  );
}

export function Quality() {
  const [minutes, setMinutes] = useState(60);
  const { data } = usePoll("quality", { minutes }, 5000);
  if (!data) return <Note>Loading…</Note>;
  const q = data.current;
  return (
    <div className="space-y-4">
      <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
        <Stat label="Latency" value={ms(q.latency_ms)} />
        <Stat label="Jitter" value={ms(q.jitter_ms)} />
        <Stat label="Packet loss" value={q.loss_pct == null ? "-" : `${q.loss_pct}%`} hint="Out of 4 pings" />
        <Stat label="Wi-Fi" value={q.wifi_ssid ?? "-"} hint={q.wifi_signal == null ? "Unavailable or wired" : `Signal ${q.wifi_signal}%`} />
      </div>
      <Note>These are local measurements to your ping target, not an internet speed test.</Note>
      <select className="field" value={minutes} onChange={(e) => setMinutes(Number(e.target.value))} aria-label="Period">
        <option value={60}>Last hour</option><option value={1440}>Last day</option><option value={10080}>Last week</option>
      </select>
      <Card title="Latency and jitter">
        <Chart data={data.samples} x="ts" format={(n) => `${n.toFixed(0)} ms`} series={[{ key: "latency_ms", name: "Latency" }, { key: "jitter_ms", name: "Jitter" }]} />
      </Card>
      <Card title="Packet loss"><Chart data={data.samples} x="ts" format={(n) => `${n.toFixed(0)}%`} series={[{ key: "loss_pct", name: "Loss" }]} /></Card>
      <Card title="Sampled throughput"><Chart data={data.samples} x="ts" format={speed} series={[{ key: "rx_bps", name: "Download" }, { key: "tx_bps", name: "Upload" }]} /></Card>
      <Card title="Disconnections">
        <Table rows={data.events} sort="ts" columns={[{ key: "ts", label: "Time", render: (r) => time(r.ts) }, { key: "kind", label: "Event" }]} />
      </Card>
    </div>
  );
}

export function Connections() {
  const live = usePoll<Row[]>("connections", {}, 4000);
  const [proto, setProto] = useState("");
  const [state, setState] = useState("");
  const rows = live.data ?? [];
  const states = [...new Set(rows.map((r) => r.state as string))].sort();
  return (
    <Card title="Active connections" actions={<>
      <select className="field" value={proto} onChange={(e) => setProto(e.target.value)} aria-label="Protocol">
        <option value="">All protocols</option><option>TCP</option><option>UDP</option>
      </select>
      <select className="field" value={state} onChange={(e) => setState(e.target.value)} aria-label="State">
        <option value="">All states</option>{states.map((s) => <option key={s}>{s}</option>)}
      </select>
    </>}>
      <Table rows={rows.filter((r) => (!proto || r.proto === proto) && (!state || r.state === state))} sort="first_seen" columns={[
        { key: "process", label: "Process" }, { key: "pid", label: "PID", numeric: true }, { key: "proto", label: "Protocol" },
        { key: "local_addr", label: "Local address" }, { key: "local_port", label: "Local port", numeric: true },
        { key: "remote_addr", label: "Remote IP" }, { key: "remote_port", label: "Remote port", numeric: true },
        { key: "state", label: "State" },
        { key: "first_seen", label: "Seen for", numeric: true, render: (r) => duration(r.first_seen) },
      ]} />
      <p className="mt-2 text-xs text-muted">Visibility only. Windows does not expose UDP peers here, and ChanduNet never blocks or closes connections.</p>
    </Card>
  );
}

export function DataUsage() {
  const [days, setDays] = useState(30);
  const { data } = usePoll<Row[]>("usage", { days }, 15000);
  const rows = data ?? [];
  const sum = (n: number) => rows.slice(0, n).reduce((a, r) => a + r.total, 0);
  return (
    <div className="space-y-4">
      <div className="grid grid-cols-3 gap-3">
        <Stat label="Latest day" value={bytes(sum(1))} /><Stat label="Last 7 recorded days" value={bytes(sum(7))} />
        <Stat label={`Last ${rows.length} recorded days`} value={bytes(sum(rows.length))} />
      </div>
      <Card title="Daily usage" actions={<>
        <select className="field" value={days} onChange={(e) => setDays(Number(e.target.value))} aria-label="Days">
          <option value={7}>7 days</option><option value={30}>30 days</option><option value={365}>1 year</option>
        </select>
        <ExportButton dataset="usage" />
      </>}>
        <Chart bars data={[...rows].reverse()} x="day" format={bytes} series={[{ key: "rx", name: "Download" }, { key: "tx", name: "Upload" }]} />
      </Card>
    </div>
  );
}

export function History() {
  const { data } = usePoll<Row[]>("connection_history", {}, 15000);
  return (
    <Card title="Connection history (remote TCP)" actions={<ExportButton dataset="connections" />}>
      <Table rows={data ?? []} sort="last_seen" columns={[
        { key: "process", label: "Process" }, { key: "remote_addr", label: "Remote IP" },
        { key: "remote_port", label: "Port", numeric: true }, { key: "state", label: "Last state" },
        { key: "first_seen", label: "First seen", render: (r) => time(r.first_seen) },
        { key: "last_seen", label: "Last seen", numeric: true, render: (r) => time(r.last_seen) },
      ]} />
    </Card>
  );
}
