/** 使用者看得到 `one`：還掛著，也不在藏起來的那一頁裡。 */
export const isOnScreen = (one: Element | null) => one !== null && !one.closest("[hidden]");
