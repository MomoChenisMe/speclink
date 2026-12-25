import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { Archive, FileText, Maximize2, MessagesSquare } from "lucide-react";
import {
  Button,
  Callout,
  Card,
  changeStage,
  cn,
  CopyButton,
  DetailActionsSlot,
  DetailActionsSlotProvider,
  discussionStatusPill,
  EmptyState,
  STAGE_PILL_TONE,
  StatusPill,
  useI18n,
} from "@speclink/ui";

import type { AgentList } from "../agents";
import type { StartIn } from "../appSettings";
import { useBoard } from "../board";
import { firstChangeDoc, firstDiscussionDoc, implementer, type Detail, type ShownDocs } from "../detail";
import { herd, type Project, type Row } from "../herdState";
import { linksTo } from "../links";
import { workRules } from "../panelRules";
import { useShowError } from "../showError";
import type { WorkHandle } from "../work";
import { ChangePage } from "../views/ChangePage";
import { useDocumentProps } from "../views/DetailPage";
import { DiscussionPage } from "../views/DiscussionPage";
import { RevertChange } from "./RevertChange";
import { SendSelection, type GiveText } from "./SendSelection";
import { WorkBar } from "./WorkBar";

type Kind = Detail["kind"];

/** 終端機的 80 欄（一欄最寬 8.5px），加上兩張卡的邊、終端機的內距與捲軸。右欄寬度裡的 736px 就是它。 */
const TERMINAL_WIDTH = 736;
/** 右欄最窄要這麼寬。 */
const NARROWEST: Record<Kind, number> = { change: 420, discussion: 380 };
/** 占主區的一部分；終端機放不下 80 欄時先讓出寬度，但不會比最窄的更窄。 */
const WIDTH: Record<Kind, string> = {
  change: "w-[clamp(420px,min(44%,calc(100%-736px)),640px)]",
  discussion: "w-[clamp(380px,min(36%,calc(100%-736px)),560px)]",
};

/** `area` 是終端機與右欄合起來的地方；回傳放不放得下終端機加上右欄。藏起來的時候量不到，沿用上一次的。 */
export function useRoom(area: HTMLElement | null): Record<Kind, boolean> {
  const [room, setRoom] = useState({ change: false, discussion: false });
  useLayoutEffect(() => {
    if (!area) return;
    const measure = () => {
      const width = area.clientWidth;
      if (width === 0) return;
      const fits = (kind: Kind) => width >= TERMINAL_WIDTH + NARROWEST[kind];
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
  about: Detail;
  /** 終端機裡的 agent。 */
  row: Row;
  project: Project;
  connected: boolean;
  list: AgentList | null;
  work: WorkHandle;
  startIn: StartIn;
  docs: ShownDocs;
  /** 以整頁顯示。 */
  onOpen: (detail: Detail) => void;
  onClose: () => void;
  /** 把選到的文字放進終端機。 */
  onGive: GiveText;
}

/** 終端機右邊的一欄：agent 正在做的變更或討論。換成別的時，讀完之前先留著上一份。 */
export function SideDetail(props: SideDetailProps) {
  const { about, project } = props;
  const key = JSON.stringify([project.path, about.kind, about.name]);
  const reading = useBoard(project.path, 0);
  const [loaded, setLoaded] = useState<string | null>(null);
  const last = useRef<{ key: string; pane: ReactNode } | null>(null);
  useEffect(() => {
    const timer = setTimeout(() => setLoaded(key), SWITCH_WITHIN_MS);
    return () => clearTimeout(timer);
  }, [key]);

  const now = { key, pane: <Pane {...props} {...reading} onLoaded={() => setLoaded(key)} /> };
  if (loaded === key) last.current = now;
  const previous = last.current?.key === key ? null : last.current;
  return (
    <div className={cn("my-2 mr-2 flex shrink-0", WIDTH[about.kind])}>
      {(previous ? [previous, now] : [now]).map((one) => (
        // 上一份只給人看：它的按鈕會動到別的變更。
        <div key={one.key} hidden={previous !== null && one === now} inert={one === previous} className="flex min-w-0 flex-1">
          {one.pane}
        </div>
      ))}
    </div>
  );
}

type PaneProps = SideDetailProps & ReturnType<typeof useBoard> & { onLoaded: () => void };

function Pane(props: PaneProps) {
  const { about, row, project, connected, list, work, startIn, docs, onOpen, onClose, onGive, data, problem, reads, refresh, onLoaded } = props;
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
    if (isArchived) {
      return (
        <EmptyState
          icon={Archive}
          title={t("detail.archived").replace("{name}", name)}
          action={
            <Button type="button" onClick={onClose}>
              {t("side.hide")}
            </Button>
          }
          className="h-full"
        />
      );
    }
    return (
      <EmptyState
        icon={kind === "change" ? FileText : MessagesSquare}
        title={t(`side.none.${kind}`).replace("{name}", name)}
        description={t(`side.none.${kind}Desc`)}
        className="h-full"
      />
    );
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
        <CopyButton value={name} label={t("common.copyName")} />
        {pill && <StatusPill tone={pill.tone}>{t(pill.labelKey)}</StatusPill>}
        <DetailActionsSlot ref={setSlot} className="ml-auto pr-0" />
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
        {doc && <SendSelection area={area} about={about} tab={doc.tab} project={project.path} address={row.address} onGive={onGive} />}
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
