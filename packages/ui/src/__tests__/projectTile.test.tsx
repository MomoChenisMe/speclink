// 專案首字母方塊（restyle-herd-left-column design D4）：取字的算法由 Desktop 圖示列、
// 系統匣與 Speclink Herd 左欄共用。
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

  it("20px 灰底灰字；名稱在旁邊，方塊不念出來", () => {
    const { container } = render(<ProjectTile name="acme-web" />);
    const tile = container.firstElementChild!;
    expect(tile.className.split(/\s+/)).toEqual(
      expect.arrayContaining(["h-5", "w-5", "shrink-0", "bg-muted", "text-muted-foreground"]),
    );
    expect(tile.getAttribute("aria-hidden")).toBe("true");
  });
});
