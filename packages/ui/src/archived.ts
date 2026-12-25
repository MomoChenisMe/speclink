/** 封存目錄的名稱（`YYYY-MM-DD-<變更名>`）裡的變更名。 */
export const archivedName = (datedName: string) => datedName.replace(/^\d{4}-\d{2}-\d{2}-/, "");
