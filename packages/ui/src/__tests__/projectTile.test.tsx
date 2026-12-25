// 專案首字母方塊（restyle-herd-left-column design D4）：取字的算法由 Desktop 圖示列、
// 系統匣與 Speclink Herd 左欄共用。
import type { ReactElement } from "react";
import { describe, expect, it } from "vitest";
import { render } from "@testing-library/react";

import { ProjectTile, projectInitial } from "../components/ProjectTile";

const CASES: [string, string, string][] = [
  ["英文轉大寫", "acme-web", "A"],
  ["中文照原樣", "文件站", "文"],
  ["去掉前後空白", "  acme-api ", "A"],
  ["兩個碼元的字不切斷", "𠮷野家", "𠮷"],
  ["空名稱沒有字", "", ""],
  ["只有空白時也沒有字", "   ", ""],
];

describe("ProjectTile", () => {
  it.each(CASES)("%s", (_, name, initial) => {
    expect(projectInitial(name)).toBe(initial);
    const { container } = render(<ProjectTile name={name} />);
    expect(container.textContent).toBe(initial);
  });

  const tileOf = (tile: ReactElement) => {
    const { container } = render(tile);
    const found = container.firstElementChild!;
    return { found, classes: found.className.split(/\s+/) };
  };

  it("22px 白底有框；名稱在旁邊，方塊不念出來", () => {
    const { found, classes } = tileOf(<ProjectTile name="acme-web" />);
    expect(classes).toEqual(
      expect.arrayContaining(["h-[22px]", "w-[22px]", "shrink-0", "border", "border-border", "bg-background", "text-foreground"]),
    );
    expect(found.getAttribute("aria-hidden")).toBe("true");
  });

  it("正在看的專案填滿主色", () => {
    const { classes } = tileOf(<ProjectTile name="acme-web" active />);
    expect(classes).toEqual(expect.arrayContaining(["border-primary", "bg-primary", "text-primary-foreground"]));
    for (const idle of ["border-border", "bg-background", "text-foreground"]) expect(classes).not.toContain(idle);
  });
});
