import { PackageSearch } from "lucide-react";
import { Badge, Callout, EmptyState, SearchField, useI18n } from "@speclink/ui";

import type { MySkill } from "../panelRules";
import type { Scanned } from "../skillPicker";
import { SkillList } from "./SkillList";

interface MySkillsProps {
  /** 所選那種 agent 的名稱。 */
  agent: string;
  /** 還沒掃完時是 null。 */
  scan: Scanned | null;
  /** 沒有任何自己的技能；不是搜尋找不到。 */
  isEmpty: boolean;
  /** 符合搜尋的，依用途分組。 */
  groups: { label: string; skills: MySkill[] }[];
  query: string;
  onSearch: (query: string) => void;
  value: string | null;
  onPick: (name: string) => void;
  autoFocus: boolean;
}

/** 使用者自己裝的技能，可以用名稱與說明搜尋。 */
export function MySkills({ agent, scan, isEmpty, groups, query, onSearch, value, onPick, autoFocus }: MySkillsProps) {
  const { t } = useI18n();
  if (!scan) return <p className="p-4 text-muted-foreground">{t("column.reading")}</p>;
  if (scan.problem) {
    return (
      <Callout role="alert" tone="warning" title={t("mine.unreadable").replace("{agent}", agent)} className="m-2">
        {t(scan.problem)}
      </Callout>
    );
  }
  const failed = scan.failed > 0 && (
    <p className="px-4 py-2 text-xs text-muted-foreground">{t("mine.failed").replace("{n}", String(scan.failed))}</p>
  );
  if (isEmpty) {
    const looked = t("mine.looked").replace("{agent}", agent).replace("{folders}", scan.folders.join("、"));
    return (
      <>
        <EmptyState icon={PackageSearch} title={t("mine.none")} description={looked} />
        {failed}
      </>
    );
  }
  const items = ({ name, about, source }: MySkill) => ({
    id: name,
    name,
    about: [t(`mine.${source}`), about].filter(Boolean).join("，"),
    end: <Badge variant="muted" className="shrink-0">{t(`mine.${source}`)}</Badge>,
  });
  return (
    <>
      <SkillList
        label={t("picker.mine")}
        groups={groups.map(({ label, skills }) => ({ label, items: skills.map(items) }))}
        value={value}
        onPick={onPick}
      >
        <SearchField label={t("mine.search")} placeholder={t("mine.search")} value={query} onChange={onSearch} autoFocus={autoFocus} />
        {groups.length === 0 && <p className="px-2 text-muted-foreground">{t("mine.notFound")}</p>}
      </SkillList>
      {failed}
    </>
  );
}
