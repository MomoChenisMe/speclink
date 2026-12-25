// 手動驗收的資料：跨變更的手動任務，與今天在這裡通過的。欄位的意義見 apps/herd/core/src/checks.rs。
import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { parseTaskDoc, splitTaskText, type ChangeItem } from "@speclink/ui";

import { detail } from "./detail";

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

/** 現在可以試的有幾項。程式任務都做完時，剩下的都是手動任務，不必讀任務清單。 */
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
      const { title, note, body, verify } = splitTaskText(item.text);
      const how = [note, body].filter(Boolean).join("；");
      const check = { change: name, task, item: item.stableId ?? `${name}#${item.ordinal}`, text: item.text, title, how, verify };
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
  const [shown, setShown] = useState<{ specs: { name: string; text: string | null }[] | null; problem: string | null }>({ specs: null, problem: null });
  useEffect(() => {
    let live = true;
    const read = async () => {
      const names = await detail.capabilities(project, change);
      return Promise.all(names.map(async (name) => ({ name, text: await detail.document(project, change, `specs/${name}/spec.md`) })));
    };
    read().then(
      (specs) => live && setShown({ specs, problem: null }),
      (reason) => live && setShown((now) => ({ ...now, problem: String(reason) })),
    );
    return () => void (live = false);
  }, [project, change, reads]);
  return shown;
}

/** 一個專案的手動任務；看板每多讀一次，`reads` 就不同，這裡也重讀一次。`problem` 是最近一次讀不到的原因。 */
export function useManualChecks(project: string, reads: number, refresh: () => Promise<void>) {
  const [shown, setShown] = useState<{ data: ManualChecks | null; problem: string | null }>({ data: null, problem: null });
  /** 第幾次讀。只用最後一次的回應，舊的才不會蓋掉新的。 */
  const latest = useRef(0);
  const read = useCallback(async () => {
    const mine = ++latest.current;
    const next = await checks.read(project).then(
      (data) => ({ data, problem: null }),
      (reason) => ({ problem: String(reason) }),
    );
    if (mine === latest.current) setShown((now) => ({ ...now, ...next }));
  }, [project]);
  useEffect(() => void read(), [read, reads]);

  /** 通過或取消。沒有寫進去時也重讀，畫面才會和檔案相同。 */
  const pass = async (check: Check, passed: boolean) => {
    try {
      await checks.pass(project, check, passed);
    } finally {
      await Promise.all([refresh(), read()]);
    }
  };
  return { ...shown, pass };
}
