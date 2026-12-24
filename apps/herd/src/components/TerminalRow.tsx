import { NavItem, StatusDot, StatusText, useI18n, type StatusPillLabel } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Row } from "../herdState";
import { CloseButton } from "./CloseButton";

// 名稱、步驟與狀態怎麼寫，左欄、專案頁和終端機卡用同一份。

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

/** 這一列的名稱；還不知道叫什麼時寫 agent 的種類。 */
export function nameText({ name, agent }: Row, t: (key: string) => string): string {
  return name.text || t(`agent.${agent}`);
}

/** 變更與討論的名稱是代號，用等寬字型。 */
export function RowName({ row }: { row: Row }) {
  const { t } = useI18n();
  const text = nameText(row, t);
  return row.name.kind === "speclink" ? <span className="font-mono">{text}</span> : text;
}

/** 圖示、名稱與編號；專案頁的一格與終端機卡用。 */
export function RowTitle({ row }: { row: Row }) {
  const { t } = useI18n();
  return (
    <>
      <AgentIcon agent={row.agent} />
      <span title={nameText(row, t)} className="truncate font-semibold">
        <RowName row={row} />
      </span>{" "}
      <span className="shrink-0 text-xs text-muted-foreground">{row.address}</span>
    </>
  );
}

/** 狀態的圓點與文字；專案頁的一格與終端機卡用。 */
export function RowState({ row }: { row: Row }) {
  const { t } = useI18n();
  const state = stateLabel(row);
  return (
    state && (
      <span className="flex shrink-0 items-center gap-1.5 text-xs">
        <StatusDot tone={state.tone} />
        <StatusText tone={state.tone}>{t(state.key)}</StatusText>
      </span>
    )
  );
}

export interface TerminalRowProps {
  row: Row;
  /** 主區正在看的終端機編號；換成別的時，還在等的「關閉？」就取消。 */
  selected: string | null;
  onSelect: () => void;
  onClosed: (reopens: boolean) => void;
}

/** 左欄的一列。第一行是圖示、名稱、編號與狀態圓點，第二行是正在做的事與狀態文字。滑鼠移到列上時，圓點換成關閉按鈕。 */
export function TerminalRow({ row, selected, onSelect, onClosed }: TerminalRowProps) {
  const { t } = useI18n();
  const state = stateLabel(row);
  return (
    <div className="group relative">
      <NavItem
        icon={<AgentIcon agent={row.agent} />}
        label={<RowName row={row} />}
        title={nameText(row, t)}
        badge={
          <>
            <span className="text-xs font-normal text-muted-foreground group-has-data-[close=asking]:invisible">
              {row.address}
            </span>
            {/* 沒有圓點也留位置，關閉按鈕才不會蓋住編號。 */}
            <span className="flex w-2 group-hover:invisible group-has-data-[close=asking]:invisible group-has-[[data-close]:focus-visible]:invisible">
              {state && <StatusDot tone={state.tone} />}
            </span>
          </>
        }
        detail={
          <>
            <span className="truncate">{stepText(row, t)}</span>{" "}
            {state && <StatusText tone={state.tone}>{t(state.key)}</StatusText>}
          </>
        }
        active={row.address === selected}
        onClick={onSelect}
      />
      <CloseButton key={selected} overlay row={row} onClosed={onClosed} />
    </div>
  );
}
