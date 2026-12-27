// Applications, Browsers and Domains.
import { useState } from "react";
import { Chart } from "../charts/Charts";
import { Card, Column, ExportButton, Note, RangeSelect, Table } from "../components/ui";
import { usePoll } from "../hooks/usePoll";
import { bytes, core, Range, Row, speed, time } from "../services/core";

const size = (key: string, label: string): Column => ({ key, label, numeric: true, render: (r) => bytes(r[key]) });

export function Applications() {
  const [range, setRange] = useState<Range>("day");
  const [selected, setSelected] = useState<{ name: string; days: Row[] } | null>(null);
  const { data } = usePoll("applications", { range }, 2000);
  if (!data) return <Note>Loading…</Note>;
  return (
    <div className="space-y-4">
      {data.attribution_error && <Note>{data.attribution_error} No figures are estimated in its place.</Note>}
      <Card title="Running applications (since Core saw them)">
        <Table rows={data.running} sort="total" columns={[
          { key: "name", label: "Process" },
          { key: "pid", label: "PID", numeric: true },
          { key: "path", label: "Path" },
          { key: "started_at", label: "Started", render: (r) => time(r.started_at) },
          { key: "rx_bps", label: "Down", numeric: true, render: (r) => speed(r.rx_bps) },
          { key: "tx_bps", label: "Up", numeric: true, render: (r) => speed(r.tx_bps) },
          size("total", "Total"),
        ]} />
      </Card>
      <Card title="Consumption" actions={<><RangeSelect value={range} onChange={setRange} /><ExportButton dataset="applications" range={range} /></>}>
        <Table rows={data.history} sort="total"
          onRow={(r) => core<Row[]>("app_history", { app_id: r.id }).then((days) => setSelected({ name: r.name, days: days.reverse() }))}
          columns={[{ key: "name", label: "Application" }, { key: "path", label: "Path" }, size("rx", "Download"), size("tx", "Upload"), size("total", "Total")]} />
      </Card>
      {selected && (
        <Card title={`Daily history: ${selected.name}`}>
          <Chart bars data={selected.days} x="day" format={bytes} series={[{ key: "rx", name: "Download" }, { key: "tx", name: "Upload" }]} />
        </Card>
      )}
    </div>
  );
}

export function Browsers() {
  const { data } = usePoll("browsers", {}, 3000);
  const history = usePoll<Row[]>("tab_history", {}, 15000);
  if (!data) return <Note>Loading…</Note>;
  return (
    <div className="space-y-4">
      {!data.browsers.length && <Note>No browser companion is connected. See Settings, Browser integration.</Note>}
      {data.browsers.map((b: Row) => (
        <Card key={b.instance} title={`${b.browser} ${b.version}`}
          actions={<span className="text-muted">{b.connected ? "Connected" : "Not responding"} · {b.tabs.length} tabs · extension {b.ext_version}</span>}>
          <Table rows={b.tabs} sort="rx" columns={[
            { key: "tab_id", label: "Tab", numeric: true },
            { key: "domain", label: "Domain" },
            { key: "active", label: "Active", render: (r) => (r.active ? "Yes" : "") },
            { key: "requests", label: "Requests", numeric: true },
            { key: "cached", label: "Cached", numeric: true },
            size("rx", "Download"), size("tx", "Upload"),
            size("rx_measured", "Measured"), size("rx_estimated", "Estimated"),
            { key: "unsized_requests", label: "Unknown size", numeric: true },
          ]} />
          <p className="mt-2 text-xs text-muted">
            Not tied to a tab this session: {b.untabbed.requests} requests, {bytes(b.untabbed.rxMeasured + b.untabbed.rxEstimated)}.
          </p>
        </Card>
      ))}
      {!!data.process_bytes.length && (
        <Card title="Browser process traffic today (Windows telemetry)">
          <Table rows={data.process_bytes} columns={[{ key: "process", label: "Process" }, size("rx", "Download"), size("tx", "Upload")]} />
          <p className="mt-2 text-xs text-muted">The gap between this and tab totals is traffic the extension cannot attribute or size.</p>
        </Card>
      )}
      <Card title="Closed tabs" actions={<ExportButton dataset="tabs" />}>
        <Table rows={history.data ?? []} sort="closed_at" columns={[
          { key: "browser", label: "Browser" }, { key: "domain", label: "Domain" },
          { key: "opened_at", label: "Opened", render: (r) => time(r.opened_at) },
          { key: "closed_at", label: "Closed", render: (r) => time(r.closed_at) },
          { key: "close_reason", label: "Reason" },
          { key: "requests", label: "Requests", numeric: true }, size("rx", "Download"), size("tx", "Upload"),
        ]} />
      </Card>
    </div>
  );
}

export function Domains() {
  const [range, setRange] = useState<Range>("day");
  const [browser, setBrowser] = useState("");
  const { data } = usePoll<Row[]>("domains", { range }, 5000);
  const rows = data ?? [];
  const browsers = [...new Set(rows.map((r) => r.browser as string))];
  return (
    <Card title="Domains" actions={<>
      <select className="field" value={browser} onChange={(e) => setBrowser(e.target.value)} aria-label="Browser">
        <option value="">All browsers</option>
        {browsers.map((b) => <option key={b}>{b}</option>)}
      </select>
      <RangeSelect value={range} onChange={setRange} />
      <ExportButton dataset="domains" range={range} />
    </>}>
      <Table rows={rows.filter((r) => !browser || r.browser === browser)} sort="total" columns={[
        { key: "domain", label: "Domain" }, { key: "browser", label: "Browser" },
        { key: "requests", label: "Requests", numeric: true }, { key: "cached", label: "Cached", numeric: true },
        size("rx_measured", "Down (measured)"), size("rx_estimated", "Down (estimated)"),
        size("tx_measured", "Up (measured)"), size("tx_estimated", "Up (estimated)"),
        { key: "unsized_requests", label: "Unknown size", numeric: true }, size("total", "Total"),
      ]} />
      <p className="mt-2 text-xs text-muted">Estimates come from declared content lengths and are not exact wire bytes.</p>
    </Card>
  );
}
