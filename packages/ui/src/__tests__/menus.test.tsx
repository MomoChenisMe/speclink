// 下拉選單、右鍵選單與 Kbd 原語（design D5）：兩套選單共用同一組 class 常數。
import { describe, it, expect, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "../components/ui/dropdown-menu";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuLabel,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "../components/ui/context-menu";
import { Kbd, MenuNote, MenuShortcut } from "../components/ui/kbd";

const classes = (el: Element) => (el.getAttribute("class") ?? "").split(/\s+/);

describe("DropdownMenu", () => {
  it("觸發後 Content 為 12px 圓角浮層、Item 8px 圓角、destructive 紅字、Shortcut 為 <kbd>、有分隔線", async () => {
    const user = userEvent.setup();
    const onRefresh = vi.fn();
    render(
      <DropdownMenu>
        <DropdownMenuTrigger>開</DropdownMenuTrigger>
        <DropdownMenuContent>
          <DropdownMenuLabel>標籤</DropdownMenuLabel>
          <DropdownMenuItem onSelect={onRefresh}>
            重新整理
            <MenuShortcut>⌘R</MenuShortcut>
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem variant="destructive">關閉專案</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>,
    );
    await user.click(screen.getByText("開"));

    const menu = screen.getByRole("menu");
    expect(classes(menu)).toEqual(expect.arrayContaining(["rounded-xl", "shadow-lg", "bg-card"]));
    const refresh = screen.getByRole("menuitem", { name: /重新整理/ });
    expect(classes(refresh)).toEqual(expect.arrayContaining(["rounded-lg", "h-8"]));
    expect(screen.getByText("⌘R").tagName).toBe("KBD");
    expect(classes(screen.getByRole("menuitem", { name: "關閉專案" }))).toContain("text-destructive");
    expect(classes(refresh)).not.toContain("text-destructive");
    expect(screen.getByRole("separator")).toBeTruthy();

    await user.click(refresh);
    expect(onRefresh).toHaveBeenCalledTimes(1);
  });

  it("單選群組的項角色為 menuitemradio，選中項 aria-checked，選另一項觸發 onValueChange", async () => {
    const user = userEvent.setup();
    const onValueChange = vi.fn();
    render(
      <DropdownMenu>
        <DropdownMenuTrigger>語言</DropdownMenuTrigger>
        <DropdownMenuContent>
          <DropdownMenuRadioGroup value="zh-TW" onValueChange={onValueChange}>
            <DropdownMenuRadioItem value="zh-TW">繁體中文</DropdownMenuRadioItem>
            <DropdownMenuRadioItem value="en">English</DropdownMenuRadioItem>
          </DropdownMenuRadioGroup>
        </DropdownMenuContent>
      </DropdownMenu>,
    );
    await user.click(screen.getByText("語言"));

    const zh = screen.getByRole("menuitemradio", { name: "繁體中文" });
    const en = screen.getByRole("menuitemradio", { name: "English" });
    expect(zh.getAttribute("aria-checked")).toBe("true");
    expect(en.getAttribute("aria-checked")).toBe("false");
    expect(classes(en)).toEqual(expect.arrayContaining(["rounded-lg", "h-8"]));

    await user.click(en);
    expect(onValueChange).toHaveBeenCalledWith("en");
  });

  it("子選單：外觀和選單相同，用方向鍵打開與收起，選了之後整個選單關閉", async () => {
    const user = userEvent.setup();
    const onSelect = vi.fn();
    render(
      <DropdownMenu>
        <DropdownMenuTrigger>開</DropdownMenuTrigger>
        <DropdownMenuContent>
          <DropdownMenuSub>
            <DropdownMenuSubTrigger>模型</DropdownMenuSubTrigger>
            <DropdownMenuSubContent>
              <DropdownMenuItem onSelect={onSelect}>opus</DropdownMenuItem>
            </DropdownMenuSubContent>
          </DropdownMenuSub>
        </DropdownMenuContent>
      </DropdownMenu>,
    );
    await user.click(screen.getByText("開"));
    const trigger = screen.getByRole("menuitem", { name: "模型" });
    expect(classes(trigger)).toEqual(expect.arrayContaining(["rounded-lg", "h-8"]));
    expect(trigger.querySelector("svg")!.getAttribute("aria-hidden")).toBe("true");

    await user.keyboard("{ArrowDown}{ArrowRight}");
    const sub = screen.getByRole("menu", { name: "模型" });
    expect(classes(sub)).toEqual(expect.arrayContaining(["rounded-xl", "shadow-lg", "bg-card"]));
    expect(document.activeElement).toBe(screen.getByRole("menuitem", { name: "opus" }));
    await user.keyboard("{ArrowLeft}");
    expect(screen.queryByRole("menu", { name: "模型" })).toBeNull();
    expect(document.activeElement).toBe(trigger);

    await user.keyboard("{ArrowRight}{Enter}");
    expect(onSelect).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("menu")).toBeNull();
  });
});

