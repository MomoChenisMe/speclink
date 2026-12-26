// 統籌者：把專案剩下的變更都做到封存的那個 Claude Code。它依技能 `herdr-speclink-lead` 做事，也用技能的名稱標記。
import { useEffect, useRef, useState, type RefObject } from "react";

import type { AgentList } from "./agents";
import type { Board } from "./board";
import { useShowNotFilled } from "./components/LeadNotices";
import type { GiveText, NotGiven } from "./components/SendSelection";
import { isTypingElsewhere } from "./dialogFocus";
import { byCreated, type HerdState, type Row } from "./herdState";
import type { useLauncher } from "./launcher";

export const LEAD_SKILL = "herdr-speclink-lead";

/** 放進統籌者輸入框的那一句。`/goal` 只能由使用者送出，所以 app 不按 Enter。 */
export const LEAD_PROMPT = `/goal 用 ${LEAD_SKILL} 技能，把這個專案還沒封存的變更全部做到封存並提交，討論裡還沒轉出的刀也轉出做完。一律不推送。`;

/** 看正在做的事，不看 `work`：它切到專案以外的資料夾時 `work` 是空的，但還是它在統籌。一般終端機沒有技能。 */
export const isLead = ({ step }: Pick<Row, "step">) => step?.kind === "skill" && step.skill === LEAD_SKILL;

/** 「變更」頁標題列的那顆按鈕：進入統籌者、開一個，或沒有安裝 Claude Code 而不能開。 */
export type LeadPlan = { kind: "enter"; row: Row } | { kind: "start" } | { kind: "notInstalled" };

/** 現在是哪一種；沒有事情可以統籌，或還沒讀到時是 null。`opened` 是 `useLead` 剛開的，還認不出是 agent 時也算。 */
export function leadButton(board: Board | null, rows: Row[], list: AgentList | null, opened: string[]): LeadPlan | null {
  const [first] = byCreated(rows.filter((row) => isLead(row) || opened.includes(row.address)));
  if (first) return { kind: "enter", row: first };
  if (!board || !list || board.changes.length + board.unpromotedCuts.length === 0) return null;
  return { kind: list.agents.some(({ id, installed }) => id === "claude" && installed) ? "start" : "notInstalled" };
}

/** 閒置之後多久試一次，與沒有放進去幾次（10 秒）就不再試，改成說明。 */
const RETRY_MS = 250;
const MAX_RETRIES = 40;

/** 開統籌者，等它閒置、使用者也正在看它時，把那一句放進輸入框，不送出。`shown` 是主區的終端機，`give` 把文字放進它。 */
export function useLead(
  { connection, projects, reading }: HerdState,
  { start }: Pick<ReturnType<typeof useLauncher>, "start">,
  shown: Row | null,
  give: RefObject<GiveText | null>,
) {
  const showNotFilled = useShowNotFilled();
  /** 開好了、還沒填的終端機編號。 */
  const [waiting, setWaiting] = useState<string[]>([]);
  const drop = (address: string) => setWaiting((now) => now.filter((one) => one !== address));
  /** 其中在清單上出現過的：剛開好時還不在清單上，出現之後又不在的才是結束了。 */
  const seen = useRef(new Set<string>());

  const settled = connection.state === "connected" && !reading;
  /** 已經不必填：使用者自己送了別的話，或它結束了。登入用的 shell 載入完之前，它是一般終端機。 */
  const isOver = (address: string) => {
    const row = projects.flatMap(({ rows }) => rows).find((one) => one.address === address);
    if (!row) return settled && seen.current.has(address);
    seen.current.add(address);
    return row.state === "working" || row.state === "done" || row.state === "error";
  };
  const over = waiting.filter(isOver);
  if (over.length > 0) setWaiting(waiting.filter((one) => !over.includes(one)));

  /** 現在可以填的那一個；斷線時 `shown` 留著最後的狀態。 */
  const ready = shown?.state === "idle" && waiting.includes(shown.address) ? shown.address : null;
  const fill = useRef((_address: string): NotGiven | null => null);
  fill.current = (address) => give.current!(address, LEAD_PROMPT);
  useEffect(() => {
    if (!ready) return;
    let retries = 0;
    const attempt = () => {
      // 填的時候焦點會移到終端機，接著打的字會跟著進去：打完再填。
      if (isTypingElsewhere()) return;
      const refused = fill.current(ready);
      if (refused && retries < MAX_RETRIES) return void (retries += 1);
      clearInterval(timer);
      drop(ready);
      if (refused) showNotFilled(ready, refused, LEAD_PROMPT);
    };
    const timer = setInterval(attempt, RETRY_MS);
    attempt();
    return () => clearInterval(timer);
  }, [ready, showNotFilled]);

  return {
    /** 在這個專案開一個統籌者，主區換成它；正在開別的 agent 時不開，回傳有沒有開。 */
    start: (project: string) =>
      start(project, { agent: "claude", work: { lead: true } }, (address) => setWaiting((now) => [...now, address])),
    /** 剛開好、那一句還沒放進去的終端機編號。 */
    opened: waiting,
  };
}
