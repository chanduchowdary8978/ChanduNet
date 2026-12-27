// ChanduNet Browser Companion. Event driven: no page scripts, no polling of tabs.
// Only hostnames and byte counts leave this file; never URLs, titles or content.
const api = globalThis.browser ?? globalThis.chrome;
const HOST = "com.chandunet.host";
const FLUSH_MS = 2000;
const MAX_USAGE_KEYS = 2000;
const MAX_PENDING = 2000;
const isFirefox = api.runtime.getURL("").startsWith("moz-extension:");

let port = null;
let coreConnected = false;
let paused = false;
let instance = "";
let browserName = "";
let flushTimer = null;
let retryMs = 1000;
let reconnectTimer = null;

const tabs = new Map(); // id -> {id, host, active}
const dirty = new Map(); // tab id -> mutation generation
const closed = new Map(); // tab id -> mutation generation
const usage = new Map(); // "tabId|host" -> delta
let mutationGeneration = 0;
let pendingBatch = null;
let fullSnapshotNeeded = true;
const totals = new Map(); // tabId -> counters, for the popup only
const uploads = new Map(); // requestId -> estimated request body bytes

const emptyCounters = () => ({
  requests: 0, cached: 0, unsizedRequests: 0,
  rxMeasured: 0, rxEstimated: 0, txMeasured: 0, txEstimated: 0,
});

function hostOf(url) {
  try {
    const u = new URL(url);
    return /^(https?|wss?):$/.test(u.protocol) ? u.hostname : "";
  } catch {
    return "";
  }
}

function detectBrowser() {
  const ua = navigator.userAgent;
  if (isFirefox) return "Firefox";
  if (navigator.brave) return "Brave";
  if (ua.includes("Edg/")) return "Microsoft Edge";
  if (ua.includes("OPR/")) return "Opera";
  if (ua.includes("Vivaldi")) return "Vivaldi"; // often hidden; selectable in the popup
  return "Google Chrome";
}

const browserVersion = () =>
  (navigator.userAgent.match(/(?:Firefox|Edg|OPR|Vivaldi|Chrome)\/([\d.]+)/) || [])[1] || "";

function post(message) {
  if (!port) return false;
  try {
    port.postMessage(message);
    return true;
  } catch {
    disconnect();
    return false;
  }
}

function hello() {
  post({
    type: "hello", instance, browser: browserName,
    browserVersion: browserVersion(), extVersion: api.runtime.getManifest().version,
  });
}

function markDirty(id) {
  mutationGeneration += 1;
  dirty.set(id, mutationGeneration);
}

function snapshot() {
  fullSnapshotNeeded = true;
  scheduleFlush();
}

function scheduleReconnect() {
  if (reconnectTimer !== null || !instance) return;
  const delay = retryMs;
  retryMs = Math.min(retryMs * 2, 60000);
  reconnectTimer = setTimeout(() => {
    reconnectTimer = null;
    connect();
  }, delay);
}

function disconnect(target = port) {
  if (!target) {
    scheduleReconnect();
    return;
  }
  // A late onDisconnect from an older port must never clear a newer connection.
  if (port === target) {
    port = null;
    coreConnected = false;
  }
  try { target.disconnect(); } catch {}
  scheduleReconnect();
}

