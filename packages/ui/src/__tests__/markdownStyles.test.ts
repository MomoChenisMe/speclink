// @vitest-environment node
// 純檔案系統斷言：以 node 環境執行，import.meta.url 才是 file:// URL。
import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

import { REPO_ROOT } from "./sourceScan";

const readCss = (path: string) => readFileSync(`${REPO_ROOT}${path}`, "utf8");

// Speclink Herd 的詳情頁要和 Desktop 相同（spec herd-detail-pages「詳情的內容照 Desktop」）。
// 文件排版寫在某一個 app 自己的樣式檔裡，另一個 app 用同一個元件就會長得不一樣。
describe("文件排版的樣式", () => {
  it("共用樣式檔只有字級行高、程式碼字樣、規格關鍵字、刪除線與任務清單（D10）", () => {
    const css = readCss("packages/ui/src/markdown.css");
    const base = css.match(/\.markdown\s*\{([^}]*)\}/)?.[1] ?? "";
    expect(base).toContain("font-size: 1rem;");
    expect(base).toContain("line-height: 1.7;");
    for (const selector of [
      ".markdown code:not(pre code) {",
      ".markdown code.spec-kw {",
      ".markdown .spec-kw-word {",
      ".markdown del {",
      '.markdown li:has(> input[type="checkbox"]) {',
      '.markdown input[type="checkbox"] {',
    ]) {
      expect(css, selector).toContain(selector);
    }
    // 排版交給 Streamdown，它自帶表格容器與程式碼框。
    for (const gone of ["@tailwindcss/typography", "--tw-prose-", "code::before"]) expect(css, gone).not.toContain(gone);
    expect(css).not.toMatch(/\.markdown (table|th|pre)\s*\{/);
  });

  it.each(["apps/desktop/src/index.css", "apps/herd/src/index.css"])("%s 匯入共用的那一份，自己不另外寫", (path) => {
    const css = readCss(path);
    expect(css).toContain('@import "../../../packages/ui/src/markdown.css";');
    expect(css).not.toMatch(/^\s*\.markdown\b/m);
  });
});
