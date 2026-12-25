import { SpecDetailPage, SpecList, useI18n, type ArchivedItem, type DetailLayout } from "@speclink/ui";

import { locate, useDocumentProps } from "../components/OpenDocument";
import { Unreadable } from "../components/Unreadable";
import type { Detail } from "../detail";
import { library, useList } from "../library";

export interface SpecsPageProps {
  /** 專案的資料夾。 */
  project: string;
  /** 看板讀過幾次；每多一次，內容也重讀一次。 */
  reads: number;
  onOpen: (detail: Detail) => void;
}

/** 「規格」頁：正式規格的清單。 */
export function SpecsPage({ project, reads, onOpen }: SpecsPageProps) {
  const { t } = useI18n();
  const { data, problem, retry } = useList(() => library.specs(project), reads);
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3 px-4 pb-4">
      {problem && <Unreadable reason={problem} onRetry={retry} />}
      {data ? (
        <SpecList
          title={t("page.specs")}
          description={t("specs.pageDesc")}
          specs={data}
          onOpen={(name) => onOpen({ kind: "spec", name })}
        />
      ) : (
        !problem && <p className="text-muted-foreground">{t("column.reading")}</p>
      )}
    </div>
  );
}

export interface SpecDetailProps extends SpecsPageProps {
  name: string;
  /** 改過它的變更只有已封存的打得開；看板還沒讀到時是空的。 */
  archivedChanges: ArchivedItem[];
  layout?: DetailLayout;
}

/** 一份規格的詳情，整頁與右欄都用。 */
export function SpecDetail({ project, reads, onOpen, name, archivedChanges, layout }: SpecDetailProps) {
  const documents = useDocumentProps(project, reads);
  return (
    <SpecDetailPage
      {...documents}
      layout={layout}
      capability={name}
      loadDocument={(name) => library.spec(project, name)}
      locateDocument={(doc) => locate(project, doc)}
      archivedChanges={archivedChanges}
      onOpenArchivedChange={(name) => onOpen({ kind: "archived", name })}
    />
  );
}