function connect() {
  if (port || !instance) return;
  let connectedPort;
  try {
    connectedPort = api.runtime.connectNative(HOST);
    port = connectedPort;
  } catch (error) {
    console.warn("[ChanduNet] Native host connection could not be opened:", String(error));
    port = null;
    coreConnected = false;
    scheduleReconnect();
    return;
  }

  connectedPort.onMessage.addListener((reply) => {
    // Ignore messages from a port superseded by a reconnect.
    if (port !== connectedPort) return;
    if (reply?.ok === true) {
      paused = false;
      retryMs = 1000;
      if (reconnectTimer !== null) {
        clearTimeout(reconnectTimer);
        reconnectTimer = null;
      }
      let resentPending = false;
      if (!coreConnected) {
        coreConnected = true;
        if (pendingBatch) {
          // Resend the same ID: Core deduplicates it if it committed before disconnect.
          post(pendingBatch.message);
          resentPending = true;
        } else {
          snapshot();
        }
      }
      const ack = reply.data?.batch_id;
      if (pendingBatch && ack && ack === pendingBatch.id) acknowledgeBatch();
      else if (pendingBatch && coreConnected && !paused && !ack && !resentPending) post(pendingBatch.message);
    } else if (reply?.error === "unknown_instance") {
      coreConnected = false;
      hello();
    } else if (reply?.error === "monitoring_paused") {
      paused = true;
    } else {
      coreConnected = false;
      console.warn("[ChanduNet] Core rejected a browser message:", String(reply?.error || "invalid response"));
      disconnect(connectedPort);
    }
  });

  connectedPort.onDisconnect.addListener(() => {
    const reason = api.runtime.lastError?.message;
    // A stale port's disconnect event must not mutate the active port state.
    if (port !== connectedPort) return;
    port = null;
    coreConnected = false;
    if (reason) console.warn("[ChanduNet] Native host disconnected:", reason);
    scheduleReconnect();
  });

  hello();
}

function scheduleFlush() {
  if (flushTimer === null) flushTimer = setTimeout(flush, FLUSH_MS);
}

function subtractCounters(current, sent) {
  for (const key of Object.keys(sent)) current[key] = Math.max(0, (current[key] || 0) - sent[key]);
}

function acknowledgeBatch() {
  const sent = pendingBatch;
  if (!sent) return;
  for (const [id, generation] of sent.dirtyVersions) {
    if (dirty.get(id) === generation) dirty.delete(id);
  }
  for (const [id, generation] of sent.closedVersions) {
    if (closed.get(id) === generation) closed.delete(id);
  }
  for (const [key, counters] of sent.usage) {
    const current = usage.get(key);
    if (!current) continue;
    subtractCounters(current, counters);
    if (Object.values(current).every((value) => value === 0)) usage.delete(key);
  }
  if (sent.full) fullSnapshotNeeded = false;
  pendingBatch = null;
  api.storage.session?.set({ totals: [...totals] });
  scheduleFlush();
}

function flush() {
  flushTimer = null;
  if (!coreConnected || paused || pendingBatch) return;
  if (!fullSnapshotNeeded && !dirty.size && !closed.size && !usage.size) return;
  const id = crypto.randomUUID();
  const dirtyVersions = [...dirty.entries()].slice(0, 1000);
  const closedVersions = [...closed.entries()].slice(0, 2000);
  const usageSnapshot = [...usage.entries()].slice(0, 2000).map(([key, value]) => [key, { ...value }]);
  const full = fullSnapshotNeeded;
  const message = {
    type: "batch", instance, batchId: id, full,
    tabs: full ? [...tabs.values()].slice(0, 1000) : dirtyVersions.map(([tabId]) => tabs.get(tabId)).filter(Boolean),
    closed: closedVersions.map(([tabId]) => tabId),
    usage: usageSnapshot.map(([, value]) => value),
  };
  pendingBatch = { id, full, dirtyVersions, closedVersions, usage: usageSnapshot, message };
  if (!post(message)) {
    pendingBatch = null;
    disconnect();
  }
}

function record(tabId, host, delta) {
  if (!host) return;
  const key = `${tabId}|${host}`;
  let entry = usage.get(key);
  if (!entry) {
    if (usage.size >= MAX_USAGE_KEYS) return;
    entry = { tabId, host, ...emptyCounters() };
    usage.set(key, entry);
  }
  let total = totals.get(tabId);
  if (!total) totals.set(tabId, (total = emptyCounters()));
  for (const [name, value] of Object.entries(delta)) {
    entry[name] += value;
    total[name] += value;
  }
  scheduleFlush();
}

function updateTab(tab) {
  if (tab.incognito || tab.id === undefined || tab.id < 0) return;
  const next = { id: tab.id, host: hostOf(tab.url || ""), active: !!tab.active };
  const old = tabs.get(tab.id);
  if (old && old.host === next.host && old.active === next.active) return;
  tabs.set(tab.id, next);
  markDirty(tab.id);
  closed.delete(tab.id);
  scheduleFlush();
}

