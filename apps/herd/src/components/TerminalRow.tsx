import { NavItem, StatusPill, useI18n, type StatusPillLabel } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Doing, Row } from "../herdState";

/** 狀態的文字與顏色；沒有回報過狀態時是 null。 */
function stateLabel({ state, waiting, seen }: Row): StatusPillLabel | null {
  switch (state) {
    case "blocked":
      return { key: waiting ? `state.waiting.${waiting}` : "state.waiting", tone: "warning" };
    case "working":
      return { key: "state.working", tone: "progress" };
    case "done":
      return { key: "state.done", tone: seen ? "neutral" : "success" };
    case "error":
      return { key: "state.error", tone: "destructive" };
    case "idle":
      return { key: "state.idle", tone: "neutral" };
    case null:
      return null;
  }
}

/** 做法的名稱，例如「實作」。 */
export function skillText(skill: string, t: (key: string) => string): string {
  const key = `skill.${skill}`;
  const known = t(key);
  return known === key ? skill.replace(/^speclink-/, "") : known;
}

/** 「正在做的事」的文字：有 Speclink 標籤時寫成「做法 · 名稱」。 */
function doingText(doing: Doing, t: (key: string) => string): string {
  return doing.kind === "text" ? doing.text : `${skillText(doing.skill, t)} · ${doing.name}`;
}

/** 左欄的一列：圖示、編號、狀態與正在做的事。 */
export function TerminalRow({ row, active, onSelect }: { row: Row; active: boolean; onSelect: () => void }) {
  const { t } = useI18n();
  const state = stateLabel(row);
  return (
    <NavItem
      icon={<AgentIcon agent={row.agent} />}
      label={row.address}
      badge={state && <StatusPill tone={state.tone}>{t(state.key)}</StatusPill>}
      detail={doingText(row.doing, t)}
      active={active}
      onClick={onSelect}
    />
  );
}
