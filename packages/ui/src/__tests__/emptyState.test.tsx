// 共用空狀態與區段標題（spec desktop-app「共用元件唯一來源」；design D8）。
import { describe, it, expect, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { Inbox } from "lucide-react";

import { EmptyState } from "../components/EmptyState";
import { SectionHeader } from "../components/SectionHeader";

const classes = (el: Element) => (el.getAttribute("class") ?? "").split(/\s+/);

describe("EmptyState", () => {
  it("置中直欄：40px 圖示、2xl 一般字重標題、13px 灰字描述、動作", () => {
    render(
      <EmptyState
        icon={Inbox}
        title="尚無專案"
        description="新增一個專案開始"
        action={<button>新增</button>}
      />,
    );
    const title = screen.getByText("尚無專案");
    expect(classes(title)).toEqual(expect.arrayContaining(["text-2xl", "font-normal"]));
    expect(classes(screen.getByText("新增一個專案開始"))).toEqual(
      expect.arrayContaining(["text-[13px]", "text-muted-foreground"]),
    );
    const root = title.parentElement as HTMLElement;
    expect(classes(root)).toEqual(
      expect.arrayContaining(["flex", "flex-col", "items-center", "text-center"]),
    );
    const icon = root.querySelector("svg") as SVGElement;
    expect(classes(icon)).toEqual(expect.arrayContaining(["h-10", "w-10"]));
    expect(icon.getAttribute("aria-hidden")).toBe("true");
    expect(screen.getByRole("button", { name: "新增" })).toBeTruthy();
  });

  it("描述與動作可省略", () => {
    render(<EmptyState icon={Inbox} title="空" />);
    expect(screen.getByText("空").parentElement!.querySelectorAll("p").length).toBe(0);
    expect(screen.queryByRole("button")).toBeNull();
  });
});

describe("SectionHeader", () => {
  it("一列 xs 粗體灰字，計數為 badge 並可帶色", () => {
    render(
      <SectionHeader
        icon={<svg data-testid="icon" />}
        label="提案中"
        count={3}
        countClassName="bg-stage-proposed/10 text-stage-proposed"
      />,
    );
    const row = screen.getByText("提案中").closest("div") as HTMLElement;
    expect(classes(row)).toEqual(
      expect.arrayContaining(["text-xs", "font-semibold", "text-muted-foreground"]),
    );
    expect(row.contains(screen.getByTestId("icon"))).toBe(true);
    const count = screen.getByTestId("section-count");
    expect(count.textContent).toBe("3");
    expect(classes(count)).toEqual(
      expect.arrayContaining(["rounded-full", "bg-stage-proposed/10", "text-stage-proposed"]),
    );
  });

  it("未給計數時不出 badge（計數未知不謊報 0）", () => {
    render(<SectionHeader label="討論" />);
    expect(screen.queryByTestId("section-count")).toBeNull();
  });

  it("計數未帶色時為中性 badge：直接用 Badge 的 secondary 變體，不以 className 改色", () => {
    render(<SectionHeader label="已轉出" count={0} />);
    const count = classes(screen.getByTestId("section-count"));
    expect(count).toEqual(expect.arrayContaining(["bg-muted", "text-foreground"]));
    expect(count).not.toContain("text-muted-foreground");
  });

  it("給了完整內容時標籤會截短，標記接在後面、不跟著截短", () => {
    render(<SectionHeader label="acme-web" title="/work/acme-web" note={<span>找不到資料夾</span>} />);
    const label = screen.getByTitle("/work/acme-web");
    expect(label.textContent).toBe("acme-web");
    expect(classes(label)).toContain("truncate");
    expect(label.nextElementSibling!.textContent).toBe("找不到資料夾");
  });

  it("給了 onClick 時標籤是按鈕，選取中的念得出來；圖示與標記不在按鈕裡", () => {
    const onClick = vi.fn();
    const props = { icon: <svg />, label: "acme-web", title: "/work/acme-web", note: <span>找不到資料夾</span>, onClick };
    const { rerender } = render(<SectionHeader {...props} />);
    const label = screen.getByRole("button", { name: "acme-web" });
    expect(label.title).toBe("/work/acme-web");
    expect(label.textContent).toBe("acme-web");
    expect(classes(label)).toContain("truncate");
    expect(label.getAttribute("aria-current")).toBeNull();
    fireEvent.click(label);
    expect(onClick).toHaveBeenCalledTimes(1);
    rerender(<SectionHeader {...props} active />);
    expect(label.getAttribute("aria-current")).toBe("page");
    expect(classes(label)).toContain("text-primary");
  });

  it("action 渲染在列尾", () => {
    render(<SectionHeader label="規格" action={<button>全部</button>} />);
    const row = screen.getByText("規格").closest("div") as HTMLElement;
    expect(row.lastElementChild!.textContent).toBe("全部");
  });
});
