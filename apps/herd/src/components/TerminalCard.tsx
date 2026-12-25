import { useEffect, useImperativeHandle, useLayoutEffect, useRef, useState, type Ref } from "react";
import { ChevronLeft, CircleStop, FolderOpen, PanelRightClose, PanelRightOpen } from "lucide-react";
import { Button, Callout, Card, cn, CopyButton, useI18n } from "@speclink/ui";

import type { ViewMode } from "../board";
import { DROP_OUTLINE, dropZone, explainRefused } from "../dropZone";
import { herd, INTERRUPT_NOTE, type Connection, type Refused, type Row } from "../herdState";
import { openFolderLabel } from "../openFolder";
import { useShowError } from "../showError";
import { CloseButton } from "./CloseButton";
import { StartButton } from "./ConnectionNotice";
import { NoteTitle } from "./NoteTitle";
import type { GiveText } from "./SendSelection";
import { TerminalView, type DropImages } from "./TerminalView";
import { RowState, RowTitle, stepText } from "./TerminalRow";
import { WorkMenu } from "./WorkMenu";

/** 返回的按鈕寫什麼，與它的名稱。 */
const BACK_TO = {
  cards: { label: "roadmap.view.cards", name: "detail.toBoard" },
  roadmap: { label: "roadmap.view.roadmap", name: "detail.toRoadmap" },
  checks: { label: "checks.title", name: "detail.toChecks" },
  agents: { label: "project.agents", name: "detail.toAgents" },
};

/** 看多久算看過。 */
const SEEN_AFTER_MS = 1000;

export interface TerminalCardProps {
  /** 主區要顯示的終端機；null 時整張卡收起來，但留著各個終端機的連線。 */
  row: Row | null;
  /** 它所在的專案。 */
  project: string | null;
  /** 保持連線的終端機編號。 */
  kept: string[];
  connection: Connection;
  /** Speclink Herd 是使用者正在操作的視窗。 */
  focused: boolean;
  /** 使用者點左欄的次數。 */
  picks: number;
  onEnded: (address: string) => void;
  onClosed: (row: Row, reopens: boolean) => void;
  /** 關閉按鈕；快捷鍵按的是同一個。 */
  closeRef: Ref<HTMLButtonElement>;
  /** 按返回會看到專案的哪一種畫面：「變更」頁的一種看法，或 agent 的清單。 */
  backTo: ViewMode | "agents";
  onBack: () => void;
  /** 右欄：在顯示哪一個、開著沒有；沒有東西可以顯示時是 null。 */
  side: { name: string; isOpen: boolean; disabled: boolean; onToggle: () => void } | null;
  /** 正在拖右欄的寬度：終端機維持開始拖時的寬度，放開後才重新填滿。 */
  held: boolean;
  /** 正拖著東西經過這張卡。 */
  dropping: boolean;
  /** 把拖進來的檔案當成圖片，貼進正在顯示的終端機。 */
  dropRef: Ref<DropImages>;
  /** 把右欄的文字放進正在顯示的終端機。 */
  giveRef: Ref<GiveText>;
}

interface Problem {
  address: string;
  reason: string;
  /** 中斷的結果，只在 agent 還在工作時才成立。 */
  whileWorking?: boolean;
  /** 拖進來沒有貼成的，`reason` 說明的就是它們；關掉說明就跟著忘記。 */
  refused?: Refused[];
}

