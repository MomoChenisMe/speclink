import { describe, it, expect, vi } from "vitest";
import { render as rtlRender, screen, fireEvent } from "@testing-library/react";
import type { ReactElement, ReactNode } from "react";

import { I18nProvider } from "../i18n";

// 既有中文斷言包 I18nProvider locale zh-TW 後照舊斷言（i18n 抽 key 的回歸保護）。
const zhWrapper = ({ children }: { children: ReactNode }) => (
  <I18nProvider locale="zh-TW">{children}</I18nProvider>
);
function render(ui: ReactElement) {
  return rtlRender(ui, { wrapper: zhWrapper });
}

import { Button, buttonVariants } from "../components/ui/button";
import { Badge } from "../components/ui/badge";
import { Card } from "../components/ui/card";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "../components/ui/tabs";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "../components/ui/tooltip";
import { Textarea } from "../components/ui/textarea";
import { Input } from "../components/ui/input";
import { Checkbox } from "../components/ui/checkbox";
import { Popover, PopoverContent, PopoverTrigger } from "../components/ui/popover";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogLook,
  AlertDialogTitle,
} from "../components/ui/alert-dialog";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "../components/ui/dropdown-menu";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "../components/ui/select";
import { Kbd } from "../components/ui/kbd";
import { HighlightText } from "../components/HighlightText";
import { cn } from "../lib/utils";

describe("shadcn 設計系統原語", () => {
  it("Button renders children and fires onClick", () => {
    const onClick = vi.fn();
    render(<Button onClick={onClick}>validate</Button>);
    const btn = screen.getByRole("button", { name: "validate" });
    expect(btn).toBeTruthy();
    fireEvent.click(btn);
    expect(onClick).toHaveBeenCalled();
  });

  it("Button applies variant/size classes via cva", () => {
    render(<Button variant="outline" size="sm">x</Button>);
    const btn = screen.getByRole("button", { name: "x" });
    expect(btn.className).toContain("border");
  });

  it("Badge renders its label", () => {
    render(<Badge>in-progress</Badge>);
    expect(screen.getByText("in-progress")).toBeTruthy();
  });

  it("cn merges and de-duplicates tailwind classes", () => {
    expect(cn("p-2", "p-4")).toBe("p-4");
  });

  it("Tooltip 氣泡為白底細框帶陰影（design D5），不借主色", () => {
    // spec「介面狀態語意色分層」：主色實心氣泡與「已就緒」徽章撞色；改為與浮層
    // 同一套白底細框，全域 tooltip 一次生效。
    render(
      <TooltipProvider>
        <Tooltip defaultOpen>
          <TooltipTrigger asChild>
            <button>觸發</button>
          </TooltipTrigger>
          <TooltipContent>提示內容</TooltipContent>
        </Tooltip>
      </TooltipProvider>,
    );
    const bubble = document.querySelector("[data-side]") as HTMLElement;
    expect(bubble.textContent).toContain("提示內容");
    const cls = bubble.className.split(/\s+/);
    for (const c of ["bg-card", "text-foreground", "border", "shadow-md", "text-xs", "rounded-md"]) {
      expect(cls).toContain(c);
    }
    expect(bubble.className).not.toContain("bg-primary");
    expect(bubble.className).not.toContain("bg-foreground");
  });
});

/** className 拆成 token；不帶變體前綴（hover:、data-[…]:）的才是靜態樣式。 */
const classes = (el: Element) => (el.getAttribute("class") ?? "").split(/\s+/);
const staticClasses = (el: Element) => classes(el).filter((c) => !c.includes(":"));

