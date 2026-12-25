// 按鈕的變體。沒有給 `joined` 時和加它之前相同：Desktop 與 server 後台的按鈕不變。
import { describe, expect, it } from "vitest";

import { buttonVariants } from "../components/ui/button";

describe("兩顆併成一塊的按鈕", () => {
  it.each(["default", "secondary", "outline"] as const)("%s 沒有給時，四個角都是圓的", (variant) => {
    const classes = buttonVariants({ variant, size: "sm" });
    expect(classes).toContain("rounded-md");
    expect(classes).not.toMatch(/rounded-[lr]-none/);
    expect(classes).toBe(buttonVariants({ variant, size: "sm", joined: "none" }));
  });

  it("相接的那一側沒有圓角", () => {
    expect(buttonVariants({ joined: "start" })).toContain("rounded-r-none");
    expect(buttonVariants({ joined: "end" })).toContain("rounded-l-none");
  });
});
