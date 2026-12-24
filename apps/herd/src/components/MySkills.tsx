import { useState } from "react";
import { PackageSearch } from "lucide-react";
import { Badge, EmptyState, Input, useI18n } from "@speclink/ui";

import { mySkillGroups, type MySkill } from "../panelRules";
import type { Scanned } from "../skillPicker";
import { SkillList } from "./SkillList";

interface MySkillsProps {
  /** 所選那種 agent 的名稱。 */
  agent: string;
  /** 還沒掃完時是 null。 */
  scan: Scanned | null;
  skills: MySkill[];
  value: string | null;
  onPick: (name: string) => void;
  autoFocus: boolean;
}

/** 使用者自己裝的技能，依用途分組，可以用名稱與說明搜尋。 */
export function MySkills({ agent, scan, skills, value, onPick, autoFocus }: MySkillsProps) {
  const { t } = useI18n();
  const [query, setQuery] = useState("");
  if (!scan) return <p className="px-2 text-muted-foreground">{t("column.reading")}</p>;
  if (scan.problem) return <p role="alert">{t(scan.problem)}</p>;
  const failed = scan.failed > 0 && (
    <p className="px-2 text-xs text-muted-foreground">{t("mine.failed").replace("{n}", String(scan.failed))}</p>
  );
  if (skills.length === 0) {
    const looked = t("mine.looked").replace("{agent}", agent).replace("{folders}", scan.folders.join("、"));
    return (
      <>
        <EmptyState icon={PackageSearch} title={t("mine.none")} description={looked} />
        {failed}
      </>
    );
  }
  const groups = mySkillGroups(skills, query).map(({ label, skills }) => ({
    label,
    items: skills.map(({ name, about, source }) => ({
      id: name,
      name,
      about,
      badge: <Badge variant="muted">{t(`mine.${source}`)}</Badge>,
    })),
  }));
  return (
    <>
      <SkillList label={t("picker.mine")} groups={groups} value={value} onPick={onPick}>
        <Input
          type="search"
          autoFocus={autoFocus}
          aria-label={t("mine.search")}
          placeholder={t("mine.search")}
          autoComplete="off"
          value={query}
          onChange={({ target }) => setQuery(target.value)}
        />
        {groups.length === 0 && <p className="px-2 text-muted-foreground">{t("mine.notFound")}</p>}
      </SkillList>
      {failed}
    </>
  );
}
