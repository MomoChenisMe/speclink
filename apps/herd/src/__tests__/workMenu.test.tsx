import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Row } from "../herdState";
import { listed, main, openCard } from "./fakeTerminals";
import { board, group, row, rowsIn, select, work } from "./openApp";
import { change, started, talk } from "./openBoard";

const cards = board([started("bulk-export"), started("add-team-invites"), change("docs-links")], {
  discussions: { active: [talk("export-format")], archived: [] },
});
const marked = (address: string, name: string | null, extra: Partial<Row> = {}) =>
  row({
    address,
    work: work({ change: name }),
    ...(name && { name: { kind: "speclink", text: name } as const }),
    ...extra,
  });

const open = (rows: Row[], commands: Parameters<typeof openCard>[1] = {}) =>
  openCard(rows, { read_board: () => cards, ...commands });
const trigger = () => main().findByRole("button", { name: /^標記的變更：/ });
const choices = async () => {
  await userEvent.click(await trigger());
  return within(await screen.findByRole("menu"));
};
const checked = (menu: Awaited<ReturnType<typeof choices>>) =>
  menu.queryAllByRole("menuitemradio", { checked: true }).map((one) => one.textContent);

afterEach(() => vi.unstubAllGlobals());

describe("從終端機卡換掉標記的變更", () => {
  it("標錯了變更：選另一個，左欄與終端機卡都換成它", async () => {
    const { app } = await open([marked("t18k", "bulk-export")]);
    const menu = await choices();
    expect(menu.getAllByRole("menuitemradio").map((one) => one.textContent)).toEqual([
      "不標記",
      "bulk-export",
      "add-team-invites",
      "docs-links",
    ]);
    expect(checked(menu)).toEqual(["bulk-export"]);
    await app.expectAccessible({ menuOpen: true });
    await userEvent.click(menu.getByRole("menuitemradio", { name: "add-team-invites" }));
    expect(app.calls("set_work_change")).toEqual([{ address: "t18k", change: "add-team-invites" }]);
    await app.send(listed([marked("t18k", "add-team-invites")]));
    expect((await trigger()).textContent).toBe("add-team-invites");
    expect(within(rowsIn(await group("acme-web"))[0]).getByText("add-team-invites")).toBeTruthy();
    expect(app.calls("terminal_interrupt")).toEqual([]);
  });

  it("還沒標記：勾選的是「不標記」；再選一次目前的不會送出", async () => {
    const { app } = await open([marked("t21c", null)]);
    expect((await trigger()).textContent).toBe("還沒標變更");
    let menu = await choices();
    expect(checked(menu)).toEqual(["不標記"]);
    await userEvent.click(menu.getByRole("menuitemradio", { name: "不標記" }));
    expect(app.calls("set_work_change")).toEqual([]);
    menu = await choices();
    await userEvent.click(menu.getByRole("menuitemradio", { name: "bulk-export" }));
    expect(app.calls("set_work_change")).toEqual([{ address: "t21c", change: "bulk-export" }]);
  });

  it("還沒標記，但最後碰過一個變更：再選「不標記」就清掉它", async () => {
    const { app } = await open([row({ address: "t21c", work: work({ focus: "bulk-export" }) })]);
    const menu = await choices();
    expect(checked(menu)).toEqual(["不標記"]);
    await userEvent.click(menu.getByRole("menuitemradio", { name: "不標記" }));
    expect(app.calls("set_work_change")).toEqual([{ address: "t21c", change: null }]);
  });

  it("標記了討論：寫出討論的名稱，可以改成不標記", async () => {
    const { app } = await open([row({ work: work({ discussion: "export-format" }) })]);
    expect((await trigger()).textContent).toBe("export-format");
    const menu = await choices();
    expect(checked(menu)).toEqual([]);
    await userEvent.click(menu.getByRole("menuitemradio", { name: "不標記" }));
    expect(app.calls("set_work_change")).toEqual([{ address: "t17p", change: null }]);
  });

  it("每次打開都重讀，看得到剛寫好的變更", async () => {
    let now = board([started("bulk-export")]);
    await open([marked("t18k", "bulk-export")], { read_board: () => now });
    await trigger();
    now = board([started("bulk-export"), change("add-sso-login")]);
    const menu = await choices();
    expect(await menu.findByRole("menuitemradio", { name: "add-sso-login" })).toBeTruthy();
  });

  it("專案沒有 Speclink：沒有這個選單", async () => {
    const { app } = await open([marked("t18k", null)], { read_board: () => Promise.reject("error.noSpecs") });
    await waitFor(() => expect(app.calls("read_board")).toEqual([{ project: "/work/acme-web" }]));
    await act(async () => {});
    expect(main().queryByRole("button", { name: /^標記的變更：/ })).toBeNull();
  });

  it("一般終端機沒有這個選單，也不去讀專案", async () => {
    const { app } = await open([row({ agent: "terminal", program: "zsh", state: null })]);
    expect(app.calls("read_board")).toEqual([]);
  });

  it("貼不上標籤：名稱不變，並說明原因", async () => {
    await open([marked("t18k", "bulk-export")], { set_work_change: () => Promise.reject("error.hcDisconnected") });
    await userEvent.click((await choices()).getByRole("menuitemradio", { name: "add-team-invites" }));
    expect(await screen.findByText("hc 中斷了連線")).toBeTruthy();
    expect((await trigger()).textContent).toBe("bulk-export");
  });

  it("換到另一個 agent 時，勾選的是它的", async () => {
    await open([marked("t18k", "bulk-export"), marked("t21c", "docs-links", { created: 2 })]);
    await trigger();
    await select("t21c");
    await waitFor(async () => expect((await trigger()).textContent).toBe("docs-links"));
    expect(checked(await choices())).toEqual(["docs-links"]);
  });
});