// 原語扁平化（desktop-design-foundation design D5）。
describe("原語扁平化：button／card／badge／tabs", () => {
  it("Button 的 choice 是並排單選的一項：沒選到時和 outline 相同，選到的是主色框與淡底", () => {
    const [outline, choice] = (["outline", "choice"] as const).map((variant) => buttonVariants({ variant, size: "sm" }).split(" "));
    const added = choice.filter((one) => !outline.includes(one));
    expect(outline.every((one) => choice.includes(one))).toBe(true);
    expect(added.sort()).toEqual(["data-[state=active]:bg-primary/10", "data-[state=active]:border-primary", "data-[state=active]:text-primary"]);
  });

  it("Button 圓角 rounded-md、焦點為 2px ring", () => {
    render(<Button>go</Button>);
    const btn = screen.getByRole("button", { name: "go" });
    expect(classes(btn)).toContain("rounded-md");
    expect(classes(btn)).toContain("focus-visible:ring-2");
  });

  it("secondary 變體為 bg-primary/10 text-primary", () => {
    render(<Button variant="secondary">s</Button>);
    const cls = classes(screen.getByRole("button", { name: "s" }));
    expect(cls).toContain("bg-primary/10");
    expect(cls).toContain("text-primary");
  });

  it("subtle 變體靜態無底、hover 有底", () => {
    render(<Button variant="subtle" size="icon-sm" aria-label="more" />);
    const btn = screen.getByRole("button", { name: "more" });
    expect(staticClasses(btn).some((c) => c.startsWith("bg-"))).toBe(false);
    expect(classes(btn)).toContain("hover:bg-foreground/5");
  });

  it("menu 變體比 subtle 只多一件事：打開選單時和 hover 一樣有底、深字", () => {
    const own = (variant: "subtle" | "menu") => {
      render(<Button variant={variant} size="icon-xs" aria-label={variant} />);
      return classes(screen.getByRole("button", { name: variant }));
    };
    const [subtle, menu] = [own("subtle"), own("menu")];
    expect(subtle.filter((name) => name.startsWith("data-"))).toEqual([]);
    expect(menu).toEqual(expect.arrayContaining(subtle));
    expect(menu.filter((name) => !subtle.includes(name))).toEqual([
      "data-[state=open]:bg-foreground/5",
      "data-[state=open]:text-foreground",
    ]);
  });

  it("destructive 為實心紅、danger 為淡紅底紅字", () => {
    render(
      <>
        <Button variant="destructive">del</Button>
        <Button variant="danger">warn</Button>
      </>,
    );
    expect(classes(screen.getByRole("button", { name: "del" }))).toContain("bg-destructive");
    const danger = classes(screen.getByRole("button", { name: "warn" }));
    expect(danger).toContain("bg-destructive/10");
    expect(danger).toContain("text-destructive");
  });

  it.each([
    ["default", "h-9"],
    ["sm", "h-7"],
    ["toolbar", "h-8"],
    ["icon", "h-8 w-8"],
    ["icon-sm", "h-7 w-7"],
    ["icon-xs", "h-6 w-6"],
  ] as const)("Button size=%s 為 %s", (size, expected) => {
    render(<Button size={size}>{size}</Button>);
    const cls = classes(screen.getByRole("button", { name: size }));
    for (const c of expected.split(" ")) expect(cls).toContain(c);
  });

  it("Card 為 rounded-2xl 細框白底、無陰影", () => {
    render(<Card data-testid="card" />);
    const cls = classes(screen.getByTestId("card"));
    expect(cls).toEqual(expect.arrayContaining(["rounded-2xl", "border", "bg-card"]));
    expect(cls.some((c) => c.startsWith("shadow"))).toBe(false);
  });

  it("card nested 變體為 rounded-xl", () => {
    render(<Card size="nested" data-testid="card" />);
    const cls = classes(screen.getByTestId("card"));
    expect(cls).toContain("rounded-xl");
    expect(cls).not.toContain("rounded-2xl");
  });

  it("card attached=top 變體去上圓角與上框線，接在卡片標頭分頁列下方", () => {
    render(<Card attached="top" data-testid="card" />);
    const cls = classes(screen.getByTestId("card"));
    expect(cls).toEqual(expect.arrayContaining(["rounded-t-none", "border-t-0"]));
  });

  it("card interactive 變體 hover 框變深、底微灰", () => {
    render(<Card interactive data-testid="card" />);
    const hover = classes(screen.getByTestId("card")).filter((c) => c.startsWith("hover:"));
    expect(hover.some((c) => c.startsWith("hover:border-"))).toBe(true);
    expect(hover.some((c) => c.startsWith("hover:bg-"))).toBe(true);
  });

  it("Badge 全圓、11px 字", () => {
    render(<Badge>b</Badge>);
    const cls = classes(screen.getByText("b"));
    expect(cls).toContain("rounded-full");
    expect(cls).toContain("text-[11px]");
  });

  // desktop-subagent-model-page：次要資訊的小籤（「未啟用」、名稱清單）用灰字變體，呼叫端不蓋字色。
  it("Badge muted 變體為灰底灰字", () => {
    render(<Badge variant="muted">m</Badge>);
    const cls = classes(screen.getByText("m"));
    expect(cls).toEqual(expect.arrayContaining(["rounded-full", "bg-muted", "text-muted-foreground"]));
    expect(cls).not.toContain("text-foreground");
  });

  it("Badge code 變體為方角、等寬、淡底灰字", () => {
    render(<Badge variant="code">t17p</Badge>);
    const cls = classes(screen.getByText("t17p"));
    expect(cls).toEqual(expect.arrayContaining(["rounded", "bg-foreground/5", "font-mono", "text-muted-foreground"]));
    expect(cls).not.toContain("rounded-full");
  });

  // desktop-requirement-block-readability：需求文的「不可」「說明」標籤用的兩個中性變體，呼叫端不蓋顏色。
  it("Badge inverse 變體為深底反白字、plain 變體為無底灰字；兩者都沒有語意色", () => {
    render(
      <>
        <Badge variant="inverse">i</Badge>
        <Badge variant="plain">p</Badge>
      </>,
    );
    const inverse = classes(screen.getByText("i"));
    expect(inverse).toEqual(expect.arrayContaining(["rounded-full", "bg-foreground", "text-background"]));
    const plain = classes(screen.getByText("p"));
    expect(plain).toEqual(expect.arrayContaining(["rounded-full", "text-muted-foreground"]));
    expect(plain.some((c) => c.startsWith("bg-"))).toBe(false);
    for (const c of [...inverse, ...plain]) expect(c).not.toMatch(/red|amber|destructive|status-|primary/);
  });

  const renderTabs = (variant?: "underline" | "card" | "segmented") =>
    render(
      <Tabs defaultValue="a">
        <TabsList variant={variant} actions={<button>開啟</button>}>
          <TabsTrigger value="a">甲</TabsTrigger>
          <TabsTrigger value="b">乙</TabsTrigger>
        </TabsList>
        <TabsContent value="a">內容</TabsContent>
      </Tabs>,
    );

  it("分頁作用中帶 border-primary 底線且無底色、List 的 actions slot 渲染在右端", () => {
    renderTabs();
    const active = screen.getByRole("tab", { name: "甲" });
    expect(active.getAttribute("data-state")).toBe("active");
    const cls = classes(active);
    expect(cls).toContain("data-[state=active]:border-primary");
    expect(cls).toContain("data-[state=active]:text-primary");
    expect(cls).toContain("border-b-2");
    expect(cls.some((c) => c.startsWith("data-[state=active]:bg-"))).toBe(false);
    expect(cls.some((c) => c.startsWith("data-[state=active]:shadow"))).toBe(false);
    // actions 不進 tablist（tablist 只容納分頁），放在同一列的右端。
    const tablist = screen.getByRole("tablist");
    const action = screen.getByRole("button", { name: "開啟" });
    expect(tablist.contains(action)).toBe(false);
    const bar = tablist.parentElement as HTMLElement;
    expect(bar.lastElementChild!.contains(action)).toBe(true);
    expect(classes(bar.lastElementChild!)).toContain("ml-auto");
  });

  it("分頁列預設為整列底線：只有底邊框，沒有外框、圓角與底色", () => {
    // 卡片標頭式要有內容卡接在下方才成立；各頁版面尚未接上前，預設不畫外框。
    renderTabs();
    const bar = classes(screen.getByRole("tablist").parentElement!);
    expect(bar).toEqual(expect.arrayContaining(["w-full", "border-b", "border-border"]));
    expect(bar).not.toContain("border");
    expect(bar).not.toContain("bg-card");
    expect(bar.some((c) => c.startsWith("rounded"))).toBe(false);
  });

  it("variant=card 為內容卡的標頭：外框、上方 16px 圓角、卡片底色", () => {
    renderTabs("card");
    const bar = classes(screen.getByRole("tablist").parentElement!);
    expect(bar).toEqual(expect.arrayContaining(["rounded-t-2xl", "bg-card", "border", "px-2"]));
  });

  it("variant=segmented 為膠囊切換：列為灰底圓角、作用中分頁為卡片底加陰影、沒有底線", () => {
    renderTabs("segmented");
    const bar = classes(screen.getByRole("tablist").parentElement!);
    expect(bar).toEqual(expect.arrayContaining(["w-auto", "h-7", "rounded-lg", "bg-muted"]));
    expect(bar).not.toContain("w-full");
    expect(bar).not.toContain("border-b");
    const active = classes(screen.getByRole("tab", { name: "甲" }));
    expect(active).toEqual(
      expect.arrayContaining(["h-6", "rounded-md", "data-[state=active]:bg-card", "data-[state=active]:shadow-sm"]),
    );
    expect(active).not.toContain("border-b-2");
    expect(active).not.toContain("data-[state=active]:text-primary");
  });
});

