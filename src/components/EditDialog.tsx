import { useEffect, useState } from "react";
import {
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  TextField,
  ToggleButton,
  ToggleButtonGroup,
} from "@mui/material";
import type { Reminder, Repeat } from "../lib/api";
import { repeatDetail } from "../lib/time";

const REPEATS: Repeat[] = ["none", "daily", "weekdays", "weekly", "monthly"];

/** ISO → <input type="datetime-local"> 需要的本地时间串 */
function toLocalInput(iso: string): string {
  const d = new Date(iso);
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`;
}

interface Props {
  reminder: Reminder | null;
  onClose: () => void;
  onSave: (id: string, title: string, remindAt: string, repeat: Repeat) => Promise<void>;
}

export default function EditDialog({ reminder, onClose, onSave }: Props) {
  const [title, setTitle] = useState("");
  const [when, setWhen] = useState("");
  const [repeat, setRepeat] = useState<Repeat>("none");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // 每次打开时用最新数据重置表单
  useEffect(() => {
    if (!reminder) return;
    setTitle(reminder.title);
    setWhen(toLocalInput(reminder.remind_at));
    setRepeat(reminder.repeat);
    setError(null);
    setSaving(false);
  }, [reminder]);

  const submit = async () => {
    if (!reminder) return;
    if (!title.trim()) {
      setError("内容不能为空");
      return;
    }
    const d = new Date(when);
    if (Number.isNaN(d.getTime())) {
      setError("时间格式不对");
      return;
    }
    setSaving(true);
    try {
      await onSave(reminder.id, title.trim(), d.toISOString(), repeat);
      onClose();
    } catch (e) {
      setError(String(e));
      setSaving(false);
    }
  };

  const isoForLabel = when ? new Date(when).toISOString() : new Date().toISOString();

  return (
    <Dialog
      open={!!reminder}
      onClose={saving ? undefined : onClose}
      maxWidth="xs"
      fullWidth
      slotProps={{
        paper: { sx: { mx: 3 } },
        transition: { timeout: 180 },
      }}
    >
      <DialogTitle>编辑提醒</DialogTitle>
      <DialogContent>
        <div className="edit-fields">
          <label className="field">
            <span>内容</span>
            <TextField
              autoFocus
              fullWidth
              value={title}
              onChange={(e) => {
                setTitle(e.target.value);
                setError(null);
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  void submit();
                }
              }}
              error={!!error && !title.trim()}
            />
          </label>

          <label className="field">
            <span>时间</span>
            <TextField
              fullWidth
              type="datetime-local"
              value={when}
              onChange={(e) => {
                setWhen(e.target.value);
                setError(null);
              }}
            />
          </label>

          <div className="edit-repeat">
            <span className="edit-label">重复</span>
            <ToggleButtonGroup
              exclusive
              size="small"
              value={repeat}
              onChange={(_, v) => v && setRepeat(v as Repeat)}
              aria-label="重复规则"
            >
              {REPEATS.map((r) => (
                <ToggleButton key={r} value={r} aria-label={r}>
                  {r === "none" ? "不重复" : repeatDetail(isoForLabel, r)}
                </ToggleButton>
              ))}
            </ToggleButtonGroup>
          </div>

          {error && <div className="edit-error">{error}</div>}
        </div>
      </DialogContent>
      <DialogActions>
        <Button onClick={onClose} disabled={saving}>
          取消
        </Button>
        <Button variant="contained" onClick={() => void submit()} disabled={saving}>
          {saving ? "保存中…" : "保存"}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
