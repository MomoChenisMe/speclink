import { Loader2, Plus } from "lucide-react";
import { Button, useI18n } from "@speclink/ui";

import type { AgentActions } from "../agents";
import type { Project } from "../herdState";
import { shortcutText } from "../shortcuts";

export interface NewAgentButtonProps {
  project: Project;
  connected: boolean;
  actions: AgentActions;
}

/** 專案標題列的「＋」：在這個專案開預設的 agent。 */
export function NewAgentButton({ project: { path, name }, connected, actions }: NewAgentButtonProps) {
  const { t } = useI18n();
  const { starting } = actions;
  return (
    <Button
      type="button"
      variant="subtle"
      size="icon-xs"
      // 資料夾不見了也能按，按了才說得出原因。
      disabled={!connected || starting !== null}
      aria-busy={starting === path}
      aria-label={t("new.agent").replace("{name}", name)}
      title={[t("new.agent").replace("{name}", name), shortcutText("newAgent")].filter(Boolean).join(" ")}
      onClick={() => actions.start(path)}
    >
      {starting === path ? (
        <Loader2 aria-hidden="true" className="h-4 w-4 animate-spin motion-reduce:animate-none" />
      ) : (
        <Plus aria-hidden="true" className="h-4 w-4" />
      )}
    </Button>
  );
}
