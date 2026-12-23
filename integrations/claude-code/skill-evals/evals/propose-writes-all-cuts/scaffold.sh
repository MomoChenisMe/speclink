#!/usr/bin/env bash
# 已結論的討論 board-tools 規劃三刀並以 --hold 保留：cut 1 與 cut 2 互不相關，cut 3 標著先等。
source "$(dirname "$0")/../fixtures.sh"
eval_init
mkdir -p src
cat >src/board.js <<'JS'
// 看板：依欄位分組顯示卡片。
function renderBoard(columns) {
  return columns.map((column) => `${column.title}: ${column.cards.map((card) => card.title).join(', ')}`).join('\n');
}

module.exports = { renderBoard };
JS
cat >src/export.js <<'JS'
// 匯出：把全部卡片寫成 JSON 字串。
function exportJson(cards) {
  return JSON.stringify(cards);
}

module.exports = { exportJson };
JS
speclink discuss new "看板的張數顯示、CSV 匯出與收合欄位" --slug board-tools >/dev/null
speclink discuss context board-tools --stdin >/dev/null <<'CTX'
使用者要三個小功能：欄位標題顯示卡片張數、卡片匯出成 CSV、收合張數太多的欄位。沒有需要 grill 的前提；相關程式碼只有 src/board.js 的 renderBoard 與 src/export.js 的 exportJson，兩個檔案互不引用。
Prior discussions: none
CTX
speclink discuss add-round board-tools --mode assumptions --stdin >/dev/null <<'ROUND'
**Focus**: 三個功能怎麼分刀
**Position**: 分三刀，前兩刀互不相關、行為都已談定，第三刀要等使用者用過張數顯示才決定。
- 張數顯示只改 renderBoard 的標題文字
- CSV 匯出只在 src/export.js 新增函式，不改 exportJson
- 收合的門檻與預設狀態，使用者說要先用過張數顯示才知道
**Ruled out**: 三個功能做成一個變更——互不相關，放在一起會拖慢前兩個
ROUND
speclink discuss conclude board-tools --hold --stdin >/dev/null <<'CONCLUSION'
**Decision**: 分三刀做，每刀一個變更。
- **cut 1 `add-card-count`**: 欄位標題顯示卡片張數
  - `renderBoard` 把標題寫成「<欄位名稱> (<張數>)」，例如 `Todo (2): a, b`
  - 沒有卡片的欄位顯示 0，例如 `Done (0): `
  - 卡片的順序與分隔方式不變
- **cut 2 `add-csv-export`**: 卡片可以匯出成 CSV
  - `src/export.js` 新增 `exportCsv(cards)`，回傳字串，第一行是 `title,column`，之後一張卡片一行，換行用 `\n`
  - 欄位值含逗號、雙引號或換行時，以雙引號包住，值裡的雙引號寫成兩個
  - 沒有卡片時只回傳標題行；`exportJson` 不變
- **cut 3 `collapse-long-columns`**: 收合張數太多的欄位
  - **Waits for**: 使用者用過 cut 1 的張數顯示之後，決定幾張以上要收合、預設收合還是展開
**Rationale**: 前兩刀互不相關，可以各自上線；第三刀的門檻現在沒有依據。
**Rejected alternatives**:
- 三個功能做成一個變更 — 互不相關，放在一起會拖慢前兩個
**Deferred**: none
**Capture to**: proposal
**Next**: /speclink-propose --from-discussion board-tools
CONCLUSION