api.tabs.onCreated.addListener(updateTab);
api.tabs.onUpdated.addListener((_id, change, tab) => {
  if (change.url || change.status === "complete") updateTab(tab);
});
api.tabs.onActivated.addListener(({ tabId, windowId }) => {
  for (const tab of tabs.values()) if (tab.id !== tabId && tab.active) markDirty(tab.id);
  api.tabs.query({ windowId }).then((list) => list.forEach(updateTab));
});
api.tabs.onRemoved.addListener((tabId) => {
  tabs.delete(tabId);
  dirty.delete(tabId);
  totals.delete(tabId);
  mutationGeneration += 1;
  closed.set(tabId, mutationGeneration);
  scheduleFlush();
});

// Network observation (non-blocking: requests are never modified or delayed).
const filter = { urls: ["<all_urls>"] };

api.webRequest.onBeforeRequest.addListener(
  (details) => {
    const raw = details.requestBody?.raw;
    if (!raw || details.incognito) return;
    const bytes = raw.reduce((sum, part) => sum + (part.bytes?.byteLength || 0), 0);
    if (bytes && uploads.size < MAX_PENDING) uploads.set(details.requestId, bytes);
  },
  filter,
  ["requestBody"],
);

api.webRequest.onCompleted.addListener(
  (details) => {
    const upload = uploads.get(details.requestId) || 0;
    uploads.delete(details.requestId);
    if (details.incognito) return;
    const delta = { requests: 1 };
    if (details.fromCache) {
      delta.cached = 1;
    } else if (isFirefox && typeof details.responseSize === "number") {
      // Firefox reports transferred sizes including headers.
      delta.rxMeasured = details.responseSize;
      delta.txMeasured = details.requestSize || 0;
    } else {
      // Chromium exposes only the declared length, so this is an estimate.
      const header = details.responseHeaders?.find((h) => h.name.toLowerCase() === "content-length");
      const length = header ? Number(header.value) : NaN;
      if (details.method === "HEAD" || details.statusCode === 204 || details.statusCode === 304) {
        // no response body
      } else if (Number.isFinite(length) && length >= 0) {
        delta.rxEstimated = length;
      } else {
        delta.unsizedRequests = 1;
      }
      if (upload) delta.txEstimated = upload;
    }
    record(details.tabId, hostOf(details.url), delta);
  },
  filter,
  ["responseHeaders"],
);

api.webRequest.onErrorOccurred.addListener((details) => uploads.delete(details.requestId), filter);

// Heartbeat and reconnection; alarms also wake a suspended background.
api.alarms.create("heartbeat", { periodInMinutes: 0.5 });
api.alarms.onAlarm.addListener(() => {
  if (!port) connect();
  else if (coreConnected && !paused) post({ type: "ping", instance });
  else hello();
});
api.runtime.onStartup.addListener(() => {});
api.permissions.onAdded.addListener(() => api.runtime.reload());

self.addEventListener("unhandledrejection", (event) => {
  post({ type: "error", instance, message: String(event.reason).slice(0, 200) });
});

api.runtime.onMessage.addListener((message, _sender, respond) => {
  if (message.type === "setBrowser") {
    browserName = message.name;
    api.storage.local.set({ browserName });
    hello();
    respond(true);
    return;
  }
  if (message.type !== "status") return;
  Promise.all([
    api.tabs.query({ active: true, currentWindow: true }),
    api.permissions.contains({ origins: ["<all_urls>"] }),
  ]).then(([[tab], permitted]) => {
    respond({
      browser: browserName,
      tab: tab?.title || "",
      domain: hostOf(tab?.url || ""),
      totals: totals.get(tab?.id) || emptyCounters(),
      browserConnected: !!port,
      coreConnected,
      paused,
      permitted,
    });
  });
  return true; // respond asynchronously
});

async function init() {
  const stored = await api.storage.local.get(["instance", "browserName"]);
  instance = stored.instance || crypto.randomUUID();
  if (!stored.instance) await api.storage.local.set({ instance });
  browserName = stored.browserName || detectBrowser();
  const session = await api.storage.session?.get("totals");
  for (const [id, value] of session?.totals || []) totals.set(id, value);
  (await api.tabs.query({})).forEach(updateTab);
  connect();
}
init();
