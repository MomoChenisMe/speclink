import { useCallback, useRef, type MouseEvent, type ReactNode } from "react";
import { flushSync } from "react-dom";
import { ChevronDown, ChevronRight } from "lucide-react";
import { Badge, Button, cn, NavItem, StatusDot, StatusText, useI18n, type StatusPillLabel } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { Board } from "../board";
import { needsUser, type Row } from "../herdState";
import { rowProgress } from "../rowProgress";
import type { CollapsedItem, RowItem } from "../terminalTree";
import { CloseButton } from "./CloseButton";
import { RowProgress } from "./RowProgress";
import { TreeLines } from "./TreeLines";

// 名稱、步驟與狀態怎麼寫，左欄、專案頁和終端機卡用同一份。

/** 狀態的文字與顏色；沒有回報過狀態時是 null。 */
export function stateLabel({ state, waiting, seen }: Row): StatusPillLabel | null {
  switch (state) {
    case "blocked":
      return { key: waiting ? `state.waiting.${waiting}` : "state.waiting", tone: "warning" };
    case "working":
      return { key: "state.working", tone: "progress", busy: true };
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

/** 正在做的事，後面接狀態；沒有狀態時只有前者。 */
export function doingText(row: Row, t: (key: string) => string): string {
  const state = stateLabel(row);
  return [stepText(row, t), state && t(state.key)].filter(Boolean).join(" · ");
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
      <AgentIcon agent={row.agent} tool={row.tool} />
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
        <StatusDot tone={state.tone} busy={state.busy} />
        <StatusText tone={state.tone}>{t(state.key)}</StatusText>
      </span>
    )
  );
}

export interface DoingLineProps {
  row: Row;
  /** 代替「正在做的事」畫出來的；文字仍寫在提示與螢幕閱讀器裡。 */
  shown?: ReactNode;
  /** 只放版面。 */
  className?: string;
  children?: ReactNode;
}

/**
 * agent 第二行的正在做的事。要使用者處理的，後面寫出狀態，整行和圓點同色，太窄時截短的是前面那一段；
 * 其他的狀態只寫在提示與螢幕閱讀器裡。左欄與看板的卡片用同一份。
 */
export function DoingLine({ row, shown, className, children }: DoingLineProps) {
  const { t } = useI18n();
  const state = stateLabel(row);
  const status = state && t(state.key);
  const text = (
    <>
      {shown} <span className={shown ? "sr-only" : "truncate"}>{stepText(row, t)}</span>
    </>
  );
  const line = { title: doingText(row, t), className: cn("flex min-w-0 gap-1", className) };
  if (!state || !needsUser(row)) {
    return (
      <span {...line}>
        {text}
        {status && <span className="sr-only"> {status}</span>}
        {children}
      </span>
    );
  }
  return (
    <StatusText tone={state.tone} {...line}>
      {text} <span aria-hidden="true">·</span> <span className="shrink-0">{status}</span>
      {children}
    </StatusText>
  );
}

/** 一列與它的小箭頭的 id；有焦點的東西消失時，焦點要移到那裡。 */
const rowId = (address: string) => `terminal-${address}`;
const arrowId = (address: string) => `opened-by-${address}`;
const focusOn = (id: string) => document.getElementById(id)?.focus();

/** 小箭頭或收起的那一行因為底下的都結束了而消失時，還在上面的焦點移到 `address` 那一列。 */
const useHandBackFocus = (address: string) =>
  useCallback(
    (one: HTMLElement | null) => () => {
      if (one === document.activeElement) focusOn(rowId(address));
    },
    [address],
  );

/** 圖示的中線離列的上緣多遠；收起的那一行和一般終端機同高。 */
const CENTER = { oneLine: 14, twoLines: 16 };

/** 縮排只看得出在誰底下，螢幕閱讀器另外念出是誰開的。 */
function OpenedBy({ address }: { address: string }) {
  const { t } = useI18n();
  return <span className="sr-only"> {t("column.openedBy").replace("{address}", address)}</span>;
}

export interface TerminalRowProps {
  item: RowItem;
  /** 這個專案最近讀到的看板；還沒有時第二行寫文字。 */
  board: Board | undefined;
  /** 主區正在看的終端機編號；換成別的時，還在等的「關閉？」就取消。 */
  selected: string | null;
  onSelect: () => void;
  /** 收起或展開它開的那些。 */
  onToggle: () => void;
  onClosed: (reopens: boolean) => void;
}

/** 一般終端機從不回報狀態，正在做的事只有程式名稱，所以只占一行。 */
const isOneLine = ({ agent }: Row) => agent === "terminal";

/**
 * 左欄的一列。第一行是圖示、名稱、編號與狀態圓點，第二行是做到哪裡，沒有進度可寫時是正在做的事；
 * 一般終端機只有第一行，正在做的事寫在名稱的提示裡。開了其他終端機的，圓點前面有小箭頭。滑鼠移到列上時，圓點換成關閉按鈕。
 */
