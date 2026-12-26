import { useCallback } from "react";
import { CopyButton, useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { reasonText } from "../guide";
import type { LeadSkillStatus } from "../leadSkill";
import { UNTIL_CLOSED } from "../showError";
import type { NotGiven } from "./SendSelection";

/** 說明為什麼沒有放進輸入框，並可以把要放的那一句複製出來。 */
export function useShowNotFilled() {
  const { t } = useI18n();
  return useCallback(
    (address: string, { key, text }: NotGiven, prompt: string) => {
      // 共用的那一句叫使用者再按一次，但這裡沒有可以再按的。
      const reason = key === "side.send.offline" ? t("lead.offline") : text;
      toast.error(t("lead.notFilled").replace("{address}", address), {
        id: "lead-not-filled",
        // 使用者要複製之後自己貼上。
        ...UNTIL_CLOSED,
        description: (
          <span className="flex flex-col items-start gap-1.5">
            <span>
              {reason}
              {t("lead.pasteIt")}
            </span>
            <CopyButton value={prompt} label={t("lead.copy")} size="sm" />
          </span>
        ),
      });
    },
    [t],
  );
}

/** 說明統籌用的技能為什麼不能用，與它在哪裡。 */
export function useShowUnusable() {
  const { t } = useI18n();
  return useCallback(
    ({ path, reason }: LeadSkillStatus) =>
      void toast.error(t("leadSkill.unusable"), {
        id: "lead-skill-unusable",
        // 使用者要照著去看那個資料夾。
        ...UNTIL_CLOSED,
        description: (
          <span className="flex flex-col gap-1">
            <span>
              {t("leadSkill.noMain")}
              {reason && reasonText(reason, t)}
            </span>
            <span className="break-all">{path}</span>
          </span>
        ),
      }),
    [t],
  );
}
