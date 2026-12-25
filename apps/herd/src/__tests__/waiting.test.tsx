import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Row } from "../herdState";
import { fakeTerminals, listed, main, openCard } from "./fakeTerminals";
import { onMac, press } from "./onMac";
import { group, herdState, openApp, project, row, select } from "./openApp";

const waiting = (address: string) => row({ address, state: "blocked", waiting: "question" });
const two = (web: Row[], api: Row[]) => herdState({ projects: [project("acme-web", web), project("acme-api", api)] });
const pressed = (...args: Parameters<typeof press>) => act(async () => press(...args));
/** 左欄選取的編號。 */
const selected = () => document.querySelector("aside [aria-current]")?.textContent?.match(/t\d+/)?.[0];
const openSettings = () => userEvent.click(screen.getByRole("button", { name: "設定" }));
const NOBODY = "沒有 agent 在等你";

beforeEach(onMac);
afterEach(() => vi.unstubAllGlobals());

/** 打開 app，等清單出現。 */
async function openWith(state: ReturnType<typeof herdState>) {
  const terminals = fakeTerminals();
  const app = openApp(state, terminals.commands);
  await group("acme-web");
  return { app, terminals };
}

describe("⌘J 跳到下一個在等的", () => {
  it("依左欄的順序，從目前選取的之後開始，到底後從頭繼續", async () => {
    const busy = row({ address: "t20" });
    const { terminals } = await openWith(two([waiting("t11"), waiting("t12"), busy], [waiting("t13")]));
    await select("t12");
    expect(await pressed("j")).toBe(true);
    expect(selected()).toBe("t13");
    await terminals.ready("t13");
    await waitFor(() => expect(terminals.region("t13").contains(document.activeElement)).toBe(true));
    await pressed("j");
    expect(selected()).toBe("t11");
    await pressed("j");
    expect(selected()).toBe("t12");
  });

  it("子終端機排在開它的那個底下時，照左欄由上到下，不是開啟的先後", async () => {
    const [opener, late, child] = [row({ address: "t1", created: 1 }), waiting("t2"), waiting("t3")];
    await openWith(two([opener, { ...child, created: 3, depth: 1 }, { ...late, created: 2 }], []));
    await select("t1");
    await pressed("j");
    expect(selected()).toBe("t3");
    await pressed("j");
    expect(selected()).toBe("t2");
  });

  it("在等的被收起來了：展開它上面的那幾層，其他收起來的不動", async () => {
    const under = (one: Row, parent: string, depth = 1): Row => ({ ...one, parent, depth });
    await openWith(
      two([row({ address: "t1" }), under(waiting("t218"), "t1"), row({ address: "t30" }), under(row({ address: "t31" }), "t30")], []),
    );
    for (const address of ["t1", "t30"]) await userEvent.click(screen.getByRole("button", { name: `收起 ${address} 開的終端機` }));
    await pressed("j");
    expect(selected()).toBe("t218");
    expect(screen.getByRole("button", { name: "收起 t1 開的終端機" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "展開 t30 開的終端機" })).toBeTruthy();
    // 選取的那一個又被收起來時，再按一次也看得到。
    await userEvent.click(screen.getByRole("button", { name: "收起 t1 開的終端機" }));
    expect(selected()).toBeUndefined();
    await pressed("j");
    expect(selected()).toBe("t218");
  });

  it("沒有選取任何一列：從最上面開始", async () => {
    await openWith(two([row({ address: "t20" }), waiting("t11")], [waiting("t13")]));
    await pressed("j");
    expect(selected()).toBe("t11");
  });

  it("主區是設定頁：離開設定，換成在等的", async () => {
    await openWith(two([waiting("t11")], []));
    await openSettings();
    await pressed("j");
    expect(selected()).toBe("t11");
    expect(screen.queryByRole("button", { name: "離開設定" })).toBeNull();
  });

  it("只有正在看的這個在等：留在這裡，鍵盤焦點回到終端機", async () => {
    const { terminals } = await openCard([waiting("t11"), row({ address: "t20" })]);
    act(() => (document.activeElement as HTMLElement).blur());
    await pressed("j");
    expect(selected()).toBe("t11");
    expect(terminals.region("t11").contains(document.activeElement)).toBe(true);
    expect(screen.queryByText(NOBODY)).toBeNull();
  });

  it("沒有人在等：主區不變，短暫說明；連按不會疊出好幾則", async () => {
    await openCard([row({ address: "t20" }), row({ address: "t21", state: "done" })]);
    await pressed("j");
    expect(await screen.findByText(NOBODY)).toBeTruthy();
    await pressed("j");
    await pressed("j");
    expect(screen.getAllByText(NOBODY)).toHaveLength(1);
    expect(selected()).toBe("t20");
  });

  it("沒有連上，或還在讀清單：不知道有沒有人在等，不攔截", async () => {
    const { app } = await openWith({ ...two([], []), connection: { state: "notRunning", version: null } });
    expect(await pressed("j")).toBe(false);
    await app.send({ ...two([], []), reading: true });
    expect(await pressed("j")).toBe(false);
    expect(screen.queryByText(NOBODY)).toBeNull();
  });
});

