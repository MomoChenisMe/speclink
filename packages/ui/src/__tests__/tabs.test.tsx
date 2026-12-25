// design D2：文件節點＝tabs 原語的直向 tree 變體——保留 tab／tabpanel 語意，作用中以主色淡底標示。
import { describe, it, expect } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";

import { STRIP_TRIGGER, Tabs, TabsContent, TabsList, TabsTrigger } from "../components/ui/tabs";

function renderTree() {
  return render(
    <Tabs defaultValue="a" orientation="vertical">
      <TabsList variant="tree">
        <TabsTrigger value="a">提案</TabsTrigger>
        <TabsTrigger value="b">設計</TabsTrigger>
      </TabsList>
      <TabsContent value="a">內文 A</TabsContent>
      <TabsContent value="b">內文 B</TabsContent>
    </Tabs>,
  );
}

describe("Tabs tree 變體", () => {
  it("觸發鈕保留 tab 語意，作用中帶主色淡底、非作用中不帶", () => {
    renderTree();
    const a = screen.getByRole("tab", { name: "提案" });
    const b = screen.getByRole("tab", { name: "設計" });
    // jsdom 不算 CSS：底色掛在 data-state 變體上，作用中與否由 data-state 決定；非作用中不得有常駐底色。
    expect(a.getAttribute("data-state")).toBe("active");
    expect(a.className).toContain("data-[state=active]:bg-primary/12");
    expect(b.getAttribute("data-state")).toBe("inactive");
    expect(b.className).not.toMatch(/(^|\s)bg-primary\/12/);
    expect(screen.getByRole("tablist").getAttribute("aria-orientation")).toBe("vertical");
  });

  it("點節點切換作用中與 tabpanel 內容", () => {
    renderTree();
    const b = screen.getByRole("tab", { name: "設計" });
    fireEvent.mouseDown(b, { button: 0, ctrlKey: false });
    expect(b.getAttribute("data-state")).toBe("active");
    expect(screen.getByRole("tabpanel").textContent).toBe("內文 B");
  });

  it("清單直向排列", () => {
    renderTree();
    expect(screen.getByRole("tablist").className).toContain("flex-col");
  });
});

// server-web-list-pages design D1：標籤後的計數籤（已封存頁與 server 使用者頁、憑證頁共用）。
describe("TabsTrigger count", () => {
  it("count 渲染在標籤之後的計數籤；未給時沒有計數籤", () => {
    render(
      <Tabs defaultValue="users">
        <TabsList variant="card">
          <TabsTrigger value="users" count={12}>
            使用者
          </TabsTrigger>
          <TabsTrigger value="pending">邀請中</TabsTrigger>
        </TabsList>
      </Tabs>,
    );
    const users = screen.getByRole("tab", { name: /使用者/ });
    const pill = users.querySelector("[data-tab-count]") as HTMLElement;
    expect(pill.textContent).toBe("12");
    expect(pill.className).toContain("rounded-full");
    expect(users.textContent).toBe("使用者12");
    expect(screen.getByRole("tab", { name: "邀請中" }).querySelector("[data-tab-count]")).toBeNull();
  });

  it("未給 count 時子節點原樣交給 Radix：asChild 搭單一子元素照常渲染", () => {
    render(
      <Tabs defaultValue="a">
        <TabsList variant="card">
          <TabsTrigger value="a" asChild>
            <a href="#a">連結分頁</a>
          </TabsTrigger>
        </TabsList>
      </Tabs>,
    );
    const tab = screen.getByRole("tab", { name: "連結分頁" });
    expect(tab.tagName).toBe("A");
  });

  it("count 為 0 時仍渲染計數籤", () => {
    render(
      <Tabs defaultValue="a">
        <TabsList variant="card">
          <TabsTrigger value="a" count={0}>
            邀請中
          </TabsTrigger>
        </TabsList>
      </Tabs>,
    );
    expect(screen.getByRole("tab").querySelector("[data-tab-count]")!.textContent).toBe("0");
  });
});

// spec herd-roadmap（restyle-herd-project-view design D2）：標題後面切換看法的那一組。
describe("Tabs views 變體與計數籤的顏色", () => {
  const list = (variant?: "views" | "segmented") => (
    <Tabs defaultValue="a">
      <TabsList variant={variant}>
        <TabsTrigger value="a">看板</TabsTrigger>
        <TabsTrigger value="b" count={2} countTone="manual">
          手動驗收
        </TabsTrigger>
        <TabsTrigger value="c" count={2}>
          其他
        </TabsTrigger>
      </TabsList>
    </Tabs>
  );

  it("外框高 34、每顆高 28，選取時是主色字", () => {
    render(list("views"));
    const frame = screen.getByRole("tablist").parentElement!;
    expect(frame.className.split(/\s+/)).toEqual(expect.arrayContaining(["h-[34px]", "bg-muted"]));
    const tab = screen.getByRole("tab", { name: "看板" }).className.split(/\s+/);
    expect(tab).toEqual(expect.arrayContaining(["h-7", "data-[state=active]:text-primary", "data-[state=active]:bg-card"]));
  });

  it("countTone 是待手動的語意色；沒有給時計數籤和以前相同", () => {
    render(list("segmented"));
    const pill = (name: RegExp) => screen.getByRole("tab", { name }).querySelector("[data-tab-count]")!.className;
    expect(pill(/手動驗收/)).toContain("bg-status-manual/10");
    expect(pill(/手動驗收/)).not.toContain("bg-muted");
    expect(pill(/其他/)).toBe(
      "inline-flex items-center justify-center min-w-5 h-5 px-1.5 rounded-full bg-muted text-muted-foreground text-xs font-medium tabular-nums",
    );
  });

  it("`strip` 的清單和以前相同", () => {
    render(
      <Tabs defaultValue="a">
        <TabsList variant="strip">
          <TabsTrigger value="a">提案</TabsTrigger>
        </TabsList>
      </Tabs>,
    );
    expect(screen.getByRole("tablist").className).toBe("flex items-center shrink-0");
  });

  it("原本的膠囊切換樣式不變", () => {
    render(list("segmented"));
    expect(screen.getByRole("tablist").parentElement!.className).toBe("flex items-center w-auto h-7 rounded-lg bg-muted p-0.5");
    expect(screen.getByRole("tablist").className).toBe("flex items-center");
  });
});

describe("STRIP_TRIGGER", () => {
  it("和 strip 變體的分頁是同一串樣式：同一列上的單選看起來和分頁相同", () => {
    render(
      <Tabs defaultValue="a">
        <TabsList variant="strip">
          <TabsTrigger value="a">提案</TabsTrigger>
        </TabsList>
      </Tabs>,
    );
    expect(screen.getByRole("tab").className).toBe(STRIP_TRIGGER);
  });
});
