import { useState } from "react";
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
  Checkbox,
  useI18n,
} from "@speclink/ui";

import { guide, reasonText, type AgentStatus, type Applied } from "../guide";
import type { AgentId } from "../herdState";
import { useShowError } from "../showError";

interface GuideConsentDialogProps {
  agents: AgentStatus[];
  content: string;
  onClose: () => void;
}

/** 第一次寫入前詢問：列出完整的內容與會寫入的檔案。取消就是「先不要」，之後不再問。 */
export function GuideConsentDialog({ agents, content, onClose }: GuideConsentDialogProps) {
  const { t } = useI18n();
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
      <AlertDialogContent className="max-h-[calc(100vh-2rem)] w-[36rem] overflow-y-auto">
        <AlertDialogHeader>
          <AlertDialogTitle>{t("consent.title")}</AlertDialogTitle>
          <AlertDialogDescription>{t("consent.desc")}</AlertDialogDescription>
        </AlertDialogHeader>
        <ul className="flex flex-col">
          {left.map(({ id, path }) => (
            <li key={id}>
              <label className="flex items-center gap-3 rounded-lg px-2 py-1.5 text-[13px] hover:bg-foreground/5">
                <Checkbox
                  aria-label={t(`agent.${id}`)}
                  checked={!unchecked.includes(id)}
                  disabled={busy}
                  onCheckedChange={(on) =>
                    setUnchecked((ids) => (on === true ? ids.filter((other) => other !== id) : [...ids, id]))
                  }
                />
                <span className="flex min-w-0 flex-1 flex-col">
                  <span>{t(`agent.${id}`)}</span>
                  <span className="break-all text-xs text-muted-foreground">{path}</span>
                </span>
              </label>
            </li>
          ))}
        </ul>
        <div
          role="region"
          aria-label={t("consent.content")}
          tabIndex={0}
          className="min-h-24 overflow-y-auto whitespace-pre-wrap rounded-lg border border-border px-4 py-3 text-xs leading-5"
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
          <AlertDialogCancel disabled={busy}>{t("consent.notNow")}</AlertDialogCancel>
          <Button type="button" disabled={busy || chosen.length === 0} onClick={() => void write()}>
            {t("consent.write")}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
