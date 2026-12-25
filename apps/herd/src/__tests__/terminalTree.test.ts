// 左欄的階層：要畫哪幾項、連接線往下延續到哪裡、收起來時算進哪幾個。
import { describe, expect, it } from "vitest";

import type { Row } from "../herdState";
import { openersOf, treeOf } from "../terminalTree";
import { row } from "./openApp";

/** 依左欄由上到下的列，寫成「編號、第幾層」；開它的是前面最近、淺一層的那一列。 */
function rowsOf(...places: [address: string, depth: number, extra?: Partial<Row>][]): Row[] {
  const path: string[] = [];
  return places.map(([address, depth, extra]) => {
    path.length = depth;
    path.push(address);
    return row({ address, depth, parent: path[depth - 1] ?? null, ...extra });
  });
}

/** `t1` 開了 `t2` 與 `t4`，`t2` 開了 `t3`。 */
const four = rowsOf(["t1", 0], ["t2", 1], ["t3", 2], ["t4", 1]);

/** 每一項寫成編號，或收起了誰開的幾個；後面是連接線。 */
const shown = (rows: Row[], ...collapsed: string[]) =>
  treeOf(rows, new Set(collapsed)).map((item) => [
    item.kind === "row" ? item.row.address : `${item.opener} 收起 ${item.count} 個`,
    item.lines,
  ]);

describe("左欄要畫的項目與連接線", () => {
  it.each<[string, string[], [string, boolean[]][]]>([
    ["沒有收起的", [], [["t1", []], ["t2", [true]], ["t3", [true, false]], ["t4", [false]]]],
    ["收起 t2", ["t2"], [["t1", []], ["t2", [true]], ["t2 收起 1 個", [true, false]], ["t4", [false]]]],
    ["收起 t1", ["t1"], [["t1", []], ["t1 收起 3 個", [false]]]],
    ["兩層都收起：只看得到外層的", ["t1", "t2"], [["t1", []], ["t1 收起 3 個", [false]]]],
  ])("%s", (_, collapsed, expected) => {
    expect(shown(four, ...collapsed)).toEqual(expected);
  });

  it("兩個最外層的互不相連", () => {
    const rows = rowsOf(["t1", 0], ["t2", 1], ["t5", 0], ["t6", 1]);
    expect(shown(rows)).toEqual([["t1", []], ["t2", [false]], ["t5", []], ["t6", [false]]]);
  });

  it("6 層：超過 4 層的和第 4 層畫在同一個位置，直線接到最後一個", () => {
    const rows = rowsOf(["t1", 0], ["t2", 1], ["t3", 2], ["t4", 3], ["t5", 4], ["t6", 5], ["t7", 6]);
    const lines = (...collapsed: string[]) => shown(rows, ...collapsed).slice(4);
    expect(lines()).toEqual([
      ["t5", [false, false, false, true]],
      ["t6", [false, false, false, true]],
      ["t7", [false, false, false, false]],
    ]);
    expect(lines("t5")).toEqual([
      ["t5", [false, false, false, true]],
      ["t5 收起 2 個", [false, false, false, false]],
    ]);
  });

  it("只有底下有其他終端機的列可以收起", () => {
    const items = treeOf(four, new Set(["t2"])).flatMap((item) => (item.kind === "row" ? [item] : []));
    expect(items.map(({ row, expandable, collapsed }) => [row.address, expandable, collapsed])).toEqual([
      ["t1", true, false],
      ["t2", true, true],
      ["t4", false, false],
    ]);
  });
});

describe("收起來的有幾個、誰要處理", () => {
  it("每一層都算在內；在等使用者與出錯的分開算", () => {
    const rows = rowsOf(
      ["t1", 0, { state: "blocked" }],
      ["t2", 1, { state: "working" }],
      ["t3", 2, { state: "blocked" }],
      ["t4", 2, { state: "error" }],
      ["t5", 1, { state: "error" }],
      ["t6", 1, { state: null }],
      ["t7", 0, { state: "blocked" }],
    );
    expect(treeOf(rows, new Set(["t1"]))[1]).toMatchObject({ opener: "t1", count: 5, waiting: 1, failed: 2 });
  });

  it("收起的編號不在清單上，或底下已經沒有終端機：當成沒有收起", () => {
    expect(shown(four, "t9", "t4")).toEqual(shown(four));
    expect(treeOf(four, new Set(["t4"]))[3]).toMatchObject({ expandable: false, collapsed: false });
    expect(treeOf([], new Set(["t1"]))).toEqual([]);
  });

  it("開它的結束了：移到最外層，沒有連接線，也不再收著", () => {
    // `t2` 結束之後，後端把 `t3` 排到最外層；`parent` 照舊是 `t2`。
    const rows = [...rowsOf(["t1", 0], ["t4", 1]), row({ address: "t3", parent: "t2", depth: 0 })];
    expect(shown(rows, "t2")).toEqual([["t1", []], ["t4", [false]], ["t3", []]]);
  });
});

describe("由誰開啟", () => {
  it("由近到遠列出每一層", () => {
    expect(openersOf(four, "t3")).toEqual(["t2", "t1"]);
    expect(openersOf(four, "t4")).toEqual(["t1"]);
  });

  it("最外層的、開它的不在清單上的，與不在清單上的：沒有", () => {
    expect(openersOf(four, "t1")).toEqual([]);
    expect(openersOf([row({ address: "t3", parent: "t2" })], "t3")).toEqual([]);
    expect(openersOf(four, "t9")).toEqual([]);
  });
});
