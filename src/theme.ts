import { createTheme } from "@mui/material/styles";

/**
 * MUI 主题：对齐 src/styles.css 里的设计 token。
 * 目标不是「Material Design 默认皮肤」，而是沿用原有的深色玻璃 + 薄荷绿强调，
 * 只把 MUI 当作可访问性与状态管理的底座（焦点、按压、过渡都由它托管）。
 */
const ACCENT = "#34d399";
const ACCENT_DARK = "#6ee7b7";
const INK = "#04231a";
const TEXT = "#e9eef5";
const TEXT_2 = "#a8b3c2";
const TEXT_3 = "#8b96a7";
const LINE = "rgba(255,255,255,0.075)";
const RAISE_1 = "rgba(255,255,255,0.035)";
const RAISE_2 = "rgba(255,255,255,0.06)";
const RAISE_3 = "rgba(255,255,255,0.09)";
const DANGER = "#f4757b";

export const theme = createTheme({
  palette: {
    mode: "dark",
    primary: { main: ACCENT, light: ACCENT_DARK, dark: "#10b981", contrastText: INK },
    secondary: { main: ACCENT_DARK },
    error: { main: DANGER },
    warning: { main: "#f0c674" },
    background: {
      default: "#0a0c0f",
      paper: "#12161b",
    },
    text: { primary: TEXT, secondary: TEXT_2, disabled: TEXT_3 },
    divider: LINE,
  },

  shape: { borderRadius: 10 },

  typography: {
    fontFamily: `"Inter", "PingFang SC", "Microsoft YaHei UI", "Microsoft YaHei", system-ui, sans-serif`,
    fontSize: 13,
    button: { textTransform: "none", fontWeight: 500, letterSpacing: 0 },
    body1: { fontSize: 13, lineHeight: 1.5 },
    body2: { fontSize: 12, color: TEXT_3 },
    caption: { fontSize: 11.5, color: TEXT_3 },
  },

  // 统一动效：偏短、偏「快出慢收」，符合桌面工具的手感
  transitions: {
    easing: {
      easeOut: "cubic-bezier(0.32, 0.72, 0, 1)",
      easeInOut: "cubic-bezier(0.4, 0, 0.2, 1)",
      sharp: "cubic-bezier(0.4, 0, 0.6, 1)",
    },
    duration: { shortest: 120, shorter: 150, short: 180, standard: 220, complex: 260 },
  },

  components: {
    MuiCssBaseline: {
      styleOverrides: {
        "*, *::before, *::after": { boxSizing: "border-box" },
        "::-webkit-scrollbar": { width: 8 },
        "::-webkit-scrollbar-thumb": {
          background: "rgba(255,255,255,.1)",
          borderRadius: 8,
        },
        "::-webkit-scrollbar-thumb:hover": { background: "rgba(255,255,255,.18)" },
      },
    },

    MuiButtonBase: {
      defaultProps: { disableRipple: false },
      styleOverrides: {
        root: {
          // 键盘焦点环：只给可聚焦控件，且用强调色
          "&:focus-visible": {
            outline: `2px solid ${ACCENT}`,
            outlineOffset: 2,
          },
        },
      },
    },

    MuiButton: {
      defaultProps: { disableElevation: true },
      styleOverrides: {
        root: {
          borderRadius: 9,
          paddingInline: 14,
          minHeight: 32,
          fontWeight: 500,
          transition: "background-color .16s cubic-bezier(.32,.72,0,1), color .16s, transform .12s",
          "&:active": { transform: "scale(0.97)" },
        },
        sizeSmall: { minHeight: 28, paddingInline: 10, fontSize: 12 },
        contained: {
          background: ACCENT,
          color: INK,
          "&:hover": { background: ACCENT_DARK },
        },
        outlined: {
          borderColor: LINE,
          color: TEXT,
          "&:hover": { borderColor: "rgba(255,255,255,.22)", background: RAISE_2 },
        },
        text: {
          color: TEXT_2,
          "&:hover": { background: RAISE_2, color: TEXT },
        },
      },
    },

    MuiIconButton: {
      styleOverrides: {
        root: {
          borderRadius: 8,
          color: TEXT_3,
          transition: "background-color .16s, color .16s, transform .12s",
          "&:hover": { background: RAISE_2, color: TEXT },
          "&:active": { transform: "scale(0.94)" },
        },
        sizeSmall: { padding: 5 },
      },
    },

    MuiTextField: {
      defaultProps: { variant: "outlined", size: "small" },
    },

    MuiOutlinedInput: {
      styleOverrides: {
        root: {
          borderRadius: 9,
          background: RAISE_1,
          fontSize: 13,
          transition: "background-color .16s, border-color .16s",
          "& .MuiOutlinedInput-notchedOutline": {
            borderColor: LINE,
            transition: "border-color .16s",
          },
          "&:hover .MuiOutlinedInput-notchedOutline": {
            borderColor: "rgba(255,255,255,.16)",
          },
          "&.Mui-focused": { background: RAISE_2 },
          "&.Mui-focused .MuiOutlinedInput-notchedOutline": {
            borderColor: `${ACCENT}55`,
            borderWidth: 1,
          },
        },
        input: {
          padding: "8px 11px",
          "&::placeholder": { color: TEXT_3, opacity: 1 },
        },
      },
    },

    MuiInputLabel: {
      styleOverrides: {
        root: {
          fontSize: 12,
          color: TEXT_3,
          "&.Mui-focused": { color: ACCENT_DARK },
        },
      },
    },

    MuiSwitch: {
      defaultProps: { size: "small" },
      styleOverrides: {
        root: { padding: 7 },
        switchBase: {
          color: "rgba(255,255,255,.28)",
          "&.Mui-checked": { color: ACCENT },
          "&.Mui-checked + .MuiSwitch-track": {
            background: ACCENT,
            opacity: 0.35,
          },
        },
        track: { background: "rgba(255,255,255,.14)", opacity: 1 },
        thumb: { boxShadow: "none" },
      },
    },

    MuiToggleButtonGroup: {
      styleOverrides: {
        root: {
          background: RAISE_1,
          border: `1px solid ${LINE}`,
          borderRadius: 10,
          padding: 2,
          gap: 2,
        },
        grouped: {
          border: "none !important",
          borderRadius: "8px !important",
          color: TEXT_3,
          fontSize: 12,
          padding: "4px 10px",
          textTransform: "none",
          transition: "background-color .16s, color .16s",
          "&:hover": { color: TEXT_2, background: RAISE_1 },
          "&.Mui-selected": {
            color: TEXT,
            background: RAISE_3,
            "&:hover": { background: RAISE_3 },
          },
        },
      },
    },

    MuiDialog: {
      styleOverrides: {
        paper: {
          colorScheme: "dark",
          borderRadius: 16,
          border: `1px solid ${LINE}`,
          backgroundImage: "none",
          backgroundColor: "#14181e",
          boxShadow: "0 24px 60px rgba(0,0,0,.6)",
        },
      },
    },

    MuiDialogTitle: {
      styleOverrides: {
        root: { fontSize: 14, fontWeight: 600, padding: "16px 18px 8px" },
      },
    },

    MuiDialogContent: {
      styleOverrides: {
        root: { padding: "4px 18px 8px" },
      },
    },

    MuiDialogActions: {
      styleOverrides: {
        root: { padding: "10px 18px 16px", gap: 8 },
      },
    },

    MuiTooltip: {
      defaultProps: { enterDelay: 400, leaveDelay: 0 },
      styleOverrides: {
        tooltip: {
          background: "#242b34",
          border: `1px solid ${LINE}`,
          color: TEXT,
          fontSize: 11.5,
          padding: "5px 9px",
          borderRadius: 7,
          boxShadow: "0 8px 24px rgba(0,0,0,.45)",
        },
        arrow: { color: "#242b34" },
      },
    },

    MuiMenuItem: {
      styleOverrides: {
        root: {
          fontSize: 12.5,
          borderRadius: 6,
          margin: "1px 4px",
          padding: "6px 10px",
          "&.Mui-selected": { background: "rgba(52,211,153,.12)", color: ACCENT_DARK },
          "&.Mui-selected:hover": { background: "rgba(52,211,153,.18)" },
        },
      },
    },

    MuiMenu: {
      styleOverrides: {
        paper: {
          background: "#1a1f27",
          border: `1px solid ${LINE}`,
          borderRadius: 10,
          boxShadow: "0 16px 40px rgba(0,0,0,.55)",
          minWidth: 150,
        },
        list: { padding: "4px 0" },
      },
    },

    MuiSnackbar: {
      styleOverrides: {
        root: { bottom: 56 },
      },
    },

    MuiChip: {
      styleOverrides: {
        root: {
          height: 20,
          fontSize: 11.5,
          borderRadius: 20,
          border: `1px solid ${LINE}`,
          background: RAISE_2,
          color: TEXT_2,
        },
        label: { paddingInline: 8 },
        sizeSmall: { height: 20 },
        colorPrimary: {
          color: ACCENT_DARK,
          background: "rgba(52,211,153,.12)",
          borderColor: "rgba(52,211,153,.24)",
        },
        colorWarning: {
          color: "#f0c674",
          background: "rgba(240,198,116,.1)",
          borderColor: "rgba(240,198,116,.22)",
        },
      },
    },

    MuiTabs: {
      styleOverrides: {
        root: { minHeight: 34 },
        indicator: {
          height: 2,
          borderRadius: 2,
          background: ACCENT,
        },
      },
    },

    MuiTab: {
      styleOverrides: {
        root: {
          minHeight: 34,
          minWidth: 0,
          // v9 不再给图标套 wrapper，图标是 Tab 的直接子元素，
          // 用 gap 给「图标 + 文字」留出呼吸感（匿名文本节点也参与 gap）
          gap: 8,
          padding: "4px 9px",
          fontSize: 12.5,
          fontWeight: 500,
          color: TEXT_3,
          textTransform: "none",
          borderRadius: 8,
          transition: "color .16s, background-color .16s",
          "& > svg": { flexShrink: 0, display: "block" },
          "&:hover": { color: TEXT_2, background: RAISE_1 },
          "&.Mui-selected": { color: ACCENT },
        },
      },
    },

    MuiPaper: {
      styleOverrides: {
        root: { backgroundImage: "none" },
        rounded: { borderRadius: 14 },
      },
    },

    MuiTypography: {
      styleOverrides: {
        root: { textWrap: "balance" },
      },
    },

    MuiDivider: {
      styleOverrides: {
        root: { borderColor: LINE },
      },
    },

    MuiAlert: {
      styleOverrides: {
        root: {
          fontSize: 12,
          borderRadius: 9,
          background: "#1e242c",
          color: TEXT,
          border: `1px solid ${LINE}`,
        },
      },
    },
  },
});

export default theme;
