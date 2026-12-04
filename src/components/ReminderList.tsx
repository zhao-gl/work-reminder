import { Button, Checkbox, Chip, ToggleButton, ToggleButtonGroup, Tooltip } from "@mui/material";
import type { Reminder } from "../lib/api";
import {
  effectiveTime,
  fmtClock,
  fmtCountdown,
  fmtDay,
  isSnoozed,
  repeatDetail,
} from "../lib/time";
import { Inbox, Pencil, Trash } from "./Icons";

export type ListMode = "pending" | "done";

interface Props {
  mode: ListMode;
  onModeChange: (m: ListMode) => void;
  pending: Reminder[];
  completed: Reminder[];
  selected: number;
  onSelect: (i: number) => void;
  onComplete: (id: string) => void;
  onRestore: (id: string) => void;
  onDelete: (id: string) => void;
  onEdit: (r: Reminder) => void;
  onSnooze: (id: string, minutes: number) => void;
  onClearCompleted: () => void;
}

function Box({ checked }: { checked?: boolean }) {
  return <span className={`cbox ${checked ? "checked" : ""}`} />;
}

export default function ReminderList({
  mode,
  onModeChange,
  pending,
  completed,
  selected,
  onSelect,
  onComplete,
  onRestore,
  onDelete,
  onEdit,
  onSnooze,
  onClearCompleted,
}: Props) {
  const isDone = mode === "done";
  const items = isDone ? completed : pending;

  return (
    <div className="list-wrap">
      <div className="seg">
        <ToggleButtonGroup
          exclusive
          size="small"
          value={mode}
          onChange={(_, v) => v && onModeChange(v as ListMode)}
          aria-label="列表分类"
        >
          <ToggleButton value="pending" aria-label="待办">
            待办
            {pending.length > 0 && <em className="seg-count">{pending.length}</em>}
          </ToggleButton>
          <ToggleButton value="done" aria-label="已完成">
            已完成
            {completed.length > 0 && <em className="seg-count">{completed.length}</em>}
          </ToggleButton>
        </ToggleButtonGroup>

        {isDone && completed.length > 0 && (
          <Button size="small" className="seg-clear" onClick={onClearCompleted}>
            清空
          </Button>
        )}
      </div>

      {items.length === 0 ? (
        <div className="list-empty">
          <div className="empty-icon">
            <Inbox />
          </div>
          <p>{isDone ? "还没有完成记录" : "还没有待办提醒"}</p>
          <span className="empty-hint">
            {isDone ? (
              "完成的提醒会收进这里，可以再放回待办"
            ) : (
              <>
                按 <kbd>Alt</kbd>
                <kbd>Space</kbd> 说一句就能建一条
              </>
            )}
          </span>
        </div>
      ) : (
        <ul
          className="reminder-list"
          role="listbox"
          aria-label={isDone ? "已完成提醒" : "待办提醒"}
        >
          {items.map((r, i) => {
            const at = effectiveTime(r);
            const snoozed = isSnoozed(r);
            const doneAt = r.completed_at || r.remind_at;
            return (
              <li
                key={r.id}
                role="option"
                aria-selected={i === selected}
                className={`reminder-item ${i === selected ? "sel" : ""} ${isDone ? "is-done" : ""}`}
                style={{ animationDelay: `${Math.min(i, 8) * 28}ms` }}
                onMouseEnter={() => onSelect(i)}
                onDoubleClick={() => onEdit(r)}
              >
                <Checkbox
                  size="small"
                  disableRipple
                  checked={isDone}
                  onChange={() => (isDone ? onRestore(r.id) : onComplete(r.id))}
                  icon={<Box />}
                  checkedIcon={<Box checked />}
                  className="r-check"
                  slotProps={{
                    input: {
                      "aria-label": isDone ? `恢复：${r.title}` : `完成：${r.title}`,
                    },
                  }}
                />

                <div className="r-time">
                  <span className="r-day">{fmtDay(isDone ? doneAt : at)}</span>
                  <span className="r-clock">{fmtClock(isDone ? doneAt : at)}</span>
                </div>

                <div className="r-main">
                  <span className="r-title">{r.title}</span>
                  {!isDone &&
                    (snoozed ? (
                      <Chip size="small" color="warning" label="已推迟" title="已推迟，原计划不变" />
                    ) : (
                      r.repeat !== "none" && (
                        <Chip size="small" label={repeatDetail(r.remind_at, r.repeat)} />
                      )
                    ))}
                </div>

                <span className="r-count">{isDone ? "已完成" : fmtCountdown(at)}</span>

                <div className="r-actions">
                  {isDone ? (
                    <Button size="small" className="ghost" onClick={() => onRestore(r.id)}>
                      恢复
                    </Button>
                  ) : (
                    <>
                      <Tooltip title="编辑">
                        <Button
                          size="small"
                          className="ghost icon"
                          onClick={() => onEdit(r)}
                          aria-label={`编辑：${r.title}`}
                        >
                          <Pencil />
                        </Button>
                      </Tooltip>
                      <Tooltip title="推迟 10 分钟">
                        <Button
                          size="small"
                          className="ghost"
                          onClick={() => onSnooze(r.id, 10)}
                          aria-label="推迟 10 分钟"
                        >
                          +10m
                        </Button>
                      </Tooltip>
                    </>
                  )}
                  <Tooltip title="删除">
                    <Button
                      size="small"
                      className="ghost icon danger"
                      onClick={() => onDelete(r.id)}
                      aria-label={`删除：${r.title}`}
                    >
                      <Trash />
                    </Button>
                  </Tooltip>
                </div>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
