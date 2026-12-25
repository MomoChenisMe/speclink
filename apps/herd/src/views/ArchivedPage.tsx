import { useState } from "react";
import { ArchivedDetailPage, ArchivedList, discussionChipStage, useI18n } from "@speclink/ui";

import type { Board } from "../board";
import { useDocumentProps } from "../components/OpenDocument";
import { Unreadable } from "../components/Unreadable";
import { changeDetail, detail, discussionDetail, sourcesOf, type Detail } from "../detail";
import { library, useList } from "../library";
import type { SpecsPageProps } from "./SpecsPage";

export interface ArchivedPageProps {
  /** 最後一次讀到的看板；還沒讀到時是 null。 */
  board: Board | null;
  /** 看板這一次讀不到的原因。 */
  problem: string | null;
  onRetry: () => void;
  onOpen: (detail: Detail) => void;
}

/** 「已封存」頁：已封存的變更與討論。 */
export function ArchivedPage({ board, problem, onRetry, onOpen }: ArchivedPageProps) {
  const { t } = useI18n();
  const [query, setQuery] = useState("");
  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3 px-4 pb-4">
      {problem && <Unreadable reason={problem} onRetry={onRetry} />}
      {board ? (
        <ArchivedList
          title={t("page.archived")}
          description={t("archived.pageDesc")}
          archived={board.archivedChanges}
          archivedDiscussions={board.discussions.archived}
          query={query}
          onQuery={setQuery}
          onOpen={(target) =>
            onOpen(target.kind === "change" ? { kind: "archived", name: target.datedName } : { kind: "archivedDiscussion", name: target.slug })
          }
        />
      ) : (
        !problem && <p className="text-muted-foreground">{t("column.reading")}</p>
      )}
    </div>
  );
}

export interface ArchivedDetailProps extends SpecsPageProps {
  /** 已封存的變更或討論。 */
  about: Detail;
  board: Board;
}

/** 已封存的變更或討論的詳情，只能看。 */
export function ArchivedDetail({ project, reads, onOpen, about: { kind, name }, board }: ArchivedDetailProps) {
  const { t } = useI18n();
  const documents = useDocumentProps(project, reads);
  /** 背景裡提到的規格要有這一份才打得開；讀不到時只是不能點。 */
  const { data: specs } = useList(() => library.specs(project), reads);
  const { changes, archivedChanges } = board;
  const discussions = [...board.discussions.active, ...board.discussions.archived];
  const change = kind === "archived" ? archivedChanges.find(({ datedName }) => datedName === name) : undefined;
  const discussion = kind === "archivedDiscussion" ? discussions.find(({ slug }) => slug === name) : undefined;
  const openDiscussion = (slug: string) => onOpen(discussionDetail(board, slug));

  /** 討論轉出的變更現在到哪裡了。 */
  const promoted = (slug: string) => {
    const archived = archivedChanges.find((one) => one.name === slug);
    if (archived) return { slug, topic: archived.date };
    if (changes.some((one) => one.name === slug)) return { slug, topic: t(discussionChipStage(slug, changes, archivedChanges)) };
    return { slug, topic: t("rdrawer.noArchiveRecord"), disabled: true };
  };

  return (
    <ArchivedDetailPage
      {...documents}
      target={kind === "archived" ? { kind: "change", datedName: name } : { kind: "discussion", slug: name }}
      loadDocument={(change, artifact) => library.archivedDocument(project, change, artifact)}
      loadCapabilities={(change) => library.archivedCapabilities(project, change)}
      loadStationTicket={(change, station) => library.archivedTicket(project, change, station)}
      loadDiscussionDocument={(slug) => detail.discussion(project, slug)}
      sourceDiscussions={sourcesOf(board, change?.fromDiscussions)}
      onOpenDiscussion={openDiscussion}
      onOpenContextDiscussion={openDiscussion}
      promotedChanges={discussion?.promotedTo.map(promoted)}
      onOpenPromotedChange={(name) => onOpen(changeDetail(board, name))}
      onOpenSpec={(name) => onOpen({ kind: "spec", name })}
      reviewStatus={change?.reviewStatus}
      verifyStatus={change?.verifyStatus}
      discussionKind={discussion?.kind}
      discussionTopic={discussion?.topic}
      createdBy={(change ?? discussion)?.createdBy}
      created={(change ?? discussion)?.created}
      archivedDate={change?.date}
      changes={changes}
      archivedChanges={archivedChanges}
      specNames={specs?.map(({ id }) => id)}
      discussionSlugs={discussions.map(({ slug }) => slug)}
    />
  );
}
