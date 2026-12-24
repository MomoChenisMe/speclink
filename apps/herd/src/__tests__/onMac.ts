import { vi } from "vitest";

/** 把執行環境換成 macOS；用到的測試檔要在每條測試後還原替身。 */
export function onMac() {
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)");
}
