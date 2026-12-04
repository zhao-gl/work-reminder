// 用 CDP 派发真实按键，验证 Ctrl+←/→ 切换面板（含覆盖输入框内的按词移动）
const PORT = 9333;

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

const evalJs = async (expression) => {
  const r = await send("Runtime.evaluate", { expression, returnByValue: true });
  return r.result?.result?.value;
};

await send("Page.enable");
await send("Runtime.enable");
await send("Emulation.setDeviceMetricsOverride", {
  width: 780,
  height: 340,
  deviceScaleFactor: 2,
  mobile: false,
});
await send("Page.navigate", { url: "about:blank" });
await new Promise((r) => setTimeout(r, 250));
await send("Page.navigate", { url: "http://localhost:1420/#composer" });
await new Promise((r) => setTimeout(r, 1600));

// 标签文字含未读数徽标（如「待办4」），去掉数字再比较
const activeTab = () =>
  evalJs(
    `[...document.querySelectorAll('.tab')].find(t=>t.classList.contains('on'))?.textContent?.replace(/\\d+/g,'').trim()`
  );

// modifiers: 1=Alt 2=Ctrl 4=Meta 8=Shift
async function press(key, vk, modifiers) {
  const base = { key, code: key, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk, modifiers };
  await send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...base });
  await send("Input.dispatchKeyEvent", { type: "keyUp", ...base });
  await new Promise((r) => setTimeout(r, 180));
}

const results = [];
const check = async (label, expect) => {
  const actual = await activeTab();
  const ok = actual === expect;
  results.push(`${ok ? "PASS" : "FAIL"}  ${label}  → ${actual}${ok ? "" : ` (期望 ${expect})`}`);
};

const CTRL = 2;
const ALT = 1;

await check("初始", "新建");

await press("ArrowRight", 39, CTRL);
await check("Ctrl+→ 第 1 次", "待办");

await press("ArrowRight", 39, CTRL);
await check("Ctrl+→ 第 2 次", "设置");

await press("ArrowRight", 39, CTRL);
await check("Ctrl+→ 第 3 次（回到首页）", "新建");

await press("ArrowLeft", 37, CTRL);
await check("Ctrl+←（反向循环）", "设置");

await press("ArrowLeft", 37, CTRL);
await check("Ctrl+← 继续", "待办");

await press("ArrowLeft", 37, CTRL);
await check("Ctrl+← 回到新建", "新建");

// 不带修饰键的 ←/→ 不应切换（留给光标移动）
await evalJs(`document.querySelector('.composer-input').focus()`);
await press("ArrowLeft", 37, 0);
await check("裸 ← 不应切换", "新建");

// 输入框内：Ctrl+← 覆盖「按词移动」，直接切换
await send("Input.insertText", { text: "明天下午三点开会" });
await new Promise((r) => setTimeout(r, 400));
await press("ArrowLeft", 37, CTRL);
await check("输入框内 Ctrl+← 应切换", "设置");

const caret = await evalJs(`document.querySelector('.composer-input').selectionStart`);
results.push(
  `${caret === 8 ? "PASS" : "FAIL"}  切换时光标未被移动  → ${caret} (期望 8)`
);

await press("ArrowRight", 39, CTRL);
await check("Ctrl+→ 切回新建", "新建");

// Alt+方向键不参与，避免和系统/菜单冲突
await press("ArrowRight", 39, ALT);
await check("Alt+→ 不切换", "新建");

console.log(results.join("\n"));
const failed = results.filter((r) => r.startsWith("FAIL")).length;
console.log(`\n${results.length - failed}/${results.length} 通过`);
ws.close();
process.exit(failed ? 1 : 0);
