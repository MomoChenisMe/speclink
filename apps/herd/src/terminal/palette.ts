// 終端機的顏色，亮色與深色各一組。底色和卡片相同；其他顏色在底色上都看得清楚。
import type { ITheme } from "@xterm/xterm";

type Scheme = "light" | "dark";

export const PALETTE: Record<Scheme, ITheme & Record<"background" | "foreground" | "cursor", string>> = {
  light: {
    background: "#ffffff",
    foreground: "#1f2328",
    cursor: "#1f2328",
    cursorAccent: "#ffffff",
    selectionBackground: "#bcd4fb",
    black: "#24292f",
    red: "#cf222e",
    green: "#116329",
    yellow: "#9a6700",
    blue: "#0969da",
    magenta: "#8250df",
    cyan: "#1b7c83",
    white: "#6e7781",
    brightBlack: "#57606a",
    brightRed: "#a40e26",
    brightGreen: "#1a7f37",
    brightYellow: "#bf5b00",
    brightBlue: "#0550ae",
    brightMagenta: "#6639ba",
    brightCyan: "#3192aa",
    brightWhite: "#656d76",
  },
  dark: {
    background: "#171717",
    foreground: "#ececec",
    cursor: "#ececec",
    cursorAccent: "#171717",
    selectionBackground: "#264f78",
    black: "#484f58",
    red: "#ff7b72",
    green: "#3fb950",
    yellow: "#d29922",
    blue: "#58a6ff",
    magenta: "#bc8cff",
    cyan: "#39c5cf",
    white: "#b1bac4",
    brightBlack: "#8b949e",
    brightRed: "#ffa198",
    brightGreen: "#56d364",
    brightYellow: "#e3b341",
    brightBlue: "#79c0ff",
    brightMagenta: "#d2a8ff",
    brightCyan: "#56d4dd",
    brightWhite: "#ffffff",
  },
};

const DARK = "(prefers-color-scheme: dark)";

/** app 現在是亮色還是深色：根元素有指定時照它，沒有就跟著系統。和 theme.css 同一套規則。 */
export function currentScheme(): Scheme {
  const { theme } = document.documentElement.dataset;
  if (theme === "light" || theme === "dark") return theme;
  return window.matchMedia(DARK).matches ? "dark" : "light";
}

/** 告訴核心的顏色，核心用它回答程式的查詢。 */
export function colors() {
  const { background: bg, foreground: fg, cursor } = PALETTE[currentScheme()];
  return { bg, fg, cursor };
}

/** 外觀可能改變時呼叫 `listener`。回傳停止的函式。 */
export function onSchemeChange(listener: () => void): () => void {
  const system = window.matchMedia(DARK);
  system.addEventListener("change", listener);
  const chosen = new MutationObserver(listener);
  chosen.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  return () => {
    system.removeEventListener("change", listener);
    chosen.disconnect();
  };
}
