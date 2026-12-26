// 開 agent、等它出現在清單上，以及關掉之後的提示。
import { useCallback, useEffect, useRef, useState } from "react";
import { useI18n } from "@speclink/ui";
import { toast } from "sonner";

import { agents, startProblem, useAskedAgent, type AgentActions, type AgentsHandle, type Start, type StartError } from "./agents";
import { useShowSkillsMissing } from "./components/SkillsMissing";
import type { HerdState, Project } from "./herdState";
import { isDefaultChoice } from "./models";
import { notShownText } from "./notShown";
import { useShowError } from "./showError";

/** 在等它出現在清單上的 agent。 */
interface Awaited {
  /** 在哪個專案開的；由網址指定的是 null，它不在左欄時要說明原因。 */
  project: string | null;
  /** 還在開的時候是 null。 */
  address: string | null;
  /** 出現時切換過去。使用者去了別的地方就不切換，免得搶走畫面。 */
  follow: boolean;
}

/** `onTools` 打開這個專案的「AI 工具」，在那裡安裝技能。 */
export function useLauncher(
  { connection, projects, unlisted, reading }: HerdState,
  { list, choicesSaved }: AgentsHandle,
  onTools: (project: Pick<Project, "path" | "name">) => void,
) {
  const { t } = useI18n();
  const showError = useShowError();
  const showSkillsMissing = useShowSkillsMissing();
  const [awaited, setAwaited] = useState<Awaited | null>(null);
  /** 要在這個專案開 agent，但沒有安裝。 */
  const [installing, setInstalling] = useState<string | null>(null);
  useAskedAgent(useCallback((address) => setAwaited({ project: null, address, follow: true }), []));

  const { address = null, project: starting = null } = awaited ?? {};
  const home = projects.find(({ rows }) => rows.some((item) => item.address === address));
  if (home && !awaited?.follow) setAwaited(null);

  const settled = connection.state === "connected" && !reading;
  useEffect(() => {
    if (!address || starting || !settled) return;
    setAwaited(null);
    const running = unlisted.find((one) => one.address === address);
    const { title, description } = notShownText(address, running, t);
    toast(title, { description });
  }, [address, starting, settled, unlisted, t]);

  // 過一陣子才用到：關掉之後的提示還留在畫面上時，與剛開的 agent 滿 3 秒時，要看那一刻的狀態。
  const latest = useRef({ starting, settled, list, onTools });
  latest.current = { starting, settled, list, onTools };
  /** 在清單上出現過的編號。 */
  const seen = useRef(new Set<string>());
  for (const { rows } of projects) for (const row of rows) seen.current.add(row.address);

  /** 要開的這一種選過模型或思考程度；沒有寫哪一種時看預設的。 */
  const hasChoice = ({ agent }: Start) => {
    const { agents: known = [], default: usual } = latest.current.list ?? {};
    const one = known.find(({ id }) => id === (agent ?? usual));
    return one !== undefined && !isDefaultChoice(one);
  };

  /** 等 3 秒，說明它有沒有開起來。出現在清單上之後才結束的，看它是不是以錯誤結束。`start` 是開新的 agent 時的。 */
  const watch = async (opened: string, start?: Start) => {
    const chosen = start !== undefined && hasChoice(start);
    const failed = await agents.failedToStart(opened).catch(() => false);
    setAwaited((now) => (now?.address === opened ? null : now));
    const missing = latest.current.settled && !seen.current.has(opened);
    if (!failed && !missing) return;
    toast.error(t("start.gone"), { description: t("start.goneDesc") + (chosen ? t("start.goneModel") : "") });
  };

  /** 說明為什麼開不了。 */
  const explain = (project: string, error: StartError) => {
    const name = projects.find(({ path }) => path === project)?.name ?? project;
    if (error.kind === "notInstalled") setInstalling(project);
    else if (error.kind === "skillMissing") showSkillsMissing(name, error.agent, () => latest.current.onTools({ path: project, name }));
    else showError(startProblem(error));
  };

  /** 正在開別的時候不開；回傳有沒有開。`done` 收到沒有開起來的原因；開好時是 null，後面接著編號。 */
  const open = (
    project: string,
    run: () => Promise<string>,
    start?: Start,
    done: (error: StartError | null, address?: string) => void = (error) => error && explain(project, error),
  ): boolean => {
    if (latest.current.starting) return false;
    // 畫面更新之前再按一次也要擋住；更新之後由上面的指派接手。
    latest.current.starting = project;
    setAwaited({ project, address: null, follow: true });
    const settle = (address: string | null) =>
      setAwaited((now) => {
        if (now?.project !== project || now.address) return now;
        return address ? { ...now, address } : null;
      });
    const opened = (address: string) => {
      settle(address);
      void watch(address, start);
      done(null, address);
    };
    run().then(opened, (error: StartError) => {
      settle(null);
      done(error);
    });
    return true;
  };
  const startIn = (project: string, start: Start, done?: (error: StartError | null, address?: string) => void) =>
    open(project, () => choicesSaved().then(() => agents.start(project, start)), start, done);
  const reopen = (project: string) => open(project, () => agents.reopen(project));

  /** 說明關掉了什麼，能重新打開時附上按鈕。 */
  const announceClosed: AgentActions["closed"] = (project, rows, reopens, note) => {
    const keeper = !reopens && rows.find(({ agent }) => agent !== "other" && agent !== "terminal");
    if (!reopens && !keeper && !note) return;
    const title = {
      0: t("close.none"),
      1: t("close.closed").replace("{address}", rows[0]?.address),
    }[rows.length];
    toast(title ?? t("close.closedMany").replace("{n}", String(rows.length)), {
      // 同一個專案只能重新打開最後關掉的，舊的提示就換掉。
      id: `closed ${project}`,
      description: [note, keeper && t("close.kept").replace("{name}", t(`agent.${keeper.agent}`))].filter(Boolean).join(" "),
      action: reopens
        ? {
            label: t("close.reopen"),
            // 現在不能開的話，留著提示讓使用者再按。
            onClick: (event) => {
              if (!reopen(project)) event.preventDefault();
            },
          }
        : null,
    });
  };

  return {
    /** 正在哪個專案開；開好之前不能再開別的。 */
    starting,
    /** `onOpened` 在開好時收到它的編號；沒有開起來時由這裡說明原因。正在開別的時候不開，回傳有沒有開。 */
    start: (project: string, start: Start = {}, onOpened?: (address: string) => void) =>
      startIn(project, start, (error, address) => (error ? explain(project, error) : onOpened?.(address!))),
    /** 和 `start` 相同，主區會切換過去，但由呼叫端說明沒有開起來的原因；開好時是 null。 */
    launchAndEnter: (project: string, start: Start) =>
      new Promise<StartError | null>((done) => {
        if (!startIn(project, start, done)) done({ kind: "failed", reason: "work.opening" });
      }),
    /** 別處剛開好的 agent：出現時切換過去。 */
    enter: (project: string, address: string) => setAwaited({ project, address, follow: true }),
    reopen,
    announceClosed,
    watch,
    explain,
    /** 出現了，要切換過去的 agent。 */
    arrived:
      home && awaited?.follow ? { project: home.path, row: home.rows.find((item) => item.address === address)! } : null,
    /** 使用者去了別的地方。 */
    leave: () => setAwaited((now) => (now?.project ? { ...now, follow: false } : null)),
    installing,
    dismissInstall: () => setInstalling(null),
  };
}
