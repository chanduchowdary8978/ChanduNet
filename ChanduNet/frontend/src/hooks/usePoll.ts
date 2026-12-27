import { useCallback, useEffect, useState } from "react";
import { core, Row } from "../services/core";

/** Refreshes a Core query while the window is visible. */
export function usePoll<T = any>(cmd: string, args: Row = {}, intervalMs = 3000) {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState("");
  const key = JSON.stringify(args);

  const refresh = useCallback(async () => {
    try {
      setData(await core<T>(cmd, JSON.parse(key)));
      setError("");
    } catch (e) {
      setError(String(e));
    }
  }, [cmd, key]);

  useEffect(() => {
    let timer: number;
    let alive = true;
    const loop = async () => {
      if (!document.hidden) await refresh();
      if (alive) timer = window.setTimeout(loop, intervalMs);
    };
    loop();
    return () => { alive = false; clearTimeout(timer); };
  }, [refresh, intervalMs]);

  return { data, error, refresh };
}
