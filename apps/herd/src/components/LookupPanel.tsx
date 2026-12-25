import { useRef, type ReactNode } from "react";
import { BookOpen, FileX2, SearchX } from "lucide-react";
import {
  Button,
  Card,
  EmptyState,
  ListRow,
  matchesQuery,
  SearchField,
  SectionHeader,
  specPurpose,
  useI18n,
  type ArchivedItem,
} from "@speclink/ui";

import type { Detail, LookupDoc, Lookups } from "../detail";
import type { Row } from "../herdState";
import { useManual, useSpecList } from "../library";
import { ManualDoc, type Writing } from "../views/ManualView";
import { SpecDetail } from "../views/SpecsPage";
import { BackButton } from "./BackButton";
import type { GiveText } from "./SendSelection";
import { SideContent, SideFrame } from "./SideFrame";
import { Unreadable } from "./Unreadable";
import { WriteManual } from "./WriteManual";

/** 右欄標題列上切換「查規格和手冊」的按鈕。 */
export function LookupButton({ isOpen, onToggle }: { isOpen: boolean; onToggle: () => void }) {
  const { t } = useI18n();
  return (
    <Button
      type="button"
      variant={isOpen ? "secondary" : "subtle"}
      size="icon-sm"
      className="shrink-0"
      data-lookup-toggle
      aria-pressed={isOpen}
      aria-label={t("lookup.title")}
      title={t("lookup.title")}
      onClick={onToggle}
    >
      <BookOpen aria-hidden="true" className="h-4 w-4" />
    </Button>
  );
}

export interface LookupPanelProps {
  lookup: ReturnType<Lookups>;
  /** 終端機裡的 agent，選到的文字交給它。 */
  row: Row;
  /** 看板讀過幾次；每多一次，內容也重讀一次。 */
  reads: number;
  /** 改過規格的變更，已封存的打得開。 */
  archivedChanges: ArchivedItem[];
  writing: Writing;
  onToggle: () => void;
  /** 以整頁顯示。 */
  onOpen: (detail: Detail) => void;
  onGive: GiveText;
}

