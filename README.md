# 工作提醒 · Work Reminder

一个用 **Tauri 2 + React 18 + TypeScript** 写的 Windows 桌面小工具：

> 按下 `Alt + Space` → 随口说一句「明天下午3点 跟产品对齐需求」→ AI 解析成结构化提醒 → 到点弹窗 + 系统通知。

当前版本 **0.3.1**

![解析预览](docs/demo.png)

## 特性

- **全局热键唤出**：`Alt + Space` 唤出无边框悬浮面板，再按一次或 `Esc` 收起，失焦自动隐藏
- **托盘常驻**：托盘图标左键呼出面板，右键出菜单（打开面板 / 待办提醒 / 设置 / 开机自启 / 退出）
- **开机自启**：设置页或托盘菜单里的开关，基于 `tauri-plugin-autostart`，状态与菜单勾选双向同步
- **单实例**：重复启动只会唤起已有窗口，不会出现两个进程抢热键、并发写同一份数据
- **按内容自适应高度**：新建 340 / 待办随条数增长 / 设置 500，出现时自动居中
- **AI 语义解析**：调用任意 OpenAI 兼容接口（OpenAI / DeepSeek / 通义千问 / 本地 Ollama…），把自然语言转成「标题 + 时间 + 重复规则」
- **本地兜底解析**：不配 API Key 也能用。内置中文时间解析器，支持「10分钟后」「半小时后」「明天下午3点半」「下周三」「每周五 18:00」「每月5号」「12月20号」等说法
- **即时预览**：输入时本地规则毫秒级出结果，AI 结果到达后自动覆盖，按 `Enter` 创建
- **键盘操作**：`Ctrl` + `←` `→` 在「新建 / 待办 / 设置」之间循环切换（该组合在输入框内也会切面板，
  不再用于按词移动光标；逐字移动仍用 `←` `→`）；
  待办页 `↑` `↓` 选择、`Enter` 完成、`Delete` 删除；输入框 `Esc` 先清空再收起
- **到点提醒**：Rust 端每 2 秒轮询，触发后弹窗 + 系统通知 + 提示音，支持「完成 / 5 分钟后 / 15 分钟后」
- **编辑待办**：待办行右侧铅笔图标（或双击行）打开编辑弹窗，可改内容、时间与重复规则
- **已完成归档**：一次性提醒完成后收进「已完成」，可恢复待办或永久删除；
  恢复时若原时间已过，自动顺延到 5 分钟后，避免一恢复就弹窗
- **重复提醒**：每天 / 工作日 / 每周 / 每月；「稍后提醒」只推迟本次，不会把之后每次的时间带偏
- **数据本地化**：提醒与配置以 JSON 存在 `%APPDATA%\com.workbuddy.workreminder\`
- **UI 基于 MUI**：自定义深色主题（`src/theme.ts`）而非 Material 默认皮肤。
  标签栏（`Tabs` + 下划线指示器）、输入框（`InputBase`）、开关（`Switch`）、
  分段控件（`ToggleButtonGroup`）、标签（`Chip`）、弹窗（`Dialog`）、
  提示（`Tooltip`）、卡片（`Paper`）均使用 MUI 组件；
  焦点、按压、过渡由 MUI 托管，动效统一 120–260ms，并响应系统「减少动态效果」设置

| 待办 | 已完成 |
| --- | --- |
| ![](docs/list.png) | ![](docs/completed.png) |

| 设置 | 到点提醒 |
| --- | --- |
| ![](docs/settings.png) | ![](docs/alert.png) |

## 开发

```bash
pnpm install
pnpm app:dev      # 启动 Tauri 开发模式
pnpm build        # 只构建前端（tsc 类型检查 + vite）
```

浏览器里预览 UI（使用内存 mock，不依赖 Tauri）：

```bash
pnpm dev          # 打开 http://localhost:1420
# #list / #settings / #alert / #demo 可直达各个界面状态
```

需要精确尺寸的截图（`--window-size` 与实际视口不一致会产生拼接伪影）时，用 CDP 版本：

```bash
chrome --headless=new --remote-debugging-port=9333 http://localhost:1420 &
node scripts/shot.mjs "http://localhost:1420/#list" docs/list.png 780 380
```

## 打包

### Windows

```bash
pnpm app:build    # NSIS 安装包，产物在 src-tauri/target/release/bundle/nsis/
```

### 跨平台

三个平台的目标格式按 `tauri.<平台>.conf.json` 自动切换：

| 平台 | 配置文件 | 产物 |
| --- | --- | --- |
| Windows | `tauri.conf.json` | `.exe`（NSIS 安装包） |
| Linux | `tauri.linux.conf.json` | `.deb` + `.AppImage` |
| macOS | `tauri.macos.conf.json` | `.app` + `.dmg` |

**打不出包的两个硬性限制：**

- **macOS 只能在 macOS 上构建**。`.app`/`.dmg` 依赖 Xcode 工具链与 `codesign`，
  Windows 上没有任何可行路径（包括交叉编译）。
- **Linux 无法从 Windows 交叉编译**。需要链接 `webkit2gtk-4.1`、`libgtk-3`、
  `librsvg2` 等系统库，Tauri 不支持跨目标链接。可行路径是 Linux 机器、
  Docker 容器或 WSL。

所以推荐用仓库里的 GitHub Actions 工作流 `.github/workflows/release.yml`：
推一个 `v*` tag 就会在四个 runner 上并行构建（Windows x64、Linux x64、
macOS arm64、macOS x64），产物自动挂到草稿 Release。

```bash
git init && git add -A && git commit -m "init"
git remote add origin <你的仓库>
git push -u origin main
git tag v0.3.0 && git push origin v0.3.0
```

**签名与公证**（可选，不做的话用户首次打开会被系统拦）：

- macOS 未签名：用户需「右键 → 打开」，或执行 `xattr -dr com.apple.quarantine /Applications/WorkReminder.app`
- macOS 签名：配置 `APPLE_CERTIFICATE`、`APPLE_SIGNING_IDENTITY`、`APPLE_ID` 等 secrets
- Windows 未签名：SmartScreen 会提示「未知发布者」，需要 EV 证书才能消除

### 只想免安装跑

```bash
cd src-tauri
cargo build --release --features custom-protocol
# → target/release/work-reminder.exe，双击即用
```

首次打包会从 GitHub 下载 NSIS 工具链，国内网络常常失败（`CONNECT proxy failed` / 超时）。
可以手动把这两样解压到 `%LOCALAPPDATA%\tauri\NSIS\`，之后打包就不会再联网：

| 文件 | 来源 |
| --- | --- |
| `nsis-3.13.zip` | `tauri-apps/binary-releases` → `nsis-3.13` |
| `nsis_tauri_utils.zip` | `tauri-apps/nsis-tauri-utils` → `nsis_tauri_utils-v0.6.1` |

解压后该目录下应有 `makensis.exe` 和 `Plugins\x86-unicode\nsis_tauri_utils.dll`。
（版本号取决于 tauri-cli 版本，可从 `@tauri-apps/cli-win32-x64-msvc` 的 `.node` 文件里
`grep -a "releases/download/"` 查出来。）

只想要一个免安装的独立 exe：

```bash
cd src-tauri
cargo build --release --features custom-protocol
# → target/release/work-reminder.exe，双击即用
```

> ⚠️ **别直接 `cargo build` 就用**。不带 `custom-protocol` feature 编出来的是「开发模式」二进制，
> 窗口会去连 `http://localhost:1420` 的 vite dev server；dev server 没开就会显示
> `ERR_CONNECTION_REFUSED`。`pnpm app:build`（即 `tauri build`）会自动带上该 feature，
> 手动构建时记得显式加。
>
> 开发调试则相反：用 `pnpm app:dev`，它同时起 dev server 和带热更新的窗口。

