// 需求區塊（RequirementBlock）的 DOM 查詢，規格詳情頁與規格差異兩組測試共用。

/** 需求文的列。 */
export const rowsOf = (root: HTMLElement) => Array.from(root.querySelectorAll<HTMLElement>("[data-row]"));

/** 每個 Scenario 列的展開鈕。 */
export const scenarioToggles = (root: HTMLElement) =>
  Array.from(root.querySelectorAll<HTMLElement>("[data-scenario] > button[aria-expanded]"));
