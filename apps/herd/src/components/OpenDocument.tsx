import { detectPlatform, DocumentActionsMenu, type DocumentTarget } from "@speclink/ui";

import { detail, type HerdDocument } from "../detail";
import { useShowError } from "../showError";

function asDocument({ doc }: DocumentTarget): HerdDocument | null {
  if (doc && "change" in doc) return { kind: "change", name: doc.change, artifact: doc.artifact };
  if (doc && "discussion" in doc) return { kind: "discussion", name: doc.discussion };
  return null;
}

/** 目前這一份文件的「開啟」選單；沒有檔案的分頁不顯示。 */
export function OpenDocument({ project, target }: { project: string; target: DocumentTarget | null }) {
  const showError = useShowError();
  const document = target && asDocument(target);
  if (!document) return null;
  return (
    <DocumentActionsMenu
      target={target}
      local
      platform={detectPlatform()}
      // 查不到時選單的每一項都停用。
      locate={() => detail.locate(project, document).catch(() => null)}
      onOpenDefault={() => void detail.open(project, document).catch(showError)}
      onReveal={() => void detail.reveal(project, document).catch(showError)}
      onCopyPath={({ path }) => void navigator.clipboard.writeText(path).catch(showError)}
      onCopyContent={(text) => void navigator.clipboard.writeText(text).catch(showError)}
    />
  );
}
