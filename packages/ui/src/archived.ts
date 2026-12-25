/** 封存目錄的名稱（`YYYY-MM-DD-<變更名>`）裡的變更名。 */
export const archivedName = (datedName: string) => datedName.replace(/^\d{4}-\d{2}-\d{2}-/, "");

/** 叫這個名稱的變更最近封存的那一份；封存之後名稱可以再用。資料夾名稱沒有日期的當成最舊。 */
export const latestArchived = <T extends { name: string; date: string }>(archived: T[], name: string): T | undefined =>
  archived.filter((one) => one.name === name).sort((a, b) => b.date.localeCompare(a.date))[0];
