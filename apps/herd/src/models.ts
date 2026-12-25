// 開 agent 時用的模型與思考程度。欄位的意義見 apps/herd/core/src/models.rs。
import { useCallback, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

import type { KnownAgent } from "./agents";
import type { AgentId } from "./herdState";

type Translate = (key: string) => string;

/** 使用者選的；照 agent 自己的預設時是 null。 */
export interface ModelChoice {
  model: string | null;
  effort: string | null;
}

export interface Model {
  /** 交給 agent 的名稱。 */
  id: string;
  name: string;
  /** 支援的思考程度；沒有這一項時，那種 agent 接受的都可以選。 */
  efforts?: string[];
}

export interface ModelsHandle {
  /** 每種 agent 可以選的模型：還沒讀到的沒有，取不到清單的是 null。 */
  models: Partial<Record<AgentId, Model[] | null>>;
  /** 讀這種 agent 的模型，要等上幾秒；讀過的不再讀，上次取不到的再試一次。 */
  readModels: (agent: AgentId) => void;
}

export function useModels(): ModelsHandle {
  const [models, setModels] = useState<ModelsHandle["models"]>({});
  /** 讀過或正在讀的。 */
  const asked = useRef(new Set<AgentId>());
  const readModels = useCallback((agent: AgentId) => {
    if (asked.current.has(agent)) return;
    asked.current.add(agent);
    const show = (found?: Model[] | null) => setModels((all) => ({ ...all, [agent]: found }));
    show();
    invoke<{ models: Model[] | null }>("list_models", { agent })
      .then(({ models }) => models)
      .catch(() => null)
      .then((found) => {
        if (!found) asked.current.delete(agent);
        show(found);
      });
  }, []);
  return { models, readModels };
}

/** 選了這個模型時，可以選的思考程度。 */
export function effortsOf(agent: KnownAgent, models: Model[] | null | undefined, model: string | null): string[] {
  return models?.find(({ id }) => id === model)?.efforts ?? agent.efforts;
}

/** 換成這個模型；它不支援目前的思考程度時，思考程度回到預設。 */
export function withModel(agent: KnownAgent, models: Model[] | null | undefined, model: string | null): ModelChoice {
  const { effort } = agent;
  return { model, effort: effort && effortsOf(agent, models, model).includes(effort) ? effort : null };
}

/** 選的模型；沒有選時寫「照 agent 的預設」。 */
export const modelText = (model: string | null, t: Translate): string => model ?? t("models.default");

/** 思考程度的中文；沒有選時寫「照 agent 的預設」，不認得的原樣顯示。 */
export function effortText(effort: string | null, t: Translate): string {
  if (!effort) return t("models.default");
  const key = `effort.${effort}`;
  const known = t(key);
  return known === key ? effort : known;
}

export const isDefaultChoice = ({ model, effort }: ModelChoice) => model === null && effort === null;

/** 目前的選擇，例如「opus・高」：模型的名稱，與接在後面的思考程度。 */
export function choiceParts(choice: ModelChoice, t: Translate): { name: string; level: string } {
  return { name: modelText(choice.model, t), level: choice.effort ? `・${effortText(choice.effort, t)}` : "" };
}

/** 打開選單的按鈕的名稱。 */
export function modelLabel(agent: KnownAgent, t: Translate): string {
  const { name, level } = choiceParts(agent, t);
  return t("models.of")
    .replace("{name}", t(`agent.${agent.id}`))
    .replace("{current}", () => name + level);
}
