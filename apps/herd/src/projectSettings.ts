// 專案設定的讀寫。欄位的意義見 apps/herd/core/src/project_settings.rs；六頁的畫面在 @speclink/ui。
import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ProjectSettingsProvider, SettingsSnapshot } from "@speclink/ui";

import { followProject } from "./board";
import type { AgentId, Project } from "./herdState";
import { isBoard, speclink, type SpeclinkStatus } from "./speclink";

export interface ProjectSettings extends SettingsSnapshot {
  /** 在這個專案裡有「更新設定」技能的 agent。 */
  configAgents: AgentId[];
}

/** 失敗時 reject 一行字串：介面字典的鍵，或系統與引擎的原文；用 t() 顯示。 */
export const readProjectSettings = (project: string) => invoke<ProjectSettings>("read_project_settings", { project });

export interface FollowedSettings extends ProjectSettingsProvider {
  /** 重新監看並補讀一次；沒有人在監看時不做事。 */
  followAgain: () => void;
}

/** 六頁的讀寫。`first` 是已經讀到的，第一次就給它；`onRead` 在每次讀到時收到內容。 */
export function settingsOf(
  project: string,
  first: ProjectSettings,
  onRead: (settings: ProjectSettings) => void,
  t: (key: string) => string,
): FollowedSettings {
  let opening: ProjectSettings | null = first;
  let followAgain = () => {};
  let last: Promise<unknown> = Promise.resolve();
  /** 讀寫一次只做一件：重讀到一半時存檔，晚到的舊內容才不會蓋掉剛存好的。 */
  const inTurn = <T,>(act: () => Promise<T>): Promise<T> => {
    const done = last.then(act);
    last = done.catch(() => {});
    return done;
  };
  // 共用的頁面直接顯示原因，先換成看得懂的字。
  const run = <T,>(command: string, args = {}) =>
    inTurn(() => invoke<T>(command, { project, ...args })).catch((reason) => Promise.reject(t(String(reason))));
  const write = (command: string, args: object) => run<void>(command, args);
  return {
    kind: "local",
    policyWrite: true,
    readSettings: () =>
      inTurn(async () => {
        const settings = opening ?? (await readProjectSettings(project));
        opening = null;
        onRead(settings);
        return settings;
      }),
    watch: (onChange) => {
      const { follow, stop } = followProject(project, onChange);
      followAgain = follow;
      follow();
      return stop;
    },
    followAgain: () => followAgain(),
    writeAppTools: (tools) => write("write_tools", { tools }),
    writeWorkflowConfig: (fields) => write("write_workflow_fields", { fields }),
    writeWorkflowContext: (context) => write("write_workflow_content", { content: { context } }),
    writeWorkflowRules: (rules) => write("write_workflow_content", { content: { rules } }),
    writeWorkflowReview: (review) => write("write_workflow_content", { content: { review } }),
    writeWorkflowSubagentModel: (subagentModel) => write("write_workflow_content", { content: { subagentModel } }),
    readSchemas: () => run("read_schemas"),
    writeWorkflowSchema: (name) => write("write_schema", { name }),
    forkSchema: (source) => run("fork_schema", { source }),
    createSchema: (name) => write("create_schema", { name }),
    revealSchema: (path) => write("reveal_schema", { path }),
    deleteSchema: (name) => write("delete_schema", { name }),
  };
}

/** 每個專案的 Speclink：哪些可以打開專案設定（讀不懂設定檔的也可以，見 `isBroken`，原因寫在裡面），哪些的頁面是看板。 */
export function useSettingsProjects(projects: Project[]) {
  const [found, setFound] = useState<Record<string, SpeclinkStatus["state"] | undefined>>({});
  /** 別的地方也問到了這個專案的狀態。 */
  const note = useCallback(
    (path: string, { state }: SpeclinkStatus) => setFound((all) => ({ ...all, [path]: state })),
    [],
  );
  // 問不到時當成沒有改變：只是少一個入口，不必打斷使用者。
  const check = useCallback((path: string) => void speclink.status(path).then((status) => note(path, status), () => {}), [note]);
  const present = projects.filter(({ missing }) => !missing).map(({ path }) => path);
  const paths = present.join("\n");
  useEffect(() => {
    if (paths) paths.split("\n").forEach(check);
  }, [paths, check]);
  const isBroken = (path: string) => found[path] === "broken";
  return {
    has: (path: string) => present.includes(path) && (found[path] === "ready" || isBroken(path)),
    isBroken,
    /** 專案的頁面是看板，不是 agent 的清單；斷線時清單是空的，照最後一次問到的。 */
    hasBoard: (path: string) => isBoard(found[path]) && !projects.some((project) => project.path === path && project.missing),
    note,
    check,
  };
}

/** 有沒儲存的修改時，要結束 app 會先收到 `onAsk`；沒有時直接結束。 */
export function useQuitGuard(unsaved: boolean, onAsk: () => void) {
  const latest = useRef(onAsk);
  latest.current = onAsk;
  useEffect(() => void invoke("hold_quit", { hold: unsaved }), [unsaved]);
  useEffect(() => {
    const listening = listen("quit-asked", () => latest.current());
    return () => void listening.then((stop) => stop());
  }, []);
}

export const quitApp = () => invoke<void>("quit_app");
