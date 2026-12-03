// design D1：正式規格 spec.md 依 `### Requirement:` 切段（Purpose、body、scenarios、段尾 @trace），
// 與 SHALL／MUST 關鍵字的 rehype 標示外掛。
import { describe, it, expect } from "vitest";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

import { PURPOSE_TBD_PREFIX, hasCjk, parseSpecSections, rehypeSpecKeywords, requirementRows } from "../specSections";

/** 比照 archive.rs trace_block 排版的 @trace 註解。 */
function trace(source: string, updated: string): string {
  return ["<!-- @trace", `source: ${source}`, `updated: ${updated}`, "code:", "  - a.rs", "-->"].join("\n");
}

const SPEC = [
  "# demo Specification",
  "",
  "## Purpose",
  "",
  "示範用的規格。",
  "",
  "## Requirements",
  "",
  "### Requirement: 登入",
  "使用者 SHALL 能登入。",
  "",
  "#### Scenario: 正確密碼",
  "- **WHEN** 輸入正確密碼",
  "- **THEN** 進入首頁",
  "",
  "##### Example: 帳密對照",
  "",
  "| 帳號 | 結果 |",
  "| --- | --- |",
  "| alice | 成功 |",
  "",
  "#### Scenario: 錯誤密碼",
  "- **WHEN** 輸入錯誤密碼",
  "- **THEN** 顯示錯誤",
  "",
  "",
  trace("add-login", "2026-07-05"),
  "",
  "---",
  "### Requirement: 登出",
  "使用者 MUST 能登出。",
  "",
  "#### Scenario: 點登出",
  "- **WHEN** 點登出",
  "- **THEN** 回登入頁",
  "",
  trace("add-logout", "2026-09-16T16:37:51+08:00"),
  "",
  "---",
  "### Requirement: 記住我",
  "系統 SHALL NOT 在未勾選時記住帳號。",
  "",
  "```",
  "## 不是標題",
  "### Requirement: 也不是需求",
  "---",
  "```",
  "",
  "#### Scenario: 未勾選",
  "- **WHEN** 未勾選記住我",
  "- **THEN** 下次需重新輸入",
  "",
].join("\n");

