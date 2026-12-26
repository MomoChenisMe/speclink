import { useCallback, useEffect, useRef, useState } from "react";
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

import { guide, reasonText, type DiffLine, type FileDiff } from "../guide";
import type { AgentId } from "../herdState";

const LINE = {
  same: { sign: " ", label: null, tone: "text-muted-foreground" },
  old: { sign: "−", label: "diff.old", tone: SEMANTIC_TONE.danger },
  new: { sign: "+", label: "diff.new", tone: SEMANTIC_TONE.success },
} as const;

/** 一種 agent 的段落，舊的與新的逐行對照。 */
export function GuideDiffDialog({ agent: { id, path }, onClose }: { agent: { id: AgentId; path: string }; onClose: () => void }) {
  const { t } = useI18n();
  const read = useCallback(() => guide.diff(id), [id]);
  return <DiffDialog title={t("diff.title").replace("{name}", t(`agent.${id}`))} path={path} read={read} onClose={onClose} />;
}

export interface DiffDialogProps {
  title: string;
  /** 在哪裡。 */
  path: string;
  /** 讀出差異：一段文字的，或每個檔案一段的。 */
  read: () => Promise<DiffLine[] | FileDiff[]>;
  onClose: () => void;
}

const isFiles = (diff: DiffLine[] | FileDiff[]): diff is FileDiff[] => diff.length > 0 && "lines" in diff[0];

/** 舊的與新的逐行對照。 */
export function DiffDialog({ title, path, read, onClose }: DiffDialogProps) {
  const { t } = useI18n();
  const [diff, setDiff] = useState<DiffLine[] | FileDiff[]>([]);
  const [error, setError] = useState<string | null>(null);
  const closeButton = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    read().then(setDiff, (reason) => setError(String(reason)));
  }, [read]);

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
          <AlertDialogTitle>{title}</AlertDialogTitle>
          <AlertDialogDescription className="break-all">{path}</AlertDialogDescription>
        </AlertDialogHeader>
        {error ? (
          <p role="alert" className={cn("text-[13px]", SEMANTIC_TONE.danger)}>
            {reasonText(error, t)}
          </p>
        ) : (
          <div role="region" aria-label={t("diff.lines")} tabIndex={0} className="min-h-0 overflow-y-auto">
            {isFiles(diff) ? (
              diff.map(({ name, lines }) => (
                <section key={name} className="[&+&]:mt-4">
                  <h3 className="mb-1 font-mono text-xs font-semibold">{name}</h3>
                  <Lines lines={lines} />
                </section>
              ))
            ) : (
              <Lines lines={diff} />
            )}
          </div>
        )}
        <AlertDialogFooter>
          <AlertDialogAction ref={closeButton}>{t("diff.close")}</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

function Lines({ lines }: { lines: DiffLine[] }) {
  const { t } = useI18n();
  return (
    <ul className="font-mono text-xs leading-5">
      {lines.map(({ kind, text }, index) => (
        <li key={index} className={cn("flex whitespace-pre-wrap", LINE[kind].tone)}>
          <span aria-hidden="true" data-sign={LINE[kind].sign} className="w-5 shrink-0 before:content-[attr(data-sign)]" />
          {LINE[kind].label && <span className="sr-only">{t(LINE[kind].label)}</span>}
          <span className="min-w-0 break-words">{text}</span>
        </li>
      ))}
    </ul>
  );
}
