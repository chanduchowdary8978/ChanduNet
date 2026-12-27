import { useEffect, useState } from "react";
import { Chart } from "../charts/Charts";
import { Card, Note, Stat, Table } from "../components/ui";
import { usePoll } from "../hooks/usePoll";
import { bytes, ms, Row, speed } from "../services/core";

export default function Overview() {
  const { data } = usePoll("overview", {}, 2000);
  const [live, setLive] = useState<Row[]>([]);

  useEffect(() => {
    if (data) setLive((l) => [...l.slice(-59), { ts: Math.floor(Date.now() / 1000), rx: data.rx_bps, tx: data.tx_bps }]);
  }, [data]);

  if (!data) return <Note>Waiting for ChanduNet Core…</Note>;
  return (
    <div className="space-y-4">
      {data.status.attribution_error && <Note>Per-application data is unavailable: {data.status.attribution_error}</Note>}
      {!data.status.monitoring && <Note>Monitoring is paused. Resume it in Settings.</Note>}
      <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
        <Stat label="Download" value={speed(data.rx_bps)} />
        <Stat label="Upload" value={speed(data.tx_bps)} />
        <Stat label="Latency" value={ms(data.quality.latency_ms)} hint="ICMP ping, not a speed test" />
        <Stat label="Today" value={bytes((data.today?.rx ?? 0) + (data.today?.tx ?? 0))} hint="Physical adapters" />
        <Stat label="Established connections" value={data.connections} />
        <Stat label="Connected browsers" value={data.browsers} hint="Profiles running the companion" />
        <Stat label="Monitored tabs" value={data.tabs} />
        <Stat label="DNS lookup, last hour" value={ms(data.dns_avg_ms)} />
      </div>
      <Card title="Live throughput">
        <Chart data={live} x="ts" format={speed} series={[{ key: "rx", name: "Download" }, { key: "tx", name: "Upload" }]} />
      </Card>
      <div className="grid gap-4 lg:grid-cols-2">
        <Card title="Top applications today">
          <Table rows={data.top_applications} sort="total" columns={[
            { key: "name", label: "Application" },
            { key: "total", label: "Total", numeric: true, render: (r) => bytes(r.total) },
          ]} />
        </Card>
        <Card title="Top domains today">
          <Table rows={data.top_domains} sort="total" columns={[
            { key: "domain", label: "Domain" },
            { key: "browser", label: "Browser" },
            { key: "total", label: "Total*", numeric: true, render: (r) => bytes(r.total) },
          ]} />
          <p className="mt-2 text-xs text-muted">*Measured plus estimated; see the Domains page.</p>
        </Card>
      </div>
    </div>
  );
}
