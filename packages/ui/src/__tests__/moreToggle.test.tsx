// 「還有 N 個」按鈕：文件裡的只能展開一次，Speclink Herd 的看板清單可以再收回（規格 herd-side-detail「看板清單的分組可以收合」）。
import { fireEvent, render, screen } from "@testing-library/react";
import { expect, it, vi } from "vitest";

import { MoreToggle } from "../components/DocParts";

const button = () => screen.getByRole("button");

it("沒有給 open 時和以前相同：念成收起的，樣式不變", () => {
  const onExpand = vi.fn();
  render(<MoreToggle label="展開其餘 2 段" onExpand={onExpand} />);
  expect(button().getAttribute("aria-expanded")).toBe("false");
  expect(button().classList).toContain("text-muted-foreground");
  fireEvent.click(button());
  expect(onExpand).toHaveBeenCalledOnce();
});

it("已經展開的念得出來，按下去再收回", () => {
  const onExpand = vi.fn();
  render(<MoreToggle label="只列前 5 個" open onExpand={onExpand} />);
  expect(button().getAttribute("aria-expanded")).toBe("true");
  fireEvent.click(button());
  expect(onExpand).toHaveBeenCalledOnce();
});