describe("parseSpecSections", () => {
  it("切出 Purpose 與三條需求的標題", () => {
    const parsed = parseSpecSections(SPEC);
    expect(parsed).not.toBeNull();
    expect(parsed!.purpose).toBe("示範用的規格。");
    expect(parsed!.requirements.map((r) => r.title)).toEqual(["登入", "登出", "記住我"]);
  });

  it("body 為標題之後到第一個 Scenario 之前", () => {
    const [login] = parseSpecSections(SPEC)!.requirements;
    expect(login.body).toBe("使用者 SHALL 能登入。");
  });

  it("每個 Scenario 一段，Example 歸屬所在 Scenario", () => {
    const [login] = parseSpecSections(SPEC)!.requirements;
    expect(login.scenarios.map((s) => s.title)).toEqual(["正確密碼", "錯誤密碼"]);
    expect(login.scenarios[0].body).toContain("##### Example: 帳密對照");
    expect(login.scenarios[0].body).toContain("| alice | 成功 |");
    expect(login.scenarios[1].body).not.toContain("Example");
  });

  it("段尾 @trace 解析 source 與 updated 日期部分並自內文移除", () => {
    const [login, logout] = parseSpecSections(SPEC)!.requirements;
    expect(login.trace).toEqual({ source: "add-login", updated: "2026-07-05" });
    expect(logout.trace).toEqual({ source: "add-logout", updated: "2026-09-16" });
    const all = [login, logout].flatMap((r) => [r.body, ...r.scenarios.map((s) => s.body)]).join("\n");
    expect(all).not.toContain("@trace");
    expect(all).not.toContain("add-login");
  });

  it("單行的 @trace 註解自內文移除、不吞掉其後內容", () => {
    const parsed = parseSpecSections("### Requirement: A\n內文。\n<!-- @trace -->\n\n#### Scenario: S\n- x\n");
    expect(parsed!.requirements[0].body).toBe("內文。");
    expect(parsed!.requirements[0].scenarios).toEqual([{ title: "S", body: "- x" }]);
  });

  it("無 @trace 的需求 trace 為 null", () => {
    const remember = parseSpecSections(SPEC)!.requirements[2];
    expect(remember.trace).toBeNull();
  });

  it("--- 分隔線不出現在 body 與 scenario，程式碼區塊內的照留", () => {
    const { requirements } = parseSpecSections(SPEC)!;
    const [login, logout, remember] = requirements;
    expect(login.scenarios[1].body).not.toMatch(/^---$/m);
    expect(logout.scenarios[0].body).not.toMatch(/^---$/m);
    // 圍欄內的 `## `、`### Requirement:`、`---` 都不是結構。
    expect(remember.body).toContain("## 不是標題");
    expect(remember.body).toContain("### Requirement: 也不是需求");
    expect(remember.body).toMatch(/^---$/m);
    expect(remember.scenarios.map((s) => s.title)).toEqual(["未勾選"]);
  });

  it("沒有任何需求標題回 null", () => {
    expect(parseSpecSections("# x\n\n## Purpose\n\n只有目的。\n")).toBeNull();
    expect(parseSpecSections("")).toBeNull();
  });

  it("Purpose 缺席為空字串", () => {
    const parsed = parseSpecSections("### Requirement: A\n內文。\n");
    expect(parsed!.purpose).toBe("");
    expect(parsed!.requirements[0].body).toBe("內文。");
  });

  it("巢狀圍欄：收尾圍欄須同字元且不短於開頭，內層圍欄裡的需求標題不切段", () => {
    const md = [
      "### Requirement: A",
      "````markdown",
      "```",
      "### Requirement: 外層圍欄內",
      "```",
      "````",
      "~~~",
      "```",
      "### Requirement: 波浪圍欄內",
      "~~~",
      "### Requirement: B",
      "B 內文。",
    ].join("\n");
    const { requirements } = parseSpecSections(md)!;
    expect(requirements.map((r) => r.title)).toEqual(["A", "B"]);
    expect(requirements[0].body).toContain("### Requirement: 外層圍欄內");
    expect(requirements[0].body).toContain("### Requirement: 波浪圍欄內");
  });

  it("`## Requirements` 下的引言與需求段之外的 `## ` 區段不丟：分別收進 intro 與 appendix", () => {
    const md = [
      "# x Specification",
      "",
      "## Purpose",
      "",
      "目的。",
      "",
      "## Requirements",
      "",
      "這些需求適用於所有平台。",
      "",
      "### Requirement: A",
      "",
      "A 內文。",
      "",
      "## 附錄",
      "",
      "補充說明。",
    ].join("\n");
    const parsed = parseSpecSections(md)!;
    expect(parsed.purpose).toBe("目的。");
    expect(parsed.intro).toBe("這些需求適用於所有平台。");
    expect(parsed.requirements[0].body).toBe("A 內文。");
    expect(parsed.appendix).toBe("## 附錄\n\n補充說明。");
  });

  it("只有 Purpose 與需求的規格：intro 與 appendix 皆為空字串", () => {
    const parsed = parseSpecSections(SPEC)!;
    expect(parsed.intro).toBe("");
    expect(parsed.appendix).toBe("");
  });
});

/** 最小 hast 節點（測試直接構樹，不經 unified）。 */
interface Node {
  type: string;
  value?: string;
  tagName?: string;
  properties?: Record<string, unknown>;
  children?: Node[];
}

const text = (value: string): Node => ({ type: "text", value });
const el = (tagName: string, children: Node[]): Node => ({ type: "element", tagName, properties: {}, children });

/** 把子節點攤成「文字」與「[kw:…]」序列，方便比對。 */
function flat(node: Node): string[] {
  return (node.children ?? []).map((c) =>
    c.type === "text"
      ? c.value!
      : `[${c.tagName}.${(c.properties?.className as string[]).join(".")}:${c.children?.[0]?.value}]`,
  );
}

