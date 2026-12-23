import { useState } from "react";
import { toast } from "sonner";
import { Button, useI18n } from "@speclink/ui";

import { guide, type AgentId, type Written } from "../guide";

interface GuideUpdatedProps {
  files: Written[];
  onCompare: (file: Written) => void;
  /** 還原之後重讀狀態，開著的設定頁才會跟著變。 */
  onRestored: () => void;
}

/** 自動更新通知的內容：更新了哪些檔案，各自可以看差異與還原。 */
export function GuideUpdated({ files, onCompare, onRestored }: GuideUpdatedProps) {
  const { t } = useI18n();
  const [restored, setRestored] = useState<AgentId[]>([]);
  const restore = async (id: AgentId) => {
    try {
      await guide.restore(id);
      setRestored((ids) => [...ids, id]);
      onRestored();
    } catch (reason) {
      toast.error(t(String(reason)));
    }
  };
  return (
    <ul className="flex flex-col gap-2 pt-1 text-muted-foreground">
      {files.map((file) => (
        <li key={file.id} className="flex flex-col items-start gap-1">
          <span className="break-all">{file.path}</span>
          {restored.includes(file.id) ? (
            <span>{t("updated.restored")}</span>
          ) : (
            file.canRestore && (
              <span className="flex gap-2">
                <Button type="button" variant="outline" size="sm" onClick={() => onCompare(file)}>
                  {t("guide.compare")}
                </Button>
                <Button type="button" variant="outline" size="sm" onClick={() => void restore(file.id)}>
                  {t("guide.restore")}
                </Button>
              </span>
            )
          )}
        </li>
      ))}
    </ul>
  );
}
