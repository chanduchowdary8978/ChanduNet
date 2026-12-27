import { ReactNode, useMemo, useState } from "react";
import { core, Range, Row } from "../services/core";

export const Card = ({ title, children, actions }: { title?: string; children: ReactNode; actions?: ReactNode }) => (
  <section className="rounded-lg border border-line bg-panel p-4">
    {(title || actions) && (
      <header className="mb-3 flex items-center justify-between gap-2">
        <h2 className="font-semibold">{title}</h2>
        <div className="flex gap-2">{actions}</div>
      </header>
    )}
    {children}
  </section>
);

export const Stat = ({ label, value, hint }: { label: string; value: ReactNode; hint?: string }) => (
  <Card>
    <div className="text-muted">{label}</div>
    <div className="mt-1 text-2xl font-semibold tabular-nums">{value}</div>
    {hint && <div className="mt-1 text-xs text-muted">{hint}</div>}
  </Card>
);

export const Note = ({ children }: { children: ReactNode }) => (
  <p className="rounded border border-line bg-panel px-3 py-2 text-muted">{children}</p>
);

export const RangeSelect = ({ value, onChange }: { value: Range; onChange: (r: Range) => void }) => (
  <select className="field" value={value} onChange={(e) => onChange(e.target.value as Range)} aria-label="Time range">
    <option value="day">Today</option>
    <option value="week">7 days</option>
    <option value="month">30 days</option>
  </select>
);

export function ExportButton({ dataset, range = "day" }: { dataset: string; range?: Range }) {
  const [result, setResult] = useState("");
  return (
    <>
      <button className="btn" onClick={() =>
        core("export", { dataset, range }).then((r) => setResult(`Saved ${r.path}`), (e) => setResult(String(e)))}>
        Export CSV
      </button>
      {result && <span className="self-center text-xs text-muted">{result}</span>}
    </>
  );
}

export interface Column {
  key: string;
  label: string;
  render?: (row: Row) => ReactNode;
  numeric?: boolean;
}

/** Sortable, searchable table. Rendering is capped to keep the dashboard light. */
export function Table({ rows, columns, sort, onRow }: {
  rows: Row[]; columns: Column[]; sort?: string; onRow?: (row: Row) => void;
}) {
  const [query, setQuery] = useState("");
  const [order, setOrder] = useState({ key: sort ?? columns[0].key, desc: !!sort });

  const visible = useMemo(() => {
    const q = query.trim().toLowerCase();
    const filtered = q
      ? rows.filter((r) => columns.some((c) => String(r[c.key] ?? "").toLowerCase().includes(q)))
      : [...rows];
    return filtered.sort((a, b) => {
      const x = a[order.key], y = b[order.key];
      const result = typeof x === "number" && typeof y === "number" ? x - y : String(x ?? "").localeCompare(String(y ?? ""));
      return order.desc ? -result : result;
    });
  }, [rows, columns, query, order]);

  return (
    <div>
      <input className="field mb-2 w-64" placeholder="Search / filter" value={query} onChange={(e) => setQuery(e.target.value)} />
      <div className="max-h-[60vh] overflow-auto">
        <table className="w-full">
          <thead className="sticky top-0 bg-panel">
            <tr>
              {columns.map((c) => (
                <th key={c.key} className={`cursor-pointer border-b border-line p-2 font-medium text-muted ${c.numeric ? "text-right" : "text-left"}`}
                  onClick={() => setOrder({ key: c.key, desc: order.key === c.key ? !order.desc : !!c.numeric })}>
                  {c.label}{order.key === c.key ? (order.desc ? " ↓" : " ↑") : ""}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {visible.slice(0, 300).map((row, i) => (
              <tr key={i} className={`border-b border-line/50 ${onRow ? "cursor-pointer hover:bg-bg" : ""}`} onClick={() => onRow?.(row)}>
                {columns.map((c) => (
                  <td key={c.key} className={`max-w-xs truncate p-2 ${c.numeric ? "text-right tabular-nums" : ""}`}>
                    {c.render ? c.render(row) : row[c.key] ?? "-"}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {!visible.length && <p className="py-4 text-center text-muted">No data yet.</p>}
      {visible.length > 300 && <p className="pt-2 text-xs text-muted">Showing 300 of {visible.length}; refine the search.</p>}
    </div>
  );
}