describe("原語扁平化：表單與浮層（design D5）", () => {
  it("Textarea 8px 圓角、無陰影、聚焦為 ring 框", () => {
    render(<Textarea aria-label="t" />);
    const cls = classes(screen.getByRole("textbox", { name: "t" }));
    for (const c of ["rounded-lg", "focus-visible:border-ring", "focus-visible:ring-2", "focus-visible:ring-ring/30"]) {
      expect(cls).toContain(c);
    }
    expect(cls.some((c) => c.includes("shadow"))).toBe(false);
  });

  it("Checkbox 為 4px 圓角", () => {
    render(<Checkbox aria-label="c" />);
    expect(classes(screen.getByRole("checkbox", { name: "c" }))).toContain("rounded-[4px]");
  });

  it("Popover 12px 圓角、p-3、shadow-md", () => {
    render(
      <Popover defaultOpen>
        <PopoverTrigger>開</PopoverTrigger>
        <PopoverContent>浮層內容</PopoverContent>
      </Popover>,
    );
    const cls = classes(screen.getByText("浮層內容"));
    for (const c of ["rounded-xl", "p-3", "shadow-md"]) expect(cls).toContain(c);
  });

  it("確認框：30% 中性遮罩、28rem 寬 12px 圓角、標題 15px、說明 13px、取消為 ghost", () => {
    render(
      <AlertDialog open>
        <AlertDialogContent>
          <AlertDialogTitle>標題</AlertDialogTitle>
          <AlertDialogDescription>說明</AlertDialogDescription>
          <AlertDialogCancel>取消</AlertDialogCancel>
          <AlertDialogAction>確認</AlertDialogAction>
        </AlertDialogContent>
      </AlertDialog>,
    );
    const content = screen.getByRole("alertdialog");
    for (const c of ["w-[28rem]", "rounded-xl", "p-5", "shadow-lg"]) {
      expect(classes(content)).toContain(c);
    }
    const overlay = content.previousElementSibling as HTMLElement;
    expect(classes(overlay)).toContain("bg-foreground/30");
    expect(classes(screen.getByText("標題"))).toEqual(
      expect.arrayContaining(["text-[15px]", "font-medium"]),
    );
    expect(classes(screen.getByText("說明"))).toEqual(
      expect.arrayContaining(["text-[13px]", "text-muted-foreground"]),
    );
    const cancel = classes(screen.getByRole("button", { name: "取消" }));
    expect(cancel).toContain("hover:bg-accent");
    expect(cancel).not.toContain("border");
  });

  it("AlertDialogLook roomy：裡面的對話框標題大一號、留白多一點，按鈕和工具列同高，取消有框；沒有包的不變", () => {
    const dialog = (name: string) => (
      <AlertDialog open>
        <AlertDialogContent aria-describedby={undefined} aria-label={name}>
          <AlertDialogTitle>{name}標題</AlertDialogTitle>
          <AlertDialogCancel>{name}取消</AlertDialogCancel>
          <AlertDialogAction>{name}確認</AlertDialogAction>
        </AlertDialogContent>
      </AlertDialog>
    );
    render(
      <>
        {dialog("原本")}
        <AlertDialogLook value="roomy">{dialog("寬鬆")}</AlertDialogLook>
      </>,
    );
    const looks = (name: string) => ({
      content: classes(screen.getByText(`${name}標題`).closest<HTMLElement>("[role=alertdialog]")!),
      title: classes(screen.getByText(`${name}標題`)),
      buttons: ["取消", "確認"].map((one) => screen.getByText(`${name}${one}`).className),
    });
    const [plain, roomy] = [looks("原本"), looks("寬鬆")];
    expect(plain.content).toContain("p-5");
    expect(plain.title).toEqual(["text-[15px]", "font-medium"]);
    expect(plain.buttons).toEqual([buttonVariants({ variant: "ghost" }), buttonVariants()]);
    expect(roomy.content).toContain("p-[22px]");
    expect(roomy.content).not.toContain("p-5");
    expect(roomy.title).toEqual(["text-lg", "font-semibold"]);
    expect(roomy.buttons).toEqual([buttonVariants({ variant: "outline", size: "toolbar" }), buttonVariants({ size: "toolbar" })]);
  });
});

