// 在畫面上找技能跳窗的各個部分。
import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect } from "vitest";

import type { Row } from "../herdState";
import { fakeTerminals, KNOWS_PASTE, listed, main, received } from "./fakeTerminals";
import { onMac, press } from "./onMac";
import { openApp, row, select } from "./openApp";
import { flow, started, type openBoard } from "./openBoard";

/** 假的後端指令。 */
export type Commands = Parameters<typeof openBoard>[2];

export const picker = () => within(screen.getByRole("alertdialog", { name: "技能" }));
export const list = () => picker().getByRole("listbox", { name: "技能" });
export const isClosed = () => waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
export const option = (name: string) => picker().getByRole("option", { name: new RegExp(`^${name}`) });
/** 「專案」組收著時的那一行。 */
export const COLLAPSED = "7 個，展開";
/** 選一個 Speclink 技能；「專案」組收著時先展開。 */
export async function pick(name: string) {
  const isShown = picker().queryByRole("option", { name });
  if (!isShown) await userEvent.click(option(COLLAPSED));
  await userEvent.click(picker().getByRole("option", { name }));
}
export const target = (name: string) => picker().getByRole<HTMLButtonElement>("checkbox", { name });
export const isTicked = (name: string) => target(name).getAttribute("aria-checked") === "true";
export const recipients = () => within(picker().getByRole("radiogroup", { name: "給" }));
export const recipient = (name: RegExp) => recipients().getByRole<HTMLInputElement>("radio", { name });
export const note = () => picker().getByRole<HTMLInputElement>("textbox", { name: "補充說明" });
/** 會送出的文字，一行一個。 */
export const outgoing = () => within(picker().getByRole("list", { name: "會送出的文字" })).getAllByRole("listitem").map((one) => one.textContent);
/** 「放到輸入框」；主區不是 agent 時沒有。 */
export const give = () => picker().queryByRole<HTMLButtonElement>("button", { name: /^放到輸入框/ });
/** 開新的 agent 的那一顆。 */
export const OPEN = /^開新的 agent 並開工/;
/** 按鈕不能按的原因。 */
export const why = (button: HTMLElement) =>
  (button.getAttribute("aria-describedby") ?? "").split(" ").map((id) => document.getElementById(id)?.textContent).join("") || null;
/** 名稱是開頭；後面可能接著按鍵。 */
export const submit = (name: string | RegExp) =>
  picker().getByRole<HTMLButtonElement>("button", { name: typeof name === "string" ? new RegExp(`^${name}`) : name });

/** 開新的那一組按鍵；測試沒有用 `onMac` 換平台時是 Ctrl+Enter。 */
export const CTRL_ENTER = "{Control>}{Enter}{/Control}";
export const CMD_ENTER = "{Meta>}{Enter}{/Meta}";

/** 按右上角的「技能」。 */
export const clickSkills = () => userEvent.click(main().getByRole("button", { name: "技能" }));
/** 按 ⌘⇧N；先用 `onMac` 換成 macOS。回傳有沒有攔截。 */
export const pressSkills = () => press("n", { key: "N", shiftKey: true });
export const openByKeys = () => act(async () => void pressSkills());

/** 主區的 agent 平常在做的變更。 */
export const MINE = "bulk-export";
/** 主區是 `mine`，從它的終端機按 ⌘⇧N 打開；`mode` 是裡面的程式分不分得出貼上的文字。 */
export async function openAtAgent(mine: Partial<Row> = {}, first = flow([started(MINE)]), commands: Commands = {}, mode = KNOWS_PASTE) {
  onMac();
  const terminals = fakeTerminals();
  const one = row(mine);
  const app = openApp(listed([one]), { ...terminals.commands, read_board: () => first, start_agent: () => "t18k", ...commands });
  await select(one.address);
  await terminals.ready(one.address);
  await terminals.print(one.address, mode);
  await openByKeys();
  await waitFor(() => list());
  return {
    app,
    terminals,
    setRows: (rows: Row[]) => app.send(listed(rows)),
    /** 終端機收到的內容。 */
    input: () => received(app),
  };
}
