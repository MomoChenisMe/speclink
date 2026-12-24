import { useState } from "react";
import {
  applyThemePreference,
  readThemePreference,
  SettingsCard,
  SettingsChoice,
  SettingsPageHeader,
  SettingsRow,
  type ThemePreference,
  useI18n,
  writeThemePreference,
} from "@speclink/ui";

const APPEARANCES = ["system", "light", "dark"];

export function GeneralPage() {
  const { t } = useI18n();
  const [theme, setTheme] = useState(() => readThemePreference());
  const label = t("general.appearance");
  const choose = (value: string) => {
    const next = value === "system" ? null : (value as ThemePreference);
    setTheme(next);
    applyThemePreference(next);
    writeThemePreference(next);
  };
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
              value={theme ?? "system"}
              options={APPEARANCES.map((value) => ({ value, label: t(`general.appearance.${value}`) }))}
              onChange={choose}
            />
          }
        />
      </SettingsCard>
    </>
  );
}
