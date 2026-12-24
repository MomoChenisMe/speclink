import { useI18n } from "@speclink/ui";

import type { AgentActions } from "../agents";
import type { Project } from "../herdState";
import { shortcutText } from "../shortcuts";
import { PlusButton } from "./PlusButton";

export interface NewAgentButtonProps {
  project: Project;
  connected: boolean;
  actions: AgentActions;
}

/** 專案標題列的「＋」：在這個專案開預設的 agent。 */
export function NewAgentButton({ project: { path, name }, connected, actions }: NewAgentButtonProps) {
  const { t } = useI18n();
  const { starting } = actions;
  const label = t("new.agent").replace("{name}", name);
  return (
    <PlusButton
      label={label}
      title={[label, shortcutText("newAgent")].filter(Boolean).join(" ")}
      busy={starting === path}
      // 資料夾不見了也能按，按了才說得出原因。
      disabled={!connected || starting !== null}
      onClick={() => actions.start(path)}
    />
  );
}
