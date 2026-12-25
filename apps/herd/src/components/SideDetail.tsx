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
import { workRules } from "../panelRules";
import { sideWidth } from "../sideWidth";
import type { WorkHandle } from "../work";
import { ChangePage } from "../views/ChangePage";
import { Gone } from "../views/DetailPage";
import { DiscussionPage } from "../views/DiscussionPage";
import { LookupButton, LookupPanel } from "./LookupPanel";
import { useDocumentProps } from "./OpenDocument";
import { RevertChange } from "./RevertChange";
import type { GiveText } from "./SendSelection";
import { SideContent, SideFrame } from "./SideFrame";
import { SideResizer } from "./SideResizer";
import { WorkBar } from "./WorkBar";

/** 量 `area` 的寬度，改變時再量一次。 */
function useMeasured(area: HTMLElement | null, onWidth: (width: number) => void) {
  useLayoutEffect(() => {
    if (!area) return;
    const measure = () => onWidth(area.clientWidth);
    measure();
    const resized = new ResizeObserver(measure);
    resized.observe(area);
    return () => resized.disconnect();
  }, [area]);
}

/** `area` 和終端機與右欄合起來一樣寬；回傳放不放得下終端機加上右欄。 */
export function useRoom(area: HTMLElement | null): boolean {
  const [hasRoom, setHasRoom] = useState(false);
  // 變更與討論最窄都一樣寬，拖過多寬也不影響。
  useMeasured(area, (width) => setHasRoom(sideWidth(width, "change", null) !== null));
  return hasRoom;
}

interface SideColumnProps {
  /** 和終端機與右欄合起來一樣寬，而且一直看得到。 */
  area: HTMLElement | null;
  kind: Marked["kind"];
  /** 使用者拖過的寬度；沒拖過時是 null。 */
  dragged: number | null;
  onDragged: (width: number | null) => void;
  /** 開始拖與拖完。拖的時候右欄跟著游標，終端機不重新排版。 */
  onHold: (isHeld: boolean) => void;
  boxRef: Ref<HTMLDivElement>;
  children: ReactNode;
}

/** 右欄的寬度與分隔線。拖的時候只有這一層重畫，裡面的文件不重畫。 */
function SideColumn({ area, kind, dragged, onDragged, onHold, boxRef, children }: SideColumnProps) {
  // 第一次畫就要是對的寬度：終端機緊接著就會量自己有多大，晚一步 agent 會多重畫一次。
  const [areaWidth, setAreaWidth] = useState(() => area?.clientWidth ?? 0);
  useMeasured(area, setAreaWidth);
  /** 正在拖的寬度；沒有在拖時是 null。 */
  const [live, setLive] = useState<number | null>(null);
  const isHeld = live !== null;
  useLayoutEffect(() => {
    if (!isHeld) return;
    onHold(true);
    // 拖到一半右欄不見了也算拖完。
    return () => onHold(false);
  }, [isHeld]);
  const size = sideWidth(areaWidth, kind, live ?? dragged);
  return (
    <div ref={boxRef} data-side-column style={{ width: size?.now }} className="relative flex shrink-0">
      {size && <SideResizer size={size} onDrag={setLive} onChange={onDragged} />}
      {children}
    </div>
  );
}

/** 換成別的時，最多等這麼久才換掉上一份。 */
const SWITCH_WITHIN_MS = 800;

export interface SideDetailProps extends Pick<SideColumnProps, "area" | "dragged" | "onDragged" | "onHold"> {
  /** `row` 標記的變更或討論。 */
  about: Marked;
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
  /** 以整頁顯示。 */
  onOpen: (detail: Detail) => void;
  onClose: () => void;
  /** 把選到的文字放進終端機。 */
  onGive: GiveText;
}

/** 終端機右邊的一欄：agent 正在做的變更或討論，或「查規格和手冊」。換成別的時，讀完之前先留著上一份。 */
export function SideDetail(props: SideDetailProps) {
  const { about, row, project, list, work, onTools, onOpen, onGive, area, dragged, onDragged, onHold } = props;
  const key = JSON.stringify([project.path, about.kind, about.name]);
  const reading = useBoard(project.path, 0);
  const [loaded, setLoaded] = useState<string | null>(null);
  const last = useRef<{ key: string; pane: ReactNode } | null>(null);
  useEffect(() => {
    const timer = setTimeout(() => setLoaded(key), SWITCH_WITHIN_MS);
    return () => clearTimeout(timer);
  }, [key]);

  const { data, reads } = reading;
  const lookup = props.lookups(row.address);
  const box = useRef<HTMLDivElement>(null);
  const toggleLookup = () => {
    flushSync(() => lookup.change({ isOpen: !lookup.isOpen }));
    // 按下的那一顆已經藏起來了：清單打開時接著打字搜尋，其他時候換到看得見的那一顆。
    const isShown = (one: HTMLElement) => !one.closest("[hidden]");
    const [toggle, search] = ["[data-lookup-toggle]", "[data-lookup-list] input"].map((which) =>
      [...box.current!.querySelectorAll<HTMLElement>(which)].find(isShown),
    );
    (search ?? toggle)?.focus();
  };

  const now = { key, pane: <Pane {...props} {...reading} onLoaded={() => setLoaded(key)} onLookUp={toggleLookup} /> };
  if (loaded === key) last.current = now;
  const previous = last.current?.key === key ? null : last.current;
  return (
    <SideColumn {...{ area, dragged, onDragged, onHold }} kind={about.kind} boxRef={box}>
      {(previous ? [previous, now] : [now]).map((one) => (
        // 查規格時只藏起來，回來時停在原本的位置。上一份只給人看：它的按鈕會動到別的變更。
        <div
          key={one.key}
          hidden={lookup.isOpen || (previous !== null && one === now)}
          inert={lookup.isOpen || one === previous}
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
          writing={{ project, rules: data && workRules(data, project, list, work.coming(project.path)), list, work, onTools }}
          onToggle={toggleLookup}
          onOpen={onOpen}
          onGive={onGive}
        />
      )}
    </SideColumn>
  );
}

type PaneProps = SideDetailProps & ReturnType<typeof useBoard> & { onLoaded: () => void; onLookUp: () => void };

function Pane(props: PaneProps) {
  const { about, row, project, connected, list, work, startIn, docs, onOpen, onClose, onGive, data, problem, reads, refresh, onLoaded, onLookUp } = props;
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
  /** 還沒有記錄的討論也看得到做完接什麼。 */
  const talk = kind === "discussion" && !isArchived ? (discussion ?? { slug: name, topic: "", status: "open" }) : undefined;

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
    return <Gone about={about} isArchived={Boolean(isArchived)} isMarked leave={t("side.hide")} onLeave={onClose} />;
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
      {data && (change || talk) && (
        <WorkBar
          row={row}
          project={project}
          connected={connected}
          item={change ? { change } : { discussion: talk! }}
          rules={workRules(data, project, list, work.coming(project.path))}
          work={work}
          startIn={startIn}
        />
      )}
      <RevertChange project={project.path} change={reverting} onClose={() => setReverting(null)} refresh={refresh} />
    </SideFrame>
  );
}
