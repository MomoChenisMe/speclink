// 左欄的階層：一個專案底下要畫哪幾項、連接線怎麼接。後端已經把一個終端機開的排在它底下，並寫上第幾層。
import type { Row } from "./herdState";

/** 最多縮幾層；左欄不寬，再深就看不到名稱了。 */
export const MAX_LEVELS = 4;

export interface Place {
  /** 每一層的直線要不要往下延續，第 1 個是第 1 層；長度是縮了幾層。 */
  lines: boolean[];
}

/** 一個終端機。 */
export interface RowItem extends Place {
  kind: "row";
  row: Row;
  /** 底下有其他終端機。 */
  expandable: boolean;
  collapsed: boolean;
}

/** 收起來時，代替底下那些列的一行。 */
export interface CollapsedItem extends Place {
  kind: "collapsed";
  /** 開它們的終端機編號。 */
  opener: string;
  /** 收起了幾個，每一層都算。 */
  count: number;
  /** 其中在等使用者的與出錯的。 */
  waiting: number;
  failed: number;
}

export type TreeItem = RowItem | CollapsedItem;

/** 左欄由上到下要畫的項目；`collapsed` 是把底下收起來的那些編號。 */
export function treeOf(rows: Row[], collapsed: ReadonlySet<string>): TreeItem[] {
  const items: TreeItem[] = [];
  const place = (depth: number): Place => ({ lines: Array(Math.min(depth, MAX_LEVELS)).fill(false) });
  for (let at = 0; at < rows.length; at += 1) {
    const row = rows[at];
    const next = rows.findIndex(({ depth }, index) => index > at && depth <= row.depth);
    const below = rows.slice(at + 1, next < 0 ? undefined : next);
    const expandable = below.length > 0;
    const isCollapsed = expandable && collapsed.has(row.address);
    items.push({ kind: "row", row, expandable, collapsed: isCollapsed, ...place(row.depth) });
    if (!isCollapsed) continue;
    const count = (state: Row["state"]) => below.filter((one) => one.state === state).length;
    items.push({
      kind: "collapsed",
      opener: row.address,
      count: below.length,
      waiting: count("blocked"),
      failed: count("error"),
      ...place(row.depth + 1),
    });
    at += below.length;
  }
  // 由下往上接：一層的直線往下延續，條件是後面還有同一層的，中間沒有隔著更淺的。
  let open: boolean[] = [];
  for (const { lines } of [...items].reverse()) {
    lines.forEach((_, level) => (lines[level] = open[level] ?? false));
    open = lines.map((line, level) => line || level === lines.length - 1);
  }
  return items;
}

/** 由近到遠，開啟這個終端機的每一個編號。 */
export function openersOf(rows: Row[], address: string): string[] {
  const row = rows.find((one) => one.address === address);
  // 最外層的也可能有 `parent`：那一個已經結束，或在別的專案。
  return row?.parent && row.depth > 0 ? [row.parent, ...openersOf(rows, row.parent)] : [];
}
