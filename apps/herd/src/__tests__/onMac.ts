import { createEvent, fireEvent } from "@testing-library/react";
import { vi } from "vitest";

/** 把執行環境換成 macOS；用到的測試檔要在每條測試後還原替身。 */
export function onMac() {
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)");
}

const KEYS = {
  j: { code: "KeyJ", keyCode: 74 },
  k: { code: "KeyK", keyCode: 75 },
  n: { code: "KeyN", keyCode: 78 },
  t: { code: "KeyT", keyCode: 84 },
  w: { code: "KeyW", keyCode: 87 },
  ",": { code: "Comma", keyCode: 188 },
};

/** 按下 ⌘ 加一個鍵；回傳有沒有攔截，沒有攔截的會交給系統。 */
export function press(key: keyof typeof KEYS, extra: KeyboardEventInit = {}, on: Element = document.activeElement ?? document.body) {
  const event = createEvent.keyDown(on, { key, ...KEYS[key], metaKey: true, ...extra });
  fireEvent(on, event);
  return event.defaultPrevented;
}
