import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { I18nProvider } from "@speclink/ui";
import { describe, expect, it } from "vitest";

import { AgentIcon } from "../agentIcons";
import type { Agent, Row, Tool } from "../herdState";
import { APP_MESSAGES } from "../i18n/messages";
import { listed, main, openCard } from "./fakeTerminals";
import { group, openApp, row, rowsIn, speclinkStatus } from "./openApp";

/** 畫出一種 agent 的標誌，用產品名找到它。 */
function icon(agent: Agent, name: string, inherit = false, tool?: Tool) {
  render(
    <I18nProvider locale="zh-TW" messages={APP_MESSAGES}>
      <AgentIcon agent={agent} inherit={inherit} tool={tool} />
    </I18nProvider>,
  );
  return screen.getByRole("img", { name });
}

describe("agent 的標誌是彩色", () => {
  it.each([
    ["claude", "Claude Code"],
    ["codex", "Codex"],
    ["antigravity", "Antigravity"],
  ] as const)("%s 用原廠的彩色圖檔，念作 %s；字色不影響圖檔", (agent, name) => {
    const logo = icon(agent, name);
    expect(logo.tagName).toBe("IMG");
    expect(logo.getAttribute("alt")).toBe(name);
    expect(logo.getAttribute("src")).toMatch(new RegExp(`${agent}.*\\.svg$|^data:image/svg`));
    expect(logo.classList).toContain("h-4");
  });

  it("Pi 沒有彩色版：固定用一般文字的顏色，不跟著選取的列變色", () => {
    const logo = icon("pi", "Pi");
    expect(logo.tagName).toBe("svg");
    expect(logo.classList).toContain("text-foreground");
    expect(logo.getAttribute("fill")).toBe("currentColor");
  });

  it.each([
    ["terminal", "終端機"],
    ["other", "其他 agent"],
  ] as const)("%s 是灰色的線條圖示", (agent, name) => {
    const logo = icon(agent, name);
    expect(logo.tagName).toBe("svg");
    expect(logo.classList).toContain("text-muted-foreground");
    expect(logo.getAttribute("fill")).toBe("none");
  });

  it("在選單裡，線條圖示和其他項目的圖示同色；標誌不受影響", () => {
    expect(icon("terminal", "終端機", true).classList).not.toContain("text-muted-foreground");
    expect(icon("other", "其他 agent", true).classList).not.toContain("text-muted-foreground");
    expect(icon("pi", "Pi", true).classList).toContain("text-foreground");
    expect(icon("claude", "Claude Code", true).tagName).toBe("IMG");
  });
});

describe("一般終端機的圖示依執行的程式", () => {
  const TOOLS: [Tool, string][] = [
    ["node", "Node.js"],
    ["npm", "npm"],
    ["pnpm", "pnpm"],
    ["bun", "Bun"],
    ["vite", "Vite"],
    ["vitest", "Vitest"],
    ["typescript", "TypeScript"],
    ["rust", "Rust"],
    ["python", "Python"],
    ["go", "Go"],
    ["postgresql", "PostgreSQL"],
    ["redis", "Redis"],
    ["docker", "Docker"],
    ["git", "Git"],
  ];
  it.each(TOOLS)("%s 是單色灰的圖示，念作 %s", (tool, name) => {
    const logo = icon("terminal", name, false, tool);
    expect(logo.tagName).toBe("svg");
    expect(logo.classList).toContain("text-muted-foreground");
    // 只有一個向量，跟著字色走；沒有各家自己的顏色。
    expect(logo.getAttribute("fill")).toBe("currentColor");
    expect(logo.querySelectorAll("path")).toHaveLength(1);
    expect(logo.querySelector("[fill], [style]")).toBeNull();
  });

  it("每一種的圖形都不同", () => {
    const shapes = TOOLS.map(([tool, name]) => icon("terminal", name, false, tool).querySelector("path")!.getAttribute("d"));
    expect(new Set(shapes).size).toBe(TOOLS.length);
  });

  it("認不出程式時是終端機的圖示", () => {
    expect(icon("terminal", "終端機").classList).toContain("lucide-square-terminal");
  });

  /** 一個一般終端機；`tool` 是認出來的程式。 */
  const shell = (address: string, tool?: Tool): Row =>
    row({ address, agent: "terminal", state: null, name: { kind: "text", text: `e2e-${address}` }, step: null, ...(tool && { tool }) });
  const icons = (box: HTMLElement) => [...box.querySelectorAll("svg[role=img]")].map((one) => one.getAttribute("aria-label"));

  it("一個 agent 開了好幾個：左欄各自不同；程式結束後變回終端機", async () => {
    const first = [shell("t1", "rust"), shell("t2", "vite"), shell("t3")];
    const app = openApp(listed(first));
    const shown = async () => rowsIn(await group("acme-web")).flatMap(icons);
    expect(await shown()).toEqual(["Rust", "Vite", "終端機"]);
    await app.send(listed([shell("t1"), ...first.slice(1)]));
    expect(await shown()).toEqual(["終端機", "Vite", "終端機"]);
    await app.expectAccessible();
  });

  it("終端機卡與專案頁的一格都和左欄相同", async () => {
    // 沒有 Speclink 的專案，點它看到的是一格一個。
    await openCard([shell("t1", "rust")], { project_speclink: () => speclinkStatus({ state: "none", later: true }) });
    expect(main().getByRole("img", { name: "Rust" })).toBeTruthy();
    await userEvent.click(within(await group("acme-web")).getByRole("button", { name: "acme-web" }));
    const card = await main().findByRole("group", { name: /e2e-t1/ });
    expect(icons(card)).toEqual(["Rust"]);
  });
});