## 配置 AI

打开面板 → 底部「设置」：

| 项 | 说明 |
| --- | --- |
| 接口地址 | 兼容 `/chat/completions` 的 base URL，如 `https://api.openai.com/v1` |
| API Key | 本地 Ollama 这类无需鉴权的服务可留空 |
| 模型 | 如 `gpt-4o-mini`、`deepseek-chat`、`qwen-plus` |

点预设按钮可一键填好常见服务。未填 Key 时自动使用本地规则解析，界面上会有提示。

## 快捷键

默认 `Alt + Space`，可在设置里改成 `Ctrl+Shift+K` 这类组合（支持字母、数字、F1–F12、Space、Enter、Tab、Esc），**修改后需重启应用**。

如果这个组合被别的程序占用，注册会失败——面板底部会出现黄色提示条并提供「换一个」入口，不会静默失效。

## 目录结构

```
src/                     # React 前端
  App.tsx                # 主界面与状态机
  theme.ts               # MUI 自定义主题（对齐 styles.css 的设计 token）
  components/            # Composer / ReminderList / SettingsPanel / AlertOverlay / EditDialog
  lib/api.ts             # Tauri 命令封装（浏览器下自动切 mock）
  lib/time.ts            # 时间格式化
  lib/sound.ts           # 提示音
src-tauri/
  tauri.linux.conf.json  # Linux 打包目标（deb / appimage）
  tauri.macos.conf.json  # macOS 打包目标（app / dmg）
src-tauri/src/
  lib.rs                 # 入口：插件、单实例、全局热键、托盘、失焦隐藏、居中
  commands.rs            # 前端可调用的命令
  parser.rs              # 本地中文时间解析（含单元测试）
  ai.rs                  # OpenAI 兼容接口调用
  scheduler.rs           # 到点轮询与触发
  store.rs / models.rs   # 状态与数据模型
scripts/shot.mjs         # 通过 CDP 精确尺寸截图（开发辅助）
scripts/keytest.mjs      # 用 CDP 派发真实按键验证 Ctrl+←/→ 切换
.github/workflows/       # 三平台构建矩阵
```

## 测试

```bash
cd src-tauri && cargo test --lib
```

12 个用例：相对时间、明天下午、周几、每周/每月重复、下周三跨周、无时间兜底，
以及「稍后提醒不改变重复计划」的回归测试。

## 已知限制

- 系统通知在开发模式下可能不显示（Windows 需要已安装应用的 AUMID），此时以弹窗提醒为准
- 修改快捷键后需要重启才能生效（热键在启动时注册）
- 开机自启写的是 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，属于当前用户级；
  开发模式下注册的是 `target/debug` 的可执行文件，装了安装包后建议重开关一次指向正式路径
