import { invoke } from "@tauri-apps/api/core";

export type Row = Record<string, any>;
export type Range = "day" | "week" | "month";

/** Sends one command to ChanduNet Core. Errors are plain strings. */
export const core = <T = any>(cmd: string, args: Row = {}) =>
  invoke<T>("core_request", { request: { cmd, ...args } });

export const startCore = () => invoke("start_core");

export function bytes(n: number | null | undefined): string {
  if (n == null) return "-";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  while (n >= 1024 && i < units.length - 1) { n /= 1024; i++; }
  return `${n.toFixed(i ? 1 : 0)} ${units[i]}`;
}
export const speed = (n?: number | null) => (n == null ? "-" : `${bytes(n)}/s`);
export const ms = (n?: number | null) => (n == null ? "-" : `${n.toFixed(1)} ms`);
export const time = (ts?: number | null) => (ts ? new Date(ts * 1000).toLocaleString() : "-");
export const duration = (from: number) => {
  const s = Math.max(0, Math.floor(Date.now() / 1000 - from));
  return s < 60 ? `${s}s` : s < 3600 ? `${Math.floor(s / 60)}m` : `${Math.floor(s / 3600)}h ${Math.floor((s % 3600) / 60)}m`;
};
