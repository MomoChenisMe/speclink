import { detectPlatform } from "@speclink/ui";

/** 打開資料夾的動作，照作業系統的說法。 */
export function openFolderLabel(t: (key: string) => string): string {
  return t(detectPlatform() === "macos" ? "column.revealInFinder" : "column.openFolder");
}