describe("快捷鍵與標示的字", () => {
  it("Kbd keycap：有框、淡灰底，像一個按鍵；省略時不變", () => {
    render(
      <>
        <Kbd>原本</Kbd>
        <Kbd variant="keycap">↑</Kbd>
      </>,
    );
    expect(screen.getByText("原本").className).toBe("font-mono text-[11px] tracking-wide text-muted-foreground");
    expect(classes(screen.getByText("↑"))).toEqual(expect.arrayContaining(["border", "border-border", "bg-muted", "font-mono"]));
  });

  const marked = (query: string | string[]) => {
    const { container } = render(<HighlightText text="Export queue: export 匯出" query={query} />);
    expect(container.textContent).toBe("Export queue: export 匯出");
    return [...container.querySelectorAll("mark")].map((one) => one.textContent);
  };

  it("HighlightText 給一段文字時只標整段的第一處", () => {
    expect(marked("export")).toEqual(["Export"]);
    expect(marked("export 匯出")).toEqual(["export 匯出"]);
    expect(marked("queue 匯出")).toEqual([]);
    expect(marked(" ")).toEqual([]);
  });

  it("HighlightText 給好幾個詞時每個詞的每一處都標，不分大小寫", () => {
    expect(marked(["export", "匯出"])).toEqual(["Export", "export", "匯出"]);
    // 其中一個詞包含另一個時標長的；符號照字面比對。
    expect(marked(["ex", "export", "e:"])).toEqual(["Export", "e:", "export"]);
    expect(marked(["."])).toEqual([]);
    expect(marked([])).toEqual([]);
    expect(marked([""])).toEqual([]);
  });
});

