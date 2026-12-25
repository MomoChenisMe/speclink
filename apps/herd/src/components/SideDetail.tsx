import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { flushSync } from "react-dom";
import { Maximize2 } from "lucide-react";
import {
  Button,
  Callout,
  Card,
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
import { herd, type Project, type Row } from "../herdState";
import { linksTo } from "../links";
import { workRules } from "../panelRules";
import { useShowError } from "../showError";
import type { WorkHandle } from "../work";
import { ChangePage } from "../views/ChangePage";
import { Gone } from "../views/DetailPage";
import { DiscussionPage } from "../views/DiscussionPage";
import { LookupButton, LookupPanel } from "./LookupPanel";
import { useDocumentProps } from "./OpenDocument";
import { RevertChange } from "./RevertChange";
import { SendSelection, type GiveText } from "./SendSelection";
import { WorkBar } from "./WorkBar";

type Kind = Marked["kind"];

/** 終端機的 80 欄（一欄最寬 8.5px），加上兩張卡的邊、終端機的內距與捲軸。 */
const TERMINAL_WIDTH = 736;
/** 占主區的一部分；終端機放不下 80 欄時先讓出寬度，但不會比最窄的更窄。 */
const width = (least: number, share: string, most: number) =>
  ({ minWidth: least, width: `min(${share}, ${most}px)`, maxWidth: `calc(100% - ${TERMINAL_WIDTH}px)` }) satisfies CSSProperties;
const WIDTH = { change: width(420, "44%", 640), discussion: width(380, "36%", 560) };

/** `area` 是終端機與右欄合起來的地方；回傳放不放得下終端機加上右欄。藏起來的時候量不到，沿用上一次的。 */
export function useRoom(area: HTMLElement | null): Record<Kind, boolean> {
  const [room, setRoom] = useState({ change: false, discussion: false });
  useLayoutEffect(() => {
    if (!area) return;
    const measure = () => {
      const width = area.clientWidth;
      if (width === 0) return;
      const fits = (kind: Kind) => width >= TERMINAL_WIDTH + WIDTH[kind].minWidth;
      const next = { change: fits("change"), discussion: fits("discussion") };
      setRoom((now) => (now.change === next.change && now.discussion === next.discussion ? now : next));
    };
    measure();
    const resized = new ResizeObserver(measure);
    resized.observe(area);
    return () => resized.disconnect();
  }, [area]);
  return room;
}

/** 換成別的時，最多等這麼久才換掉上一份。 */
const SWITCH_WITHIN_MS = 800;

export interface SideDetailProps {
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
  const { about, row, project, list, work, onTools, onOpen, onGive } = props;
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
    // 按下的那一顆已經藏起來了。打開清單時，焦點已經在搜尋框。
    const isPlaced = box.current!.contains(document.activeElement) && !document.activeElement!.closest("[hidden]");
    const toggles = [...box.current!.querySelectorAll<HTMLElement>("[data-lookup-toggle]")];
    if (!isPlaced) toggles.find((one) => !one.closest("[hidden]"))?.focus();
  };

  const now = { key, pane: <Pane {...props} {...reading} onLoaded={() => setLoaded(key)} onLookUp={toggleLookup} /> };
  if (loaded === key) last.current = now;
  const previous = last.current?.key === key ? null : last.current;
  return (
    <div ref={box} style={WIDTH[about.kind]} className="my-2 mr-2 flex shrink-0">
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
    </div>
  );
}

type PaneProps = SideDetailProps & ReturnType<typeof useBoard> & { onLoaded: () => void; onLookUp: () => void };

function Pane(props: PaneProps) {
  const { about, row, project, connected, list, work, startIn, docs, onOpen, onClose, onGive, data, problem, reads, refresh, onLoaded, onLookUp } = props;
  const { kind, name } = about;
  const { t } = useI18n();
  const showError = useShowError();
  const documents = useDocumentProps(project.path, reads);
  const [slot, setSlot] = useState<HTMLDivElement | null>(null);
  const area = useRef<HTMLDivElement>(null);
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
    <Card
      role="region"
      aria-label={t("side.label").replace("{name}", name)}
      data-side-detail
      size="nested"
      className="flex min-w-0 flex-1 flex-col overflow-hidden"
    >
      <div
        data-tauri-drag-region="deep"
        className="flex h-10 shrink-0 select-none items-center gap-2 border-b border-border px-3"
      >
        <h2 title={name} className="truncate font-mono text-[13px] font-semibold">
          {name}
        </h2>
        <CopyButton value={name} label={t(kind === "change" ? "common.copyName" : "discussion.copySlug")} />
        {pill && <StatusPill tone={pill.tone}>{t(pill.labelKey)}</StatusPill>}
        <DetailActionsSlot ref={setSlot} className="ml-auto pr-0" />
        <LookupButton isOpen={false} onToggle={onLookUp} />
        {isFound && (
          <Button
            type="button"
            variant="subtle"
            size="icon-sm"
            className="shrink-0"
            aria-label={t("side.expand")}
            title={t("side.expand")}
            disabled={!connected}
            onClick={() => onOpen(about)}
          >
            <Maximize2 aria-hidden="true" className="h-4 w-4" />
          </Button>
        )}
      </div>
      {problem && (
        <Callout role="alert" tone="warning" title={t("board.unreadable")} className="m-3 mb-0">
          {t(problem)}
        </Callout>
      )}
      <div ref={area} className="relative min-h-0 flex-1" {...linksTo((url) => void herd.openUrl(url).catch(showError))}>
        <DetailActionsSlotProvider value={slot}>{content()}</DetailActionsSlotProvider>
        {doc && <SendSelection area={area} about={about} project={project.path} address={row.address} onGive={onGive} />}
      </div>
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
    </Card>
  );
}
