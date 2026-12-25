// 打開 acme-web 裡第一個 agent 的終端機，右欄放得下；看板與文件由測試給，也可以中途改。
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, vi } from "vitest";

import type { Board } from "../board";
import type { Row } from "../herdState";
import { fakeTerminals, listed } from "./fakeTerminals";
import { board, openApp, select } from "./openApp";
import { mainArea } from "./openTerminal";

/** 變更資料夾裡的檔案，以 `變更/檔案` 為鍵；討論的記錄以名稱為鍵。 */
export type Files = Record<string, string | undefined>;

/** 兩邊都放得下的寬度，與只放得下終端機的。 */
export const [WIDE, NARROW] = [1400, 900];

/** 右欄內容與裡面閱讀區的範圍；上面的 40px 是文件清單。 */
const [CONTENT, READING] = [new DOMRect(400, 100, 500, 500), new DOMRect(400, 140, 500, 460)];
/** 選取的一行，從畫面的 `top` 開始，高 20px。 */
const lineAt = (top: number) => new DOMRect(500, top, 120, 20);

/** jsdom 不排版：右欄的範圍是固定的，選取的每一行由測試放。用完要呼叫 `restore`。 */
export function layOutSelection() {
  const none = new DOMRect();
  const measured = vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (this: Element) {
    if (this.matches("[data-detail-reading]")) return READING;
    return this.querySelector("[data-detail-reading]") ? CONTENT : none;
  });
  const selected = { lines: [lineAt(300)] };
  Range.prototype.getClientRects = () => selected.lines as unknown as DOMRectList;
  return {
    /** 捲動之後，選取的每一行在畫面上的位置。 */
    scrollTo: async (...tops: number[]) => {
      selected.lines = tops.map(lineAt);
      await act(async () => void fireEvent.scroll(side()!.querySelector("[data-detail-reading]")!));
    },
    restore: () => {
      measured.mockRestore();
      Reflect.deleteProperty(Range.prototype, "getClientRects");
    },
  };
}

export async function openBeside(
  rows: Row[],
  first: Board = board(),
  files: Files = {},
  commands: Parameters<typeof openApp>[1] = {},
  width = WIDE,
) {
  const terminals = fakeTerminals();
  mainArea.width = width;
  const backend = { board: first, files, problem: null as string | null };
  const app = openApp(listed(rows), {
    ...terminals.commands,
    read_board: () => (backend.problem === null ? backend.board : Promise.reject(backend.problem)),
    change_document: ({ change, artifact }) => backend.files[`${change}/${artifact}`] ?? null,
    discussion_document: ({ slug }) => {
      const content = backend.files[slug as string];
      return content === undefined ? null : { content, cuts: [] };
    },
    ...commands,
  });
  await select(rows[0].address);
  await terminals.ready(rows[0].address);
  // 問到這個專案有沒有 Speclink 之後，才知道有沒有右欄。
  await waitFor(() => expect(app.calls("project_speclink")).not.toHaveLength(0));
  await act(async () => {});
  return {
    app,
    terminals,
    backend,
    /** agent 改了檔案或看板。 */
    change: async (next: Partial<typeof backend>) => {
      Object.assign(backend, next);
      await app.sendChanged("acme-web");
    },
    setRows: (next: Row[]) => app.send(listed(next)),
    /** 視窗變寬或變窄。 */
    resize: async (next: number) => {
      mainArea.width = next;
      await terminals.resizeTo(next === WIDE ? 90 : 80, 30);
    },
  };
}

/** 正在看的那一份詳情；沒有右欄時是 null。讀取新的一份時，還看得到上一份。 */
export const side = () =>
  [...document.querySelectorAll<HTMLElement>("[data-side-detail]")].find((one) => !one.closest("[hidden]")) ?? null;
export const inSide = () => within(side()!);
/** 右欄現在的寬度，例如 `422px`。 */
export const sideWidthNow = () => document.querySelector<HTMLElement>("[data-side-column]")!.style.width;
/** 右欄正在看哪一個；沒有右欄時是 null。 */
export const beside = () => side()?.getAttribute("aria-label")?.replace(/ 的詳情$/, "") ?? null;
/** 等到右欄換成這一個。 */
export const showing = (name: string) => waitFor(() => expect(beside()).toBe(name));
export const docTab = (name: string) => inSide().getByRole("tab", { name: new RegExp(`^${name}`) });
export const isOn = (name: string) => docTab(name).getAttribute("aria-selected") === "true";
export const goTo = (name: string) => userEvent.click(docTab(name));
/** 終端機卡上方打開與收起右欄的按鈕。 */
export const toggle = (verb: "打開" | "收起", name: string) => screen.queryByRole("button", { name: `${verb} ${name} 的詳情` });
