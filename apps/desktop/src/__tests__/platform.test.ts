import { describe, expect, it } from "vitest";

import { modKey } from "../platform";

describe("modKey：快捷鍵標籤的修飾鍵", () => {
  it("macOS 為 ⌘，Windows／Linux 為 Ctrl+", () => {
    expect(modKey("macos")).toBe("⌘");
    expect(modKey("windows")).toBe("Ctrl+");
    expect(modKey("linux")).toBe("Ctrl+");
  });
});
