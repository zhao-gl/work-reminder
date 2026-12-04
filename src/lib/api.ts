import { invoke } from "@tauri-apps/api/core";
import { mockApi } from "./mock";

export type Repeat = "none" | "daily" | "weekdays" | "weekly" | "monthly";

export interface Reminder {
  id: string;
  title: string;
  note?: string | null;
  remind_at: string;
  created_at: string;
  repeat: Repeat;
  done: boolean;
  fired_count: number;
  /** 稍后提醒的临时时间，存在时优先于 remind_at */
  snooze_until?: string | null;
  /** 一次性提醒的完成时间 */
  completed_at?: string | null;
}

export interface ParsedDraft {
  ok: boolean;
  title: string;
  remind_at: string | null;
  repeat: Repeat;
  source: "ai" | "local";
  message?: string | null;
}

export interface Settings {
  base_url: string;
  api_key: string;
  model: string;
  use_ai: boolean;
  shortcut: string;
  sound: boolean;
}

export interface AppStatus {
  shortcut_ok: boolean;
  shortcut: string;
  data_dir: string;
  autostart: boolean;
  version: string;
}

const realApi = {
  parseDraft: (text: string, useAi: boolean) =>
    invoke<ParsedDraft>("parse_draft", { text, use_ai: useAi }),

  createReminder: (title: string, remindAt: string, repeat: Repeat, note?: string) =>
    invoke<Reminder>("create_reminder", {
      title,
      remind_at: remindAt,
      repeat,
      note: note ?? null,
    }),

  listReminders: () => invoke<Reminder[]>("list_reminders"),

  updateReminder: (id: string, title: string, remindAt: string, repeat: Repeat) =>
    invoke<Reminder>("update_reminder", {
      id,
      title,
      remind_at: remindAt,
      repeat,
    }),

  listCompleted: (limit?: number) => invoke<Reminder[]>("list_completed", { limit: limit ?? null }),

  restoreReminder: (id: string) => invoke<Reminder>("restore_reminder", { id }),

  clearCompleted: () => invoke<number>("clear_completed"),

  completeReminder: (id: string) => invoke<void>("complete_reminder", { id }),

  deleteReminder: (id: string) => invoke<void>("delete_reminder", { id }),

  snoozeReminder: (id: string, minutes: number) =>
    invoke<void>("snooze_reminder", { id, minutes }),

  dismissAlert: (id: string) => invoke<void>("dismiss_alert", { id }),

  getActiveAlerts: () => invoke<Reminder[]>("get_active_alerts"),

  getSettings: () => invoke<Settings>("get_settings"),

  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),

  getDataDir: () => invoke<string>("get_data_dir"),

  getStatus: () => invoke<AppStatus>("get_status"),

  setAutostart: (enabled: boolean) => invoke<boolean>("set_autostart", { enabled }),

  setPanelHeight: (height: number) => invoke<void>("set_panel_height", { height }),

  hideWindow: () => invoke<void>("hide_window"),

  quit: () => invoke<void>("quit_app"),
};

const isTauri =
  typeof window !== "undefined" &&
  "__TAURI_INTERNALS__" in (window as unknown as Record<string, unknown>);

/** 浏览器开发预览时使用内存 mock，其余情况走真实 Tauri 命令 */
export const api: typeof realApi =
  import.meta.env.DEV && !isTauri ? (mockApi as unknown as typeof realApi) : realApi;