export function TerminalRow({ item, board, selected, onSelect, onToggle, onClosed }: TerminalRowProps) {
  const { t } = useI18n();
  const { row, lines, expandable, collapsed } = item;
  const handBack = useHandBackFocus(row.address);
  const oneLine = isOneLine(row);
  const center = CENTER[oneLine ? "oneLine" : "twoLines"];
  const name = nameText(row, t);
  const state = stateLabel(row);
  const step = stepText(row, t);
  const progress = rowProgress(row, board);
  const openedBy = row.depth > 0 && <OpenedBy address={row.parent ?? ""} />;
  const marks = (
    <>
      <span className="flex group-has-data-[close=asking]:invisible">
        <Badge variant="code">{row.address}</Badge>
      </span>
      {/* 小箭頭疊在這個位置：列本身是按鈕，裡面不能再放按鈕。 */}
      {expandable && <span className="w-[18px]" />}
      {/* 沒有圓點也留位置，關閉按鈕才不會蓋住編號。 */}
      <span className="ml-0.5 flex w-2 group-hover:invisible group-has-data-[close=asking]:invisible group-has-[[data-close]:focus-visible]:invisible">
        {state && <StatusDot tone={state.tone} busy={state.busy} />}
      </span>
    </>
  );
  /** 這一列出現之後還沒被按過。 */
  const fresh = useRef(true);
  /** 在收起的那一行連按兩下時，第二下會落在剛出現的這一列：不管落在哪個按鈕都不算，也不拿走焦點。 */
  const ignoreSecondPress = (event: MouseEvent) => {
    if (event.detail < 2) fresh.current = false;
    else if (fresh.current) {
      event.preventDefault();
      event.stopPropagation();
    }
  };
  const toggle = () => {
    const focused = document.activeElement;
    flushSync(onToggle);
    // 焦點在被收起來的裡面：移到小箭頭，鍵盤才不會從頭開始。
    if (focused && !focused.isConnected) focusOn(arrowId(row.address));
  };
  return (
    <TreeLines
      lines={lines}
      center={center}
      expandable={expandable}
      className="group"
      onMouseDownCapture={ignoreSecondPress}
      onClickCapture={ignoreSecondPress}
    >
      <NavItem
        variant="entry"
        icon={<AgentIcon agent={row.agent} tool={row.tool} />}
        label={
          oneLine ? (
            <span className="font-normal">
              <RowName row={row} />
            </span>
          ) : (
            <RowName row={row} />
          )
        }
        // 沒有 `step` 時，名稱就是程式名稱，不必再寫一次。
        title={oneLine && row.step ? `${name} · ${step}` : name}
        badge={
          oneLine ? (
            <>
              {" "}
              <span className="ml-auto flex shrink-0 items-center gap-1.5">{marks}</span>
              {row.step && <span className="sr-only"> {step}</span>}
              {openedBy}
            </>
          ) : (
            marks
          )
        }
        detail={
          oneLine ? undefined : (
            <DoingLine row={row} shown={progress && <RowProgress progress={progress} inherit={needsUser(row)} />} className="flex-1">
              {openedBy}
            </DoingLine>
          )
        }
        active={row.address === selected}
        className="pl-4"
        asChild
      >
        <button id={rowId(row.address)} type="button" onClick={onSelect} />
      </NavItem>
      {expandable && (
        <Button
          ref={handBack}
          id={arrowId(row.address)}
          type="button"
          variant="subtle"
          size="icon-xs"
          aria-expanded={!collapsed}
          aria-label={t(collapsed ? "column.expand" : "column.collapse").replace("{address}", row.address)}
          // 用滑鼠按時不拿走焦點：使用者可能正在終端機裡打字。
          onMouseDown={(event) => event.preventDefault()}
          onClick={toggle}
          className="absolute right-[26px] h-[18px] w-[18px] group-has-data-[close=asking]:invisible"
          style={{ top: center - 9 }}
        >
          {collapsed ? <ChevronRight aria-hidden="true" className="h-3.5 w-3.5" /> : <ChevronDown aria-hidden="true" className="h-3.5 w-3.5" />}
        </Button>
      )}
      {/* 展開時也取消「關閉？」：它在的時候小箭頭是隱藏的，焦點移不過去。 */}
      <CloseButton resetKey={`${selected} ${collapsed}`} overlay={center} row={row} onClosed={onClosed} />
    </TreeLines>
  );
}

/** 收起來時代替底下那些列的一行：收起幾個，其中幾個要使用者處理。按下就展開。 */
export function CollapsedRow({ item, onExpand }: { item: CollapsedItem; onExpand: () => void }) {
  const { t } = useI18n();
  const { opener, count, waiting, failed, lines } = item;
  const handBack = useHandBackFocus(opener);
  const parts: [string, number][] = [["column.collapsed", count], ["column.collapsedWaiting", waiting], ["column.collapsedFailed", failed]];
  const text = parts.filter(([, n]) => n > 0).map(([key, n]) => t(key).replace("{n}", String(n))).join(" · ");
  const expand = () => {
    flushSync(onExpand);
    focusOn(arrowId(opener));
  };
  return (
    <TreeLines lines={lines} center={CENTER.oneLine}>
      <NavItem
        variant="entry"
        label={<StatusText tone={waiting ? "warning" : failed ? "destructive" : "neutral"}>{text}</StatusText>}
        title={text}
        badge={<OpenedBy address={opener} />}
        // 比圖示多 2px：文字的左緣沒有圖示那樣的留白。
        className="pl-[18px]"
        asChild
      >
        <button ref={handBack} type="button" aria-expanded={false} onClick={expand} />
      </NavItem>
    </TreeLines>
  );
}