describe("ContextMenu", () => {
  it("右鍵開啟，Content／Item／destructive 與下拉選單同一組 class", () => {
    render(
      <ContextMenu>
        <ContextMenuTrigger>方塊</ContextMenuTrigger>
        <ContextMenuContent>
          <ContextMenuLabel>錯誤</ContextMenuLabel>
          <ContextMenuItem>在 Finder 顯示</ContextMenuItem>
          <ContextMenuSeparator />
          <ContextMenuItem variant="destructive">
            關閉專案
            <MenuShortcut>⌘W</MenuShortcut>
          </ContextMenuItem>
        </ContextMenuContent>
      </ContextMenu>,
    );
    fireEvent.contextMenu(screen.getByText("方塊"));

    expect(classes(screen.getByRole("menu"))).toEqual(
      expect.arrayContaining(["rounded-xl", "shadow-lg", "bg-card"]),
    );
    expect(classes(screen.getByRole("menuitem", { name: "在 Finder 顯示" }))).toEqual(
      expect.arrayContaining(["rounded-lg", "h-8"]),
    );
    expect(classes(screen.getByRole("menuitem", { name: /^關閉專案/ }))).toContain("text-destructive");
    expect(screen.getByRole("separator")).toBeTruthy();
    // 快捷鍵槽兩套選單共用同一個元件：右端對齊的 <kbd>。
    const shortcut = screen.getByText("⌘W");
    expect(shortcut.tagName).toBe("KBD");
    expect(classes(shortcut)).toContain("ml-auto");
  });
});

describe("Kbd", () => {
  it("等寬 11px 灰字", () => {
    render(<Kbd>Ctrl+W</Kbd>);
    const kbd = screen.getByText("Ctrl+W");
    expect(kbd.tagName).toBe("KBD");
    expect(classes(kbd)).toEqual(
      expect.arrayContaining(["font-mono", "text-[11px]", "text-muted-foreground"]),
    );
  });

  it("variant=inherit 跟隨所在元素的字色（放在按鈕內）", () => {
    render(<Kbd variant="inherit">Ctrl+S</Kbd>);
    const cls = classes(screen.getByText("Ctrl+S"));
    expect(cls).toEqual(expect.arrayContaining(["font-mono", "text-[11px]", "opacity-80"]));
    expect(cls).not.toContain("text-muted-foreground");
  });

  it("plain 換成內文的字型，其他照舊；沒有給時樣式不變", () => {
    render(
      <>
        <Kbd variant="inherit" plain>
          ⌘↩
        </Kbd>
        <Kbd variant="inherit">⌘S</Kbd>
      </>,
    );
    expect(classes(screen.getByText("⌘↩")).sort()).toEqual(["font-sans", "opacity-80", "text-[11px]", "tracking-wide"]);
    expect(classes(screen.getByText("⌘S")).sort()).toEqual(["font-mono", "opacity-80", "text-[11px]", "tracking-wide"]);
  });
});

describe("選單項右端的說明與快捷鍵", () => {
  it("沒有另外指定時，快捷鍵是靠右的 Kbd：等寬 11px 灰字", () => {
    render(<MenuShortcut>⌘R</MenuShortcut>);
    const keys = screen.getByText("⌘R");
    expect(keys.tagName).toBe("KBD");
    expect(classes(keys).sort()).toEqual(
      ["font-mono", "ml-auto", "text-[11px]", "text-muted-foreground", "tracking-wide"].sort(),
    );
  });

  it("plain 的快捷鍵和說明同字型、同大小、灰字；不用等寬字型，「⌘」才不會被擠小", () => {
    render(
      <>
        <MenuNote>預設</MenuNote>
        <MenuShortcut plain>⌘T</MenuShortcut>
      </>,
    );
    const [note, keys] = [screen.getByText("預設"), screen.getByText("⌘T")];
    expect([note.tagName, keys.tagName]).toEqual(["SPAN", "KBD"]);
    for (const one of [note, keys]) {
      expect(classes(one)).toEqual(expect.arrayContaining(["ml-auto", "text-xs", "text-muted-foreground"]));
    }
    expect(classes(keys)).toContain("[font-family:inherit]");
    expect(classes(keys)).not.toContain("font-mono");
  });
});
