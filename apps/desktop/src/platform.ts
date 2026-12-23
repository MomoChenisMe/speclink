import type { Platform } from "@speclink/ui";

export { detectPlatform, type Platform } from "@speclink/ui";

/** 快捷鍵標籤的修飾鍵：macOS 為 ⌘，其餘為 Ctrl+（選單與按鈕的快捷鍵提示共用）。 */
export const modKey = (platform: Platform) => (platform === "macos" ? "⌘" : "Ctrl+");
