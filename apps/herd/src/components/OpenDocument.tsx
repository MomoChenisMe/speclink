import { detectPlatform, DocumentActionsMenu, useI18n, type DocumentRef, type DocumentTarget } from "@speclink/ui";

import { detail, type HerdDocument } from "../detail";
import { useShowError } from "../showError";

function asDocument(doc: DocumentRef): HerdDocument {
  if ("change" in doc) return { kind: "change", name: doc.change, artifact: doc.artifact };
  if ("archived" in doc) return { kind: "archived", name: doc.archived, artifact: doc.artifact };
  if ("discussion" in doc) return { kind: "discussion", name: doc.discussion };
  return "spec" in doc ? { kind: "spec", name: doc.spec } : { kind: "manual", name: doc.manual };
}

/** 這一份文件在哪裡；查不到時是 null。 */
export const locate = (project: string, doc: DocumentRef) => detail.locate(project, asDocument(doc)).catch(() => null);

/** 重讀文件的時機、讀不到時的說明與「開啟」選單。`reads` 是看板讀過幾次。 */
export function useDocumentProps(project: string, reads: number) {
  const { t } = useI18n();
  return {
    refreshGen: reads,
    failureText: (reason: unknown) => t("detail.unreadable").replace("{reason}", t(String(reason))),
    renderDocumentActions: (target: DocumentTarget | null) => <OpenDocument project={project} target={target} />,
  };
}

/** 目前這一份文件的「開啟」選單；沒有檔案的分頁不顯示，已封存的討論只能複製內容。 */
export function OpenDocument({ project, target }: { project: string; target: DocumentTarget | null }) {
  const showError = useShowError();
  /** 選單上有這兩項時一定有檔案。 */
  const document = () => asDocument(target!.doc!);
  return (
    <DocumentActionsMenu
      target={target}
      local
      platform={detectPlatform()}
      // 查不到時選單的每一項都停用。
      locate={(doc) => locate(project, doc)}
      onOpenDefault={() => void detail.open(project, document()).catch(showError)}
      onReveal={() => void detail.reveal(project, document()).catch(showError)}
      onCopyPath={({ path }) => void navigator.clipboard.writeText(path).catch(showError)}
      onCopyContent={(text) => void navigator.clipboard.writeText(text).catch(showError)}
    />
  );
}
