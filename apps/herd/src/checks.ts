// 手動驗收的資料：跨變更的手動任務，與今天在這裡通過的。欄位的意義見 apps/herd/core/src/checks.rs。
import { useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { fenceFlags, parseSpecSections, parseTaskDoc, specPath, splitDeltaSections, splitTaskText, type ChangeItem } from "@speclink/ui";

import { detail } from "./detail";
import { useLatest } from "./latest";

export interface ManualChecks {
  /** `tasks` 是任務清單的原文。 */
  changes: { name: string; tasks: string }[];
  /** 任務清單讀不到的變更。 */
  failed: { name: string; reason: string }[];
  /** 今天通過的。 */
  passed: { change: string; task: string; at: number }[];
}

/** 失敗時 reject 一行字串：介面字典的鍵，或系統與引擎的原文；用 t() 顯示。 */
const checks = {
  read: (project: string) => invoke<ManualChecks>("read_manual_checks", { project }),
  /** `passed` 是 false 時取消。 */
  pass: (project: string, { change, task }: Check, passed: boolean) =>
    invoke<void>("pass_check", { project, change, task, passed }),
};

/** 一項手動任務。 */
export interface Check {
  change: string;
  /** 任務的 ID；沒有 ID 的任務用它是第幾項，從 1 開始。 */
  task: string;
  /** 處理它的 agent，標籤上怎麼寫這一項。 */
  item: string;
  /** 任務清單上的全文。 */
  text: string;
  /** 任務的編號（4.1）；沒有寫時是 null。 */
  number: string | null;
  title: string;
  /** 怎麼試；沒有寫時是空的。 */
  how: string;
  /** 怎樣算通過；沒有寫時是 null。 */
  verify: string | null;
}

/** 一個變更的手動任務。 */
export interface ChangeChecks {
  change: ChangeItem;
  checks: Check[];
}

/** 還剩幾項程式任務。 */
export const codeLeft = ({ codeRemaining = 0 }: ChangeItem) => codeRemaining;

/**
 * 現在可以試的有幾項。程式任務都做完時，剩下的都是手動任務，不必讀任務清單。
 * 和卡片的 `awaitingManualCount` 差在全是手動任務的變更：卡片不標，但那些項目現在就可以試，和下面的清單一樣要算。
 */
export const countToTry = (changes: ChangeItem[]) =>
  changes.reduce((sum, change) => sum + (codeLeft(change) === 0 ? change.totalTasks - change.completedTasks : 0), 0);

/** 分成三段，變更依看板的順序。看板上沒有的已經封存或刪除，不列。 */
export function sectionsOf({ changes, passed }: ManualChecks, items: ChangeItem[]) {
  const now: ChangeChecks[] = [];
  const waiting: ChangeChecks[] = [];
  const today: ChangeChecks[] = [];
  for (const change of items) {
    const { name } = change;
    const open: Check[] = [];
    const done: Check[] = [];
    for (const item of parseTaskDoc(changes.find((one) => one.name === name)?.tasks)) {
      if (item.kind !== "task" || !item.manual) continue;
      const task = item.stableId ?? String(item.ordinal);
      const { number, title, note, body, verify } = splitTaskText(item.text);
      const how = [note, body].filter(Boolean).join("；");
      const check = { change: name, task, item: item.stableId ?? `${name}#${item.ordinal}`, text: item.text, number, title, how, verify };
      if (!item.done) open.push(check);
      else if (passed.some((one) => one.change === name && one.task === task)) done.push(check);
    }
    if (open.length > 0) (codeLeft(change) === 0 ? now : waiting).push({ change, checks: open });
    if (done.length > 0) today.push({ change, checks: done });
  }
  return { now, waiting, today };
}

/** 一個變更的規格，依能力排列；還沒讀到時是 null。看板每多讀一次，`reads` 就不同，這裡也重讀一次。 */
export function useSpecs(project: string, change: string, reads: number) {
  const load = useCallback(async () => {
    const names = await detail.capabilities(project, change);
    return Promise.all(names.map(async (name) => ({ name, text: await detail.document(project, change, specPath(name)) })));
  }, [project, change]);
  const { data: specs, problem } = useLatest(load, reads);
  return { specs, problem };
}

/** 拿掉程式碼區塊：`splitDeltaSections` 會把裡面的 `## ` 當成下一段的標題。 */
const withoutFences = (text: string) => {
  const lines = text.split(/\r?\n/);
  const inFence = fenceFlags(lines);
  return lines.filter((_, index) => !inFence[index]).join("\n");
};

/** 規格新增與修改的需求一共有幾個情境；移除的不算。 */
export const scenarioCount = (specs: { text: string | null }[]) =>
  specs
    .flatMap(({ text }) => splitDeltaSections(withoutFences(text ?? "")))
    .filter(({ op }) => op === "added" || op === "modified")
    .flatMap(({ content }) => parseSpecSections(content)?.requirements ?? [])
    .reduce((sum, { scenarios }) => sum + scenarios.length, 0);

/** 一個專案的手動任務；和 `useSpecs` 一樣跟著看板重讀。 */
export function useManualChecks(project: string, reads: number, refresh: () => Promise<void>) {
  const load = useCallback(() => checks.read(project), [project]);
  const { data, problem, read } = useLatest(load, reads);
  /** 通過或取消。沒有寫進去時也重讀，畫面才會和檔案相同。 */
  const pass = async (check: Check, passed: boolean) => {
    try {
      await checks.pass(project, check, passed);
    } finally {
      await Promise.all([refresh(), read()]);
    }
  };
  return { data, problem, pass };
}
