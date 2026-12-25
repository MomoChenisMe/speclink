import { useState } from "react";
import { ArchivedDetailPage, ArchivedList, promotedLinks, useI18n, type ArchivedItem, type DiscussionItem } from "@speclink/ui";

import type { Board } from "../board";
import { useDocumentProps } from "../components/OpenDocument";
import { Unreadable } from "../components/Unreadable";
import { changeDetail, detail, discussionDetail, sourcesOf, type Detail } from "../detail";
import { library, useSpecNames } from "../library";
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

/** 已封存的變更或討論，兩個裡面只有一個。 */
type Archived = { change: ArchivedItem; discussion?: never } | { change?: never; discussion: DiscussionItem };

export type ArchivedDetailProps = SpecsPageProps & Archived & { board: Board };

/** 已封存的變更或討論的詳情，只能看。 */
export function ArchivedDetail({ project, reads, onOpen, change, discussion, board }: ArchivedDetailProps) {
  const { t } = useI18n();
  const documents = useDocumentProps(project, reads);
  const specNames = useSpecNames(project, reads);
  const { changes, archivedChanges } = board;
  const { active, archived } = board.discussions;
  const { createdBy, created } = change ?? discussion;
  const openDiscussion = (slug: string) => onOpen(discussionDetail(board, slug));

  return (
    <ArchivedDetailPage
      {...documents}
      target={change ? { kind: "change", datedName: change.datedName } : { kind: "discussion", slug: discussion.slug }}
      loadDocument={(change, artifact) => library.archivedDocument(project, change, artifact)}
      loadCapabilities={(change) => library.archivedCapabilities(project, change)}
      loadStationTicket={(change, station) => library.archivedTicket(project, change, station)}
      loadDiscussionDocument={(slug) => detail.discussion(project, slug)}
      sourceDiscussions={sourcesOf(board, change?.fromDiscussions)}
      onOpenDiscussion={openDiscussion}
      onOpenContextDiscussion={openDiscussion}
      promotedChanges={promotedLinks(discussion?.promotedTo ?? [], changes, archivedChanges, t)}
      onOpenPromotedChange={(name) => onOpen(changeDetail(board, name))}
      onOpenSpec={(name) => onOpen({ kind: "spec", name })}
      reviewStatus={change?.reviewStatus}
      verifyStatus={change?.verifyStatus}
      discussionKind={discussion?.kind}
      discussionTopic={discussion?.topic}
      createdBy={createdBy}
      created={created}
      archivedDate={change?.date}
      changes={changes}
      archivedChanges={archivedChanges}
      specNames={specNames}
      discussionSlugs={[...active, ...archived].map(({ slug }) => slug)}
    />
  );
}
