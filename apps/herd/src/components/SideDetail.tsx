import { useEffect, useLayoutEffect, useRef, useState, type ReactNode, type Ref } from "react";
import { flushSync } from "react-dom";
import { Maximize2 } from "lucide-react";
import {
  Button,
  Callout,
  changeStage,
  CopyButton,
  DetailActionsSlot,
  DetailActionsSlotProvider,
  discussionStatusPill,
  STAGE_PILL_TONE,
  StatusPill,
  useI18n,
} from "@speclink/ui";

import type { AgentList } from "../agents";
import type { StartIn } from "../appSettings";
import { useBoard } from "../board";
import { firstChangeDoc, firstDiscussionDoc, implementer, type Detail, type Lookups, type Marked, type ShownDocs } from "../detail";
import type { Project, Row } from "../herdState";
import { isFocusNowhere } from "../landing";
import { useMeasured } from "../measured";
import { isOnScreen } from "../onScreen";
import { startupLeft, workRules, type WorkRules } from "../panelRules";
import type { SideBoardState } from "../sideBoard";
import { hasRoomFor, sideWidth } from "../sideWidth";
import type { OpenSkills } from "../skillPicker";
import type { WorkHandle } from "../work";
import { ChangePage } from "../views/ChangePage";
import { Gone } from "../views/DetailPage";
import { DiscussionPage } from "../views/DiscussionPage";
import { BackButton } from "./BackButton";
import { LookupButton, LookupPanel } from "./LookupPanel";
import { useDocumentProps } from "./OpenDocument";
import { RevertChange } from "./RevertChange";
import type { GiveText } from "./SendSelection";
import { SideBoard } from "./SideBoard";
import { SideContent, SideFrame } from "./SideFrame";
import { SideResizer } from "./SideResizer";
import { WorkBar } from "./WorkBar";

/** `area` 和終端機與右欄合起來一樣寬；回傳放不放得下終端機加上右欄。 */
export function useRoom(area: HTMLElement | null): boolean {
  const [hasRoom, setHasRoom] = useState(false);
  useMeasured(area, ({ clientWidth }) => setHasRoom(hasRoomFor(clientWidth)));
  return hasRoom;
}

/** 右欄多寬，由主區決定。 */
export interface SideColumnWidth {
  /** 和終端機與右欄合起來一樣寬，而且一直看得到。 */
  area: HTMLElement | null;
  /** 使用者決定的寬度；還沒決定過時是 null。 */
  chosen: number | null;
  onChoose: (width: number | null) => void;
  /** 開始拖與拖完。拖的時候右欄跟著游標，終端機不重新排版。 */
  onResizing: (isResizing: boolean) => void;
}

interface SideColumnProps extends SideColumnWidth {
  kind: Marked["kind"];
  boxRef: Ref<HTMLDivElement>;
  children: ReactNode;
}

/** 右欄的寬度與分隔線。拖的時候只有這一層重畫，裡面的文件不重畫。 */
function SideColumn({ area, chosen, onChoose, onResizing, kind, boxRef, children }: SideColumnProps) {
  // 第一次畫就要是對的寬度：終端機緊接著就會量自己有多大，晚一步 agent 會多重畫一次。
  const [areaWidth, setAreaWidth] = useState(() => area?.clientWidth ?? 0);
  useMeasured(area, ({ clientWidth }) => setAreaWidth(clientWidth));
  /** 正在拖的寬度；沒有在拖時是 null。 */
  const [dragged, setDragged] = useState<number | null>(null);
  const isResizing = dragged !== null;
  useLayoutEffect(() => {
    if (!isResizing) return;
    onResizing(true);
    // 拖到一半右欄不見了也算拖完。
    return () => onResizing(false);
  }, [isResizing]);
  const size = sideWidth(areaWidth, kind, dragged ?? chosen);
  return (
    <div ref={boxRef} data-side-column style={{ width: size?.now }} className="relative flex shrink-0">
      {size && <SideResizer size={size} onDrag={setDragged} onChange={onChoose} />}
      {children}
    </div>
  );
}

/** 換成別的時，最多等這麼久才換掉上一份。 */
const SWITCH_WITHIN_MS = 800;

export interface SideDetailProps {
  column: SideColumnWidth;
  /** `row` 標記的變更或討論；它還沒有標記時是 null，顯示看板清單。 */
  about: Marked | null;
  /** 看板清單停在哪裡。 */
  board: SideBoardState;
  /** 終端機裡的 agent。 */
  row: Row;
  project: Project;
  connected: boolean;
  list: AgentList | null;
  work: WorkHandle;
  startIn: StartIn;
  docs: ShownDocs;
  lookups: Lookups;
  /** 打開這個專案的「AI 工具」。 */
  onTools: () => void;
  onSkills: OpenSkills;
  /** 進入看板清單上的一個 agent。 */
  onEnter: (row: Row) => void;
  /** 以整頁顯示；null 是完整的看板。 */
  onOpen: (detail: Detail | null) => void;
  onClose: () => void;
  /** 把選到的文字放進終端機。 */
  onGive: GiveText;
}

