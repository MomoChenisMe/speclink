import { useState, type ReactNode } from "react";
import { ChevronDown, Maximize2, PanelRightClose, TextCursorInput } from "lucide-react";
import {
  Button,
  Callout,
  ChangeCard,
  changeStage,
  cn,
  DISCUSSION_TONE,
  DiscussionCard,
  isCollapsedPromoted,
  PlanCycleNote,
  REVEAL_ON_GROUP_HOVER,
  SectionHeader,
  STAGE_BADGE,
  STAGE_BAR,
  useI18n,
} from "@speclink/ui";

import type { StartIn } from "../appSettings";
import type { Board } from "../board";
import type { Marked } from "../detail";
import type { Project, Row } from "../herdState";
import { asOffline, changeAgents, discussionAgents, type WorkRules } from "../panelRules";
import { useShowError } from "../showError";
import { boardGroups, type BoardGroup, type BoardItem, type GroupId, type SideBoardState } from "../sideBoard";
import type { OpenSkills } from "../skillPicker";
import { waitingFor } from "../views/BoardView";
import type { WorkHandle } from "../work";
import { AgentFooter } from "./AgentFooter";
import { AgentLine } from "./CardAgent";
import { CardMenu, RevertItem } from "./CardMenu";
import { LookupButton } from "./LookupPanel";
import { RevertChange } from "./RevertChange";
import type { GiveText } from "./SendSelection";
import { SideFrame } from "./SideFrame";

/** 每一組的名稱與數量的顏色，和看板的欄相同。 */
const GROUPS: Record<GroupId, { label: string; badge: string }> = {
  proposed: { label: "stage.proposed", badge: STAGE_BADGE.proposed },
  "in-progress": { label: "stage.in-progress", badge: STAGE_BADGE["in-progress"] },
  ready: { label: "stage.ready", badge: STAGE_BADGE.ready },
  discussions: { label: "discussion.heading", badge: DISCUSSION_TONE.badge },
  promoted: { label: "ddrawer.stationPromoted", badge: DISCUSSION_TONE.badge },
};

/** 一組先列幾項。 */
const FEW = 5;

export interface SideBoardProps {
  /** 終端機裡的 agent，還沒有標記。 */
  row: Row;
  project: Project;
  connected: boolean;
  /** 最後一次讀到的；還沒讀到時是 null。 */
  data: Board | null;
  /** 最近一次讀不到的原因。 */
  problem: string | null;
  refresh: () => Promise<void>;
  rules: WorkRules | null;
  work: WorkHandle;
  startIn: StartIn;
  state: SideBoardState;
  /** 在同一欄打開一項。 */
  onPick: (item: Marked) => void;
  /** 進入正在做的 agent。 */
  onEnter: (row: Row) => void;
  onSkills: OpenSkills;
  onLookUp: () => void;
  /** 打開完整的看板。 */
  onExpand: () => void;
  onClose: () => void;
  /** 把名稱放進終端機。 */
  onGive: GiveText;
}

