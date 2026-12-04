import { useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  Button,
  Chip,
  IconButton,
  InputBase,
  Paper,
  Tab,
  Tabs,
  Tooltip,
  Typography,
} from "@mui/material";
import { api, type AppStatus, type ParsedDraft, type Reminder, type Settings } from "./lib/api";
import { fmtCountdown, fmtDay, fmtClock, repeatDetail } from "./lib/time";
import { playChime } from "./lib/sound";
import ReminderList, { type ListMode } from "./components/ReminderList";
import SettingsPanel from "./components/SettingsPanel";
import AlertOverlay from "./components/AlertOverlay";
import EditDialog from "./components/EditDialog";
import { Bolt, Clock, Gear, ListIcon, Sparkle, Close } from "./components/Icons";

type View = "composer" | "list" | "settings";

const VIEWS: View[] = ["composer", "list", "settings"];

const EXAMPLES = [
  "明天下午3点 跟产品对齐需求",
  "30分钟后 起来活动一下",
  "每周五 18:00 写周报",
  "下周一上午10点 提交季度预算",
];

export default function App() {
  const initial = typeof location !== "undefined" ? location.hash.replace("#", "") : "";
  const [view, setView] = useState<View>(
    initial === "list" || initial === "settings" ? initial : "composer"
  );
  const [text, setText] = useState(
    // dev 预览用：#demo 预填一句示例
    import.meta.env.DEV && initial === "demo" ? "明天下午3点 跟产品对齐需求" : ""
  );
  const [draft, setDraft] = useState<ParsedDraft | null>(null);
  /** draft 对应的输入文本，用于识别「解析结果已过期」 */
  const [draftFor, setDraftFor] = useState("");
  const [aiPending, setAiPending] = useState(false);
  const [creating, setCreating] = useState(false);
  const [reminders, setReminders] = useState<Reminder[]>([]);
  const [completed, setCompleted] = useState<Reminder[]>([]);
  const [listMode, setListMode] = useState<ListMode>("pending");
  const [alerts, setAlerts] = useState<Reminder[]>([]);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const [shake, setShake] = useState(false);
  const [sel, setSel] = useState(0);
  const [status, setStatus] = useState<AppStatus | null>(null);
  const [autostart, setAutostart] = useState(false);
  const [editing, setEditing] = useState<Reminder | null>(null);

  const inputRef = useRef<HTMLInputElement>(null);
  const seqRef = useRef(0);
  const timerRef = useRef<number | null>(null);
  const toastTimer = useRef<number | null>(null);
  const settingsRef = useRef<Settings | null>(null);

  useEffect(() => {
    settingsRef.current = settings;
  }, [settings]);

  const refreshList = () => {
    api.listReminders().then(setReminders).catch(() => {});
    api.listCompleted().then(setCompleted).catch(() => {});
  };
  const refreshAlerts = () => {
    api.getActiveAlerts().then(setAlerts).catch(() => {});
  };

  const showToast = (msg: string) => {
    setToast(msg);
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToast(null), 2200);
  };

  useEffect(() => {
    api.getSettings().then(setSettings).catch(() => {});
    api.getStatus()
      .then((s) => {
        setStatus(s);
        setAutostart(s.autostart);
      })
      .catch(() => {});
    refreshList();
    refreshAlerts();

    const unlisteners: Array<() => void> = [];
    let disposed = false;

    const setup = async () => {
      try {
        const a = await listen("panel-opened", () => {
          setView("composer");
          setText("");
          setDraft(null);
          setDraftFor("");
          setAiPending(false);
          setSel(0);
          // 面板收起时若编辑框还开着，重开后会看到一个残留弹窗
          setEditing(null);
          refreshList();
          refreshAlerts();
          setTimeout(() => inputRef.current?.focus(), 30);
        });
        const b = await listen<Reminder>("reminder-fired", () => {
          refreshAlerts();
          if (settingsRef.current?.sound !== false) playChime();
        });
        const c = await listen("data-changed", () => refreshList());
        const d = await listen<string>("navigate", (e) => {
          if (e.payload === "list" || e.payload === "settings") setView(e.payload);
        });
        const f = await listen<boolean>("autostart-changed", (e) => setAutostart(e.payload));
        if (disposed) {
          a();
          b();
          c();
          d();
          f();
        } else {
          unlisteners.push(a, b, c, d, f);
        }
      } catch {
        // 非 Tauri 环境（浏览器预览）没有事件系统，忽略
      }
    };
    void setup();

    return () => {
      disposed = true;
      unlisteners.forEach((f) => f());
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  /** 当前列表模式下的条目 */
  const activeItems = listMode === "done" ? completed : reminders;

  /** 有模态层时，全局快捷键必须让位（否则在编辑框里按 Delete 会删掉后面的待办） */
  const modalOpen = alerts.length > 0 || editing !== null;

  // 焦点跟随视图：新建页聚焦输入框，其他页让出焦点，
  // 否则列表的 ↑↓/Enter/Delete 会被「焦点在输入框」这条规则挡住
  useEffect(() => {
    if (view === "composer") inputRef.current?.focus();
    else inputRef.current?.blur();
  }, [view]);

  /** 焦点在输入类元素里时，不响应列表快捷键 */
  const inEditable = () => {
    const el = document.activeElement as HTMLElement | null;
    if (!el) return false;
    return (
      el.tagName === "INPUT" ||
      el.tagName === "TEXTAREA" ||
      el.isContentEditable ||
      !!el.closest('[role="dialog"]')
    );
  };

  // 按视图/内容调整窗口高度，避免固定高度留下大片空白
  useEffect(() => {
    // 快捷键冲突提示条会占掉一块高度，不补的话下面的内容会被裁掉
    const warn = status && !status.shortcut_ok ? 36 : 0;
    const base =
      view === "settings"
        ? 580 + warn
        : view === "list"
          ? Math.max(406, Math.min(646, 218 + 53 * activeItems.length)) + warn
          : 340 + warn;
    void api.setPanelHeight(alerts.length ? Math.max(base, 440) : base);
  }, [view, reminders.length, completed.length, listMode, alerts.length, status]);

  // 输入防抖解析：先本地即时出结果，再等 AI 覆盖
  useEffect(() => {
    if (timerRef.current) window.clearTimeout(timerRef.current);
    const t = text.trim();
    if (!t) {
      setDraft(null);
      setDraftFor("");
      setAiPending(false);
      seqRef.current++;
      return;
    }
    setAiPending(settings?.use_ai !== false);

    timerRef.current = window.setTimeout(async () => {
      const seq = ++seqRef.current;
      try {
        const local = await api.parseDraft(t, false);
        if (seq !== seqRef.current) return;
        setDraft(local);
        setDraftFor(t);
      } catch {
        /* ignore */
      }
      if (!settings?.use_ai) {
        setAiPending(false);
        return;
      }
      try {
        const better = await api.parseDraft(t, true);
        if (seq !== seqRef.current) return;
        setDraft(better);
        setDraftFor(t);
      } catch {
        /* ignore */
      } finally {
        if (seq === seqRef.current) setAiPending(false);
      }
    }, 240);

    return () => {
      if (timerRef.current) window.clearTimeout(timerRef.current);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [text, settings?.use_ai]);

  const isFresh = draftFor === text.trim();
  const canSubmit = !!draft?.ok && !!draft.remind_at && isFresh && !creating;

  async function submit() {
    if (creating) return;
    const t = text.trim();
    if (!t) return;

    if (!isFresh) {
      // 输入已经变了但新解析还没回来，不能拿旧结果建提醒
      showToast("正在重新解析…");
      return;
    }
    if (!canSubmit || !draft?.remind_at) {
      setShake(true);
      window.setTimeout(() => setShake(false), 420);
      showToast(draft?.message || "还没识别出时间，换个说法试试");
      return;
    }

    setCreating(true);
    try {
      await api.createReminder(draft.title, draft.remind_at, draft.repeat);
      setText("");
      setDraft(null);
      setDraftFor("");
      refreshList();
      showToast("已创建提醒");
      inputRef.current?.focus();
    } catch (e) {
      showToast(String(e));
    } finally {
      setCreating(false);
    }
  }

  function onKeyDown(e: React.KeyboardEvent<HTMLInputElement>) {
    if (e.nativeEvent.isComposing) return;
    if (e.key === "Enter") {
      e.preventDefault();
      void submit();
    } else if (e.key === "Escape") {
      e.preventDefault();
      if (text) {
        setText("");
        setDraft(null);
      } else if (view !== "composer") {
        setView("composer");
      } else {
        void api.hideWindow();
      }
    }
  }

  // Ctrl+←/→ 切换面板。
  // 全局生效，在输入框里会覆盖「按词移动光标」的原行为（cater 仍可用 ←/→ 逐字移动）。
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (!e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return;
      if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
      if (modalOpen) return; // 弹层/编辑框是模态的

      e.preventDefault();
      const i = VIEWS.indexOf(view);
      const step = e.key === "ArrowRight" ? 1 : -1;
      setView(VIEWS[(i + step + VIEWS.length) % VIEWS.length]);
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [view, modalOpen]);

  // 待办/已完成的键盘操作：↑↓ 选择，Enter 完成或恢复，Delete 删除
  useEffect(() => {
    if (view !== "list") return;
    const handler = (e: KeyboardEvent) => {
      if (!activeItems.length) return;
      if (modalOpen || inEditable()) return;
      if (e.key === "ArrowDown") {
        e.preventDefault();
        setSel((i) => Math.min(i + 1, activeItems.length - 1));
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        setSel((i) => Math.max(i - 1, 0));
      } else if (e.key === "Enter") {
        e.preventDefault();
        const r = activeItems[sel];
        if (!r) return;
        if (listMode === "done") {
          void api.restoreReminder(r.id).then(() => {
            refreshList();
            showToast("已放回待办");
          });
        } else {
          void api.completeReminder(r.id).then(refreshList);
        }
      } else if (e.key === "Delete" || e.key === "Backspace") {
        e.preventDefault();
        const r = activeItems[sel];
        if (r) {
          void api.deleteReminder(r.id).then(() => {
            refreshList();
            showToast("已删除");
          });
        }
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [view, activeItems, sel, listMode, modalOpen]);

  // 列表长度变化后修正选中项
  useEffect(() => {
    if (sel > activeItems.length - 1) setSel(Math.max(0, activeItems.length - 1));
  }, [activeItems.length, sel]);

  // 全局 Esc：设置页 → 新建页 → 收起
  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      if (modalOpen) return; // 先让弹窗消费 Esc
      if (e.key === "Escape" && document.activeElement !== inputRef.current) {
        if (view !== "composer") setView("composer");
        else void api.hideWindow();
      }
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, [view, modalOpen]);

  const activeAlert = alerts[0];
  const aiReady =
    !!settings?.use_ai && !!settings?.base_url?.trim() && !!settings?.model?.trim();

  return (
    <div className="shell">
      <div className={`card ${shake ? "shake" : ""} ${aiPending ? "thinking" : ""}`}>
        <header className="head">
          <div className="logo">
            <Bolt />
          </div>
          <InputBase
            inputRef={inputRef}
            className="composer-input"
            value={text}
            onChange={(e) => {
              setText(e.target.value);
              if (view !== "composer") setView("composer");
            }}
            onKeyDown={onKeyDown}
            placeholder="说一句，我来定提醒…"
            autoFocus
            fullWidth
            inputProps={{
              spellCheck: "false",
              autoComplete: "off",
              "aria-label": "输入提醒内容",
            }}
          />
          {text ? (
            <Tooltip title="清空 (Esc)">
              <IconButton
                size="small"
                className="clear-btn"
                onClick={() => {
                  setText("");
                  setDraft(null);
                  inputRef.current?.focus();
                }}
                aria-label="清空输入"
              >
                <Close />
              </IconButton>
            </Tooltip>
          ) : null}
          {aiPending ? (
            <Chip
              size="small"
              className="ai-flag busy"
              label="解析中"
              icon={<span className="dot" />}
            />
          ) : draft?.ok ? (
            <Chip
              size="small"
              className="ai-flag"
              icon={<Sparkle />}
              label={draft.source === "ai" ? "AI" : "本地"}
            />
          ) : null}
        </header>

        <div className="divider" />

        <main className="body">
          {view === "composer" && (
            <Composer
              text={text}
              draft={draft}
              fresh={isFresh}
              aiReady={aiReady}
              creating={creating}
              onOpenSettings={() => setView("settings")}
              onExample={(v) => {
                setText(v);
                inputRef.current?.focus();
              }}
            />
          )}
          {view === "list" && (
            <ReminderList
              mode={listMode}
              onModeChange={(m) => {
                setListMode(m);
                setSel(0);
              }}
              pending={reminders}
              completed={completed}
              selected={sel}
              onSelect={setSel}
              onComplete={async (id) => {
                await api.completeReminder(id);
                refreshList();
              }}
              onEdit={(r) => setEditing(r)}
              onRestore={async (id) => {
                await api.restoreReminder(id);
                refreshList();
                showToast("已放回待办");
              }}
              onDelete={async (id) => {
                await api.deleteReminder(id);
                refreshList();
                showToast("已删除");
              }}
              onSnooze={async (id, m) => {
                await api.snoozeReminder(id, m);
                refreshList();
                showToast(`${m} 分钟后再提醒`);
              }}
              onClearCompleted={async () => {
                const n = await api.clearCompleted();
                refreshList();
                showToast(`已清空 ${n} 条记录`);
              }}
            />
          )}
          {view === "settings" && settings && (
            <SettingsPanel
              settings={settings}
              autostart={autostart}
              version={status?.version ?? ""}
              onChange={setSettings}
              onToggleAutostart={async (v) => {
                try {
                  const actual = await api.setAutostart(v);
                  setAutostart(actual);
                  showToast(actual ? "已开启开机自启" : "已关闭开机自启");
                } catch (e) {
                  showToast(String(e));
                }
              }}
              onSaved={() => showToast("设置已保存")}
            />
          )}
        </main>

        {status && !status.shortcut_ok && (
          <div className="warn-bar">
            <span className="warn-dot" />
            <span>
              <kbd>{status.shortcut}</kbd> 被其他程序占用
            </span>
            <button className="warn-action" onClick={() => setView("settings")}>
              换一个
            </button>
          </div>
        )}

        <footer className="foot">
          <Tabs
            value={view}
            onChange={(_, v) => setView(v as View)}
            className="tabs"
            aria-label="面板切换"
          >
            <Tab
              value="composer"
              icon={<Clock />}
              iconPosition="start"
              label="新建"
              disableRipple
            />
            <Tab
              value="list"
              icon={<ListIcon />}
              iconPosition="start"
              disableRipple
              label={
                <span className="tab-label">
                  待办
                  {reminders.length > 0 && <em className="badge">{reminders.length}</em>}
                </span>
              }
            />
            <Tab
              value="settings"
              icon={<Gear />}
              iconPosition="start"
              label="设置"
              disableRipple
            />
          </Tabs>
          <div className="foot-hint">
            {toast ? (
              <span className="toast">{toast}</span>
            ) : view === "list" && activeItems.length > 0 ? (
              <>
                <kbd>↑</kbd>
                <kbd>↓</kbd>
                <span>选择</span>
                <span className="sep">·</span>
                <kbd>Enter</kbd>
                <span>{listMode === "done" ? "恢复" : "完成"}</span>
                <span className="sep">·</span>
                <kbd>Del</kbd>
                <span>删除</span>
              </>
            ) : (
              <>
                <kbd>Ctrl</kbd>
                <kbd>←</kbd>
                <kbd>→</kbd>
                <span>切换</span>
                <span className="sep">·</span>
                <kbd>Esc</kbd>
                <span>{view === "composer" ? "收起" : "返回"}</span>
              </>
            )}
          </div>
        </footer>

        {activeAlert && (
          <AlertOverlay
            alert={activeAlert}
            extra={alerts.length - 1}
            onComplete={async () => {
              await api.completeReminder(activeAlert.id);
              refreshAlerts();
              refreshList();
            }}
            onSnooze={async (m) => {
              await api.snoozeReminder(activeAlert.id, m);
              refreshAlerts();
              refreshList();
            }}
            onDismiss={async () => {
              await api.dismissAlert(activeAlert.id);
              refreshAlerts();
            }}
          />
        )}

        <EditDialog
          reminder={editing}
          onClose={() => setEditing(null)}
          onSave={async (id, title, remindAt, repeat) => {
            await api.updateReminder(id, title, remindAt, repeat);
            refreshList();
            showToast("已保存");
          }}
        />
      </div>
    </div>
  );
}

function Composer(props: {
  text: string;
  draft: ParsedDraft | null;
  fresh: boolean;
  aiReady: boolean;
  creating: boolean;
  onOpenSettings: () => void;
  onExample: (v: string) => void;
}) {
  const { text, draft, fresh, aiReady, creating, onOpenSettings, onExample } = props;

  if (!text.trim()) {
    return (
      <div className="composer empty">
        <div className="composer-empty">
          <div className="examples">
            {EXAMPLES.map((e, i) => (
              <Button
                key={e}
                size="small"
                variant="outlined"
                className="chip"
                onClick={() => onExample(e)}
                sx={{ animationDelay: `${i * 40}ms` }}
              >
                {e}
              </Button>
            ))}
          </div>
          <p className="tip">
            支持「10分钟后」「明天下午3点半」「每周一 9:00」「下月5号」等说法
          </p>
          {!aiReady && (
            <Button
              className="ai-setup"
              size="small"
              variant="text"
              onClick={onOpenSettings}
              startIcon={<span className="dot-off" />}
            >
              未配置 AI，当前用本地规则解析 · 点此配置大模型
            </Button>
          )}
        </div>
      </div>
    );
  }

  if (!draft || !fresh) {
    return (
      <div className="composer">
        <div className="pending-line">
          <span className="spinner" />
          正在理解这句话…
        </div>
      </div>
    );
  }

  return (
    <div className="composer">
      {!draft.ok ? (
        <Paper className="preview bad" elevation={0}>
          <div className="preview-row">
            <span className="warn-dot" />
            <span className="bad-msg">{draft.message || "没识别出时间"}</span>
          </div>
          <p className="bad-tip">补一个时间点，例如「明天 15:00」「30 分钟后」</p>
        </Paper>
      ) : (
        <Paper className="preview" elevation={0}>
          <div className="preview-main">
            <div className="when">
              <span className="when-day">{fmtDay(draft.remind_at!)}</span>
              <span className="when-clock">{fmtClock(draft.remind_at!)}</span>
              {draft.repeat !== "none" && (
                <Chip
                  size="small"
                  color="primary"
                  label={repeatDetail(draft.remind_at!, draft.repeat)}
                />
              )}
            </div>
            <Typography className="what" component="div">
              {draft.title}
            </Typography>
          </div>
          <div className="preview-side">
            <span className="count">{fmtCountdown(draft.remind_at!)}</span>
            <span className="enter-hint">
              {creating ? (
                "创建中…"
              ) : (
                <>
                  <kbd>Enter</kbd> 创建
                </>
              )}
            </span>
          </div>
        </Paper>
      )}
    </div>
  );
}
