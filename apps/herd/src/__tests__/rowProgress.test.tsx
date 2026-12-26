// 左欄的第二行寫什麼：做到哪裡，或 null（照舊寫文字）。怎麼畫見 projectColumn.test.tsx。
import { describe, expect, it } from "vitest";

import type { Row, Work } from "../herdState";
import { rowProgress } from "../rowProgress";
import { change, ready, started, talk } from "./openBoard";
import { board, row, work } from "./openApp";

const web = board([change("add-export-queue"), started("bulk-export", 4, { totalTasks: 15 }), change("add-team-invites", ready)], {
  discussions: { active: [talk("background-exports", { rounds: 2 })], archived: [talk("rewrite-install-guide")] },
});
const doing = (labels: Partial<Work>, extra: Partial<Row> = {}) => rowProgress(row({ work: work(labels), ...extra }), web);

describe("第二行用圖示與進度寫出做到哪裡", () => {
  it.each([
    ["add-export-queue", "proposed"],
    ["bulk-export", "in-progress"],
    ["add-team-invites", "ready"],
  ])("標記了變更 %s：它的階段是 %s", (name, stage) => {
    const shown = doing({ change: name, skill: "speclink-apply" });
    expect(shown).toEqual({ kind: "change", change: web.changes.find((one) => one.name === name), stage });
  });

  it("正在寫提案：不論變更的檔案寫到哪裡，都是提案中", () => {
    expect(doing({ change: "bulk-export", skill: "speclink-propose" })).toMatchObject({ kind: "change", stage: "proposed" });
    expect(doing({ discussion: "background-exports", skill: "speclink-propose" })).toEqual({ kind: "proposing" });
    // 轉成提案的討論可能已經封存。
    expect(doing({ discussion: "rewrite-install-guide", skill: "speclink-propose" })).toEqual({ kind: "proposing" });
  });

  it.each<[string, Row["state"], unknown]>([
    ["還在寫", "working", { kind: "proposing" }],
    ["在等使用者", "blocked", { kind: "proposing" }],
    ["出錯", "error", { kind: "proposing" }],
    ["閒著", "idle", { kind: "discussion", rounds: 2 }],
    ["做完", "done", { kind: "discussion", rounds: 2 }],
  ])("只標記了討論的寫提案，%s", (_, state, shown) => {
    expect(doing({ discussion: "background-exports", skill: "speclink-propose" }, { state })).toEqual(shown);
  });

  it("標記了討論：有幾個回合", () => {
    expect(doing({ discussion: "background-exports", skill: "speclink-discuss" })).toEqual({ kind: "discussion", rounds: 2 });
  });

  it("同時有變更與討論：以變更為準，變更找不到時也不換成討論", () => {
    const both = { discussion: "background-exports", skill: "speclink-apply" };
    expect(doing({ ...both, change: "bulk-export" })).toMatchObject({ kind: "change", stage: "in-progress" });
    expect(doing({ ...both, change: "already-archived" })).toBeNull();
  });
});

describe("沒有進度可寫時照舊寫文字", () => {
  const marked = { change: "bulk-export", skill: "speclink-apply" };
  it.each<[string, Partial<Work>]>([
    ["沒有標記變更也沒有標記討論", {}],
    ["只是 speclink 指令碰過的變更", { focus: "bulk-export" }],
    ["變更已經封存", { change: "already-archived", skill: "speclink-archive" }],
    ["討論已經封存", { discussion: "rewrite-install-guide", skill: "speclink-discuss" }],
    ["在代測手動任務", { ...marked, check: "test:tsk_1" }],
  ])("%s", (_, labels) => {
    expect(doing(labels)).toBeNull();
  });

  it("還沒讀到看板", () => {
    expect(rowProgress(row({ work: work(marked) }), undefined)).toBeNull();
    // 正在寫提案不必看看板，但沒有看板的專案（例如規格在伺服器上）都寫文字。
    expect(rowProgress(row({ work: work({ discussion: "background-exports", skill: "speclink-propose" }) }), undefined)).toBeNull();
  });

  it("一般終端機：標籤是 speclink 指令自動貼的，不代表在做事", () => {
    expect(doing(marked, { agent: "terminal", state: null })).toBeNull();
  });

  it("修手動驗收的問題仍算在做那個變更", () => {
    expect(doing({ ...marked, check: "fix:tsk_1" })).toMatchObject({ kind: "change" });
  });
});
