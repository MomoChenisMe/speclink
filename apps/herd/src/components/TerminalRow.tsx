import { NavItem, StatusDot, StatusText, useI18n, type StatusPillLabel } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Name, Row } from "../herdState";

// 名稱、步驟與狀態怎麼寫，左欄和終端機卡用同一份。

/** 狀態的文字與顏色；沒有回報過狀態時是 null。 */
export function stateLabel({ state, waiting, seen }: Row): StatusPillLabel | null {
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
function skillText(skill: string, t: (key: string) => string): string {
  const key = `skill.${skill}`;
  const known = t(key);
  return known === key ? skill.replace(/^speclink-/, "") : known;
}

/** 正在做的那一步；說不出來時寫 agent 的種類。 */
export function stepText({ step, agent }: Row, t: (key: string) => string): string {
  if (!step) return t(`agent.${agent}`);
  return step.kind === "skill" ? skillText(step.skill, t) : step.text;
}

/** 變更與討論的名稱是代號，用等寬字型。 */
export function RowName({ name }: { name: Name }) {
  return name.kind === "speclink" ? <span className="font-mono">{name.text}</span> : name.text;
}

/** 左欄的一列。第一行是圖示、名稱、編號與狀態圓點，第二行是正在做的事與狀態文字。 */
export function TerminalRow({ row, active, onSelect }: { row: Row; active: boolean; onSelect: () => void }) {
  const { t } = useI18n();
  const state = stateLabel(row);
  return (
    <NavItem
      icon={<AgentIcon agent={row.agent} />}
      label={<RowName name={row.name} />}
      title={row.name.text}
      badge={
        <>
          <span className="text-xs font-normal text-muted-foreground">{row.address}</span>
          {state && <StatusDot tone={state.tone} />}
        </>
      }
      detail={
        <>
          <span className="truncate">{stepText(row, t)}</span>{" "}
          {state && <StatusText tone={state.tone}>{t(state.key)}</StatusText>}
        </>
      }
      active={active}
      onClick={onSelect}
    />
  );
}
