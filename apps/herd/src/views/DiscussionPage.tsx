import { DiscussionDetailPage, type DiscussionItem } from "@speclink/ui";

import type { Board } from "../board";
import { detail, discussionDetail } from "../detail";
import { useSpecNames } from "../library";
import type { DetailPageProps, SharedProps } from "./DetailPage";

export interface DiscussionPageProps extends Pick<DetailPageProps, "project" | "onOpen"> {
  discussion: DiscussionItem;
  board: Board;
  /** 變更與討論的詳情相同的部分。 */
  shared: SharedProps;
}

/** 討論的詳情，整頁與右欄都用。 */
export function DiscussionPage({ discussion, board, shared, project, onOpen }: DiscussionPageProps) {
  const { active, archived } = board.discussions;
  const specNames = useSpecNames(project.path, shared.refreshGen);
  return (
    <DiscussionDetailPage
      {...shared}
      discussion={discussion}
      loadDocument={(slug) => detail.discussion(project.path, slug)}
      changes={board.changes}
      archivedChanges={board.archivedChanges}
      discussionSlugs={[...active, ...archived].map(({ slug }) => slug)}
      onOpenChangeCard={(name) => onOpen({ kind: "change", name })}
      onOpenArchivedChange={(name) => onOpen({ kind: "archived", name })}
      onOpenDiscussion={(slug) => onOpen(discussionDetail(board, slug))}
      specNames={specNames}
      onOpenSpec={(name) => onOpen({ kind: "spec", name })}
      specDir={board.specDir}
    />
  );
}
