import { DiscussionDetailPage, type DiscussionItem } from "@speclink/ui";

import type { Board } from "../board";
import { detail } from "../detail";
import type { DetailPageProps, SharedProps } from "./DetailPage";

export interface DiscussionPageProps extends Pick<DetailPageProps, "project" | "onOpen"> {
  discussion: DiscussionItem;
  board: Board;
  /** 變更與討論的詳情相同的部分。 */
  shared: SharedProps;
}

/** 討論的詳情，整頁與右欄都用。 */
export function DiscussionPage({ discussion, board, shared, project, onOpen }: DiscussionPageProps) {
  return (
    <DiscussionDetailPage
      {...shared}
      discussion={discussion}
      loadDocument={(slug) => detail.discussion(project.path, slug)}
      changes={board.changes}
      archivedChanges={board.archivedChanges}
      // 記錄裡提到的討論，只有還沒封存的可以點開。
      discussionSlugs={board.discussions.active.map(({ slug }) => slug)}
      onOpenChangeCard={(name) => onOpen({ kind: "change", name })}
      onOpenDiscussion={(slug) => onOpen({ kind: "discussion", name: slug })}
      specDir={board.specDir}
    />
  );
}
