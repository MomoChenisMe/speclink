// 在畫面上找技能跳窗的各個部分。
import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect } from "vitest";

import { main } from "./fakeTerminals";
import { press } from "./onMac";
import type { openBoard } from "./openBoard";

/** 假的後端指令。 */
export type Commands = Parameters<typeof openBoard>[2];

export const picker = () => within(screen.getByRole("alertdialog", { name: "技能" }));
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
/** 終端機裡的程式說它分得出貼上的文字；它收到的文字會包在這兩個標記裡。 */
export const KNOWS_PASTE = "\x1b[?2004h";
export const pasted = (text: string) => `\x1b[200~${text}\x1b[201~`;

/** 按右上角的「技能」。 */
export const clickSkills = () => userEvent.click(main().getByRole("button", { name: "技能" }));
/** 按 ⌘⇧N；先用 `onMac` 換成 macOS。回傳有沒有攔截。 */
export const pressSkills = () => press("n", { key: "N", shiftKey: true });
export const openByKeys = () => act(async () => void pressSkills());