/** 右欄的「查規格和手冊」：一個搜尋框與兩份清單，點一份就在同一個位置讀它。 */
export function LookupPanel({ lookup, row, reads, archivedChanges, writing, onToggle, onOpen, onGive }: LookupPanelProps) {
  const { query, trail, change } = lookup;
  const project = writing.project.path;
  const { t } = useI18n();
  const list = useRef<HTMLDivElement>(null);
  const specs = useSpecList(project, reads);
  const manual = useManual(project, reads);
  const [doc, previous]: (LookupDoc | undefined)[] = [...trail].reverse();
  const go = (next: LookupDoc) => change({ trail: [...trail, next] });
  const pageOf = ({ kind, name }: LookupDoc) => (kind === "manual" ? manual.data?.pages.find(({ slug }) => slug === name) : undefined);
  /** 手冊寫的是那一頁的標題。 */
  const nameOf = (doc: LookupDoc) => pageOf(doc)?.title ?? doc.name;
  /** 正在看的那一頁手冊改了名稱，或已經刪除。 */
  const isGone = doc?.kind === "manual" && manual.data !== null && !pageOf(doc);

  // 比對的是列上看得到的字：還沒寫說明的規格是「Purpose 待補」，不是佔位的原文。
  const foundSpecs = specs.data?.filter(({ id, purposeTbd, purposeExcerpt }) =>
    matchesQuery(query, id, purposeTbd ? t("specs.purposeTbd") : purposeExcerpt),
  );
  const foundPages = manual.data?.pages.filter(({ title, slug, section, keywords }) =>
    matchesQuery(query, title, slug, section, ...keywords),
  );
  const isNowhere = query.trim() !== "" && foundSpecs?.length === 0 && foundPages?.length === 0;
  const clear = () => {
    change({ query: "" });
    list.current!.querySelector("input")!.focus();
  };

  return (
    <SideFrame
      label={t("lookup.title")}
      divided
      header={
        <>
          {doc && (
            <BackButton
              label={previous ? t("detail.backTo").replace("{name}", () => nameOf(previous)) : t("lookup.backToList")}
              onBack={() => change({ trail: trail.slice(0, -1) })}
            />
          )}
          <h2 title={doc && nameOf(doc)} className="truncate text-[13px] font-semibold">
            {doc ? nameOf(doc) : t("lookup.title")}
          </h2>
          <span className="ml-auto flex shrink-0">
            <LookupButton isOpen onToggle={onToggle} />
          </span>
        </>
      }
    >
      {/* 看其中一份時清單只藏起來，回來時停在原本的位置。 */}
      <div
        ref={list}
        data-lookup-list
        hidden={doc !== undefined}
        inert={doc !== undefined}
        className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-5 py-4"
      >
        <SearchField
          label={t("lookup.search")}
          placeholder={t("lookup.search")}
          value={query}
          onChange={(query) => change({ query })}
        />
        {isNowhere ? (
          <EmptyState
            icon={SearchX}
            title={t("lookup.none").replace("{query}", () => query.trim())}
            action={
              <Button type="button" variant="outline" onClick={clear}>
                {t("lookup.clear")}
              </Button>
            }
          />
        ) : (
          <>
            <Group label={t("page.specs")} source={specs} count={foundSpecs?.length}>
              {foundSpecs?.map((spec) => (
                <ListRow
                  key={spec.id}
                  title={spec.id}
                  description={specPurpose(spec, t)}
                  onClick={() => go({ kind: "spec", name: spec.id })}
                />
              ))}
            </Group>
            <Group
              label={t("page.manual")}
              source={manual}
              count={foundPages?.length}
              empty={
                manual.data?.present === false && (
                  <div>
                    <p className="text-muted-foreground">{t("manual.emptyTitle")}</p>
                    <WriteManual {...writing} page={null} />
                  </div>
                )
              }
            >
              {foundPages?.map(({ slug, title, section }) => (
                <ListRow
                  key={slug}
                  mono={false}
                  title={title}
                  description={section}
                  onClick={() => go({ kind: "manual", name: slug })}
                />
              ))}
            </Group>
          </>
        )}
      </div>
      {doc && (
        <SideContent about={isGone ? null : doc} project={project} address={row.address} onGive={onGive}>
          {isGone ? (
            <EmptyState icon={FileX2} title={t("lookup.gone")} description={t("lookup.goneDesc")} className="h-full" />
          ) : doc.kind === "spec" ? (
            <SpecDetail
              key={doc.name}
              layout="column"
              project={project}
              reads={reads}
              name={doc.name}
              archivedChanges={archivedChanges}
              onOpen={onOpen}
            />
          ) : manual.data ? (
            <ManualDoc
              layout="column"
              project={project}
              reads={reads}
              index={manual.data}
              specs={specs.data}
              writing={writing}
              page={doc.name}
              onPageChange={(name) => go({ kind: "manual", name })}
              onOpenSpec={(name) => go({ kind: "spec", name })}
            />
          ) : (
            <p className="p-4 text-muted-foreground">{manual.problem ? t(manual.problem) : t("column.reading")}</p>
          )}
        </SideContent>
      )}
    </SideFrame>
  );
}

interface GroupProps {
  label: string;
  source: { data: unknown; problem: string | null; read: () => Promise<void> };
  /** 找到幾份；還沒讀到時沒有。 */
  count: number | undefined;
  /** 沒有任何一份時要說的。 */
  empty?: ReactNode;
  children: ReactNode;
}

/** 其中一份清單；一份也沒找到、也沒有要說的事時不顯示。 */
function Group({ label, source: { data, problem, read }, count, empty, children }: GroupProps) {
  const { t } = useI18n();
  if (count === 0 && !problem && !empty) return null;
  return (
    <section aria-label={label} className="flex flex-col gap-2">
      <SectionHeader label={label} count={count} />
      {problem && <Unreadable reason={problem} onRetry={() => void read()} />}
      {data === null && !problem && <p className="text-muted-foreground">{t("column.reading")}</p>}
      {empty}
      {count ? (
        <Card size="nested" className="overflow-hidden">
          {children}
        </Card>
      ) : null}
    </section>
  );
}
