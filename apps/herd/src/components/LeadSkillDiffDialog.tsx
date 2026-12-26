import { useI18n } from "@speclink/ui";

import { leadSkill } from "../leadSkill";
import { DiffDialog } from "./GuideDiffDialog";

/** 統籌用的技能，舊的與新的逐行對照，每個有改變的檔案一段。 */
export function LeadSkillDiffDialog({ path, onClose }: { path: string; onClose: () => void }) {
  const { t } = useI18n();
  return <DiffDialog title={t("leadSkill.diff")} path={path} read={leadSkill.diff} onClose={onClose} />;
}
