/**
 * 仅在 `vite dev` 且不在 Tauri 环境时启用的模拟后端，
 * 用于在浏览器里预览 / 调试界面。生产构建不会包含真实调用分支之外的逻辑。
 */
import type { ParsedDraft, Reminder, Repeat, Settings } from "./api";

const now = Date.now();
const iso = (ms: number) => new Date(ms).toISOString();

let reminders: Reminder[] = [
  {
    id: "a1",
    title: "跟产品对齐需求",
    remind_at: iso(now + 1000 * 60 * 90),
    created_at: iso(now),
    repeat: "none",
    done: false,
    fired_count: 0,
  },
  {
    id: "a2",
    title: "写周报",
    remind_at: iso(now + 1000 * 60 * 60 * 26),
    created_at: iso(now),
    repeat: "weekly",
    done: false,
    fired_count: 0,
  },
  {
    id: "a3",
    title: "站会",
    remind_at: iso(now + 1000 * 60 * 60 * 14),
    created_at: iso(now),
    repeat: "daily",
    done: false,
    fired_count: 0,
  },
  {
    id: "a4",
    title: "给客户回电话",
    remind_at: iso(now + 1000 * 60 * 90),
    snooze_until: iso(now + 1000 * 60 * 6),
    created_at: iso(now),
    repeat: "none",
    done: false,
    fired_count: 0,
  },
  {
    id: "b1",
    title: "提交上周报销单",
    remind_at: iso(now - 1000 * 60 * 60 * 5),
    created_at: iso(now - 1000 * 60 * 60 * 30),
    repeat: "none",
    done: true,
    fired_count: 1,
    completed_at: iso(now - 1000 * 60 * 60 * 4),
  },
  {
    id: "b2",
    title: "预约体检",
    remind_at: iso(now - 1000 * 60 * 60 * 26),
    created_at: iso(now - 1000 * 60 * 60 * 50),
    repeat: "none",
    done: true,
    fired_count: 1,
    completed_at: iso(now - 1000 * 60 * 60 * 25),
  },
];

let settings: Settings = {
  base_url: "https://api.openai.com/v1",
  api_key: "sk-demo-key-for-preview",
  model: "gpt-4o-mini",
  use_ai: true,
  shortcut: "Alt+Space",
  sound: true,
};

function fakeParse(text: string): ParsedDraft {
  const nowD = new Date();
  let when = new Date(nowD.getTime() + 60 * 60 * 1000);
  let repeat: Repeat = "none";
  let title = text;

  if (/每天/.test(text)) {
    repeat = "daily";
    when = new Date(nowD.getFullYear(), nowD.getMonth(), nowD.getDate() + 1, 9, 0, 0);
  } else if (/每周/.test(text)) {
    repeat = "weekly";
    when = new Date(nowD.getFullYear(), nowD.getMonth(), nowD.getDate() + 3, 18, 0, 0);
  } else if (/明天/.test(text)) {
    when = new Date(nowD.getFullYear(), nowD.getMonth(), nowD.getDate() + 1, 15, 0, 0);
  } else if (/分钟/.test(text)) {
    const m = text.match(/(\d+)\s*分钟/);
    when = new Date(nowD.getTime() + Number(m?.[1] ?? 30) * 60000);
  }

  title = text
    .replace(/(每天|每周[一二三四五六日天]|明天|今天|后天|上午|下午|晚上|早上|中午)/g, "")
    .replace(/\d{1,2}\s*[:：]\s*\d{2}/g, "")
    .replace(/\d+\s*分钟(后|之后)?/g, "")
    .replace(/\d{1,2}\s*点(半)?/g, "")
    .replace(/[，,、\s]+/g, " ")
    .trim();

  return {
    ok: true,
    title: title || "提醒",
    remind_at: when.toISOString(),
    repeat,
    source: "ai",
    message: null,
  };
}

export const mockApi = {
  parseDraft: async (text: string, _useAi: boolean) => fakeParse(text),
  createReminder: async (title: string, remindAt: string, repeat: Repeat) => {
    const r: Reminder = {
      id: String(Math.random()),
      title,
      remind_at: remindAt,
      created_at: iso(Date.now()),
      repeat,
      done: false,
      fired_count: 0,
    };
    reminders = [...reminders, r];
    return r;
  },
  listReminders: async () =>
    reminders
      .filter((r) => !r.done)
      .sort((a, b) =>
        (a.snooze_until || a.remind_at).localeCompare(b.snooze_until || b.remind_at)
      ),
  completeReminder: async (id: string) => {
    reminders = reminders.map((r) =>
      r.id === id ? { ...r, done: true, completed_at: iso(Date.now()) } : r
    );
  },
  updateReminder: async (id: string, title: string, remindAt: string, repeat: Repeat) => {
    reminders = reminders.map((r) =>
      r.id === id ? { ...r, title, remind_at: remindAt, repeat, snooze_until: null } : r
    );
    return reminders.find((r) => r.id === id)!;
  },
  listCompleted: async () =>
    reminders
      .filter((r) => r.done)
      .sort((a, b) => (b.completed_at || "").localeCompare(a.completed_at || "")),
  restoreReminder: async (id: string) => {
    reminders = reminders.map((r) =>
      r.id === id ? { ...r, done: false, completed_at: null } : r
    );
    return reminders.find((r) => r.id === id)!;
  },
  clearCompleted: async () => {
    const n = reminders.filter((r) => r.done).length;
    reminders = reminders.filter((r) => !r.done);
    return n;
  },
  deleteReminder: async (id: string) => {
    reminders = reminders.filter((r) => r.id !== id);
  },
  snoozeReminder: async (id: string, minutes: number) => {
    reminders = reminders.map((r) =>
      r.id === id ? { ...r, remind_at: iso(Date.now() + minutes * 60000) } : r
    );
  },
  dismissAlert: async () => {},
  getActiveAlerts: async () => {
    // 预览用：#alert 访问时展示提醒弹层
    if (typeof location !== "undefined" && location.hash === "#alert") {
      return reminders.slice(0, 1);
    }
    return [] as Reminder[];
  },
  getSettings: async () => settings,
  getStatus: async () => ({
    shortcut_ok: true,
    shortcut: settings.shortcut,
    data_dir: "C:/Users/demo/AppData/Roaming/WorkReminder",
    autostart: false,
    version: "0.0.0-dev",
  }),
  setAutostart: async (enabled: boolean) => enabled,
  saveSettings: async (s: Settings) => {
    settings = s;
  },
  getDataDir: async () => "C:/Users/demo/AppData/Roaming/WorkReminder",
  setPanelHeight: async () => {},
  hideWindow: async () => {},
  quit: async () => {},
};
