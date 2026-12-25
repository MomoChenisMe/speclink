import { useState } from "react";
import { ChangeDetailPage, ConfirmDialog, siblingChangesOf, useI18n, type ChangeItem, type VerbDrawerResult } from "@speclink/ui";

import type { Board } from "../board";
import { detail } from "../detail";
import type { Row } from "../herdState";
import { useShowError } from "../showError";
import type { DetailPageProps, SharedProps } from "./DetailPage";

export interface ChangePageProps extends Pick<DetailPageProps, "project" | "refresh" | "onRevert" | "onOpen" | "onHome"> {
  change: ChangeItem;
  board: Board;
  /** 正在實作它的 agent；任務裡會標出正在做的那一項。 */
  worker?: Row;
  /** 變更與討論的詳情相同的部分。 */
  shared: SharedProps;
}

/** 變更的詳情，整頁與右欄都用。 */
export function ChangePage({ change, board, worker, shared, project, refresh, onRevert, onOpen, onHome }: ChangePageProps) {
  const { path } = project;
  const { name, fromDiscussions = [] } = change;
  const { changes, discussions } = board;
  const { t } = useI18n();
  const showError = useShowError();
  const [analysis, setAnalysis] = useState<VerbDrawerResult | null>(null);
  const [deleting, setDeleting] = useState(false);

  const analyze = async () => {
    setAnalysis(
      await detail.analyze(path, name).then(
        (result) => ({ change: name, ...result }),
        (reason) => ({ change: name, error: t(String(reason)) }),
      ),
    );
  };
  /** 寫完一定重讀：沒寫進去時，畫面要回到檔案裡的樣子。 */
  const write = (writing: Promise<void>) => writing.catch(showError).then(refresh);
  const remove = async () => {
    try {
      await detail.remove(path, name);
      onHome();
    } catch (reason) {
      showError(reason);
    }
    void refresh();
  };

  const all = [...discussions.active, ...discussions.archived];
  return (
    <>
      <ChangeDetailPage
        {...shared}
        working={worker && t("side.working").replace("{address}", worker.address)}
        hideArchive
        change={change}
        changes={changes}
        loadDocument={(change, artifact) => detail.document(path, change, artifact)}
        loadCapabilities={(change) => detail.capabilities(path, change)}
        loadMeta={(change) => detail.meta(path, change)}
        loadStationTicket={(change, station) => detail.ticket(path, change, station)}
        loadDependsCandidates={(change) => detail.dependsCandidates(path, change)}
        onRunVerb={() => void analyze()}
        detailVerb={analysis}
        onClearVerb={() => setAnalysis(null)}
        onRevert={onRevert}
        onDelete={() => setDeleting(true)}
        onToggleTask={async (change, task, done) => {
          try {
            await detail.setTaskDone(path, change, task, done);
          } catch (reason) {
            // 詳情頁會把那一項恢復，並把原因寫在清單上面。
            throw new Error(t(String(reason)));
          } finally {
            void refresh();
          }
        }}
        onMoveTask={(change, ...move) => write(detail.moveTask(path, change, ...move))}
        onSetAllTasks={(change, done) => write(detail.setAllTasks(path, change, done))}
        onSetDepends={(change, on, remove) => void write(detail.setDepends(path, change, on, remove))}
        sourceDiscussions={fromDiscussions.map((slug) => ({
          slug,
          topic: all.find((one) => one.slug === slug)?.topic ?? slug,
        }))}
        siblingChanges={siblingChangesOf(changes, fromDiscussions, name)}
        onOpenDiscussion={(slug) => onOpen({ kind: "discussion", name: slug })}
        onOpenSibling={(name) => onOpen({ kind: "change", name })}
      />
      <ConfirmDialog
        open={deleting}
        onOpenChange={setDeleting}
        destructive
        title={t("detail.deleteTitle")}
        description={t("detail.deleteDesc").replace("{name}", name)}
        confirmLabel={t("detail.deleteConfirm")}
        onConfirm={() => void remove()}
      />
    </>
  );
}
