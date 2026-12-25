// 共用導覽項（design D4）：desktop 專案欄與 server-web 管理面導覽同一份。
import { describe, it, expect, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { Archive } from "lucide-react";

import { NavItem } from "../components/NavItem";

const classes = (el: Element) => (el.getAttribute("class") ?? "").split(/\s+/);

describe("NavItem", () => {
  it("32px 高、8px 圓角；作用中為主色淡底主色字", () => {
    render(<NavItem icon={<Archive />} label="變更" active onClick={() => {}} />);
    const item = screen.getByRole("button", { name: "變更" });
    expect(classes(item)).toEqual(
      expect.arrayContaining(["h-8", "rounded-lg", "bg-primary/12", "text-primary", "font-medium"]),
    );
    expect(item.getAttribute("aria-current")).toBe("page");
  });

  it("非作用中為一般字色、無主色淡底", () => {
    render(<NavItem icon={<Archive />} label="規格" />);
    const item = screen.getByRole("button", { name: "規格" });
    expect(classes(item)).toContain("text-foreground");
    expect(classes(item)).not.toContain("bg-primary/12");
    expect(item.getAttribute("aria-current")).toBeNull();
  });

  it("計數徽章渲染在右端；ariaLabel 讓無障礙名稱不含數字", () => {
    const onClick = vi.fn();
    render(<NavItem icon={<Archive />} label="已封存" ariaLabel="已封存" count={7} onClick={onClick} />);
    const item = screen.getByRole("button", { name: "已封存" });
    const badge = screen.getByText("7");
    expect(item.contains(badge)).toBe(true);
    expect(classes(badge)).toEqual(expect.arrayContaining(["ml-auto", "rounded-full", "text-[11px]"]));
    fireEvent.click(item);
    expect(onClick).toHaveBeenCalledTimes(1);
  });

  it("count 為 0 仍顯示徽章（數字本身是資訊）", () => {
    render(<NavItem icon={<Archive />} label="已封存" count={0} />);
    expect(screen.getByText("0")).toBeTruthy();
  });

  it("asChild：渲染成子元素（如路由連結），圖示與標籤落在子元素內", () => {
    render(
      <NavItem asChild icon={<Archive data-testid="icon" />} label="成員" active>
        <a href="/admin/members" />
      </NavItem>,
    );
    const link = screen.getByRole("link", { name: "成員" });
    expect(link.getAttribute("href")).toBe("/admin/members");
    expect(classes(link)).toEqual(expect.arrayContaining(["h-8", "text-primary"]));
    expect(link.contains(screen.getByTestId("icon"))).toBe(true);
    expect(screen.queryByRole("button")).toBeNull();
  });

  // desktop-subagent-model-page design「NavItem 的子項變體」：設定分類欄上層分類底下的子項。
  it("子項變體：不渲染圖示、28px 高、文字左緣對齊預設變體的文字；選中帶 aria-current", () => {
    render(<NavItem variant="sub" icon={<Archive data-testid="icon" />} label="審查規則" active onClick={() => {}} />);
    const item = screen.getByRole("button", { name: "審查規則" });
    expect(screen.queryByTestId("icon")).toBeNull();
    expect(item.querySelector("svg")).toBeNull();
    expect(classes(item)).toEqual(expect.arrayContaining(["h-7", "pl-[34px]", "bg-primary/12", "text-primary"]));
    expect(classes(item)).not.toContain("h-8");
    expect(item.getAttribute("aria-current")).toBe("page");
  });

  it("子項變體未選中時為一般字色、無 aria-current", () => {
    render(<NavItem variant="sub" label="子代理模型" />);
    const item = screen.getByRole("button", { name: "子代理模型" });
    expect(classes(item)).toContain("text-foreground");
    expect(item.getAttribute("aria-current")).toBeNull();
  });

  it("不傳 variant 時維持預設變體：32px 高、渲染圖示、左右同內距", () => {
    render(<NavItem icon={<Archive data-testid="icon" />} label="變更" />);
    const item = screen.getByRole("button", { name: "變更" });
    expect(classes(item)).toEqual(expect.arrayContaining(["h-8", "px-2.5"]));
    expect(classes(item)).not.toContain("pl-[34px]");
    expect(item.contains(screen.getByTestId("icon"))).toBe(true);
  });

  // restyle-herd-left-column design D2：Speclink Herd 左欄的一列，名稱在前、第二行放步驟與狀態。
  it("說明行變體：第一行粗體名稱、標記靠右，第二行放兩段文字，高度隨內容", () => {
    render(
      <NavItem
        icon={<Archive data-testid="icon" />}
        label="bulk-export"
        title="bulk-export"
        badge={<span>t17p</span>}
        detail={
          <>
            <span>實作</span> <span>工作中</span>
          </>
        }
        active
        onClick={() => {}}
      />,
    );
    const item = screen.getByRole("button", { name: "bulk-export t17p 實作 工作中" });
    expect(classes(item)).toEqual(expect.arrayContaining(["py-1.5", "bg-primary/12", "text-primary"]));
    expect(classes(item)).not.toContain("h-8");
    const label = screen.getByText("bulk-export");
    expect(classes(label)).toEqual(expect.arrayContaining(["truncate", "font-semibold"]));
    expect(label.getAttribute("title")).toBe("bulk-export");
    expect(classes(screen.getByText("t17p").parentElement!)).toEqual(expect.arrayContaining(["ml-auto", "shrink-0"]));
    const detail = screen.getByText("實作").parentElement!;
    expect(detail.contains(screen.getByText("工作中"))).toBe(true);
    expect(classes(detail)).toEqual(expect.arrayContaining(["text-xs", "text-muted-foreground"]));
    expect(item.contains(screen.getByTestId("icon"))).toBe(true);
    expect(item.getAttribute("aria-current")).toBe("page");
  });

  it("標籤可以是元素，例如等寬字型的名稱", () => {
    render(<NavItem label={<span className="font-mono">bulk-export</span>} title="bulk-export" detail="實作" />);
    const label = screen.getByText("bulk-export");
    expect(classes(label)).toContain("font-mono");
    expect(label.closest("[title]")?.getAttribute("title")).toBe("bulk-export");
    expect(screen.getByRole("button", { name: "bulk-export 實作" })).toBeTruthy();
  });

  // restyle-herd-sidebar design D2：Speclink Herd 左欄的專案列。
  it("分組列變體：34px 高、名稱粗體；作用中只換底色，不換字色", () => {
    const { rerender } = render(<NavItem variant="group" icon={<Archive data-testid="icon" />} label="acme-web" />);
    const item = screen.getByRole("button", { name: "acme-web" });
    expect(classes(item)).toEqual(expect.arrayContaining(["h-[34px]", "px-2", "font-semibold", "text-foreground", "hover:bg-foreground/5"]));
    expect(classes(item)).not.toContain("h-8");
    expect(item.contains(screen.getByTestId("icon"))).toBe(true);
    expect(item.getAttribute("aria-current")).toBeNull();
    rerender(<NavItem variant="group" label="acme-web" active />);
    expect(classes(item)).toEqual(expect.arrayContaining(["bg-primary/12", "font-semibold", "text-foreground"]));
    expect(classes(item)).not.toContain("text-primary");
    expect(item.getAttribute("aria-current")).toBe("page");
  });

  it("列尾的按鈕：不在這一列的按鈕裡面，按了不會觸發這一列；兩者念得出來", () => {
    const [open, add] = [vi.fn(), vi.fn()];
    const { container } = render(
      <NavItem variant="group" label="acme-web" onClick={open} action={<button onClick={add}>新增</button>} />,
    );
    const item = screen.getByRole("button", { name: "acme-web" });
    const button = screen.getByRole("button", { name: "新增" });
    expect(container.querySelector("button button")).toBeNull();
    fireEvent.click(button);
    expect([open.mock.calls.length, add.mock.calls.length]).toEqual([0, 1]);
    fireEvent.click(item);
    expect(open).toHaveBeenCalledTimes(1);
  });

  it("有列尾的按鈕時，圓角與底色在外層，版面的樣式也在外層；作用中仍寫在這一列", () => {
    const props = { variant: "group", label: "acme-web", action: <button>新增</button>, className: "mt-auto" } as const;
    const { rerender } = render(<NavItem {...props} />);
    const item = screen.getByRole("button", { name: "acme-web" });
    const row = item.parentElement!;
    expect(row.contains(screen.getByRole("button", { name: "新增" }))).toBe(true);
    expect(classes(row)).toEqual(expect.arrayContaining(["rounded-lg", "hover:bg-foreground/5", "mt-auto"]));
    expect(classes(item)).not.toContain("hover:bg-foreground/5");
    expect(classes(item)).not.toContain("mt-auto");
    rerender(<NavItem {...props} active />);
    expect(classes(row)).toContain("bg-primary/12");
    expect(classes(row)).not.toContain("hover:bg-foreground/5");
    expect(classes(item)).not.toContain("bg-primary/12");
    expect(item.getAttribute("aria-current")).toBe("page");
  });

  it("清單列變體：字比預設的小一號，有第二行時圖示不管是不是 SVG 都對齊第一行", () => {
    render(<NavItem variant="entry" icon={<img alt="Codex" />} label="bulk-export" detail="實作" active className="pl-4" />);
    const item = screen.getByRole("button", { name: "Codex bulk-export 實作" });
    expect(classes(item)).toEqual(
      expect.arrayContaining(["py-[7px]", "pl-4", "text-xs", "leading-[18px]", "[&>:first-child]:mt-px", "text-primary"]),
    );
    expect(classes(item)).not.toEqual(expect.arrayContaining(["text-[13px]"]));
    expect(classes(screen.getByText("實作"))).toEqual(expect.arrayContaining(["text-[11.5px]", "text-muted-foreground"]));
  });

  // add-herd-terminal-tree design D3：Speclink Herd 左欄的一般終端機。
  it("清單列變體沒有第二行時：28px 高", () => {
    render(<NavItem variant="entry" label="dev-server" />);
    const item = screen.getByRole("button", { name: "dev-server" });
    expect(classes(item)).toEqual(expect.arrayContaining(["h-7", "items-center", "text-xs"]));
    expect(classes(item)).not.toContain("h-8");
  });

  // Desktop 的專案欄與 server 後台用一行的排法。
  it("沒有給新欄位時，一行排法的樣式類別不變", () => {
    const base =
      "flex w-full gap-2 rounded-lg text-[13px] transition-colors [&_svg]:h-4 [&_svg]:w-4 [&_svg]:shrink-0 items-center";
    const idle = "text-foreground hover:bg-foreground/5";
    const active = "bg-primary/12 font-medium text-primary";
    const { container } = render(
      <>
        <NavItem label="變更" />
        <NavItem label="規格" active />
        <NavItem label="審查規則" variant="sub" />
      </>,
    );
    const items = [...container.children];
    const set = (names: string) => names.split(" ").sort();
    expect(items.map((item) => set(item.className))).toEqual([
      set(`${base} px-2.5 h-8 ${idle}`),
      set(`${base} px-2.5 h-8 ${active}`),
      set(`${base} pl-[34px] pr-2.5 h-7 ${idle}`),
    ]);
    for (const item of items) {
      expect(item.children).toHaveLength(1);
      expect(item.firstElementChild!.outerHTML).toBe(`<span class="truncate">${item.textContent}</span>`);
    }
  });
});
