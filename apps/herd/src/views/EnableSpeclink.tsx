import { useState } from "react";
import { Folder } from "lucide-react";
import {
  Button,
  Callout,
  Card,
  cn,
  CommandChip,
  InlineMarks,
  NESTED_CARD_BUTTON,
  useI18n,
} from "@speclink/ui";

import { pickAgent, type AgentActions } from "../agents";
import { CheckRow } from "../components/CheckRow";
import type { AgentId, Project } from "../herdState";
import { speclink, type SpeclinkStatus } from "../speclink";

const INSTALL_COMMAND = "npm i -g @speclink/cli";
/** 啟用之後可以從這兩個技能開始。 */
const STARTS = ["discuss", "baseline"];
/** 啟用前與啟用後同一個寬度。 */
const PAGE = "mx-auto flex w-full max-w-[520px] flex-col pt-6";
const TITLE = "text-lg font-semibold";

export interface EnableSpeclinkProps {
  project: Project;
  status: SpeclinkStatus;
  /** 找不找得到 `speclink` 指令；還在找時是 null。 */
  command: boolean | null;
  actions: AgentActions;
  onRecheck: () => Promise<unknown>;
  /** 使用者選過「先不用」之後沒有。 */
  onLater?: () => void;
  /** 啟用完成，也決定好要不要開始了。 */
  onDone: () => void;
}

/** 替專案啟用 Speclink：先寫出會建立什麼，按了才寫；之後問從哪裡開始。 */
export function EnableSpeclink({ project: { path, name: title }, status, command, actions, onRecheck, onLater, onDone }: EnableSpeclinkProps) {
  const { t } = useI18n();
  const known = actions.list?.agents ?? [];
  const tools = status.tools.flatMap(({ id }) =>
    known.filter((one) => one.id === id).map((one) => ({ ...one, name: t(`agent.${id}`) })),
  );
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
    const first = pickAgent(chosen, actions.list?.default ?? null)!;
    return (
      <div className={cn(PAGE, "gap-3")}>
        <h3 className={TITLE}>{t("speclink.startTitle")}</h3>
        {STARTS.map((skill) => (
          <Card key={skill} size="nested" interactive className="relative">
            <button
              type="button"
              disabled={actions.starting !== null}
              className={cn("flex w-full flex-col gap-0.5 px-4 py-3 text-left disabled:opacity-50", NESTED_CARD_BUTTON)}
              onClick={() => {
                actions.start(path, { agent: first.id, prompt: `${first.skills}${skill}` });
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

  const creates = status.state !== "needsAdopt" ? "speclink.creates" : status.renames ? "speclink.renames" : "speclink.keeps";
  const names = chosen.map(({ name }) => name).join("、");
  return (
    <div className={cn(PAGE, "gap-4")}>
      <div className="flex flex-col gap-1">
        <h3 className={TITLE}>{t("speclink.title").replace("{name}", title)}</h3>
        <p className="text-muted-foreground">{t("speclink.desc")}</p>
      </div>
      {command === false && (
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
      <Card size="nested" className="flex flex-col items-start gap-2 p-4">
        <h4 className="flex items-center gap-2 text-sm font-semibold">
          <Folder aria-hidden="true" className="h-4.5 w-4.5 text-primary" />
          {t("speclink.here")}
        </h4>
        <p>{t("speclink.hereDesc")}</p>
        <div role="group" aria-label={t("speclink.tools")} className="-ml-2 flex flex-wrap">
          {tools.map(({ id, name, installed }) => (
            <CheckRow
              key={id}
              label={name}
              checked={chosen.some((one) => one.id === id)}
              disabled={busy}
              onChange={(on) => {
                const others = chosen.map((one) => one.id).filter((one) => one !== id);
                setPicked(on ? [...others, id] : others);
              }}
            >
              <span>{name}</span>
              {!installed && <span className="text-xs text-muted-foreground">{t("speclink.notInstalled")}</span>}
            </CheckRow>
          ))}
        </div>
        {known
          .filter(({ installed, skills }) => installed && !skills)
          .map(({ id }) => (
            <p key={id} className="text-xs text-muted-foreground">
              {t("speclink.noSkills").replace("{name}", t(`agent.${id}`))}
            </p>
          ))}
        <p className="text-xs leading-relaxed text-muted-foreground">
          <InlineMarks text={`${t(creates)}${names && t("speclink.installs").replace("{names}", names)}。`} />
        </p>
        <Button
          type="button"
          size="toolbar"
          disabled={busy || !command || chosen.length === 0}
          onClick={() =>
            void run(async () => {
              await speclink.enable(path, chosen.map(({ id }) => id));
              setEnabled(true);
            })
          }
        >
          {t("speclink.enable")}
        </Button>
      </Card>
      {error && (
        <Callout role="alert" tone="caution" title={t("speclink.failed")} className="my-0">
          {t(error)}
        </Callout>
      )}
      {onLater && (
        <Button type="button" variant="subtle" size="toolbar" className="-ml-3 -mt-2 self-start" disabled={busy} onClick={onLater}>
          {t("speclink.later")}
        </Button>
      )}
    </div>
  );
}
