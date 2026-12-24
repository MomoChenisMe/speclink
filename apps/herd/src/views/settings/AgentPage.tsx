import { useEffect, useRef, useState, type FormEvent } from "react";
import {
  Button,
  SettingsCard,
  SettingsChoice,
  SettingsPageHeader,
  SettingsRow,
  Switch,
  useI18n,
} from "@speclink/ui";

import { agents, offered } from "../../agents";
import type { StartIn } from "../../appSettings";
import { ExactInput } from "../../components/ExactInput";
import { ModelButton } from "../../components/ModelPicker";
import type { SettingsPageProps } from "../../settingsCatalog";

const START_IN: StartIn[] = ["ask", "worktree", "main"];

export function AgentPage({ agents: actions, startIn }: SettingsPageProps) {
  const { list, refresh, change } = actions;
  const { t } = useI18n();
  const [busy, setBusy] = useState(false);
  // 這段期間可能裝了別的 agent，每次打開這一頁都重新找。
  useEffect(() => refresh(true), [refresh]);

  const run = async (action: Parameters<typeof change>[0]) => {
    setBusy(true);
    const changed = await change(action);
    setBusy(false);
    return changed;
  };

  const choices = list ? offered(list, t) : [];
  const installed = list?.agents.filter((agent) => agent.installed) ?? [];
  return (
    <>
      <SettingsPageHeader title={t("settings.agent")} description={t("agents.desc")} />
      {choices.length > 0 && (
        <SettingsCard title={t("agents.defaultCard")}>
          <SettingsRow
            label={t("agents.default")}
            description={t("agents.defaultDesc")}
            control={
              <SettingsChoice
                ariaLabel={t("agents.default")}
                value={list?.default ?? ""}
                options={choices.map(({ id, name }) => ({ value: id, label: name }))}
                disabled={busy}
                onChange={(id) => void run(agents.setDefault(id))}
              />
            }
          />
        </SettingsCard>
      )}
      <SettingsCard title={t("work.start")}>
        <SettingsRow
          label={t("startIn.label")}
          description={t("startIn.desc")}
          control={
            <SettingsChoice
              ariaLabel={t("startIn.label")}
              value={startIn.value}
              options={START_IN.map((value) => ({ value, label: t(`startIn.${value}`) }))}
              disabled={startIn.busy}
              onChange={(value) => void startIn.choose(value as StartIn)}
            />
          }
        />
      </SettingsCard>
      <SettingsCard title={t("agents.found")}>
        {installed.map((agent) => {
          const { id, hidden } = agent;
          const name = t(`agent.${id}`);
          const isDefault = id === list?.default;
          return (
            <SettingsRow
              key={id}
              label={name}
              description={isDefault ? t("agents.defaultStays") : undefined}
              control={
                <>
                  <ModelButton agent={agent} actions={actions} />
                  <Switch
                    aria-label={name}
                    checked={!hidden}
                    disabled={busy || isDefault}
                    onCheckedChange={(on) => void run(agents.setHidden(id, !on))}
                  />
                </>
              }
            />
          );
        })}
        {installed.length === 0 && (
          <p className="px-4 py-3 text-muted-foreground">{t(list ? "guide.noAgents" : "column.reading")}</p>
        )}
      </SettingsCard>
      <SettingsCard title={t("agents.own")}>
        {list?.custom.map(({ id, name, command }) => (
          <SettingsRow
            key={id}
            label={name}
            description={<span className="break-all font-mono">{command}</span>}
            control={
              <Button
                type="button"
                variant="outline"
                size="sm"
                disabled={busy}
                aria-label={t("agents.removeOf").replace("{name}", name)}
                onClick={() => void run(agents.removeCustom(id))}
              >
                {t("agents.remove")}
              </Button>
            }
          />
        ))}
        <AddAgent busy={busy} onAdd={(name, command) => run(agents.addCustom(name, command))} />
      </SettingsCard>
    </>
  );
}

const FIELDS = ["name", "command"] as const;
type Field = (typeof FIELDS)[number];
const BLANK = { name: "", command: "" };

/** 加入自己的 agent：一個名稱與一行指令。 */
function AddAgent({ busy, onAdd }: { busy: boolean; onAdd: (name: string, command: string) => Promise<boolean> }) {
  const { t } = useI18n();
  const form = useRef<HTMLFormElement>(null);
  const [values, setValues] = useState(BLANK);
  /** 按「加入」時還沒填的那一格。 */
  const [missing, setMissing] = useState<Field | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    const empty = FIELDS.find((field) => !values[field].trim()) ?? null;
    setMissing(empty);
    if (empty) form.current?.querySelector<HTMLInputElement>(`[name=${empty}]`)?.focus();
    else if (await onAdd(values.name, values.command)) setValues(BLANK);
  };

  return (
    <form ref={form} onSubmit={(event) => void submit(event)} className="flex flex-col gap-2 px-4 py-3">
      <p className="text-xs text-muted-foreground">{t("agents.addDesc")}</p>
      <div className="flex items-start gap-2">
        {FIELDS.map((field) => (
          <div key={field} className={field === "name" ? "w-36 shrink-0" : "min-w-0 flex-1"}>
            <ExactInput
              name={field}
              aria-label={t(`agents.${field}`)}
              placeholder={t(`agents.${field}`)}
              value={values[field]}
              problem={missing === field ? t(`error.${field}Required`) : null}
              onChange={(value) => {
                setValues({ ...values, [field]: value });
                setMissing((now) => (now === field ? null : now));
              }}
            />
          </div>
        ))}
        <Button type="submit" variant="outline" size="toolbar" disabled={busy}>
          {t("add.confirm")}
        </Button>
      </div>
    </form>
  );
}
