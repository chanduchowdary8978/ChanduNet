import { StrictMode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import { usePoll } from "./hooks/usePoll";
import { Connections, DataUsage, Dns, History, Quality } from "./pages/Network";
import Overview from "./pages/Overview";
import Settings from "./pages/Settings";
import { Applications, Browsers, Domains } from "./pages/Traffic";
import { core, startCore } from "./services/core";

const PAGES = ["Overview", "Applications", "Browsers", "Domains", "DNS Intelligence", "Network Quality",
  "Connections", "Data Usage", "History", "Settings"] as const;

function App() {
  const [page, setPage] = useState<(typeof PAGES)[number]>("Overview");
  const [theme, setTheme] = useState("dark");
  const status = usePoll("status", {}, 5000);

  useEffect(() => { document.documentElement.classList.toggle("light", theme === "light"); }, [theme]);
  const online = status.data && !status.error;
  useEffect(() => { if (online) core("get_config").then((c) => setTheme(c.theme)); }, [!!online]);

  const views = {
    "Overview": <Overview />, "Applications": <Applications />, "Browsers": <Browsers />, "Domains": <Domains />,
    "DNS Intelligence": <Dns />, "Network Quality": <Quality />, "Connections": <Connections />,
    "Data Usage": <DataUsage />, "History": <History />, "Settings": <Settings onTheme={setTheme} />,
  };

  return (
    <div className="flex h-screen">
      <nav className="flex w-48 shrink-0 flex-col gap-1 border-r border-line bg-panel p-3">
        <div className="mb-3 px-2 text-lg font-semibold text-accent">ChanduNet</div>
        {PAGES.map((p) => (
          <button key={p} onClick={() => setPage(p)} aria-current={page === p ? "page" : undefined}
            className={`rounded px-2 py-1.5 text-left ${page === p ? "bg-accent/15 text-accent" : "hover:bg-bg"}`}>{p}</button>
        ))}
        <div className="mt-auto px-2 text-xs text-muted">
          {online ? (status.data.monitoring ? "● Monitoring" : "○ Paused") : "Core not running"}
          {status.data?.hotkey_failed && <div>Shortcut unavailable. Choose another in Settings.</div>}
        </div>
      </nav>
      <main className="flex-1 overflow-auto p-5">
        {status.error === "core_unavailable" && (
          <div className="mb-4 flex items-center gap-3 rounded border border-line bg-panel p-3">
            ChanduNet Core is not running.
            <button className="btn" onClick={() => startCore().then(status.refresh)}>Start Core</button>
          </div>
        )}
        <h1 className="mb-4 text-xl font-semibold">{page}</h1>
        {views[page]}
      </main>
    </div>
  );
}

createRoot(document.getElementById("root")!).render(<StrictMode><App /></StrictMode>);
