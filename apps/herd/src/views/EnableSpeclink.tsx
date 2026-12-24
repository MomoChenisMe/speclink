import { useState } from "react";
import { Button, Callout, Card, Checkbox, CommandChip, SettingsCard, useI18n } from "@speclink/ui";

import type { AgentActions } from "../agents";
import type { AgentId } from "../herdState";
import { speclink, type SpeclinkStatus } from "../speclink";

const INSTALL_COMMAND = "npm i -g @speclink/cli";
/** 啟用之後可以從這兩個技能開始。 */
const STARTS = ["discuss", "baseline"];

export interface EnableSpeclinkProps {
  /** 專案的路徑。 */
  project: string;
  status: SpeclinkStatus;
  actions: AgentActions;
  onRecheck: () => Promise<unknown>;
  /** 使用者選過「先不用」之後沒有。 */
  onLater?: () => void;
  /** 啟用完成，也決定好要不要開始了。 */
  onDone: () => void;
}

/** 替專案啟用 Speclink：先列出會寫什麼，按了才寫；之後問從哪裡開始。 */
export function EnableSpeclink({ project, status, actions, onRecheck, onLater, onDone }: EnableSpeclinkProps) {
  const { t } = useI18n();
  const known = actions.list?.agents ?? [];
  const tools = status.tools.flatMap(({ id, folder }) => known.filter((one) => one.id === id).map((one) => ({ ...one, folder })));
  /** 使用者改過的勾選；還沒改時是已安裝的。 */
  const [picked, setPicked] = useState<AgentId[] | null>(null);
  const chosen = tools.filter(({ id, installed }) => (picked ? picked.includes(id) : installed));
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [enabled, setEnabled] = useState(false);

  const run = async (work: () => Promise<unknown>) => {
    setBusy(true);
    setError(null);
    try {
      await work();
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  };

  if (enabled) {
    const first =
      chosen.find(({ id }) => id === actions.list?.default) ?? chosen.find(({ installed }) => installed) ?? chosen[0];
    return (
      <div className="mx-auto flex max-w-2xl flex-col gap-4">
        <h3 className="text-base font-semibold">{t("speclink.startTitle")}</h3>
        {STARTS.map((skill) => (
          <Card key={skill} size="nested" interactive>
            <button
              type="button"
              className="flex w-full flex-col gap-0.5 rounded-xl px-4 py-3 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring"
              onClick={() => {
                actions.start(project, { agent: first.id, prompt: `${first.skills}${skill}` });
                onDone();
              }}
            >
              <span className="text-sm font-medium">{t(`speclink.start.${skill}`)}</span>{" "}
              <span className="text-xs text-muted-foreground">
                {t(`speclink.start.${skill}Desc`).replace("{name}", first.name)}
              </span>
            </button>
          </Card>
        ))}
        <Button type="button" variant="outline" className="self-start" onClick={onDone}>
          {t("speclink.startLater")}
        </Button>
      </div>
    );
  }

  const adopts = status.state === "needsAdopt";
  const files = [
    { path: "speclink/", note: t(adopts ? (status.renames ? "speclink.file.renamed" : "speclink.file.kept") : "speclink.file.specs") },
    { path: ".speclink.yaml", note: t("speclink.file.config") },
    { path: ".gitignore", note: t("speclink.file.gitignore") },
    ...chosen.map(({ folder, name }) => ({
      path: `${folder}/speclink-*`,
      note: t("speclink.file.skills").replace("{name}", name),
    })),
  ];
  return (
    <div className="mx-auto flex max-w-2xl flex-col gap-5">
      <div className="flex flex-col gap-1">
        <h3 className="text-base font-semibold">{t("speclink.title")}</h3>
        <p className="text-muted-foreground">{t("speclink.desc")}</p>
        {adopts && <p>{t("speclink.adopts")}</p>}
      </div>
      {!status.command && (
        <Callout tone="warning" title={t("speclink.noCommand")} className="my-0">
          <p>{t("speclink.noCommandDesc")}</p>
          <div className="my-1 flex flex-wrap items-center gap-2">
            <CommandChip command={INSTALL_COMMAND} copyLabel={t("hc.copyInstall")} />
            <Button type="button" variant="outline" size="sm" disabled={busy} onClick={() => void run(onRecheck)}>
              {t("speclink.recheck")}
            </Button>
          </div>
        </Callout>
      )}
      <SettingsCard title={t("speclink.tools")}>
        {tools.map(({ id, name, installed }) => {
          const checked = chosen.some((one) => one.id === id);
          return (
            <label key={id} className="flex items-center gap-3 px-4 py-2.5">
              <Checkbox
                aria-label={name}
                checked={checked}
                disabled={busy}
                onCheckedChange={(on) => {
                  const others = chosen.map((one) => one.id).filter((one) => one !== id);
                  setPicked(on === true ? [...others, id] : others);
                }}
              />
              <span>{name}</span>
              {!installed && <span className="text-xs text-muted-foreground">{t("speclink.notInstalled")}</span>}
            </label>
          );
        })}
        {known.some(({ installed, skills }) => installed && !skills) && (
          <p className="px-4 py-2.5 text-xs text-muted-foreground">{t("speclink.antigravity")}</p>
        )}
      </SettingsCard>
      <SettingsCard title={t("speclink.files")}>
        <ul className="divide-y divide-border">
          {files.map(({ path, note }) => (
            <li key={path} className="flex items-baseline gap-3 px-4 py-2.5">
              <span className="shrink-0 font-mono text-xs">{path}</span>
              <span className="ml-auto text-right text-xs text-muted-foreground">{note}</span>
            </li>
          ))}
        </ul>
      </SettingsCard>
      {error && (
        <Callout role="alert" tone="caution" title={t("speclink.failed")} className="my-0">
          {t(error)}
        </Callout>
      )}
      <div className="flex gap-2">
        <Button
          type="button"
          disabled={busy || !status.command || chosen.length === 0}
          onClick={() =>
            void run(async () => {
              await speclink.enable(project, chosen.map(({ id }) => id));
              setEnabled(true);
            })
          }
        >
          {t("speclink.enable")}
        </Button>
        {onLater && (
          <Button type="button" variant="outline" disabled={busy} onClick={onLater}>
            {t("speclink.later")}
          </Button>
        )}
      </div>
    </div>
  );
}
