import { Button, IconButton, Tooltip } from "@mui/material";
import type { Reminder } from "../lib/api";
import { fmtClock, fmtDay, repeatDetail } from "../lib/time";
import { Bell, Check, Close } from "./Icons";

interface Props {
  alert: Reminder;
  extra: number;
  onComplete: () => void;
  onSnooze: (minutes: number) => void;
  onDismiss: () => void;
}

export default function AlertOverlay({ alert, extra, onComplete, onSnooze, onDismiss }: Props) {
  return (
    <div className="alert-layer">
      <div className="alert-card">
        <Tooltip title="关闭">
          <IconButton className="alert-close" onClick={onDismiss} aria-label="关闭" size="small">
            <Close />
          </IconButton>
        </Tooltip>

        <div className="alert-bell">
          <span className="ring" />
          <Bell />
        </div>

        <div className="alert-when">
          {fmtDay(alert.remind_at)} {fmtClock(alert.remind_at)}
          {alert.repeat !== "none" && <em>· {repeatDetail(alert.remind_at, alert.repeat)}</em>}
        </div>

        <h2 className="alert-title">{alert.title}</h2>
        {extra > 0 && <p className="alert-extra">还有 {extra} 条提醒</p>}

        <div className="alert-actions">
          <Button
            variant="contained"
            className="act-primary"
            onClick={onComplete}
            startIcon={<Check />}
          >
            完成
          </Button>
          <Button variant="outlined" className="act" onClick={() => onSnooze(5)}>
            5 分钟后
          </Button>
          <Button variant="outlined" className="act" onClick={() => onSnooze(15)}>
            15 分钟后
          </Button>
        </div>
      </div>
    </div>
  );
}