// desktop-board-reskin 品質關卡 round 1（review CRITICAL）：openspec/config.yaml rules.design 規定
// 「呼叫端不得以 className 覆蓋變體的顏色、圓角與陰影」——搜尋列要的全圓輸入與篩選開關鈕
// 改由原語變體提供，呼叫端只選變體。
describe("原語變體：全圓輸入與開關圖示鈕", () => {
  it("Input 預設 8px 圓角；shape=pill 為全圓、不殘留 rounded-lg", () => {
    render(
      <>
        <Input aria-label="plain" />
        <Input aria-label="pill" shape="pill" />
      </>,
    );
    expect(classes(screen.getByLabelText("plain"))).toContain("rounded-lg");
    const pill = classes(screen.getByLabelText("pill"));
    expect(pill).toContain("rounded-full");
    expect(pill).not.toContain("rounded-lg");
  });

  it("Input shape=bare：沒有外框、底色與聚焦的框，由外層自己畫", () => {
    render(<Input aria-label="bare" shape="bare" />);
    const bare = classes(screen.getByLabelText("bare"));
    for (const c of ["border-0", "bg-transparent", "focus-visible:ring-0"]) expect(bare).toContain(c);
    for (const c of ["border", "bg-background", "rounded-lg", "focus-visible:ring-2"]) expect(bare).not.toContain(c);
  });

  it("Button toggle 變體：8px 圓角、靜態無底灰字，展開態（aria-expanded）淺灰底深字", () => {
    render(<Button variant="toggle" size="icon" aria-label="filters" aria-expanded={false} />);
    const btn = screen.getByRole("button", { name: "filters" });
    expect(classes(btn)).toEqual(
      expect.arrayContaining(["rounded-lg", "text-muted-foreground", "aria-expanded:bg-muted", "aria-expanded:text-foreground"]),
    );
    expect(classes(btn)).not.toContain("rounded-md");
    expect(staticClasses(btn).some((c) => c.startsWith("bg-"))).toBe(false);
  });
});

