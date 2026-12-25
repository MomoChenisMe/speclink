import { render, screen } from "@testing-library/react";
import { I18nProvider } from "@speclink/ui";
import { describe, expect, it } from "vitest";

import { AgentIcon } from "../agentIcons";
import type { Agent } from "../herdState";
import { APP_MESSAGES } from "../i18n/messages";

/** 畫出一種 agent 的標誌，用產品名找到它。 */
function icon(agent: Agent, name: string, inherit = false) {
  render(
    <I18nProvider locale="zh-TW" messages={APP_MESSAGES}>
      <AgentIcon agent={agent} inherit={inherit} />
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
