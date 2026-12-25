import { changeStage, type ChangeItem, type Stage } from "@speclink/ui";

import type { Board } from "./board";
import type { Row } from "./herdState";
import { isTest } from "./panelRules";

/** agent 手上的東西做到哪裡。 */
export type RowProgress =
  | { kind: "change"; change: ChangeItem; stage: Stage }
  /** 從討論寫提案，還沒標記變更。 */
  | { kind: "proposing" }
  | { kind: "discussion"; rounds: number };

/** 左欄的第二行要畫的進度；沒有可寫的時是 null，照舊寫正在做的事。和這一列的名稱一樣以標籤為準。 */
export function rowProgress({ agent, work }: Row, board: Board | undefined): RowProgress | null {
  if (!board || agent === "terminal" || isTest(work)) return null;
  const isProposing = work.skill === "speclink-propose";
  if (work.change !== null) {
    const change = board.changes.find(({ name }) => name === work.change);
    return change ? { kind: "change", change, stage: isProposing ? "proposed" : changeStage(change) } : null;
  }
  if (work.discussion === null) return null;
  if (isProposing) return { kind: "proposing" };
  const discussion = board.discussions.active.find(({ slug }) => slug === work.discussion);
  return discussion ? { kind: "discussion", rounds: discussion.rounds } : null;
}
