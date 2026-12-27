import { Area, AreaChart, Bar, BarChart, CartesianGrid, Legend, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { Row } from "../services/core";

const COLORS = ["rgb(56 189 248)", "rgb(167 139 250)", "rgb(251 191 36)"];
const tooltipStyle = { background: "rgb(var(--panel))", border: "1px solid rgb(var(--line))" };

interface Props {
  data: Row[];
  x: string;
  series: { key: string; name: string }[];
  format: (n: number) => string;
  bars?: boolean;
}

export function Chart({ data, x, series, format, bars }: Props) {
  const axes = (
    <>
      <CartesianGrid stroke="rgb(var(--line))" vertical={false} />
      <XAxis dataKey={x} stroke="rgb(var(--muted))" minTickGap={40}
        tickFormatter={(v) => (typeof v === "number" ? new Date(v * 1000).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) : v)} />
      <YAxis stroke="rgb(var(--muted))" width={80} tickFormatter={format} />
      <Tooltip contentStyle={tooltipStyle} formatter={(v) => format(Number(v))}
        labelFormatter={(v: any) => (typeof v === "number" ? new Date(v * 1000).toLocaleString() : v)} />
      <Legend />
    </>
  );
  return (
    <ResponsiveContainer width="100%" height={240}>
      {bars ? (
        <BarChart data={data}>
          {axes}
          {series.map((s, i) => <Bar key={s.key} dataKey={s.key} name={s.name} fill={COLORS[i]} isAnimationActive={false} />)}
        </BarChart>
      ) : (
        <AreaChart data={data}>
          {axes}
          {series.map((s, i) => (
            <Area key={s.key} dataKey={s.key} name={s.name} stroke={COLORS[i]} fill={COLORS[i]} fillOpacity={0.15} isAnimationActive={false} />
          ))}
        </AreaChart>
      )}
    </ResponsiveContainer>
  );
}
