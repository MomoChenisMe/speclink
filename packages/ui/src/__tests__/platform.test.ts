import { afterEach, describe, expect, it, vi } from "vitest";

import { detectPlatform } from "../platform";

const MAC_UA =
  "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)";
const WINDOWS_UA =
  "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Edg/120.0";
const LINUX_UA = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko)";

describe("detectPlatform", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("macOS 的 UA 回 macos", () => {
    expect(detectPlatform(MAC_UA)).toBe("macos");
  });

  it("Windows 的 UA 回 windows", () => {
    expect(detectPlatform(WINDOWS_UA)).toBe("windows");
  });

  it("Linux 的 UA 回 linux", () => {
    expect(detectPlatform(LINUX_UA)).toBe("linux");
  });

  it("非瀏覽器環境（無 navigator）回 linux", () => {
    vi.stubGlobal("navigator", undefined);
    expect(detectPlatform()).toBe("linux");
  });

  it("未傳 UA 時讀 navigator.userAgent", () => {
    vi.stubGlobal("navigator", { userAgent: MAC_UA });
    expect(detectPlatform()).toBe("macos");
  });
});
