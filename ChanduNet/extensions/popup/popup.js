const api = globalThis.browser ?? globalThis.chrome;
const $ = (id) => document.getElementById(id);

function bytes(n) {
  const units = ["B", "KB", "MB", "GB"];
  let i = 0;
  while (n >= 1024 && i < units.length - 1) { n /= 1024; i++; }
  return `${n.toFixed(i ? 1 : 0)} ${units[i]}`;
}

async function refresh() {
  const s = await api.runtime.sendMessage({ type: "status" });
  if (!s) return;
  const c = s.totals;
  $("grant").hidden = s.permitted;
  $("browser").value = s.browser;
  $("tab").textContent = s.tab || "-";
  $("domain").textContent = s.domain || "-";
  $("requests").textContent = `${c.requests} (${c.cached})`;
  $("rxm").textContent = bytes(c.rxMeasured);
  $("rxe").textContent = bytes(c.rxEstimated);
  $("tx").textContent = bytes(c.txMeasured + c.txEstimated) + (c.txEstimated ? " (est.)" : "");
  $("unsized").textContent = `${c.unsizedRequests} requests`;
  $("host").textContent = s.browserConnected ? "Connected" : "Not connected";
  $("core").textContent = s.paused ? "Paused" : s.coreConnected ? "Connected" : "Not connected";
}

$("grant").addEventListener("click", () => api.permissions.request({ origins: ["<all_urls>"] }));
$("browser").addEventListener("change", (e) => api.runtime.sendMessage({ type: "setBrowser", name: e.target.value }));
refresh();
setInterval(refresh, 2000); // runs only while the popup is open
