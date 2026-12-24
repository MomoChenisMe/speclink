// 哪個 agent 在做哪張卡片，用 Herdr 面板的規則。前端只有這個檔案引用面板的程式。
import type { ChangeItem, DiscussionItem } from "@speclink/ui";

import {
  changeAgents as changeAgentsOf,
  discussionAgents as discussionAgentsOf,
} from "../../../integrations/herdr/mods/speclink/model.js";
import type { Row } from "./herdState";

/** 面板的規則看的形狀。 */
const asPanel = ({ address, state, folder, work }: Row) => ({
  address,
  status: state,
  cwd: folder,
  labels: {
    "speclink.change": work.change,
    "speclink.discussion": work.discussion,
    "speclink.skill": work.skill,
    "speclink.focus": work.focus,
  },
});

/** 規則挑出來的，依 `rows` 原本的順序；一般終端機不算 agent。 */
function pick(rows: Row[], rule: (agents: ReturnType<typeof asPanel>[]) => { address: string }[]): Row[] {
  const agents = rows.filter(({ agent }) => agent !== "terminal");
  const picked = new Set(rule(agents.map(asPanel)).map(({ address }) => address));
  return agents.filter(({ address }) => picked.has(address));
}

/** 在做這個變更的 agent：標籤寫著它，或工作資料夾在它的 worktree 裡；寫完提案停下來的不算。 */
export const changeAgents = (change: ChangeItem, rows: Row[]) => pick(rows, (agents) => changeAgentsOf(change, agents));

/** 在談這個討論的 agent。 */
export const discussionAgents = (discussion: DiscussionItem, rows: Row[]) =>
  pick(rows, (agents) => discussionAgentsOf(discussion, agents));