// 選單項與下拉選項取用游標變數（design D5）：網頁是手指、桌面是箭頭，不寫死箭頭。
describe("原語游標：選單項與下拉選項", () => {
  it("下拉選單項目為變數游標、不帶 cursor-default", async () => {
    render(
      <DropdownMenu defaultOpen>
        <DropdownMenuTrigger>open</DropdownMenuTrigger>
        <DropdownMenuContent>
          <DropdownMenuItem>開啟</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>,
    );
    const item = classes(await screen.findByRole("menuitem", { name: "開啟" }));
    expect(item).toContain("cursor-(--cursor-interaction)");
    expect(item).not.toContain("cursor-default");
  });

  it("下拉選項為變數游標；捲動鈕（hover 即捲動、非點擊）維持 cursor-default", async () => {
    // jsdom 沒有版面：撐出可捲動的高度，Radix 才會渲染捲動鈕。
    const scrollHeight = vi.spyOn(Element.prototype, "scrollHeight", "get").mockReturnValue(1000);
    const clientHeight = vi.spyOn(Element.prototype, "clientHeight", "get").mockReturnValue(100);
    try {
      render(
        <Select defaultValue="a" defaultOpen>
          <SelectTrigger aria-label="狀態">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="a">有效</SelectItem>
            <SelectItem value="b">已停權</SelectItem>
          </SelectContent>
        </Select>,
      );
      const option = classes(await screen.findByRole("option", { name: "有效" }));
      expect(option).toContain("cursor-(--cursor-interaction)");
      expect(option).not.toContain("cursor-default");
      const scrollButtons = [...screen.getByRole("listbox").querySelectorAll<HTMLElement>(":scope > [aria-hidden=true]")];
      expect(scrollButtons.length).toBeGreaterThan(0);
      for (const button of scrollButtons) expect(classes(button)).toContain("cursor-default");
    } finally {
      scrollHeight.mockRestore();
      clientHeight.mockRestore();
    }
  });
});

describe("資料檔解析失敗的提示（spec「畫面依實際規格資料夾與資料檔名顯示」）", () => {
  it("以「變更資料檔」稱呼並附原因，不帶寫死的檔名", async () => {
    const { translatorFor } = await import("../i18n");
    const zh = translatorFor("zh-TW").t("card.invalidMetaTitle");
    const en = translatorFor("en").t("card.invalidMetaTitle");
    expect(zh).toContain("變更資料檔解析失敗");
    expect(en).toContain("change data file");
    for (const text of [zh, en]) {
      expect(text).toContain("{reason}");
      expect(text).not.toContain(".openspec.yaml");
    }
  });
});
