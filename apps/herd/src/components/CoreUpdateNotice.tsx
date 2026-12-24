import { useEffect, useRef, type MouseEvent } from "react";
import { CircleArrowUp, ExternalLink } from "lucide-react";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  Callout,
  CommandChip,
  Markdown,
  NavItem,
  useI18n,
} from "@speclink/ui";

import { isNew, type CoreUpdateHandle, type CoreUpdateState } from "../coreUpdate";
import { herd } from "../herdState";
import { useShowError } from "../showError";

/** 官方每一版的更新紀錄。 */
const CHANGELOG_URL = "https://github.com/herdrdev/herdr-core/blob/HEAD/CHANGELOG.md";
/** 更新說明最多顯示幾個字。 */
const MAX_NOTES = 20_000;

/** 有新版的那一行字：提示、對話框與設定頁用同一句。 */
export function newVersionText({ kind, latest }: CoreUpdateState, t: (key: string) => string): string {
  return t(kind === "needsNewerHerd" ? "update.released" : "update.available").replace("{version}", latest ?? "");
}

/** 左欄最下面的一行；沒有新版，或使用者略過這一版時不出現。 */
export function CoreUpdateNotice({ update: { state, noticed, show } }: { update: CoreUpdateHandle }) {
  const { t } = useI18n();
  if (!state || !noticed) return null;
  return (
    <NavItem
      icon={<CircleArrowUp className="text-primary" />}
      label={
        <span className="font-semibold text-primary">
          {isNew(state) ? newVersionText(state, t) : t("update.busy")}
        </span>
      }
      detail={state.kind === "needsNewerHerd" ? t("update.herdFirst") : undefined}
      onClick={show}
    />
  );
}

/** 按下之前要知道的事，或是為什麼不能在這裡更新。 */
export function CoreUpdateAdvice({ state: { kind, installedBy, command } }: { state: CoreUpdateState }) {
  const { t } = useI18n();
  if (kind === "needsNewerHerd") return <p>{t("update.herdFirstDesc")}</p>;
  if (kind !== "managed" || !installedBy) return <p>{t("update.keepsRunning")}</p>;
  const how = `update.by.${installedBy}`;
  // 字典裡沒有這種安裝方式的說明時，寫出 hc 回報的名稱。
  const text = t(how) === how ? t("update.by.other").replace("{name}", installedBy) : t(how);
  return (
    <>
      <p>{text}</p>
      {command && <CommandChip command={command} copyLabel={t("hc.copyUpdate")} />}
    </>
  );
}

/** 官方的更新說明。內容不可信：HTML 由 `Markdown` 丟掉，圖片改成連結，只有 https 的連結能打開。 */
export function CoreUpdateNotes({ notes }: { notes: string | null }) {
  const { t } = useI18n();
  const showError = useShowError();
  if (!notes?.trim()) return null;
  const openUrl = (url: string) => void herd.openUrl(url).catch(showError);
  const linkOf = (event: MouseEvent) => (event.target as HTMLElement).closest("a");
  const onClick = (event: MouseEvent) => {
    const url = linkOf(event)?.getAttribute("href");
    if (url === undefined) return;
    event.preventDefault(); // 不讓視窗自己換頁
    if (url && /^https:\/\//i.test(url)) openUrl(url);
  };
  return (
    <>
      <div
        role="region"
        aria-label={t("update.notes")}
        tabIndex={0}
        className="min-h-24 self-stretch overflow-y-auto rounded-lg border border-border px-4 py-3 text-[13px]"
        onClick={onClick}
        // 右鍵選單的「打開連結」會繞過上面的檢查，讓視窗自己換頁。
        onContextMenu={(event) => linkOf(event) && event.preventDefault()}
      >
        <Markdown content={notes.slice(0, MAX_NOTES).replace(/!+\[/g, "[")} />
      </div>
      {notes.length > MAX_NOTES && (
        <Button type="button" variant="outline" size="sm" className="self-start" onClick={() => openUrl(CHANGELOG_URL)}>
          {t("update.fullNotes")}
          <ExternalLink aria-hidden="true" className="h-3.5 w-3.5" />
        </Button>
      )}
    </>
  );
}

/** 按下提示或「更新」之後的對話框。更新中不能關閉。 */
export function CoreUpdateDialog({ update }: { update: CoreUpdateHandle }) {
  const { t } = useI18n();
  const { state, busy, failure } = update;
  const content = useRef<HTMLDivElement>(null);
  // 按鈕停用時會丟掉焦點，之後按 Tab 會跑到對話框後面。
  useEffect(() => {
    if (busy) content.current?.focus();
  }, [busy]);
  if (!state) return null;

  const { kind, current, latest, notes, skipped } = state;
  const hasNew = isNew(state);
  return (
    <AlertDialog open onOpenChange={() => !busy && update.close()}>
      <AlertDialogContent
        ref={content}
        className="max-h-[calc(100vh-2rem)] w-[32rem] outline-none"
        // 預設把焦點放到「稍後」，更新中它是停用的。
        onOpenAutoFocus={(event) => {
          event.preventDefault();
          content.current?.focus();
        }}
      >
        <AlertDialogHeader>
          <AlertDialogTitle>
            {busy ? t("update.title") : hasNew ? newVersionText(state, t) : t(kind === "overdue" ? "update.overdue" : "update.title")}
          </AlertDialogTitle>
          <AlertDialogDescription asChild>
            <div className="flex flex-col items-start gap-2">
              {busy ? (
                <p role="status">{t("update.updatingTo").replace("{version}", latest ?? "")}</p>
              ) : hasNew ? (
                <>
                  {current && <p>{t("update.current").replace("{version}", current)}</p>}
                  <CoreUpdateAdvice state={state} />
                </>
              ) : (
                <p>{t(`update.kind.${kind}`)}</p>
              )}
            </div>
          </AlertDialogDescription>
        </AlertDialogHeader>
        {!busy && hasNew && <CoreUpdateNotes notes={notes} />}
        {failure && (
          <Callout role="alert" tone="caution" title={t("update.failed")} className="my-0 text-[13px]">
            {t(failure)}
          </Callout>
        )}
        <AlertDialogFooter>
          {hasNew && !skipped && (
            <Button type="button" variant="ghost" className="mr-auto" disabled={busy} onClick={() => void update.skip()}>
              {t("update.skip")}
            </Button>
          )}
          {hasNew || busy ? (
            <AlertDialogCancel disabled={busy}>{t("update.later")}</AlertDialogCancel>
          ) : (
            <AlertDialogAction>{t("update.close")}</AlertDialogAction>
          )}
          {(kind === "available" || busy) && (
            <Button type="button" disabled={busy} onClick={() => void update.update()}>
              {t(busy ? "update.busyButton" : "update.start")}
            </Button>
          )}
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