describe("rehypeSpecKeywords", () => {
  it("整詞包住 SHALL NOT／SHALL／MUST NOT／MUST", () => {
    const p = el("p", [text("系統 SHALL NOT 當機、SHALL 記錄，且 MUST 回報、MUST NOT 吞錯。")]);
    rehypeSpecKeywords()(el("root", [p]));
    expect(flat(p)).toEqual([
      "系統 ",
      "[code.spec-kw:SHALL NOT]",
      " 當機、",
      "[code.spec-kw:SHALL]",
      " 記錄，且 ",
      "[code.spec-kw:MUST]",
      " 回報、",
      "[code.spec-kw:MUST NOT]",
      " 吞錯。",
    ]);
  });

  it("不包非整詞（SHALLOW、MUSTER）", () => {
    const p = el("p", [text("SHALLOW MUSTER")]);
    rehypeSpecKeywords()(el("root", [p]));
    expect(flat(p)).toEqual(["SHALLOW MUSTER"]);
  });

  it("行內 code 與程式碼區塊內不處理", () => {
    const inline = el("code", [text("SHALL")]);
    const block = el("pre", [el("code", [text("MUST")])]);
    const p = el("p", [text("見 "), inline]);
    rehypeSpecKeywords()(el("root", [p, block]));
    expect(inline.children).toEqual([text("SHALL")]);
    expect(block.children![0].children).toEqual([text("MUST")]);
  });

  // design D4：替換模式把關鍵字換成指定的詞（粗體、title 帶原關鍵字），並收掉前後各一個半形空白。
  const WORDS = { words: { must: "必須", mustNot: "不可" } };
  const flatWords = (node: Node) =>
    (node.children ?? []).map((c) =>
      c.type === "text"
        ? c.value!
        : `[${c.tagName}.${(c.properties?.className as string[] | undefined)?.join(".") ?? ""}@${c.properties?.title ?? ""}:${c.children?.[0]?.value}]`,
    );

  it("替換模式：SHALL／MUST 換成「必須」、SHALL NOT／MUST NOT 換成「不可」，前後各一個半形空白不留", () => {
    const p = el("p", [text("系統 SHALL NOT 當機，且  MUST 回報。")]);
    rehypeSpecKeywords(WORDS)(el("root", [p]));
    expect(flatWords(p)).toEqual([
      "系統",
      "[strong.spec-kw-word@SHALL NOT:不可]",
      "當機，且 ",
      "[strong.spec-kw-word@MUST:必須]",
      "回報。",
    ]);
  });

  it("SHALL 與 NOT 之間是換行或多個空白時仍是一個關鍵字：換成「不可」，title 是單一空白的原關鍵字", () => {
    const p = el("p", [text("指令 SHALL\nNOT 寫入，且 MUST  NOT 刪除。")]);
    rehypeSpecKeywords(WORDS)(el("root", [p]));
    expect(flatWords(p)).toEqual([
      "指令",
      "[strong.spec-kw-word@SHALL NOT:不可]",
      "寫入，且",
      "[strong.spec-kw-word@MUST NOT:不可]",
      "刪除。",
    ]);
    const chip = el("p", [text("指令 SHALL\nNOT 寫入。")]);
    rehypeSpecKeywords()(el("root", [chip]));
    expect(flatWords(chip)).toEqual(["指令 ", "[code.spec-kw@:SHALL NOT]", " 寫入。"]);
  });

  it("替換模式：關鍵字在文字節點開頭或結尾時不吃掉別的字；行內 code 與程式碼區塊照舊不處理", () => {
    const inline = el("code", [text("SHALL")]);
    const p = el("p", [text("SHALL 做事，"), inline, text(" 之後 MUST")]);
    const block = el("pre", [el("code", [text("MUST")])]);
    rehypeSpecKeywords(WORDS)(el("root", [p, block]));
    expect(flatWords(p)).toEqual([
      "[strong.spec-kw-word@SHALL:必須]",
      "做事，",
      "[code.@:SHALL]",
      " 之後",
      "[strong.spec-kw-word@MUST:必須]",
    ]);
    expect(block.children![0].children).toEqual([text("MUST")]);
  });
});

