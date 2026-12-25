import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";

import type { Found } from "../herdState";
import { herdState, openApp, project, row } from "./openApp";

const item = (name: string, extra: Partial<Found> = {}): Found => ({
  path: `/work/${name}`,
  shortPath: `~/work/${name}`,
  name,
  terminals: 0,
  agents: 0,
  speclink: false,
  desktop: false,
  ...extra,
});
const found = [item("acme-api", { terminals: 3, agents: 3 }), item("docs-site", { terminals: 1 })];

const box = (dialog: HTMLElement, name: string) => within(dialog).getByRole<HTMLInputElement>("checkbox", { name });
/** 一項的名稱下面與右邊寫了什麼。 */
const about = (dialog: HTMLElement, name: string) =>
  box(dialog, name).getAttribute("aria-describedby")!.split(" ").map((id) => document.getElementById(id)!.textContent);

async function openDialog() {
  const column = await screen.findByRole("complementary");
  await userEvent.click(await within(column).findByRole("button", { name: "加入專案" }));
  return screen.findByRole("alertdialog", { name: "加入專案" });
}

const added = ({ path }: Record<string, unknown>) => ({ outcome: "added", path });

describe("加入專案", () => {
  it("選資料夾：加入選到的資料夾，關閉對話框", async () => {
    const app = openApp(herdState(), { pick_folder: () => "/work/acme-web", add_project: added });
    const dialog = await openDialog();
    await userEvent.click(within(dialog).getByRole("button", { name: "選資料夾…" }));
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(app.calls("add_project")).toEqual([{ path: "/work/acme-web" }]);
    await app.send(herdState({ projects: [project("acme-web", [row()])] }));
    expect(screen.getByRole("region", { name: "acme-web" })).toBeTruthy();
  });

  it("選資料夾時取消：什麼都不加入，對話框留著", async () => {
    const app = openApp(herdState(), { pick_folder: () => null });
    const dialog = await openDialog();
    await userEvent.click(within(dialog).getByRole("button", { name: "選資料夾…" }));
    await waitFor(() => expect(app.calls("pick_folder")).toHaveLength(1));
    expect(app.calls("add_project")).toEqual([]);
    expect(screen.getByRole("alertdialog")).toBeTruthy();
  });

  it.each([
    ["裡面有 agent", { terminals: 3, agents: 1, speclink: true, desktop: true }, ["~/work/infra · 已經有 Speclink", "有 1 個 agent 在跑"]],
    ["只有一般終端機", { terminals: 2, desktop: true }, ["~/work/infra · 還沒有 Speclink", "有 2 個終端機在跑"]],
    ["現在沒有人在用", { speclink: true, desktop: true }, ["~/work/infra · 已經有 Speclink", "Speclink Desktop 開過"]],
  ])("找到的專案%s：寫出路徑、有沒有 Speclink 與第一個成立的說明", async (_, extra, lines) => {
    openApp(herdState({ found: [item("infra", extra)] }));
    const dialog = await openDialog();
    expect(about(dialog, "infra")).toEqual(lines);
    expect(within(dialog).getByText("infra")).toBeTruthy();
  });

  it("按鈕寫出要加入幾個，沒有勾時停用；只加入勾選的", async () => {
    const more = [...found, item("infra", { desktop: true })];
    const app = openApp(herdState({ found: more }), { add_project: added });
    const dialog = await openDialog();
    const confirm = () => within(dialog).getByRole<HTMLButtonElement>("button", { name: /^加入/ });
    expect([confirm().textContent, confirm().disabled]).toEqual(["加入", true]);
    await app.expectAccessible();
    await userEvent.click(box(dialog, "acme-api"));
    // 整張卡都能點。
    await userEvent.click(within(dialog).getByText("Speclink Desktop 開過"));
    expect([confirm().textContent, confirm().disabled]).toEqual(["加入 2 個", false]);
    await userEvent.click(box(dialog, "infra"));
    expect(confirm().textContent).toBe("加入 1 個");
    await userEvent.click(confirm());
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(app.calls("add_project")).toEqual([{ path: "/work/acme-api" }]);
  });

  it("「選資料夾…」在找到的專案上面", async () => {
    openApp(herdState({ found }));
    const dialog = await openDialog();
    const pick = within(dialog).getByRole("button", { name: "選資料夾…" });
    const list = within(dialog).getByRole("list", { name: "找到的專案" });
    expect(pick.compareDocumentPosition(list) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("對話框開著時專案從清單消失：不算在要加入的裡面", async () => {
    const app = openApp(herdState({ found }), { add_project: added });
    const dialog = await openDialog();
    await userEvent.click(box(dialog, "acme-api"));
    await userEvent.click(box(dialog, "docs-site"));
    await app.send(herdState({ found: [found[1]] }));
    await userEvent.click(within(dialog).getByRole("button", { name: "加入 1 個" }));
    expect(app.calls("add_project")).toEqual([{ path: "/work/docs-site" }]);
  });

  it("選到 worktree：加入的是後端回傳的主資料夾", async () => {
    const app = openApp(herdState(), {
      pick_folder: () => "/work/wt/bulk-export",
      add_project: () => ({ outcome: "added", path: "/work/acme-web" }),
    });
    const dialog = await openDialog();
    await userEvent.click(within(dialog).getByRole("button", { name: "選資料夾…" }));
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    await app.send(herdState({ projects: [project("acme-web")] }));
    expect(screen.getByRole("region", { name: "acme-web" })).toBeTruthy();
  });

  it("選到已經在清單上的專案：告訴使用者已經加入", async () => {
    openApp(herdState({ projects: [project("acme-web")] }), {
      pick_folder: () => "/work/wt/bulk-export",
      add_project: () => ({ outcome: "alreadyListed", path: "/work/acme-web" }),
    });
    const dialog = await openDialog();
    await userEvent.click(within(dialog).getByRole("button", { name: "選資料夾…" }));
    expect((await within(dialog).findByRole("alert")).textContent).toBe("這個專案已經加入了/work/acme-web");
  });

  it("還沒讀完各專案的檔案：不說沒有找到其他專案", async () => {
    openApp(herdState({ reading: true }));
    const dialog = await openDialog();
    expect(within(dialog).getByText("讀取中…")).toBeTruthy();
    expect(within(dialog).queryByText("沒有找到其他專案")).toBeNull();
  });

  it("沒有找到專案：只提供選資料夾", async () => {
    const app = openApp(herdState());
    const dialog = await openDialog();
    expect(within(dialog).getByText("沒有找到其他專案")).toBeTruthy();
    expect(within(dialog).queryByRole("checkbox")).toBeNull();
    expect(within(dialog).queryByRole("button", { name: /^加入/ })).toBeNull();
    await app.expectAccessible();
  });

  it("勾選好幾個、中間一個失敗：其他的照樣加入，只列出沒加入的那一個", async () => {
    const more = [...found, item("globex-web", { terminals: 1 })];
    const app = openApp(herdState({ found: more }), {
      add_project: ({ path }) =>
        path === "/work/docs-site" ? Promise.reject("error.notOffered") : { outcome: "added", path },
    });
    const dialog = await openDialog();
    for (const box of within(dialog).getAllByRole("checkbox")) await userEvent.click(box);
    await userEvent.click(within(dialog).getByRole("button", { name: "加入 3 個" }));
    const alert = await within(dialog).findByRole("alert");
    expect(alert.textContent).toBe("沒有加入/work/docs-site只能用剛選到、剛拖進來，或列出來的");
    expect(app.calls("add_project").map(({ path }) => path)).toEqual(more.map(({ path }) => path));
    await app.expectAccessible();
  });

  it("加入失敗：說出原因，對話框留著", async () => {
    openApp(herdState(), {
      pick_folder: () => "/work/notes.txt",
      add_project: () => Promise.reject("error.notFolder"),
    });
    const dialog = await openDialog();
    await userEvent.click(within(dialog).getByRole("button", { name: "選資料夾…" }));
    expect((await within(dialog).findByRole("alert")).textContent).toContain("找不到這個資料夾");
  });
});
