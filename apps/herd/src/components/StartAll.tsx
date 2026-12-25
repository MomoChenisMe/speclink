import { ChevronDown } from "lucide-react";
import { Button, Callout, useI18n } from "@speclink/ui";

import { AgentIcon } from "../agentIcons";
import type { AgentId } from "../herdState";
import type { Batch } from "../work";
import { NoteTitle } from "./NoteTitle";

export interface StartAllButtonProps {
  /** 現在能一起開工的數量。 */
  count: number;
  /** 會開哪一種 agent。 */
  agent: AgentId;
  onClick: () => void;
  onChoose: (button: HTMLElement) => void;
}

/** 「提案中」標題與路線圖右上角的按鈕。小箭頭用 `onChoose` 打開技能跳窗，只開其中幾個。 */
export function StartAllButton({ count, agent, onClick, onChoose }: StartAllButtonProps) {
  const { t } = useI18n();
  return (
    // 欄最窄 220px，標題要放得下，兩個按鈕就排緊一點。
    <span className="-mr-1 flex items-center">
      <Button type="button" variant="secondary" size="sm" joined="start" className="gap-1.5 pl-2 pr-1" onClick={onClick}>
        {/* 標題列裡面比 209px 窄時，一欄不到 235px。 */}
        <span className="@max-[209px]/column:hidden">
          <AgentIcon agent={agent} />
        </span>{" "}
        {t("all.start").replace("{n}", String(count))}
      </Button>
      <Button type="button" variant="secondary" size="sm" joined="end" className="px-1" aria-label={t("all.choose")} title={t("all.choose")} onClick={({ currentTarget }) => onChoose(currentTarget)}>
        <ChevronDown aria-hidden="true" className="h-3.5 w-3.5" />
      </Button>
    </span>
  );
}

/** 整批開工進行到哪裡；停下來時寫出哪一個沒有建好、哪些還沒開工。 */
export function StartAllNotice({ batch, onStop, onDismiss }: { batch: Batch; onStop: () => void; onDismiss: () => void }) {
  const { t } = useI18n();
  const { plans, at, stopped } = batch;
  const name = plans[at].work.change!;
  const rest = plans.slice(at + 1).map(({ work }) => work.change);
  const text = (key: string) => t(key).replace("{name}", name).replace("{n}", String(at + 1)).replace("{total}", String(plans.length));
  if (!stopped) {
    return (
      <Callout role="status" tone="note" title={text("all.running")} className="my-0">
        <div className="flex items-center gap-2">
          <span>{text(rest.length > 0 ? "all.waits" : "all.last")}</span>
          <Button type="button" variant="outline" size="sm" className="ml-auto" onClick={onStop}>
            {t("all.stop")}
          </Button>
        </div>
      </Callout>
    );
  }
  return (
    <Callout
      role="alert"
      tone="warning"
      title={<NoteTitle onClose={onDismiss}>{text(`all.stopped.${stopped}`)}</NoteTitle>}
      className="my-0"
    >
      {t(`all.stopped.${stopped}Desc`)}
      {rest.length > 0 && t("all.rest").replace("{names}", rest.join("、"))}
    </Callout>
  );
}
