// 專案設定的分類欄（desktop-settings-mode design D2；spec「側欄導覽結構」）。
import { describe, it, expect, vi } from "vitest";
import { fireEvent, render as rtlRender, screen, within } from "@testing-library/react";
import type { ReactElement, ReactNode } from "react";

import { I18nProvider } from "../i18n";
import { ProjectSettingsColumn } from "../project-settings/ProjectSettingsColumn";

const zhWrapper = ({ children }: { children: ReactNode }) => <I18nProvider locale="zh-TW">{children}</I18nProvider>;
const enWrapper = ({ children }: { children: ReactNode }) => <I18nProvider locale="en">{children}</I18nProvider>;
const render = (ui: ReactElement) => rtlRender(ui, { wrapper: zhWrapper });

const navItems = (nav: HTMLElement) =>
  within(nav)
    .getAllByRole("button")
    .map((b) => b.textContent);

describe("ProjectSettingsColumn", () => {
  // spec「設定頁圖形化讀寫兩層設定」：組名與分類名一律用概念名，與應用程式設定的分類欄相同。
  it("local：「工作流程」組（品質關卡下有兩個子項）與「專案」組 AI 工具，分類欄內不出現設定檔檔名", () => {
    const onSelect = vi.fn();
    render(<ProjectSettingsColumn section="context" remote={false} configParseError={false} speclinkParseError={false} onSelect={onSelect} />);
    const nav = screen.getByRole("navigation", { name: "專案設定分類" });
    const headers = [within(nav).getByText("工作流程"), within(nav).getByText("專案")];
    expect(headers[0].compareDocumentPosition(headers[1]) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(navItems(nav)).toEqual(["專案說明", "產出規則", "品質關卡", "審查規則", "子代理模型", "產出流程", "AI 工具"]);
    expect(nav.textContent).not.toContain("config.yaml");
    expect(nav.textContent).not.toContain(".speclink.yaml");
    expect(within(nav).getByRole("button", { name: "專案說明" }).getAttribute("aria-current")).toBe("page");
    fireEvent.click(within(nav).getByRole("button", { name: "AI 工具" }));
    expect(onSelect).toHaveBeenCalledWith("speclink");
  });

  it("英文介面：組名為 Spec workflow、Project，最後一項為 AI tools", () => {
    rtlRender(
      <ProjectSettingsColumn section="context" remote={false} configParseError={false} speclinkParseError={false} onSelect={() => {}} />,
      { wrapper: enWrapper },
    );
    const nav = screen.getByRole("navigation", { name: "Project settings categories" });
    expect(within(nav).getByText("Spec workflow")).toBeTruthy();
    const group = within(nav).getByRole("group", { name: "Quality gates" });
    expect(within(group).getAllByRole("button").map((b) => b.textContent)).toEqual(["Quality gates", "Review rules", "Sub-agent models"]);
    expect(within(nav).getByText("Project")).toBeTruthy();
    expect(navItems(nav).slice(-1)).toEqual(["AI tools"]);
  });

  it("remote：只有「工作流程」組，兩個子項仍在，無「專案」組與 AI 工具", () => {
    render(<ProjectSettingsColumn section="context" remote configParseError={false} speclinkParseError={false} onSelect={() => {}} />);
    const nav = screen.getByRole("navigation", { name: "專案設定分類" });
    expect(navItems(nav)).toEqual(["專案說明", "產出規則", "品質關卡", "審查規則", "子代理模型", "產出流程"]);
    expect(within(nav).getByText("工作流程")).toBeTruthy();
    expect(within(nav).queryByText("專案")).toBeNull();
  });

  it("config.yaml 解析失敗時兩個子項與其他 config 分類項帶警示點、品質關卡不帶；.speclink.yaml 解析失敗時 AI 工具帶警示點", () => {
    const { rerender } = render(
      <ProjectSettingsColumn section="context" remote={false} configParseError speclinkParseError={false} onSelect={() => {}} />,
    );
    const warned = () =>
      screen.getAllByTestId("tab-warning").map((dot) => dot.closest("button")?.getAttribute("aria-label") ?? dot.closest("button")?.textContent);
    expect(warned()).toEqual(["專案說明", "產出規則", "審查規則", "子代理模型", "產出流程"]);
    rerender(
      <ProjectSettingsColumn section="context" remote={false} configParseError={false} speclinkParseError onSelect={() => {}} />,
    );
    expect(warned()).toEqual(["AI 工具"]);
  });

  // desktop-subagent-model-page design「分類欄渲染兩層與警示點」。
  it("上層分類「品質關卡」帶圖示、點擊開審查規則頁且自身不帶選中；兩個子項無圖示、與它包在同一個群組", () => {
    const onSelect = vi.fn();
    const { rerender } = render(<ProjectSettingsColumn section="review" remote={false} configParseError={false} speclinkParseError={false} onSelect={onSelect} />);
    const nav = screen.getByRole("navigation", { name: "專案設定分類" });
    const group = within(nav).getByRole("group", { name: "品質關卡" });
    expect(within(group).getAllByRole("button").map((b) => b.textContent)).toEqual(["品質關卡", "審查規則", "子代理模型"]);
    const parent = within(group).getByRole("button", { name: "品質關卡" });
    expect(parent.querySelector("svg")).not.toBeNull();
    expect(parent.getAttribute("aria-current")).toBeNull();
    for (const name of ["審查規則", "子代理模型"]) {
      expect(within(group).getByRole("button", { name }).querySelector("svg")).toBeNull();
    }
    expect(within(group).getByRole("button", { name: "審查規則" }).getAttribute("aria-current")).toBe("page");
    fireEvent.click(parent);
    expect(onSelect).toHaveBeenLastCalledWith("review");
    fireEvent.click(within(group).getByRole("button", { name: "子代理模型" }));
    expect(onSelect).toHaveBeenLastCalledWith("subagent");
    rerender(<ProjectSettingsColumn section="subagent" remote={false} configParseError={false} speclinkParseError={false} onSelect={onSelect} />);
    expect(within(group).getByRole("button", { name: "子代理模型" }).getAttribute("aria-current")).toBe("page");
    expect(within(group).getByRole("button", { name: "審查規則" }).getAttribute("aria-current")).toBeNull();
    expect(parent.getAttribute("aria-current")).toBeNull();
  });

  it("底部 notice 槽渲染提示卡", () => {
    render(
      <ProjectSettingsColumn
        section="context"
        remote={false}
        configParseError={false}
        speclinkParseError={false}
        onSelect={() => {}}
        notice={<div>技能檔是舊版</div>}
      />,
    );
    expect(screen.getByText("技能檔是舊版")).toBeTruthy();
  });
});
