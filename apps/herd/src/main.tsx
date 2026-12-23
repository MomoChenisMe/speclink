import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { I18nProvider } from "@speclink/ui";

import { App } from "./App";
import { loadSettings } from "./appSettings";
import { APP_MESSAGES } from "./i18n/messages";
// Noto Sans TC 隨 app 打包，和 Desktop 同一套字型。
import "@fontsource-variable/noto-sans-tc";
// 終端機的字型。
import "@fontsource/jetbrains-mono/latin-400.css";
import "@fontsource/jetbrains-mono/latin-500.css";
import "@fontsource/jetbrains-mono/latin-700.css";
import "./index.css";

const root = document.getElementById("root");
if (root) {
  void loadSettings().then((settings) =>
    createRoot(root).render(
      <StrictMode>
        <I18nProvider locale="zh-TW" messages={APP_MESSAGES}>
          <App settings={settings} />
        </I18nProvider>
      </StrictMode>,
    ),
  );
}
