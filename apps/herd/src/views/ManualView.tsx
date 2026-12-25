import { ManualPage, useI18n, type ManualIndex, type ManualPageProps, type SpecItem } from "@speclink/ui";

import { locate, useDocumentProps } from "../components/OpenDocument";
import { Unreadable } from "../components/Unreadable";
import { WriteManual, type WriteManualProps } from "../components/WriteManual";
import { herd } from "../herdState";
import { library, useList } from "../library";
import { linksTo } from "../links";
import { useShowError } from "../showError";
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
  const { refreshGen, renderDocumentActions } = useDocumentProps(project, reads);
  return (
    <ManualPage
      {...props}
      loadPage={(slug) => library.manualPage(project, slug)}
      loadSpec={(name) => library.spec(project, name)}
      capabilities={(specs ?? []).map(({ id }) => id)}
      refreshGen={refreshGen}
      renderDocumentActions={renderDocumentActions}
      locateDocument={(doc) => locate(project, doc)}
      renderStaleAction={({ slug }) => <WriteManual {...writing} key={slug} page={slug} />}
      emptyAction={<WriteManual {...writing} page={null} />}
    />
  );
}

export interface ManualViewProps extends SpecsPageProps {
  writing: Writing;
}

/** 「手冊」頁。 */
export function ManualView({ project, reads, onOpen, writing }: ManualViewProps) {
  const { t } = useI18n();
  const showError = useShowError();
  const { data: index, problem, retry } = useList(() => library.manual(project), reads);
  const specs = useList(() => library.specs(project), reads);
  const reason = problem ?? specs.problem;
  const retryAll = () => {
    retry();
    specs.retry();
  };
  return (
    <div className="flex min-h-0 flex-1 flex-col" {...linksTo((url) => void herd.openUrl(url).catch(showError))}>
      {reason && (
        <div className="px-4 pb-3">
          <Unreadable reason={reason} onRetry={retryAll} />
        </div>
      )}
      {index ? (
        <div className="min-h-0 flex-1">
          <ManualDoc
            project={project}
            reads={reads}
            index={index}
            specs={specs.data}
            writing={writing}
            onOpenSpec={(name) => onOpen({ kind: "spec", name })}
          />
        </div>
      ) : (
        !problem && <p className="px-4 text-muted-foreground">{t("column.reading")}</p>
      )}
    </div>
  );
}
