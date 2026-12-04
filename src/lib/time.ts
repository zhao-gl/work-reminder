import type { Repeat } from "./api";

const WEEK = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];

function pad(n: number) {
  return String(n).padStart(2, "0");
}

function startOfDay(d: Date) {
  return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
}

export function dayDiff(iso: string, now = new Date()): number {
  const d = new Date(iso);
  return Math.round((startOfDay(d) - startOfDay(now)) / 86400000);
}

/** 主时间：今天 / 明天 / 周四 / 12月20日 */
export function fmtDay(iso: string, now = new Date()): string {
  const d = new Date(iso);
  const diff = dayDiff(iso, now);
  if (diff === 0) return "今天";
  if (diff === 1) return "明天";
  if (diff === 2) return "后天";
  if (diff === -1) return "昨天";
  if (diff > 2 && diff < 7) return WEEK[d.getDay()];
  const sameYear = d.getFullYear() === now.getFullYear();
  return sameYear
    ? `${d.getMonth() + 1}月${d.getDate()}日`
    : `${d.getFullYear()}/${d.getMonth() + 1}/${d.getDate()}`;
}

export function fmtClock(iso: string): string {
  const d = new Date(iso);
  return `${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

/** 完整：明天 15:00 */
export function fmtWhen(iso: string, now = new Date()): string {
  return `${fmtDay(iso, now)} ${fmtClock(iso)}`;
}

/** 倒计时：12 分钟后 / 3 小时后 / 2 天后 */
export function fmtCountdown(iso: string, now = new Date()): string {
  const ms = new Date(iso).getTime() - now.getTime();
  if (ms < 0) return "已到期";
  const min = Math.floor(ms / 60000);
  if (min < 1) return "不到 1 分钟";
  if (min < 60) return `${min} 分钟后`;
  const h = Math.floor(min / 60);
  if (h < 24) {
    const rest = min % 60;
    return rest ? `${h}小时${rest}分后` : `${h} 小时后`;
  }
  const d = Math.floor(h / 24);
  return `${d} 天后`;
}

export const repeatLabel = (r: Repeat): string =>
  ({
    none: "",
    daily: "每天",
    weekdays: "工作日",
    weekly: "每周",
    monthly: "每月",
  })[r] ?? "";

/** 实际生效的触发时间：稍后提醒优先 */
export function effectiveTime(r: { remind_at: string; snooze_until?: string | null }): string {
  return r.snooze_until || r.remind_at;
}

export const isSnoozed = (r: { snooze_until?: string | null }): boolean => !!r.snooze_until;

const WEEK_ALL = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];

export function repeatDetail(iso: string, r: Repeat): string {
  if (r === "weekly") return `每${WEEK_ALL[new Date(iso).getDay()]}`;
  if (r === "monthly") return `每月${new Date(iso).getDate()}日`;
  return repeatLabel(r);
}