/** 終端機右邊的看板清單：和看板相同的卡片排成一欄，依階段分組。 */
export function SideBoard(props: SideBoardProps) {
  const { row, project, connected, data, problem, refresh, rules, work, startIn, state, onPick, onEnter, onSkills, onLookUp, onExpand, onClose, onGive } = props;
  const { t } = useI18n();
  /** 使用者正在確認要不要退回的變更。 */
  const [reverting, setReverting] = useState<string | null>(null);

  const cardOf = ({ change, discussion }: BoardItem) => {
    const about = change ? { change: change.name } : { discussion: discussion.slug };
    const name = change?.name ?? discussion!.slug;
    const agents = change ? changeAgents(change, project.rows) : discussionAgents(discussion, project.rows);
    const steps = change ? rules!.steps(change) : rules!.discussion(discussion);
    const start = change ? rules!.start(change) : null;
    const footer = (
      <AgentFooter
        agents={agents}
        project={project}
        work={work}
        startIn={startIn}
        card={{
          about,
          steps: connected ? steps : { next: steps.next && asOffline(steps.next), others: [] },
          start: connected ? start : start && [asOffline(start[0])],
          waiting: change && agents.length === 0 && waitingFor(change, t, true),
          note: "always",
          // 斷線時「⋯」裡沒有可以做的。
          onSkills: connected ? (opener) => onSkills({ targets: [about] }, opener) : undefined,
          children: change && changeStage(change) === "in-progress" && <RevertItem onSelect={() => setReverting(name)} />,
        }}
        renderAgent={(one, { cardItems, menuRef }) => (
          <AgentLine
            key={one.address}
            row={one}
            onOpen={() => onEnter(one)}
            actions={
              cardItems && (
                <CardMenu name={name} buttonRef={menuRef}>
                  {cardItems}
                </CardMenu>
              )
            }
          />
        )}
      />
    );
    const shared = { opensFromName: true, nameActions: <GiveName name={name} address={row.address} onGive={onGive} /> };
    return change ? (
      <ChangeCard
        key={name}
        {...shared}
        change={change}
        barClass={STAGE_BAR[changeStage(change)]}
        onOpen={() => onPick({ kind: "change", name })}
        footer={footer}
      />
    ) : (
      <DiscussionCard
        key={name}
        {...shared}
        d={discussion}
        onOpenDiscussion={() => onPick({ kind: "discussion", name })}
        footer={!isCollapsedPromoted(discussion) && footer}
      />
    );
  };

  return (
    <SideFrame
      label={t("roadmap.view.cards")}
      divided
      header={
        <>
          <h2 className="truncate text-[13px] font-semibold">{t("roadmap.view.cards")}</h2>
          <span className="ml-auto flex shrink-0 items-center gap-0.5">
            <LookupButton isOpen={false} onToggle={onLookUp} />
            <Button type="button" variant="subtle" size="icon-sm" aria-label={t("side.expand")} title={t("side.expand")} onClick={onExpand}>
              <Maximize2 aria-hidden="true" className="h-4 w-4" />
            </Button>
            <Button type="button" variant="subtle" size="icon-sm" aria-label={t("side.hide")} title={t("side.hide")} onClick={onClose}>
              <PanelRightClose aria-hidden="true" className="h-4 w-4" />
            </Button>
          </span>
        </>
      }
    >
      <div data-side-board className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-4 py-3">
        {problem && (
          <Callout role="alert" tone="warning" title={t("board.unreadable")} className="my-0">
            {t(problem)}
          </Callout>
        )}
        {!data && !problem && <p className="text-muted-foreground">{t("column.reading")}</p>}
        {data?.planError && <PlanCycleNote planError={data.planError} />}
        {data &&
          boardGroups(data).map((group) => (
            <Group
              key={group.id}
              group={group}
              isOpen={state.isOpen(group.id)}
              onToggle={() => state.toggle(group.id)}
              cardOf={cardOf}
            />
          ))}
      </div>
      <RevertChange project={project.path} change={reverting} onClose={() => setReverting(null)} refresh={refresh} />
    </SideFrame>
  );
}

interface GroupProps {
  group: BoardGroup;
  isOpen: boolean;
  onToggle: () => void;
  cardOf: (item: BoardItem) => ReactNode;
}

/** 清單的一組，點標題收起或打開。項目多時先列幾項；全部列出來的不記住。 */
function Group({ group: { id, items }, isOpen, onToggle, cardOf }: GroupProps) {
  const { t } = useI18n();
  const [isAll, setAll] = useState(false);
  const label = t(GROUPS[id].label);
  return (
    <section aria-label={label} className="flex flex-col gap-2">
      <button
        type="button"
        aria-expanded={isOpen}
        onClick={onToggle}
        className="rounded-sm outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
      >
        <SectionHeader
          icon={<ChevronDown aria-hidden="true" className={cn("h-3.5 w-3.5 transition-transform", !isOpen && "-rotate-90")} />}
          label={label}
          count={items.length}
          countClassName={GROUPS[id].badge}
        />
      </button>
      {isOpen && (isAll ? items : items.slice(0, FEW)).map(cardOf)}
      {isOpen && items.length > FEW && (
        <Button type="button" variant="subtle" size="sm" className="self-start" onClick={() => setAll(!isAll)}>
          {isAll ? t("side.fewer").replace("{n}", String(FEW)) : t("side.more").replace("{n}", String(items.length - FEW))}
        </Button>
      )}
    </section>
  );
}

/** 把名稱放進終端機的輸入區，由使用者自己寫要做什麼。樣式和旁邊的複製按鈕相同。 */
function GiveName({ name, address, onGive }: { name: string; address: string; onGive: GiveText }) {
  const { t } = useI18n();
  const showError = useShowError();
  const label = t("side.giveName").replace("{name}", () => name).replace("{address}", address);
  return (
    <Button
      type="button"
      variant="subtle"
      size="icon-xs"
      aria-label={label}
      title={label}
      className={cn("h-5 w-5 shrink-0", REVEAL_ON_GROUP_HOVER)}
      onClick={() => {
        const refused = onGive(address, `${name} `);
        if (refused) showError(refused);
      }}
    >
      <TextCursorInput aria-hidden="true" className="h-3.5 w-3.5" />
    </Button>
  );
}
