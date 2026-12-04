import { useState } from "react";
import { Button, Switch, TextField } from "@mui/material";
import { api, type Settings } from "../lib/api";

interface Props {
  settings: Settings;
  autostart: boolean;
  version: string;
  onChange: (s: Settings) => void;
  onToggleAutostart: (v: boolean) => void;
  onSaved: () => void;
}

const PRESETS = [
  { label: "OpenAI", base: "https://api.openai.com/v1", model: "gpt-4o-mini" },
  { label: "DeepSeek", base: "https://api.deepseek.com/v1", model: "deepseek-chat" },
  { label: "通义千问", base: "https://dashscope.aliyuncs.com/compatible-mode/v1", model: "qwen-plus" },
  { label: "本地 Ollama", base: "http://localhost:11434/v1", model: "qwen2.5:7b" },
];

export default function SettingsPanel({
  settings,
  autostart,
  version,
  onChange,
  onToggleAutostart,
  onSaved,
}: Props) {
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [reveal, setReveal] = useState(false);

  const set = (patch: Partial<Settings>) => onChange({ ...settings, ...patch });

  async function save() {
    setSaving(true);
    setSaveError(null);
    try {
      await api.saveSettings(settings);
      onSaved();
    } catch (e) {
      // 以前这里没有 catch，保存失败时用户什么都看不到
      setSaveError(String(e));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="settings-wrap">
      <div className="settings">
        <div className="field-row">
          <label>AI 解析</label>
          <Switch
            checked={settings.use_ai}
            onChange={(e) => set({ use_ai: e.target.checked })}
            slotProps={{ input: { "aria-label": "切换 AI 解析" } }}
          />
        </div>

        <div className="presets">
          {PRESETS.map((p) => (
            <Button
              key={p.label}
              size="small"
              variant="outlined"
              className={`chip sm ${settings.base_url === p.base ? "sel" : ""}`}
              onClick={() => set({ base_url: p.base, model: p.model })}
              aria-pressed={settings.base_url === p.base}
            >
              {p.label}
            </Button>
          ))}
        </div>

        <label className="field">
          <span>接口地址</span>
          <TextField
            value={settings.base_url}
            onChange={(e) => set({ base_url: e.target.value })}
            placeholder="https://api.openai.com/v1"
            fullWidth
            slotProps={{ htmlInput: { spellCheck: false as unknown as string } }}
          />
        </label>

        <label className="field">
          <span>API Key</span>
          <TextField
            type={reveal ? "text" : "password"}
            value={settings.api_key}
            onChange={(e) => set({ api_key: e.target.value })}
            placeholder="sk-..."
            fullWidth
            slotProps={{
              htmlInput: {
                spellCheck: false as unknown as string,
                sx: { fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace" },
              },
              input: {
                endAdornment: (
                  <Button size="small" className="reveal" onClick={() => setReveal(!reveal)}>
                    {reveal ? "隐藏" : "显示"}
                  </Button>
                ),
              },
            }}
          />
        </label>

        <label className="field">
          <span>模型</span>
          <TextField
            value={settings.model}
            onChange={(e) => set({ model: e.target.value })}
            placeholder="gpt-4o-mini"
            fullWidth
            slotProps={{ htmlInput: { spellCheck: false as unknown as string } }}
          />
        </label>

        <div className="row-inline">
          <label title="修改后需重启应用">快捷键</label>
          <TextField
            value={settings.shortcut}
            onChange={(e) => set({ shortcut: e.target.value })}
            placeholder="Alt+Space"
            slotProps={{
              htmlInput: { spellCheck: false as unknown as string, className: "mini" },
            }}
          />
        </div>

        <div className="toggles">
          <div className="toggle-item">
            <label htmlFor="sw-sound">提醒音</label>
            <Switch
              id="sw-sound"
              checked={settings.sound}
              onChange={(e) => set({ sound: e.target.checked })}
              slotProps={{ input: { "aria-label": "切换提醒音" } }}
            />
          </div>
          <div className="toggle-item">
            <label htmlFor="sw-auto">开机自启</label>
            <Switch
              id="sw-auto"
              checked={autostart}
              onChange={(e) => onToggleAutostart(e.target.checked)}
              slotProps={{ input: { "aria-label": "切换开机自启" } }}
            />
          </div>
        </div>
      </div>

      <div className="settings-foot">
        <span className={`hint-text ${saveError ? "err" : ""}`}>
          {saveError ? `保存失败：${saveError}` : "不填 Key 也能用，自动回落到本地规则解析"}
        </span>
        <div className="settings-right">
          <span className="ver" title="当前版本">
            v{version || "—"}
          </span>
          <div className="settings-btns">
            <Button size="small" className="ghost-btn" onClick={() => api.quit()}>
              退出
            </Button>
            <Button
              size="small"
              variant="contained"
              className="primary-btn"
              onClick={save}
              disabled={saving}
            >
              {saving ? "保存中…" : "保存"}
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
}