/** 這麼多毫秒之後重畫一次，0 是不必：剛開好的 agent 到時候就能收工作，不會有別的資料改變。 */
function useRedrawIn(left: number) {
  const [drawn, redraw] = useState(0);
  const isWaiting = left > 0;
  useEffect(() => {
    if (!isWaiting) return;
    const timer = setTimeout(() => redraw(drawn + 1), left);
    return () => clearTimeout(timer);
  }, [isWaiting, drawn]);
}

/**
 * 終端機右邊的一欄：agent 正在做的變更或討論，還沒有標記時是看板清單與從那裡打開的一項；或「查規格和手冊」。
 * 換成別的時，讀完之前先留著上一份。
 */
export function SideDetail(props: SideDetailProps) {
  const { about, board, row, project, list, work, onTools, onOpen, onGive, column } = props;
  /** 正在看的一項；null 是看板清單。 */
  const item = about ?? board.picked(row.address);
  const keyOf = (one: Marked | null) => JSON.stringify([project.path, one?.kind, one?.name]);
  const key = keyOf(item);
  const reading = useBoard(project.path, 0);
  const [loaded, setLoaded] = useState<string | null>(null);
  const last = useRef<{ key: string; pane: ReactNode } | null>(null);
  useEffect(() => {
    const timer = setTimeout(() => setLoaded(key), SWITCH_WITHIN_MS);
    return () => clearTimeout(timer);
  }, [key]);

  const { data, problem, reads } = reading;
  const rules = data && workRules(data, project, list, work.coming(project.path), row);
  useRedrawIn(startupLeft(row));
  const lookup = props.lookups(row.address);
  const box = useRef<HTMLDivElement>(null);
  const toggleLookup = () => {
    flushSync(() => lookup.change({ isOpen: !lookup.isOpen }));
    // 按下的那一顆已經藏起來了：清單打開時接著打字搜尋，其他時候換到看得見的那一顆。
    const [toggle, search] = ["[data-lookup-toggle]", "[data-lookup-list] input"].map((which) =>
      [...box.current!.querySelectorAll<HTMLElement>(which)].find(isOnScreen),
    );
    (search ?? toggle)?.focus();
  };

  const goBack = (to: Marked) => {
    flushSync(() => board.pick(row.address, undefined));
    const cards = [...box.current!.querySelectorAll<HTMLElement>("[data-side-board] :is([data-change], [data-discussion])")];
    const card = cards.find(({ dataset }) => (to.kind === "change" ? dataset.change : dataset.discussion) === to.name);
    card?.querySelector<HTMLElement>("[data-name]")!.focus({ preventScroll: true });
  };

  const shared = { ...props, ...reading, rules, onLookUp: toggleLookup };
  const listing = {
    key: keyOf(null),
    pane: <SideBoard {...shared} state={board} onPick={(one) => board.pick(row.address, one)} onExpand={() => onOpen(null)} />,
  };
  const now = item
    ? { key, pane: <Pane {...shared} about={item} onLoaded={() => setLoaded(key)} onBack={about ? undefined : () => goBack(item)} /> }
    : listing;
  // 清單的資料就是這裡讀的，不必等。
  if (item ? loaded === key : data !== null || problem !== null) last.current = now;
  const previous = last.current?.key === key ? null : last.current;
  /** 打開一項時清單藏在後面，回來時停在原本的位置。它排最前面：在頁面上移動會讓它忘記捲到哪裡。 */
  const layers = new Map([...(about ? [] : [listing]), ...(previous ? [previous] : []), now].map((one) => [one.key, one]));
  const visible = previous?.key ?? key;
  useEffect(() => {
    // 用鍵盤打開的，焦點跟著清單藏起來了：接到返回的按鈕。
    if (!about && item && visible === key && (isFocusNowhere() || !isOnScreen(document.activeElement))) {
      box.current!.querySelector<HTMLElement>("[data-side-back] button")!.focus();
    }
  }, [visible]);
  return (
    <SideColumn {...column} kind={about?.kind ?? "change"} boxRef={box}>
      {[...layers.values()].map((one) => (
        // 查規格時只藏起來，回來時停在原本的位置。上一份只給人看：它的按鈕會動到別的變更。
        <div
          key={one.key}
          hidden={lookup.isOpen || one.key !== visible}
          inert={lookup.isOpen || one.key !== key}
          className="flex min-w-0 flex-1"
        >
          {one.pane}
        </div>
      ))}
      {lookup.isOpen && (
        <LookupPanel
          key={`${project.path} ${row.address}`}
          lookup={lookup}
          row={row}
          reads={reads}
          archivedChanges={data?.archivedChanges ?? []}
          writing={{ project, rules, list, work, onTools }}
          onToggle={toggleLookup}
          onOpen={onOpen}
          onGive={onGive}
        />
      )}
    </SideColumn>
  );
}

