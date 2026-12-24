import { useEffect, useRef, useState } from "react";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  cn,
  SEMANTIC_TONE,
  useI18n,
} from "@speclink/ui";

import { guide, reasonText, type DiffLine } from "../guide";
import type { AgentId } from "../herdState";

const LINE = {
  same: { sign: " ", label: null, tone: "text-muted-foreground" },
  old: { sign: "−", label: "diff.old", tone: SEMANTIC_TONE.danger },
  new: { sign: "+", label: "diff.new", tone: SEMANTIC_TONE.success },
} as const;

/** 一種 agent 的段落，舊的與新的逐行對照。 */
export function GuideDiffDialog({ agent, onClose }: { agent: { id: AgentId; path: string }; onClose: () => void }) {
  const { t } = useI18n();
  const [lines, setLines] = useState<DiffLine[]>([]);
  const [error, setError] = useState<string | null>(null);
  const closeButton = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    guide.diff(agent.id).then(setLines, (reason) => setError(String(reason)));
  }, [agent.id]);

  return (
    <AlertDialog open onOpenChange={onClose}>
      <AlertDialogContent
        className="max-h-[calc(100vh-2rem)] w-[40rem]"
        // 預設只會把焦點放到「取消」，這裡沒有。
        onOpenAutoFocus={(event) => {
          event.preventDefault();
          closeButton.current?.focus();
        }}
      >
        <AlertDialogHeader>
          <AlertDialogTitle>{t("diff.title").replace("{name}", t(`agent.${agent.id}`))}</AlertDialogTitle>
          <AlertDialogDescription className="break-all">{agent.path}</AlertDialogDescription>
        </AlertDialogHeader>
        {error ? (
          <p role="alert" className={cn("text-[13px]", SEMANTIC_TONE.danger)}>
            {reasonText(error, t)}
          </p>
        ) : (
          <div role="region" aria-label={t("diff.lines")} tabIndex={0} className="min-h-0 overflow-y-auto">
            <ul className="font-mono text-xs leading-5">
              {lines.map(({ kind, text }, index) => (
                <li key={index} className={cn("flex whitespace-pre-wrap", LINE[kind].tone)}>
                  <span aria-hidden="true" data-sign={LINE[kind].sign} className="w-5 shrink-0 before:content-[attr(data-sign)]" />
                  {LINE[kind].label && <span className="sr-only">{t(LINE[kind].label)}</span>}
                  <span className="min-w-0 break-words">{text}</span>
                </li>
              ))}
            </ul>
          </div>
        )}
        <AlertDialogFooter>
          <AlertDialogAction ref={closeButton}>{t("diff.close")}</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