/** 終端機卡：上方是身分、在做的事與動作，下面是終端機。 */
export function TerminalCard(props: TerminalCardProps) {
  const { row, project, kept, connection, focused, picks, onEnded, onClosed, closeRef, backTo, onBack, side, held, dropping, dropRef, giveRef } = props;
  const { t } = useI18n();
  const showError = useShowError();
  const [problem, setProblem] = useState<Problem | null>(null);
  const [interrupting, setInterrupting] = useState<string[]>([]);
  const connected = connection.state === "connected";
  const address = row?.address;

  const reportProblem = (where: string, reason: string) => setProblem({ address: where, reason });
  const changeRefused = (where: string, change: (listed: Refused[]) => Refused[]) =>
    setProblem((now) => {
      const mine = now?.address === where ? now : null;
      const refused = change(mine?.refused ?? []);
      if (refused.length > 0) return { address: where, reason: explainRefused(refused, t), refused };
      return mine ? null : now;
    });
  if (problem?.whileWorking && problem.address === address && row?.state !== "working") setProblem(null);

  const unseen = connected && focused && row?.state === "done" && !row.seen;
  useEffect(() => {
    if (!unseen || !address) return;
    // 記不下來時左欄維持綠色，不必打斷使用者。
    const timer = setTimeout(() => void herd.markSeen(address).catch(() => {}), SEEN_AFTER_MS);
    return () => clearTimeout(timer);
  }, [unseen, address]);

  const screens = useRef<HTMLDivElement>(null);
  const [heldWidth, setHeldWidth] = useState<number>();
  useLayoutEffect(() => setHeldWidth(held ? screens.current!.clientWidth : undefined), [held]);

  const pasteText = useRef<(text: string) => string | null>(null);
  useImperativeHandle(giveRef, () => (to, text) => {
    // 查出處的時候，使用者可能已經換到別的終端機，agent 也可能開始問問題。
    if (to !== address) return t("side.send.moved").replace("{address}", to);
    if (row?.state === "blocked") return t("side.send.blocked").replace("{address}", to);
    const refused = connected ? pasteText.current!(text) : "side.send.offline";
    return refused && t(refused);
  });

  const interrupt = async (where: string) => {
    setProblem(null);
    setInterrupting((now) => [...now, where]);
    try {
      const reason = INTERRUPT_NOTE[await herd.interrupt(where)];
      if (reason) setProblem({ address: where, reason, whileWorking: true });
    } catch (reason) {
      reportProblem(where, String(reason));
    } finally {
      setInterrupting((now) => now.filter((one) => one !== where));
    }
  };

  const openFolder = openFolderLabel(t);
  const sideLabel = side && t(side.isOpen ? "side.close" : "side.open").replace("{name}", side.name);
  const SideIcon = side?.isOpen ? PanelRightClose : PanelRightOpen;
  return (
    <Card
      {...dropZone("terminal")}
      size="nested"
      hidden={!row}
      className={cn("relative m-2 flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden", dropping && DROP_OUTLINE)}
    >
      {row && (
        <div
          data-tauri-drag-region="deep"
          className="@container flex h-10 shrink-0 select-none items-center gap-2 border-b border-border px-3"
        >
          {/* 停用的按鈕收不到滑鼠，提示寫在外層。 */}
          <span title={t(connected ? BACK_TO[backTo].name : "side.offline")} className="flex shrink-0">
            <Button type="button" variant="outline" size="sm" aria-label={t(BACK_TO[backTo].name)} disabled={!connected} onClick={onBack}>
              <ChevronLeft aria-hidden="true" className="h-3.5 w-3.5" />
              {t(BACK_TO[backTo].label)}
            </Button>
          </span>
          <RowTitle row={row} />
          {/* 換終端機時重新開始，不沿用上一個的「已複製」。 */}
          <CopyButton key={row.address} value={row.address} label={t("terminal.copyAddress")} />
          {project && row.agent !== "terminal" && (
            <WorkMenu key={project} project={project} row={row} disabled={!connected} />
          )}
          {/* 只用剩下的寬度：訊息再長，名稱也不會跟著被截短。放不下時資料夾先縮，旁邊開著右欄時不顯示。 */}
          <span title={stepText(row, t)} className="grow basis-24 truncate">
            {stepText(row, t)}
          </span>
          <span title={row.folder} className="max-w-[40%] shrink-3 truncate text-xs text-muted-foreground @max-[760px]:hidden">
            {row.folder}
          </span>
          <Button
            type="button"
            variant="outline"
            size="sm"
            title={t("terminal.interrupt")}
            disabled={!connected || row.state !== "working" || interrupting.includes(row.address)}
            onClick={() => void interrupt(row.address)}
          >
            <CircleStop aria-hidden="true" className="h-3.5 w-3.5" />
            <span className="@max-[640px]:sr-only">{t("terminal.interrupt")}</span>
          </Button>
          <Button
            type="button"
            variant="subtle"
            size="icon-sm"
            className="shrink-0"
            aria-label={openFolder}
            title={openFolder}
            onClick={() => void herd.openFolder(row.folder).catch(showError)}
          >
            <FolderOpen aria-hidden="true" className="h-4 w-4" />
          </Button>
          {side && sideLabel && (
            <Button
              type="button"
              variant="subtle"
              size="icon-sm"
              className="shrink-0"
              aria-label={sideLabel}
              title={sideLabel}
              disabled={side.disabled}
              onClick={side.onToggle}
            >
              <SideIcon aria-hidden="true" className="h-4 w-4" />
            </Button>
          )}
          <RowState row={row} />
          {/* 換終端機時重新開始，不沿用上一個的「關閉？」。 */}
          <CloseButton
            key={`close ${row.address}`}
            ref={closeRef}
            row={row}
            shortcut="close"
            disabled={!connected}
            onClosed={(reopens) => onClosed(row, reopens)}
          />
        </div>
      )}
      <div ref={screens} data-terminal-screens style={{ width: heldWidth }} className="relative min-h-0 flex-1">
        {kept.map((one) => (
          <TerminalView
            key={one}
            address={one}
            shown={one === address}
            focused={focused}
            picks={picks}
            offline={
              connection.state === "notRunning" && (
                <>
                  <p>{t("hc.notRunning")}</p>
                  <StartButton />
                </>
              )
            }
            dropRef={one === address ? dropRef : undefined}
            textRef={one === address ? pasteText : undefined}
            onProblem={reportProblem}
            onRefused={changeRefused}
            onEnded={onEnded}
          />
        ))}
      </div>
      {problem && problem.address === address && (
        <Callout
          role="alert"
          tone="warning"
          className="mx-2 mb-2 mt-0 shrink-0"
          title={<NoteTitle onClose={() => setProblem(null)}>{t(problem.reason)}</NoteTitle>}
        />
      )}
    </Card>
  );
}
