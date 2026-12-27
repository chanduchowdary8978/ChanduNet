import { useEffect, useState } from "react";
import { Card, Note } from "../components/ui";
import { core, Row, startCore } from "../services/core";

type Field = [key: string, label: string, kind: "bool" | "number" | "text"];

const GROUPS: [string, Field[]][] = [
  ["Startup and background", [
    ["start_with_windows", "Start Core with Windows", "bool"],
    ["monitoring_enabled", "Monitoring enabled", "bool"],
    ["tray_enabled", "Show tray icon", "bool"],
    ["hotkey", "Dashboard shortcut (e.g. Ctrl+Alt+N)", "text"],
  ]],
  ["Monitoring intervals", [
    ["quality_enabled", "Measure latency with ping", "bool"],
    ["ping_target", "Ping target (IPv4)", "text"],
    ["quality_interval_s", "Quality interval (seconds)", "number"],
    ["connections_interval_s", "Connection refresh (seconds)", "number"],
  ]],
  ["Privacy and retention", [
    ["retention_days", "Keep detailed data (days)", "number"],
    ["tab_history", "Keep per-tab history", "bool"],
    ["connection_history", "Keep connection history", "bool"],
    ["store_full_hostnames", "Store full hostnames, not only the main domain", "bool"],
  ]],
  ["Export", [["export_dir", "Export folder (blank = Downloads)", "text"]]],
];

export default function Settings({ onTheme }: { onTheme: (t: string) => void }) {
  const [config, setConfig] = useState<Row | null>(null);
  const [custom, setCustom] = useState("");
  const [message, setMessage] = useState("");

  const load = () => core("get_config").then((c) => { setConfig(c); setCustom(c.custom_dns.join(", ")); }, (e) => setMessage(String(e)));
  useEffect(() => { load(); }, []);

  if (!config) return (
    <div className="space-y-3">
      <Note>ChanduNet Core is not running. {message}</Note>
      <button className="btn" onClick={() => startCore().then(() => setTimeout(load, 1000), (e) => setMessage(String(e)))}>Start Core</button>
    </div>
  );

  const set = (key: string, value: unknown) => setConfig({ ...config, [key]: value });
  const save = async () => {
    const next: Row = { ...config, custom_dns: custom.split(",").map((s) => s.trim()).filter(Boolean) };
    try {
      await core("set_config", { config: next });
      onTheme(next.theme);
      setMessage("Saved.");
    } catch (e) {
      setMessage(String(e));
    }
  };
  const action = (cmd: string, args: Row, done: string) => core(cmd, args).then(() => { setMessage(done); load(); }, (e) => setMessage(String(e)));

  return (
    <div className="max-w-2xl space-y-4">
      <Card title="Appearance">
        <label className="flex items-center justify-between">Theme
          <select className="field" value={config.theme} onChange={(e) => set("theme", e.target.value)}>
            <option value="dark">Dark</option><option value="light">Light</option>
          </select>
        </label>
      </Card>
      {GROUPS.map(([title, fields]) => (
        <Card key={title} title={title}>
          <div className="space-y-2">
            {fields.map(([key, label, kind]) => (
              <label key={key} className="flex items-center justify-between gap-4">{label}
                {kind === "bool"
                  ? <input type="checkbox" checked={config[key]} onChange={(e) => set(key, e.target.checked)} />
                  : <input className="field w-56" type={kind} value={config[key]}
                      onChange={(e) => set(key, kind === "number" ? Number(e.target.value) : e.target.value)} />}
              </label>
            ))}
          </div>
        </Card>
      ))}
      <Card title="DNS configuration">
        <label className="flex items-center justify-between gap-4">Custom DNS servers (comma separated)
          <input className="field w-72" value={custom} onChange={(e) => setCustom(e.target.value)} />
        </label>
      </Card>
      <Card title="Browser integration">
        <p className="text-muted">Run scripts\configure-browsers.ps1 from the installation folder, then load the extension from its extensions folder. Browsers do not allow silent installation. See BROWSER_SETUP.md.</p>
      </Card>
      <div className="flex flex-wrap items-center gap-2">
        <button className="btn" onClick={save}>Save settings</button>
        <button className="btn" onClick={() => action("set_monitoring", { enabled: !config.monitoring_enabled }, "Updated.")}>
          {config.monitoring_enabled ? "Stop monitoring" : "Resume monitoring"}
        </button>
        <button className="btn" onClick={() => confirm("Delete all collected history?") && action("clear_history", {}, "History deleted.")}>Delete history</button>
        <button className="btn" onClick={() => confirm("Exit ChanduNet Core? Monitoring stops until it is started again.") &&
          core("shutdown").then(() => { setConfig(null); setMessage("Core stopped."); })}>Exit ChanduNet</button>
        <span className="text-muted">{message}</span>
      </div>
    </div>
  );
}
