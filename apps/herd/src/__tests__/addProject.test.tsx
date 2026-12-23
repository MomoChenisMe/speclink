import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";

import { herdState, openApp, project, row } from "./openApp";

const found = [
  { path: "/work/acme-api", name: "acme-api", terminals: 3 },
  { path: "/work/docs-site", name: "docs-site", terminals: 1 },
];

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

  it("勾選找到的專案：列出名稱、路徑與終端機數量，只加入勾選的", async () => {
    const app = openApp(herdState({ found }), { add_project: added });
    const dialog = await openDialog();
    expect(within(dialog).getByText("/work/acme-api")).toBeTruthy();
    expect(within(dialog).getByText("3 個執行中的終端機")).toBeTruthy();
    await app.expectAccessible();
    const confirm = within(dialog).getByRole("button", { name: "加入" });
    expect((confirm as HTMLButtonElement).disabled).toBe(true);
    await userEvent.click(within(dialog).getByRole("checkbox", { name: /acme-api/ }));
    await userEvent.click(confirm);
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(app.calls("add_project")).toEqual([{ path: "/work/acme-api" }]);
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
    expect(within(dialog).queryByRole("button", { name: "加入" })).toBeNull();
    await app.expectAccessible();
  });

  it("勾選好幾個、中間一個失敗：其他的照樣加入，只列出沒加入的那一個", async () => {
    const more = [...found, { path: "/work/globex-web", name: "globex-web", terminals: 1 }];
    const app = openApp(herdState({ found: more }), {
      add_project: ({ path }) =>
        path === "/work/docs-site" ? Promise.reject("error.notOffered") : { outcome: "added", path },
    });
    const dialog = await openDialog();
    for (const box of within(dialog).getAllByRole("checkbox")) await userEvent.click(box);
    await userEvent.click(within(dialog).getByRole("button", { name: "加入" }));
    const alert = await within(dialog).findByRole("alert");
    expect(alert.textContent).toBe("沒有加入/work/docs-site只能加入選到的資料夾，或列出來的專案");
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
