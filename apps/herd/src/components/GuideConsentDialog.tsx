import { useState } from "react";
import { Check, CircleCheckBig } from "lucide-react";
import { toast } from "sonner";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  Callout,
  SEMANTIC_TONE,
  useI18n,
} from "@speclink/ui";

import { guide, reasonText, type AgentStatus, type Applied } from "../guide";
import type { AgentId } from "../herdState";
import { useShowError } from "../showError";
import { CheckRow } from "./CheckRow";

interface GuideConsentDialogProps {
  agents: AgentStatus[];
  /** 第一次開啟時找到的：連上的 hc 版本，與電腦上每一種 agent。不是第一次開啟時是 null。 */
  found: { version: string; agents: AgentId[] } | null;
  content: string;
  onClose: () => void;
}

/** 第一次寫入前詢問：列出完整的內容與會寫入的檔案。取消就是「先不要」，之後不再問。 */
export function GuideConsentDialog({ agents, found, content, onClose }: GuideConsentDialogProps) {
  const { t } = useI18n();
  // 開著時不變：寫好幾個之後仍是第一次開啟。
  const [first] = useState(found);
  const showError = useShowError();
  // 寫好的從清單拿掉，留下寫不進去的讓使用者再試。
  const [left, setLeft] = useState(agents);
  const [unchecked, setUnchecked] = useState<AgentId[]>([]);
  const [failed, setFailed] = useState<Applied["failed"]>([]);
  const [written, setWritten] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const chosen = left.filter(({ id }) => !unchecked.includes(id));

  /** 記下不要寫這幾種，之後不再問；再列出寫好的檔案。 */
  const finish = async (declined: AgentId[], paths: string[]) => {
    setBusy(true);
    try {
      for (const id of declined) await guide.disable(id);
    } catch (reason) {
      showError(reason);
    }
    onClose();
    if (paths.length === 0) return;
    toast.success(t("consent.written"), {
      description: paths.map((path) => (
        <p key={path} className="break-all text-muted-foreground">
          {path}
        </p>
      )),
    });
  };

  const write = async () => {
    setBusy(true);
    const applied = await guide.apply(chosen.map(({ id }) => id)).catch(showError);
    if (!applied) return setBusy(false);
    const paths = [...written, ...applied.written.map(({ path }) => path)];
    if (applied.failed.length === 0) return finish(unchecked, paths);
    setWritten(paths);
    setFailed(applied.failed);
    setLeft(left.filter(({ id }) => unchecked.includes(id) || applied.failed.some((item) => item.id === id)));
    setBusy(false);
  };

  return (
    // 正在寫入時按 Esc 也不關：那會把剛寫好的又移除。
    <AlertDialog open onOpenChange={() => !busy && void finish(left.map(({ id }) => id), written)}>
      <AlertDialogContent className="max-h-[calc(100vh-2rem)] w-[640px] overflow-y-auto p-[22px]">
        <AlertDialogHeader>
          <AlertDialogTitle className="text-lg font-semibold">{t(first ? "consent.first.title" : "consent.title")}</AlertDialogTitle>
          {first && (
            <ul aria-label={t("consent.first.found")} className="mb-1 flex flex-col text-[13px]">
              <FoundLine name={t("consent.first.core")} note={first.version} />
              <FoundLine name="speclink" note={t("consent.first.builtIn")} />
              <FoundLine
                name={first.agents.map((id) => t(`agent.${id}`)).join("、")}
                note={t("consent.first.agents").replace("{n}", String(first.agents.length))}
              />
            </ul>
          )}
          <AlertDialogDescription>
            {first && <strong className="font-semibold text-foreground">{t("consent.first.what")}</strong>}
            {t(first ? "consent.first.desc" : "consent.desc")}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <ul className="flex flex-col">
          {left.map(({ id, path }) => (
            <li key={id}>
              <CheckRow
                label={t(`agent.${id}`)}
                checked={!unchecked.includes(id)}
                disabled={busy}
                onChange={(on) => setUnchecked((ids) => (on ? ids.filter((other) => other !== id) : [...ids, id]))}
              >
                <span className="flex min-w-0 flex-1 flex-col">
                  <span>{t(`agent.${id}`)}</span>
                  <span className="break-all text-xs text-muted-foreground">{path}</span>
                </span>
              </CheckRow>
            </li>
          ))}
        </ul>
        <div
          role="region"
          aria-label={t("consent.content")}
          tabIndex={0}
          className="max-h-[210px] min-h-24 overflow-y-auto whitespace-pre-wrap rounded-lg bg-muted px-3 py-2.5 font-mono text-[11.5px] leading-[1.7]"
        >
          {content.trim()}
        </div>
        {failed.length > 0 && (
          <Callout role="alert" tone="caution" title={t("consent.failed")} className="my-0 text-[13px]">
            {failed.map(({ id, reason }) => (
              <p key={id}>
                {t(`agent.${id}`)}
                <br />
                {reasonText(reason, t)}
              </p>
            ))}
          </Callout>
        )}
        <AlertDialogFooter>
          <AlertDialogCancel variant="outline" size="toolbar" disabled={busy}>
            {t("consent.notNow")}
          </AlertDialogCancel>
          <Button type="button" size="toolbar" disabled={busy || chosen.length === 0} onClick={() => void write()}>
            {first && <Check aria-hidden="true" className="h-4 w-4" />}
            {t(first ? "consent.first.write" : "consent.write")}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

function FoundLine({ name, note }: { name: string; note: string }) {
  return (
    <li className="flex items-center gap-2 py-1">
      <CircleCheckBig aria-hidden="true" className={`h-4 w-4 shrink-0 ${SEMANTIC_TONE.success}`} />
      <span>{name}</span>
      <span className="ml-auto shrink-0 text-xs text-muted-foreground">{note}</span>
    </li>
  );
}