describe("⌘, 打開設定", () => {
  it("在終端機裡按：主區換成設定頁，終端機沒有收到按鍵，也不再有鍵盤焦點", async () => {
    const { app, terminals, input } = await openCard();
    await waitFor(() => expect(terminals.region("t17p").contains(document.activeElement)).toBe(true));
    expect(await pressed(",")).toBe(true);
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("一般");
    expect(document.activeElement!.closest("[hidden]")).toBeNull();
    await userEvent.keyboard("abc");
    expect([input(), app.calls("terminal_reply")]).toEqual(["", []]);
  });

  it("沒有連上時也打得開；已經在設定頁時留在這裡", async () => {
    await openWith({ ...two([], []), connection: { state: "notRunning", version: null } });
    await pressed(",");
    await userEvent.click(screen.getByRole("button", { name: "關於" }));
    await pressed(",");
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("關於");
  });
});

describe("終端機卡下方提示快捷鍵", () => {
  it("看著終端機時列出四個，沒有任何數量；離開終端機就收起來", async () => {
    const { app } = await openCard([row(), waiting("t11"), waiting("t12")]);
    const hints = main().getByRole("list", { name: "快捷鍵" });
    const texts = within(hints).getAllByRole("listitem").map((item) => item.textContent);
    expect(texts).toEqual(["⌘T 開 agent", "⌘⇧T 開終端機", "⌘W 關閉", "⌘J 跳到下一個在等的"]);
    await app.expectAccessible();
    await openSettings();
    expect(main().queryByRole("list", { name: "快捷鍵" })).toBeNull();
  });

  it("macOS 以外不顯示", async () => {
    vi.restoreAllMocks();
    await openCard();
    expect(main().queryByRole("list", { name: "快捷鍵" })).toBeNull();
    expect(document.body.innerHTML).not.toContain("⌘");
  });
});

describe("告訴後端使用者正在看哪一個", () => {
  const told = (app: ReturnType<typeof openApp>) => app.calls("set_watching").map(({ address }) => address);

  it("沒有選取是 null；切換 agent、打開設定、離開視窗再回來都會更新", async () => {
    const { app, terminals } = await openWith(two([row({ address: "t11" })], [row({ address: "t13" })]));
    expect(told(app)).toEqual([null]);
    await select("t11");
    await select("t13");
    expect(told(app)).toEqual([null, "t11", "t13"]);
    await openSettings();
    await userEvent.click(screen.getByRole("button", { name: "離開設定" }));
    expect(told(app).slice(3)).toEqual([null, "t13"]);
    await terminals.windowFocus(false);
    await terminals.windowFocus(true);
    expect(told(app).slice(5)).toEqual([null, "t13"]);
  });

  it("狀態更新但看的還是同一個：不重複送；它結束後是 null", async () => {
    const { app } = await openCard();
    await app.send(listed([row({ state: "blocked", waiting: "question" })]));
    expect(told(app)).toEqual([null, "t17p"]);
    await app.send(listed([]));
    expect(told(app)).toEqual([null, "t17p", null]);
  });
});
