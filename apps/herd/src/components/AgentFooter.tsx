import { useLayoutEffect, useRef, type ReactNode, type RefObject } from "react";
import { cn } from "@speclink/ui";

import type { StartIn } from "../appSettings";
import { waitingOrFirst, type Project, type Row } from "../herdState";
import { isFocusNowhere } from "../landing";
import { offersStep } from "../panelRules";
import type { Opener } from "../skillPicker";
import type { WorkHandle } from "../work";
import type { CardAgentProps } from "./CardAgent";
import { NextStep, StepItems, type NextStepProps } from "./NextStep";

/** 一張卡片的下一步與「⋯」裡的項目。 */
export type CardStep = Pick<NextStepProps, "about" | "steps" | "start" | "waiting" | "children" | "note"> & {
  /** 用這張卡片打開技能跳窗。沒有給時不畫「⋯」。 */
  onSkills?: (opener: Opener) => void;
};

export interface AgentFooterProps {
  /** 在做它的 agent，由上到下。 */
  agents: Row[];
  project: Project;
  work: WorkHandle;
  startIn: StartIn;
  card: CardStep;
  renderAgent: (row: Row, extra: Pick<CardAgentProps, "cardItems" | "menuRef">) => ReactNode;
}

/** 卡片最下面：在做它的 agent，與下一步那一列。沒有那一列時，「⋯」裡的項目併進其中一個 agent 的「⋯」：在等使用者的，都沒有在等時是最早開的。 */
export function AgentFooter({ agents, project, work, startIn, card, renderAgent }: AgentFooterProps) {
  const { about, steps, onSkills, children } = card;
  /** 這時放著卡片項目的那顆「⋯」。 */
  const menu = useRef<HTMLButtonElement>(null);
  const hasStep = offersStep(steps, agents, work.pending(project.path, about) !== null);
  const holder = hasStep ? undefined : waitingOrFirst(agents);
  const openSkills =
    onSkills &&
    (() => {
      const opener = menu.current;
      // 跳窗開著時 agent 可能開始忙，打開它的那一顆就不在了。
      onSkills(() => (opener?.isConnected ? opener : menu.current));
    });
  const items = openSkills && (
    <StepItems project={project} work={work} about={about} steps={steps} onSkills={openSkills}>
      {children}
    </StepItems>
  );
  return (
    <>
      {agents.length > 0 && (
        <div className={cn("flex flex-col divide-y divide-border", hasStep && "border-b border-border")}>
          {agents.map((row) => renderAgent(row, row === holder ? { cardItems: items, menuRef: menu } : {}))}
        </div>
      )}
      {hasStep && (
        <StepRow menu={menu}>
          <NextStep project={project} work={work} startIn={startIn} note="tooltip" {...card} menuRef={menu} onSkills={openSkills} />
        </StepRow>
      )}
    </>
  );
}

/** 下一步那一列。它消失時，還在上面或它的選單裡的焦點，移到 `menu` 換過去的那一顆。 */
function StepRow({ menu, children }: { menu: RefObject<HTMLButtonElement | null>; children: ReactNode }) {
  const row = useRef<HTMLDivElement>(null);
  useLayoutEffect(
    () => () => {
      const focused = document.activeElement;
      // 選單畫在別的地方，以按鈕的 id 認出是哪一顆的。
      const openedBy = focused?.closest("[role=menu]")?.getAttribute("aria-labelledby");
      const isInMenu = openedBy != null && openedBy === menu.current?.id;
      if (!isInMenu && !row.current?.contains(focused)) return;
      queueMicrotask(() => {
        if (isFocusNowhere()) menu.current?.focus();
      });
    },
    [menu],
  );
  return (
    <div ref={row} className="py-1.5 pl-2.5 pr-1.5">
      {children}
    </div>
  );
}