// spec「需求區塊的逐句排列與關鍵字顯示」（desktop-requirement-block-readability design D2、D3）。
describe("requirementRows", () => {
  const shape = (md: string) => requirementRows(md).map((r) => [r.kind, r.markdown]);

  it("Example「一段切成三列」：句號與分號切列、標點留在前一列句尾、標籤依關鍵字", () => {
    const rows = requirementRows(
      "設定檔無法解析時，讀取政策的指令 SHALL 以非零 exit code 失敗；SHALL NOT 以內建預設繼續執行。此行為為刻意設計。",
    );
    expect(rows).toEqual([
      { kind: "must", markdown: "設定檔無法解析時，讀取政策的指令 SHALL 以非零 exit code 失敗；", paragraph: 0 },
      { kind: "mustNot", markdown: "SHALL NOT 以內建預設繼續執行。", paragraph: 0 },
      { kind: "note", markdown: "此行為為刻意設計。", paragraph: 0 },
    ]);
  });

  it.each([
    ["欄位 SHALL 儲存於設定檔（經儲存介面讀取；不直接讀檔）。", 1],
    ["錯誤訊息 SHALL 為「找不到變更。請先建立。」並以非零結束。", 1],
    ["指令 SHALL 印出 `a; b.` 這一行。之後 SHALL 結束。", 2],
    ["版本 SHALL 為 1.63.0 以上。", 1],
    ["The file SHALL exist. The command SHALL NOT write it.", 2],
    ["**整句都是粗體。**", 1],
    ["Clients, e.g. the CLI, SHALL retry.", 1],
    ["步驟：1. 先做 A。2. 再做 B。", 2],
    ["數值 SHALL &lt; 10 且不為零。", 1],
  ])("Example「斷句的邊界」：%s → %i 列", (md, n) => {
    expect(requirementRows(md)).toHaveLength(n);
  });

  it("斷句的邊界：切開的兩列各自取標籤", () => {
    expect(shape("指令 SHALL 印出 `a; b.` 這一行。之後 SHALL 結束。")).toEqual([
      ["must", "指令 SHALL 印出 `a; b.` 這一行。"],
      ["must", "之後 SHALL 結束。"],
    ]);
    expect(shape("The file SHALL exist. The command SHALL NOT write it.")).toEqual([
      ["must", "The file SHALL exist."],
      ["mustNot", "The command SHALL NOT write it."],
    ]);
  });

  it("清單一項一列、項目內不再切；表格與程式碼區塊各成一列且無標籤", () => {
    const md = [
      "以下三種情況：",
      "- 第一項 SHALL 記錄。之後 SHALL 回報。",
      "- 第二項 SHALL NOT 寫入。",
      "- 第三項照舊。",
      "",
      "| 狀態 | 行為 |",
      "| --- | --- |",
      "| 失敗 | SHALL 回報 |",
      "",
      "```",
      "SHALL 在程式碼裡。不切。",
      "",
      "仍在圍欄內。",
      "```",
    ].join("\n");
    expect(requirementRows(md)).toEqual([
      { kind: "note", markdown: "以下三種情況：", paragraph: 0 },
      { kind: "must", markdown: "- 第一項 SHALL 記錄。之後 SHALL 回報。", paragraph: 0 },
      { kind: "mustNot", markdown: "- 第二項 SHALL NOT 寫入。", paragraph: 0 },
      { kind: "note", markdown: "- 第三項照舊。", paragraph: 0 },
      { kind: "block", markdown: "| 狀態 | 行為 |\n| --- | --- |\n| 失敗 | SHALL 回報 |", paragraph: 1 },
      { kind: "block", markdown: "```\nSHALL 在程式碼裡。不切。\n\n仍在圍欄內。\n```", paragraph: 2 },
    ]);
  });

  it("巢狀清單與接續行留在所屬的項目；編號清單同樣一項一列", () => {
    expect(shape("- 甲 SHALL 做。\n  - 甲之一。\n- 乙。\n\n1. 第一步。\n2. 第二步 MUST 完成。")).toEqual([
      ["must", "- 甲 SHALL 做。\n  - 甲之一。"],
      ["note", "- 乙。"],
      ["note", "1. 第一步。"],
      ["must", "2. 第二步 MUST 完成。"],
    ]);
  });

  it("標籤看該列的第一個關鍵字；行內程式碼裡的關鍵字不算", () => {
    expect(shape("指令 SHALL 失敗且 SHALL NOT 寫入任何檔案。")).toEqual([["must", "指令 SHALL 失敗且 SHALL NOT 寫入任何檔案。"]]);
    expect(shape("說明文字提到 `SHALL` 這個字。")).toEqual([["note", "說明文字提到 `SHALL` 這個字。"]]);
    expect(shape("`MUST` 之外，系統 MUST NOT 重試。")).toEqual([["mustNot", "`MUST` 之外，系統 MUST NOT 重試。"]]);
  });

  it("引號或括號不成對時整段一列", () => {
    expect(requirementRows("錯誤訊息為「找不到變更。之後 SHALL 結束。")).toHaveLength(1);
    expect(requirementRows("欄位（未收尾。第二句 SHALL 不切。")).toHaveLength(1);
    expect(requirementRows("指令印出 `未收尾。第二句。")).toHaveLength(1);
  });

  it("段落序號依空行遞增；換行後的下一句另起一列且去掉前後空白", () => {
    expect(requirementRows("第一句。\n第二句。\n\n第二段。").map((r) => [r.markdown, r.paragraph])).toEqual([
      ["第一句。", 0],
      ["第二句。", 0],
      ["第二段。", 1],
    ]);
  });

  it("成對的強調標記裡的標點不切；沒有收尾的星號與夾在英數字中間的底線不算強調標記", () => {
    expect(shape("**注意：第一句。第二句。** 後面 SHALL 做。")).toEqual([
      ["must", "**注意：第一句。第二句。** 後面 SHALL 做。"],
    ]);
    expect(shape("~~舊的說法。~~ 新的說法 SHALL 成立。")).toEqual([["must", "~~舊的說法。~~ 新的說法 SHALL 成立。"]]);
    expect(shape("_整句斜體。_ 之後 SHALL 結束。")).toEqual([["must", "_整句斜體。_ 之後 SHALL 結束。"]]);
    // 沒有收尾：Markdown 照字面畫，不影響斷句。
    expect(shape("*.md 檔 SHALL 存在。之後 SHALL 結束。")).toEqual([
      ["must", "*.md 檔 SHALL 存在。"],
      ["must", "之後 SHALL 結束。"],
    ]);
    expect(shape("欄位 spec_locale SHALL 存在。欄位 app_locale SHALL NOT 存在。")).toEqual([
      ["must", "欄位 spec_locale SHALL 存在。"],
      ["mustNot", "欄位 app_locale SHALL NOT 存在。"],
    ]);
    // 萬用字元：緊貼在英數字或底線後面的星號不是強調標記的開頭。
    expect(shape("尚無 started_* 欄位時 SHALL 蓋章。已有 started_* 時 SHALL 保留。")).toEqual([
      ["must", "尚無 started_* 欄位時 SHALL 蓋章。"],
      ["must", "已有 started_* 時 SHALL 保留。"],
    ]);
    expect(shape("既有欄位（created_*、from_x 等）SHALL 保留。已有 started_* 時值 SHALL NOT 變。")).toEqual([
      ["must", "既有欄位（created_*、from_x 等）SHALL 保留。"],
      ["mustNot", "已有 started_* 時值 SHALL NOT 變。"],
    ]);
    // 反斜線跳脫的星號是字面。
    expect(shape("乘號寫成 \\*。之後的 \\* 也一樣。")).toEqual([
      ["note", "乘號寫成 \\*。"],
      ["note", "之後的 \\* 也一樣。"],
    ]);
  });

  it("縮寫的句點、句中編號的句點與字元參照的分號不切；句尾的數字照樣切", () => {
    expect(shape("Clients, e.g. the CLI, SHALL retry. Others, i.e. the rest, SHALL NOT retry.")).toEqual([
      ["must", "Clients, e.g. the CLI, SHALL retry."],
      ["mustNot", "Others, i.e. the rest, SHALL NOT retry."],
    ]);
    expect(shape("步驟：1. 先做 A。2. 再做 B。")).toEqual([
      ["note", "步驟：1. 先做 A。"],
      ["note", "2. 再做 B。"],
    ]);
    expect(shape("數值 SHALL &lt; 10 且不為零；另一個 SHALL &#62; 3。")).toEqual([
      ["must", "數值 SHALL &lt; 10 且不為零；"],
      ["must", "另一個 SHALL &#62; 3。"],
    ]);
    expect(shape("The limit SHALL be 10. The system SHALL NOT exceed it.")).toEqual([
      ["must", "The limit SHALL be 10."],
      ["mustNot", "The system SHALL NOT exceed it."],
    ]);
  });

  it("HTML 註解裡的標點不切；只含註解的一列不輸出", () => {
    expect(shape("<!-- 備註。之後再改。 -->")).toEqual([]);
    expect(shape("前文 SHALL 成立。<!-- 備註。之後再改。 -->")).toEqual([["must", "前文 SHALL 成立。"]]);
    expect(shape("前文 SHALL 成立。<!-- 備註。之後再改。 --> 後文。")).toEqual([
      ["must", "前文 SHALL 成立。"],
      ["note", "<!-- 備註。之後再改。 --> 後文。"],
    ]);
  });

  it("只含 HTML 註解的清單項目不輸出；項目裡還有別的字就照常是一列", () => {
    expect(shape("- <!-- 備註。 -->\n- 第二項 SHALL 做")).toEqual([["must", "- 第二項 SHALL 做"]]);
    expect(shape("1. <!-- 備註 -->\n   <!-- 續 -->\n2. 第二項")).toEqual([["note", "2. 第二項"]]);
    expect(shape("- <!-- 備註 --> 第一項 SHALL NOT 做")).toEqual([["mustNot", "- <!-- 備註 --> 第一項 SHALL NOT 做"]]);
    // 完全空的清單項目沒有註解，照舊是一列。
    expect(shape("-\n- 第二項")).toEqual([["note", "-"], ["note", "- 第二項"]]);
    expect(shape("1.")).toEqual([["note", "1."]]);
  });

  it("清單項目裡縮排的圍欄程式碼含空行時，整個項目仍是一列", () => {
    const md = ["- 項目一：", "  ```sh", "  a", "", "  b", "  ```", "- 項目二 SHALL NOT 做"].join("\n");
    expect(shape(md)).toEqual([
      ["note", ["- 項目一：", "  ```sh", "  a", "", "  b", "  ```"].join("\n")],
      ["mustNot", "- 項目二 SHALL NOT 做"],
    ]);
  });

  it("SHALL 與 NOT 之間是換行或多個空白時，仍是「不可」", () => {
    expect(shape("指令 SHALL\nNOT 寫入。")).toEqual([["mustNot", "指令 SHALL\nNOT 寫入。"]]);
    expect(shape("指令 MUST  NOT 寫入。")).toEqual([["mustNot", "指令 MUST  NOT 寫入。"]]);
  });

  it("空字串沒有列", () => {
    expect(requirementRows("")).toEqual([]);
    expect(requirementRows("  \n\n ")).toEqual([]);
  });

  it("本 repo 每一條需求的需求文都切得出列：不拋例外、沒有空的列、除了只含 HTML 註解的列之外不丟字", () => {
    const REPO_ROOT = resolve(dirname(expect.getState().testPath ?? ""), "../../../..");
    const specsDir = resolve(REPO_ROOT, "speclink/specs");
    // 只讀資料夾：規格目錄裡的雜檔（如 macOS 的 .DS_Store）不是能力。
    const capabilities = readdirSync(specsDir, { withFileTypes: true }).filter((d) => d.isDirectory());
    const bodies = capabilities.flatMap(({ name: cap }) => {
      const parsed = parseSpecSections(readFileSync(resolve(specsDir, cap, "spec.md"), "utf8"));
      return (parsed?.requirements ?? []).map((r) => ({ at: `${cap} / ${r.title}`, body: r.body }));
    });
    expect(bodies.length).toBeGreaterThan(500);
    // 只含 HTML 註解的列不輸出，所以比對前兩邊都先去掉註解。
    const visible = (s: string) => s.replace(/\s+/g, "").replace(/<!--.*?-->/g, "");
    for (const { at, body } of bodies) {
      const rows = requirementRows(body);
      for (const row of rows) expect(row.markdown.trim(), at).not.toBe("");
      expect(visible(rows.map((r) => r.markdown).join("")), at).toBe(visible(body));
    }
  });
});

