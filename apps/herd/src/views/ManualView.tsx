import { BookOpen } from "lucide-react";
import { EmptyState, ManualPage, useI18n, type ManualIndex, type ManualPageProps, type SpecItem } from "@speclink/ui";

import { locate, useDocumentProps } from "../components/OpenDocument";
import { Unreadable } from "../components/Unreadable";
import { WriteManual, type WriteManualProps } from "../components/WriteManual";
import { library, useManual, useSpecList } from "../library";
import { useWebLinks } from "../links";
import type { SpecsPageProps } from "./SpecsPage";

/** 請 agent 寫手冊要用到的。 */
export type Writing = Omit<WriteManualProps, "page">;

interface ManualDocProps extends Pick<ManualPageProps, "layout" | "page" | "onPageChange" | "onOpenSpec"> {
  /** 專案的資料夾。 */
  project: string;
  reads: number;
  index: ManualIndex;
  /** 出處要有這一份規格才打得開；還沒讀到時是 null。 */
  specs: SpecItem[] | null;
  writing: Writing;
}

/** 手冊，整頁與右欄都用。 */
export function ManualDoc({ project, reads, specs, writing, ...props }: ManualDocProps) {
  const documents = useDocumentProps(project, reads);
  return (
    <ManualPage
      {...props}
      {...documents}
      loadPage={(slug) => library.manualPage(project, slug)}
      loadSpec={(name) => library.spec(project, name)}
      capabilities={(specs ?? []).map(({ id }) => id)}
      locateDocument={(doc) => locate(project, doc)}
      renderStaleAction={({ slug }) => <WriteManual {...writing} key={slug} page={slug} />}
    />
  );
}

export interface ManualViewProps extends SpecsPageProps, Pick<ManualPageProps, "page" | "onPageChange"> {
  writing: Writing;
}

/** 「手冊」頁。 */
export function ManualView({ project, reads, onOpen, writing, page, onPageChange }: ManualViewProps) {
  const { t } = useI18n();
  const links = useWebLinks();
  const { data: index, problem, read } = useManual(project, reads);
  const specs = useSpecList(project, reads);
  // 規格的清單讀不到時手冊照常可看，但要說明出處為什麼打不開。
  const reason = problem ?? specs.problem;
  const retryAll = () => {
    void read();
    void specs.read();
  };
  return (
    <div className="flex min-h-0 flex-1 flex-col" {...links}>
      {reason && (
        <div className="px-4 pb-3">
          <Unreadable reason={reason} onRetry={retryAll} />
        </div>
      )}
      {index?.present === false ? (
        <EmptyState
          icon={BookOpen}
          title={t("manual.emptyTitle")}
          description={t("manual.emptyDesc")}
          action={<WriteManual {...writing} page={null} />}
          className="min-h-0 flex-1"
        />
      ) : index ? (
        <div className="min-h-0 flex-1">
          <ManualDoc
            project={project}
            reads={reads}
            index={index}
            specs={specs.data}
            writing={writing}
            page={page}
            onPageChange={onPageChange}
            onOpenSpec={(name) => onOpen({ kind: "spec", name })}
          />
        </div>
      ) : (
        !problem && <p className="px-4 text-muted-foreground">{t("column.reading")}</p>
      )}
    </div>
  );
}
