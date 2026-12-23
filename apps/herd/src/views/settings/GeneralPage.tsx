import { SettingsCard, SettingsChoice, SettingsPageHeader, SettingsRow, useI18n } from "@speclink/ui";

import type { Appearance } from "../../appSettings";
import type { SettingsPageProps } from "../../settingsCatalog";

const APPEARANCES: Appearance[] = ["system", "light", "dark"];

export function GeneralPage({ appearance, onAppearance }: SettingsPageProps) {
  const { t } = useI18n();
  const label = t("general.appearance");
  return (
    <>
      <SettingsPageHeader title={t("settings.general")} />
      <SettingsCard title={t("general.interface")}>
        <SettingsRow
          label={label}
          description={t("general.appearanceDesc")}
          control={
            <SettingsChoice
              ariaLabel={label}
              value={appearance}
              options={APPEARANCES.map((value) => ({ value, label: t(`general.appearance.${value}`) }))}
              onChange={(value) => onAppearance(value as Appearance)}
            />
          }
        />
      </SettingsCard>
    </>
  );
}
