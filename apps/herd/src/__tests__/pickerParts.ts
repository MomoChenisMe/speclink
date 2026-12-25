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
export const target = (name: string) => picker().getByRole<HTMLButtonElement>("checkbox", { name });
export const isTicked = (name: string) => target(name).getAttribute("aria-checked") === "true";
export const recipients = () => within(picker().getByRole("radiogroup", { name: "交給誰" }));
export const recipient = (name: RegExp) => recipients().getByRole<HTMLInputElement>("radio", { name });
export const note = () => picker().getByRole<HTMLInputElement>("textbox", { name: "補一句話" });
/** 會送出的文字，一行一個。 */
export const outgoing = () => within(picker().getByRole("list", { name: "會送出的文字" })).getAllByRole("listitem").map((one) => one.textContent);
export const submit = (name: string | RegExp) => picker().getByRole<HTMLButtonElement>("button", { name });

/** 按右上角的「技能」。 */
export const clickSkills = () => userEvent.click(main().getByRole("button", { name: "技能" }));
/** 按 ⌘⇧N；先用 `onMac` 換成 macOS。回傳有沒有攔截。 */
export const pressSkills = () => press("n", { key: "N", shiftKey: true });
export const openByKeys = () => act(async () => void pressSkills());
