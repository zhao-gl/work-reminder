import React from "react";
import ReactDOM from "react-dom/client";
import { ThemeProvider } from "@mui/material";
import App from "./App";
import theme from "./theme";
import "./styles.css";

// 浏览器预览时用深色底板模拟桌面，否则半透明面板会透出白底、颜色失真
const inTauri =
  typeof window !== "undefined" &&
  "__TAURI_INTERNALS__" in (window as unknown as Record<string, unknown>);
if (import.meta.env.DEV && !inTauri) {
  document.body.classList.add("preview-backdrop");
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <ThemeProvider theme={theme}>
      <App />
    </ThemeProvider>
  </React.StrictMode>
);
