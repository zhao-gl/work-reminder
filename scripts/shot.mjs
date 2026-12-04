// 用 CDP 精确设置视口后截图，避免 --window-size 与实际视口不一致产生的拼接伪影
import { writeFileSync } from "node:fs";

const PORT = 9333;
const [url, out, wStr, hStr, preScript] = process.argv.slice(2);
const width = Number(wStr || 780);
const height = Number(hStr || 500);

const list = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
const page = list.find((t) => t.type === "page" && t.url.includes("localhost:1420"));
if (!page) throw new Error("no page target");

const ws = new WebSocket(page.webSocketDebuggerUrl);
let id = 0;
const pending = new Map();
ws.addEventListener("message", (ev) => {
  const m = JSON.parse(ev.data);
  if (m.id && pending.has(m.id)) {
    pending.get(m.id)(m);
    pending.delete(m.id);
  }
});
await new Promise((r) => ws.addEventListener("open", r));
const send = (method, params = {}) =>
  new Promise((resolve) => {
    const mid = ++id;
    pending.set(mid, resolve);
    ws.send(JSON.stringify({ id: mid, method, params }));
  });

await send("Page.enable");
await send("Emulation.setDeviceMetricsOverride", {
  width,
  height,
  deviceScaleFactor: 2,
  mobile: false,
});
// 先清空再导航，确保 hash 变化触发整页重新加载（React 只在挂载时读 hash）
await send("Page.navigate", { url: "about:blank" });
await new Promise((r) => setTimeout(r, 250));
await send("Page.navigate", { url });
await new Promise((r) => setTimeout(r, 1800));

// 可选：截图前先执行一段 JS（例如点开某个 tab）
if (preScript) {
  await send("Runtime.evaluate", { expression: preScript });
  await new Promise((r) => setTimeout(r, 500));
}

const shot = await send("Page.captureScreenshot", { format: "png" });
const data = shot.result?.data;
if (!data) throw new Error("no screenshot data: " + JSON.stringify(shot).slice(0, 200));
writeFileSync(out, Buffer.from(data, "base64"));
console.log("saved", out, width + "x" + height);
ws.close();
process.exit(0);
