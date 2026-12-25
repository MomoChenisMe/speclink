import { Badge, cn, NavItem, SEMANTIC_TONE, StatusDot, StatusText, useI18n, type StatusPillLabel } from "@speclink/ui";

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
  return row.name.kind === "speclink" ? <span className="font-mono leading-none">{text}</span> : text;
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

/** 終端機的編號。 */
export function RowNumber({ address }: { address: string }) {
  return (
    <Badge variant="muted" className="rounded bg-foreground/5 px-1 py-0.5 font-mono leading-none">
      {address}
    </Badge>
  );
}

/** 要使用者處理的狀態：左欄除了圓點，還要寫出文字，整行用這個顏色。 */
const URGENT: Partial<Record<NonNullable<Row["state"]>, string>> = {
  blocked: SEMANTIC_TONE.warning,
  error: SEMANTIC_TONE.danger,
};

/** 一層縮排的寬度，與最多縮幾層；左欄不寬，再深就看不到名稱了。 */
const INDENT = 14;
const MAX_INDENTS = 4;

export interface TerminalRowProps {
  row: Row;
  /** 開啟它的終端機編號；最外層的沒有。 */
  opener?: string;
  /** 主區正在看的終端機編號；換成別的時，還在等的「關閉？」就取消。 */
  selected: string | null;
  onSelect: () => void;
  onClosed: (reopens: boolean) => void;
}

/** 左欄的一列。第一行是圖示、名稱、編號與狀態圓點，第二行是正在做的事。滑鼠移到列上時，圓點換成關閉按鈕。 */
export function TerminalRow({ row, opener, selected, onSelect, onClosed }: TerminalRowProps) {
  const { t } = useI18n();
  const state = stateLabel(row);
  const step = stepText(row, t);
  const status = state && t(state.key);
  const urgent = row.state && URGENT[row.state];
  return (
    <div className="group relative" style={{ marginLeft: Math.min(row.depth, MAX_INDENTS) * INDENT }}>
      <NavItem
        icon={
          <span className="mt-px flex">
            <AgentIcon agent={row.agent} />
          </span>
        }
        label={<RowName row={row} />}
        title={nameText(row, t)}
        badge={
          <>
            <span className="flex group-has-data-[close=asking]:invisible">
              <RowNumber address={row.address} />
            </span>
            {/* 沒有圓點也留位置，關閉按鈕才不會蓋住編號。 */}
            <span className="ml-0.5 flex w-2 group-hover:invisible group-has-data-[close=asking]:invisible group-has-[[data-close]:focus-visible]:invisible">
              {state && <StatusDot tone={state.tone} pulse={row.state === "working"} />}
            </span>
          </>
        }
        detail={
          <span
            title={[step, status].filter(Boolean).join(" · ")}
            className={cn("flex min-w-0 pt-px text-[11.5px] leading-normal", urgent)}
          >
            <span className="truncate">{step}</span>
            {status &&
              (urgent ? (
                <>
                  {" "}
                  <span aria-hidden="true">·</span> <span className="shrink-0">{status}</span>
                </>
              ) : (
                <span className="sr-only"> {status}</span>
              ))}
            {opener && <span className="sr-only"> {t("column.openedBy").replace("{address}", opener)}</span>}
          </span>
        }
        active={row.address === selected}
        onClick={onSelect}
        className="py-[7px] pl-4 text-xs leading-[18px]"
      />
      <CloseButton key={selected} overlay row={row} onClosed={onClosed} />
    </div>
  );
}