interface PaneProps extends Omit<SideDetailProps, "about">, ReturnType<typeof useBoard> {
  about: Marked;
  rules: WorkRules | null;
  onLoaded: () => void;
  onLookUp: () => void;
  /** 回到看板清單；不是從那裡打開的沒有。 */
  onBack?: () => void;
}

function Pane(props: PaneProps) {
  const { about, row, project, connected, rules, work, startIn, docs, onOpen, onClose, onGive, onBack, data, problem, reads, refresh, onLoaded, onLookUp } = props;
  const { kind, name } = about;
  const { t } = useI18n();
  const documents = useDocumentProps(project.path, reads);
  const [slot, setSlot] = useState<HTMLDivElement | null>(null);
  const [reverting, setReverting] = useState<string | null>(null);
  const change = kind === "change" ? data?.changes.find((one) => one.name === name) : undefined;
  const discussion = kind === "discussion" ? data?.discussions.active.find(({ slug }) => slug === name) : undefined;
  const isFound = Boolean(change ?? discussion);
  const isArchived =
    kind === "change"
      ? data?.archivedChanges.some((one) => one.name === name)
      : data?.discussions.archived.some(({ slug }) => slug === name);
  /** agent 標記的討論還沒有記錄時，也看得到做完接什麼。 */
  const unwritten = onBack ? undefined : ({ slug: name, topic: "", status: "open" } as const);
  const talk = kind === "discussion" && !isArchived ? (discussion ?? unwritten) : undefined;

  // 找到的由詳情頁說讀完了沒有。
  const isSettled = !isFound && (data !== null || problem !== null);
  useEffect(() => {
    if (isSettled) onLoaded();
  }, [isSettled]);

  const doc =
    (change && docs(row.address, about, firstChangeDoc(change, row.work.skill))) ??
    (discussion && docs(row.address, about, firstDiscussionDoc(discussion)));
  const shared = { ...documents, layout: "column" as const, onLoaded, ...doc };
  const content = () => {
    if (change && data) {
      return (
        <ChangePage
          change={change}
          board={data}
          worker={implementer(change, project.rows)}
          project={project}
          refresh={refresh}
          onRevert={setReverting}
          onOpen={onOpen}
          // 刪除之後看板會重讀，這裡就會說明它不在了。
          onHome={() => {}}
          shared={shared}
        />
      );
    }
    if (discussion && data) {
      return (
        <DiscussionPage
          discussion={discussion}
          board={data}
          project={project}
          onOpen={onOpen}
          shared={shared}
        />
      );
    }
    if (!data) return !problem && <p className="p-4 text-muted-foreground">{t("column.reading")}</p>;
    const leave = onBack ? { leave: t("detail.toBoard"), onLeave: onBack } : { leave: t("side.hide"), onLeave: onClose };
    return <Gone about={about} isArchived={Boolean(isArchived)} isMarked={!onBack} {...leave} />;
  };

  const pill = change
    ? { labelKey: `stage.${changeStage(change)}`, tone: STAGE_PILL_TONE[changeStage(change)] }
    : discussion && discussionStatusPill(discussion);
  return (
    <SideFrame
      label={t("side.label").replace("{name}", name)}
      divided={!doc}
      header={
        <>
          {onBack && (
            // 不佔位置的一層：返回鈕的寬度上限是照標題列算的。
            <span data-side-back className="contents">
              <BackButton label={t("roadmap.view.cards")} name={t("side.backToBoard")} onBack={onBack} />
            </span>
          )}
          <h2 title={name} className="truncate font-mono text-[13px] font-semibold">
            {name}
          </h2>
          <CopyButton value={name} label={t(kind === "change" ? "common.copyName" : "discussion.copySlug")} />
          {pill && <StatusPill tone={pill.tone}>{t(pill.labelKey)}</StatusPill>}
          <span className="ml-auto flex shrink-0 items-center gap-0.5">
            <LookupButton isOpen={false} onToggle={onLookUp} />
            <DetailActionsSlot ref={setSlot} className="pr-0" />
            {isFound && (
              <Button
                type="button"
                variant="subtle"
                size="icon-sm"
                aria-label={t("side.expand")}
                title={t("side.expand")}
                disabled={!connected}
                onClick={() => onOpen(about)}
              >
                <Maximize2 aria-hidden="true" className="h-4 w-4" />
              </Button>
            )}
          </span>
        </>
      }
    >
      {problem && (
        <Callout role="alert" tone="warning" title={t("board.unreadable")} className="m-3 mb-0">
          {t(problem)}
        </Callout>
      )}
      <SideContent about={doc ? about : null} project={project.path} address={row.address} onGive={onGive}>
        <DetailActionsSlotProvider value={slot}>{content()}</DetailActionsSlotProvider>
      </SideContent>
      {rules && (change || talk) && (
        <WorkBar
          row={onBack ? undefined : row}
          project={project}
          connected={connected}
          item={change ? { change } : { discussion: talk! }}
          rules={rules}
          work={work}
          startIn={startIn}
        />
      )}
      <RevertChange project={project.path} change={reverting} onClose={() => setReverting(null)} refresh={refresh} />
    </SideFrame>
  );
}
