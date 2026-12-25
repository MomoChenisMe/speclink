import { useEffect, useRef } from "react";
import { useI18n } from "@speclink/ui";

import type { AgentList } from "../agents";
import { useFollowedBoard, type Board } from "../board";
import type { Project } from "../herdState";
import { changeAgents, workRules } from "../panelRules";
import { isMarked, offerSteps, stepsToOffer, type WorkHandle } from "../work";

/** 整批開工時，一個 agent 要在這段時間內建好 worktree。 */
const LIMIT_MS = 5 * 60_000;

export interface FollowWorkProps {
  project: Project;
  list: AgentList | null;
  work: WorkHandle;
  /** 讀到新的看板；左欄用它寫出每個 agent 做到哪裡。 */
  onRead: (project: string, board: Board) => void;
}

/** 跟著一個不一定在主區的專案：把看板交給左欄、把下一步交給 flockbell；整批開工時，等這一個的 worktree 建好再開下一個。不畫東西。 */
export function FollowWork({ project, list, work, onRead }: FollowWorkProps) {
  const { path, rows } = project;
  const { t } = useI18n();
  const { data } = useFollowedBoard(path);
  useEffect(() => {
    if (data) onRead(path, data);
  }, [path, data, onRead]);

  const steps = data && rows.some(isMarked) && stepsToOffer(data, rows, workRules(data, project, list, work.coming(path)), t);

  // 左欄一直在更新，下一步不同了才再給一次。
  const offered = JSON.stringify(steps);
  useEffect(() => {
    const now = JSON.parse(offered);
    if (now) void offerSteps(path, now);
  }, [path, offered]);

  const batch = work.batch(path);
  const waiting = batch && !batch.stopped ? batch : null;
  const address = waiting?.address ?? null;
  const find = (name?: string) => data?.changes.find((change) => change.name === name);
  const isBuilt = waiting !== null && Boolean(find(waiting.plans[waiting.at].work.change)?.worktree);
  /** 最後一個有結果的 agent。它建好之後、畫面換成下一個之前，不能再算一次。 */
  const settled = useRef<string | null>(null);
  useEffect(() => {
    const isOver = isBuilt || (address !== null && work.hasEnded(address));
    // 斷線時開不了下一個，接回來再算。
    if (address === null || settled.current === address || !isOver || !work.isLive) return;
    settled.current = address;
    const isTaken = (name: string) => {
      const change = find(name);
      return change !== undefined && changeAgents(change, rows).length > 0;
    };
    if (isBuilt) work.startNext(path, isTaken);
    else work.stopAll(path, "ended");
  });

  const isAsking = rows.some((row) => row.address === address && row.state === "blocked");
  // 斷線時看不出它是不是在等使用者。
  useDeadline(address, isAsking || !work.isLive, () => work.stopAll(path, "late"));
  return null;
}

/** `LIMIT_MS` 後呼叫 `onPass`。`paused` 的時間不算；換了 `key` 就重新計時，null 時不計時。 */
function useDeadline(key: string | null, paused: boolean, onPass: () => void) {
  const latest = useRef(onPass);
  latest.current = onPass;
  const left = useRef({ key, ms: LIMIT_MS });
  if (left.current.key !== key) left.current = { key, ms: LIMIT_MS };
  useEffect(() => {
    if (key === null || paused) return;
    const clock = left.current;
    // 不看時刻：電腦睡著的時間不算。
    const began = performance.now();
    const timer = setTimeout(() => latest.current(), clock.ms);
    return () => {
      clearTimeout(timer);
      clock.ms -= performance.now() - began;
    };
  }, [key, paused]);
}
