import { useEffect, useState } from "react";
import { CircleStop, FolderOpen, X } from "lucide-react";
import { Button, Callout, Card, useI18n } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import { herd, type Connection, type Row } from "../herdState";
import { useShowError } from "../showError";
import { StartButton } from "./ConnectionNotice";
import { openFolderLabel } from "./ProjectColumn";
import { TerminalView } from "./TerminalView";
import { skillText } from "./TerminalRow";

/** 看多久算看過。 */
const SEEN_AFTER_MS = 1000;

export interface TerminalCardProps {
  /** 主區要顯示的終端機；null 時整張卡收起來，但留著各個終端機的連線。 */
  row: Row | null;
  /** 保持連線的終端機編號。 */
  kept: string[];
  connection: Connection;
  /** Speclink Herd 是使用者正在操作的視窗。 */
  focused: boolean;
  /** 使用者點左欄的次數。 */
  picks: number;
  onEnded: (address: string) => void;
}

/** 終端機卡：上方是身分、在做的事與動作，下面是終端機。 */
export function TerminalCard({ row, kept, connection, focused, picks, onEnded }: TerminalCardProps) {
  const { t } = useI18n();
  const showError = useShowError();
  /** `whileWorking` 是中斷的結果，只在 agent 還在工作時才成立。 */
  const [problem, setProblem] = useState<{ address: string; reason: string; whileWorking?: boolean } | null>(null);
  const [interrupting, setInterrupting] = useState<string[]>([]);
  const connected = connection.state === "connected";
  const address = row?.address;

  const reportProblem = (where: string, reason: string) => setProblem({ address: where, reason });
  if (problem?.whileWorking && problem.address === address && row?.state !== "working") setProblem(null);

  const unseen = connected && focused && row?.state === "done" && !row.seen;
  useEffect(() => {
    if (!unseen || !address) return;
    // 記不下來時左欄維持綠色，不必打斷使用者。
    const timer = setTimeout(() => void herd.markSeen(address).catch(() => {}), SEEN_AFTER_MS);
    return () => clearTimeout(timer);
  }, [unseen, address]);

  const interrupt = async (where: string) => {
    setProblem(null);
    setInterrupting((now) => [...now, where]);
    try {
      const outcome = await herd.interrupt(where);
      if (outcome === "stillWorking") setProblem({ address: where, reason: "terminal.stillWorking", whileWorking: true });
      if (outcome === "unknown") setProblem({ address: where, reason: "terminal.interruptUnknown", whileWorking: true });
    } catch (reason) {
      reportProblem(where, String(reason));
    } finally {
      setInterrupting((now) => now.filter((one) => one !== where));
    }
  };

  const openFolder = openFolderLabel(t);
  return (
    <Card size="nested" hidden={!row} className="m-2 flex min-h-0 flex-1 flex-col overflow-hidden">
      {row && (
        <div
          data-tauri-drag-region="deep"
          className="flex h-10 shrink-0 select-none items-center gap-2 border-b border-border pl-3 pr-1.5"
        >
          <AgentIcon agent={row.agent} />
          <span className="shrink-0 font-medium">{row.address}</span>
          {row.doing.kind === "speclink" ? (
            <>
              <span className="shrink-0">{skillText(row.doing.skill, t)}</span>
              <span title={row.doing.name} className="truncate font-mono text-xs">
                {row.doing.name}
              </span>
            </>
          ) : (
            <span title={row.doing.text} className="truncate">
              {row.doing.text}
            </span>
          )}
          <span title={row.folder} className="ml-auto max-w-[40%] shrink-0 truncate text-xs text-muted-foreground">
            {row.folder}
          </span>
          <Button
            type="button"
            variant="outline"
            size="sm"
            disabled={!connected || row.state !== "working" || interrupting.includes(row.address)}
            onClick={() => void interrupt(row.address)}
          >
            <CircleStop aria-hidden="true" className="h-3.5 w-3.5" />
            {t("terminal.interrupt")}
          </Button>
          <Button
            type="button"
            variant="subtle"
            size="icon-sm"
            aria-label={openFolder}
            title={openFolder}
            onClick={() => void herd.openFolder(row.folder).catch(showError)}
          >
            <FolderOpen aria-hidden="true" className="h-4 w-4" />
          </Button>
        </div>
      )}
      <div className="relative min-h-0 flex-1">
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
            onProblem={reportProblem}
            onEnded={onEnded}
          />
        ))}
      </div>
      {problem && problem.address === address && (
        <Callout
          role="alert"
          tone="warning"
          className="mx-2 mb-2 mt-0 shrink-0"
          title={
            <span className="flex items-center gap-2 text-[13px]">
              <span className="min-w-0 flex-1">{t(problem.reason)}</span>
              <Button
                type="button"
                variant="subtle"
                size="icon-xs"
                aria-label={t("terminal.closeNote")}
                onClick={() => setProblem(null)}
              >
                <X aria-hidden="true" className="h-3.5 w-3.5" />
              </Button>
            </span>
          }
        />
      )}
    </Card>
  );
}