// spec「需求區塊的逐句排列與關鍵字顯示」句中關鍵字的顯示：該列含不含中日文字元（design D4）。
describe("hasCjk", () => {
  it.each([
    ["系統 SHALL 回應 404。", true],
    ["The system SHALL return 404.", false],
    ["システムは SHALL 応答する。", true],
    ["これは説明です", true],
    ["", false],
  ])("%s → %s", (text, expected) => {
    expect(hasCjk(text)).toBe(expected);
  });
});

describe("Purpose 佔位前綴跨語言對齊（引擎 ↔ UI）", () => {
  it("PURPOSE_TBD_PREFIX 與 lifecycle/model.rs 的同名常數逐字一致", () => {
    // 規格詳情頁的「Purpose 待補」提示框與引擎的 purposeTbd 同一前綴——讀原始檔逐字比對
    //（同 discussionDetailPage.test.tsx 的 STRUCTURAL_HEADERS 對齊題；repo root 由測試檔路徑推出）。
    const REPO_ROOT = resolve(dirname(expect.getState().testPath ?? ""), "../../../..");
    const source = readFileSync(resolve(REPO_ROOT, "crates/engine/speclink-core/src/lifecycle/model.rs"), "utf8");
    const m = /pub const PURPOSE_TBD_PREFIX: &str = "([^"]*)";/.exec(source);
    expect(m).not.toBeNull();
    expect(PURPOSE_TBD_PREFIX).toBe(m![1]);
  });
});
