// 專案設定的讀寫。欄位的意義見 apps/herd/core/src/project_settings.rs；六頁的畫面在 @speclink/ui。
import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ProjectSettingsProvider, SettingsSnapshot } from "@speclink/ui";

import { board } from "./board";
import type { AgentId, Project } from "./herdState";
import { speclink, type SpeclinkStatus } from "./speclink";

export interface ProjectSettings extends SettingsSnapshot {
  /** 在這個專案裡有「更新設定」技能的 agent。 */
  configAgents: AgentId[];
}

/** 失敗時 reject 一行字串：介面字典的鍵，或系統與引擎的原文；用 t() 顯示。 */
export const readProjectSettings = (project: string) => invoke<ProjectSettings>("read_project_settings", { project });

/** 六頁的讀寫。`first` 是已經讀到的，第一次就給它；`onRead` 在每次讀到時收到內容。 */
export function settingsOf(
  project: string,
  first: ProjectSettings,
  onRead: (settings: ProjectSettings) => void,
  t: (key: string) => string,
): ProjectSettingsProvider {
  let opening: ProjectSettings | null = first;
  // 共用的頁面直接顯示原因，先換成看得懂的字。
  const run = <T,>(command: string, args = {}) =>
    invoke<T>(command, { project, ...args }).catch((reason) => Promise.reject(t(String(reason))));
  const write = (command: string, args: object) => run<void>(command, args);
  return {
    kind: "local",
    policyWrite: true,
    readSettings: async () => {
      const settings = opening ?? (await readProjectSettings(project));
      opening = null;
      onRead(settings);
      return settings;
    },
    watch: (onChange) => {
      let live = true;
      // 先聽、再監看、最後才重讀，中間的改變才不會漏掉。檔案改變之後再監看一次，和看板相同。
      const follow = async () => {
        await listening;
        if (!live) return;
        // 監看掛不上時照樣能看，只是不會自己更新。
        await board.watch(project).catch(() => {});
        if (live) onChange();
      };
      const listening = listen<string>("project-changed", ({ payload }) => {
        if (live && payload === project) void follow();
      });
      void follow();
      return () => {
        live = false;
        void listening.then((stop) => stop());
        void board.watch(null).catch(() => {});
      };
    },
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

/** 哪些專案有本機的 Speclink，可以打開專案設定；讀不懂設定檔的也可以，原因寫在裡面。 */
export function useSettingsProjects(projects: Project[]) {
  const [found, setFound] = useState<Record<string, boolean>>({});
  /** 別的地方也問到了這個專案的狀態。 */
  const note = useCallback(
    (path: string, { state }: SpeclinkStatus) =>
      setFound((all) => ({ ...all, [path]: state === "ready" || state === "broken" })),
    [],
  );
  // 問不到時當成沒有改變：只是少一個入口，不必打斷使用者。
  const check = useCallback((path: string) => void speclink.status(path).then((status) => note(path, status), () => {}), [note]);
  const present = projects.filter(({ missing }) => !missing).map(({ path }) => path);
  const paths = present.join("\n");
  useEffect(() => {
    if (paths) paths.split("\n").forEach(check);
  }, [paths, check]);
  return { has: (path: string) => present.includes(path) && !!found[path], note, check };
}

/** 有沒儲存的修改時，要結束 app 會先收到 `onAsk`；沒有時直接結束。 */
export function useQuitGuard(unsaved: boolean, onAsk: () => void) {
  useEffect(() => void invoke("hold_quit", { hold: unsaved }), [unsaved]);
  useEffect(() => {
    const listening = listen("quit-asked", onAsk);
    return () => void listening.then((stop) => stop());
  }, [onAsk]);
}

export const quitApp = () => invoke<void>("quit_app");
