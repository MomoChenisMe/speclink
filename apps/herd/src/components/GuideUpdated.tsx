import { guide, type Written } from "../guide";
import { UpdatedFile } from "./UpdatedFile";

interface GuideUpdatedProps {
  files: Written[];
  onCompare: (file: Written) => void;
  /** 還原之後重讀狀態，開著的設定頁才會跟著變。 */
  onRestored: () => void;
}

/** 自動更新通知的內容：更新了哪些檔案，各自可以看差異與還原。 */
export function GuideUpdated({ files, onCompare, onRestored }: GuideUpdatedProps) {
  return (
    <ul className="flex flex-col gap-2 pt-1 text-muted-foreground">
      {files.map((file) => (
        <li key={file.id}>
          <UpdatedFile {...file} onCompare={() => onCompare(file)} restore={() => guide.restore(file.id).then(onRestored)} />
        </li>
      ))}
    </ul>
  );
}
