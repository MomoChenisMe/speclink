import { useState, type ReactNode } from "react";

import type { DeltaCounts } from "../delta";
import { splitScenarioSteps } from "../docModel";
import { useI18n } from "../i18n";
import {
  hasCjk,
  requirementRows,
  type RequirementRow,
  type RequirementRowKind,
  type SpecRequirement,
  type SpecScenario,
} from "../specSections";
import { Badge, type BadgeProps } from "./ui/badge";
import { Callout } from "./ui/callout";
import { DELTA_BORDER } from "./DeltaBadges";
import { ExpandToggle, MoreToggle, ROW_MD_CLS, SECTION_HEADING_CLS } from "./DocParts";
import { Markdown } from "./Markdown";

/** 收合列的 hover 提示：滑過淡底（與文件樹節點同一濃度）；游標由呼叫端取共用游標變數。 */
const TOGGLE_HOVER_CLS = "rounded-lg transition-colors hover:bg-foreground/5";

/** 「Requirement」小標：與需求文未替換的 SHALL／MUST 關鍵字同款等寬灰底。 */
const KW_LABEL_CLS = "shrink-0 rounded bg-muted px-1.5 py-0.5 font-mono text-[11px] text-muted-foreground";

/** 需求文的左欄標籤（desktop-requirement-block-readability design D5）：共用徽章的三個中性變體——必須淺灰底、
 * 不可深底反白字（三者對比最強）、說明無底灰字；暗色主題隨顏色變數反轉。 */
const ROW_LABEL: Record<Exclude<RequirementRowKind, "block">, { key: string; variant: BadgeProps["variant"] }> = {
  must: { key: "sdetail.rowMust", variant: "secondary" },
  mustNot: { key: "sdetail.rowMustNot", variant: "inverse" },
  note: { key: "sdetail.rowNote", variant: "plain" },
};

/** 列的兩欄：左欄標籤、右欄內容（與 Scenario 的 WHEN／THEN 兩欄同寬，兩者的內容欄對齊）。 */
const ROW_GRID_CLS = "grid grid-cols-[4rem_minmax(0,1fr)] items-start gap-x-3";

/** 需求文的列：共用的列內 Markdown 樣式，加上清單不留上下外距（清單一項一列）。 */
const ROW_LIST_CLS = `${ROW_MD_CLS} [&_ol]:my-0 [&_ul]:my-0`;

/** delta 檢視的需求段設定；缺席＝規格詳情頁的畫法（不收合、無色條、無移除提示）。 */
export interface RequirementDelta {
  /** 左色條取該操作色。 */
  op: keyof DeltaCounts;
  /** 本需求以 REMOVED-SCENARIO 宣告移除的 scenario 名稱。 */
  removedScenarios: string[];
  defaultOpen: boolean;
}

export interface RequirementBlockProps {
  req: SpecRequirement;
  /** 標題列右端（規格詳情頁的溯源錨點）；放在收合鈕之外，點它不切換收合。 */
  anchor?: ReactNode;
  delta?: RequirementDelta;
  /** 非 delta 畫法的收合模式（規格詳情頁）；缺席＝恆展開、無收合鈕。`onToggle` 在每次展開／收合後
   * 呼叫（頁據以重掃本頁目錄：收起的內文不在 DOM 裡）。 */
  collapse?: { defaultOpen: boolean; onToggle?: () => void };
}

/** 規格差異的需求文超過這個段數時先收起來。 */
const VISIBLE_PARAGRAPHS = 3;

/**
 * 需求區塊裡的一段 Markdown，句中關鍵字照 design D4 顯示：介面語言為 zh-TW 且這段文字含中日文字元時，
 * 換成「必須」「不可」；其餘照原文等寬灰底。
 */
function KeywordMarkdown({ content, className }: { content: string; className?: string }) {
  const { locale, t } = useI18n();
  const replace = locale === "zh-TW" && hasCjk(content);
  return (
    <Markdown
      content={content}
      specKeywords={replace ? { must: t("sdetail.rowMust"), mustNot: t("sdetail.rowMustNot") } : true}
      className={className}
    />
  );
}

/** 需求文（design D2–D5）：依段落分組，一列一句（清單一項一列），左欄標籤；表格、程式碼等區塊左欄留空。 */
function RequirementText({ rows }: { rows: RequirementRow[] }) {
  const { t } = useI18n();
  const groups: RequirementRow[][] = [];
  for (const row of rows) {
    if (groups.length === 0 || groups[groups.length - 1][0].paragraph !== row.paragraph) groups.push([]);
    groups[groups.length - 1].push(row);
  }
  return (
    <div data-requirement-rows className="flex flex-col gap-3">
      {groups.map((group) => (
        <div key={group[0].paragraph} data-row-paragraph className="divide-y divide-border/60">
          {group.map((row, i) => (
            <div key={i} data-row={row.kind} className={`${ROW_GRID_CLS} py-1.5`}>
              {row.kind !== "block" && (
                <Badge
                  data-row-label
                  variant={ROW_LABEL[row.kind].variant}
                  className="mt-[3px] justify-self-start whitespace-nowrap leading-snug"
                >
                  {t(ROW_LABEL[row.kind].key)}
                </Badge>
              )}
              <KeywordMarkdown content={row.markdown} className={`col-start-2 ${ROW_LIST_CLS}`} />
            </div>
          ))}
        </div>
      ))}
    </div>
  );
}

/** Scenario（design D6）：小標「情境 · N」，每個 Scenario 一列、只顯示標題、預設收起；展開狀態只存在元件裡。 */
function Scenarios({ scenarios }: { scenarios: SpecScenario[] }) {
  const { t } = useI18n();
  if (scenarios.length === 0) return null;
  return (
    <div className="flex flex-col gap-1">
      <div data-scenarios-heading className="text-xs font-semibold text-muted-foreground">
        {t("sdetail.scenarios").replace("{n}", String(scenarios.length))}
      </div>
      <div className="flex flex-col">
        {/* key 帶標題：文件重載後 Scenario 的順序或數量變了，展開狀態不會落到另一個 Scenario 上。 */}
        {scenarios.map((s, i) => (
          <ScenarioRow key={`${i}:${s.title}`} scenario={s} />
        ))}
      </div>
    </div>
  );
}

/** 一個 Scenario 列：展開後開頭的 WHEN／THEN 等列點成「標籤／內容」兩欄，其餘（如 Example）照 Markdown 接在下方。 */
function ScenarioRow({ scenario }: { scenario: SpecScenario }) {
  const [open, setOpen] = useState(false);
  const split = open ? splitScenarioSteps(scenario.body) : null;
  return (
    <div data-scenario>
      <ExpandToggle open={open} onToggle={() => setOpen((v) => !v)} className="gap-1.5 px-2 py-1.5 text-sm">
        <span className="min-w-0 flex-1">{scenario.title}</span>
      </ExpandToggle>
      {open && (
        <div className="flex flex-col gap-1 pb-2 pl-7 pr-2">
          {split ? (
            <>
              <div data-scenario-steps className={`${ROW_GRID_CLS} gap-y-1`}>
                {split.steps.map((step, i) => (
                  <div key={i} className="contents">
                    <span className="pt-1 font-mono text-xs lowercase text-muted-foreground">{step.label}</span>
                    <KeywordMarkdown content={step.text} className={ROW_LIST_CLS} />
                  </div>
                ))}
              </div>
              {split.rest && <KeywordMarkdown content={split.rest} />}
            </>
          ) : (
            <KeywordMarkdown content={scenario.body} />
          )}
        </div>
      )}
    </div>
  );
}

/**
 * 一條需求段：「Requirement」小標＋標題＋右端錨點、需求文、Scenario。需求文與 Scenario 兩種畫法共用
 * （desktop-requirement-block-readability design D1）：需求文一句一列帶左欄標籤、Scenario 一列一個預設收起。
 * 規格詳情頁帶 `collapse` 時整段可收合為一列（desktop-spec-manual-pages design D3）；delta 檢視另加操作色
 * 左色條、REMOVED-SCENARIO 提示框、超過三段需求文時收合，且整段可收合為一列。兩種畫法的標題常駐、皆為
 * 本頁目錄錨點。
 */
export function RequirementBlock({ req, anchor, delta, collapse }: RequirementBlockProps) {
  const { t, tn } = useI18n();
  const [open, setOpen] = useState(delta?.defaultOpen ?? collapse?.defaultOpen ?? true);
  const [allParagraphs, setAllParagraphs] = useState(false);
  const rows = requirementRows(req.body);
  if (!delta) {
    const head = (
      <>
        <span data-requirement-label className={`mt-0.5 ${KW_LABEL_CLS}`}>
          {t("sdetail.requirementLabel")}
        </span>
        <h2 data-doc-heading className={`min-w-0 flex-1 ${SECTION_HEADING_CLS}`}>
          {req.title}
        </h2>
      </>
    );
    return (
      <section data-requirement className="border-t border-border/70 pt-4">
        {/* 收合列的淡底蓋整列（含錨點）；左右各外推 8px，文字與未收合的段落對齊不變。 */}
        <div className={`flex min-w-0 items-start gap-2 ${collapse ? `-mx-2 ${TOGGLE_HOVER_CLS}` : ""}`}>
          {collapse ? (
            <button
              type="button"
              aria-expanded={open}
              onClick={() => {
                setOpen((v) => !v);
                collapse.onToggle?.();
              }}
              className="flex min-w-0 flex-1 cursor-(--cursor-interaction) items-start gap-2 px-2 py-1.5 text-left"
            >
              {head}
              {!open && (
                <Badge variant="secondary" className="shrink-0">
                  {tn("doc.scenarioCount", req.scenarios.length)}
                </Badge>
              )}
            </button>
          ) : (
            head
          )}
          {collapse ? <div className="shrink-0 py-1.5 pr-2">{anchor}</div> : anchor}
        </div>
        {open && (
          <div className="mt-2 flex flex-col gap-3">
            {rows.length > 0 && <RequirementText rows={rows} />}
            <Scenarios scenarios={req.scenarios} />
          </div>
        )}
      </section>
    );
  }
  const removed = delta.removedScenarios;
  // 先決定顯示哪幾段，再把顯示的段各自切列（design D6）。
  const paragraphCount = rows.length > 0 ? rows[rows.length - 1].paragraph + 1 : 0;
  const shownRows = allParagraphs ? rows : rows.filter((r) => r.paragraph < VISIBLE_PARAGRAPHS);
  return (
    <section data-requirement className={`border-l-4 ${DELTA_BORDER[delta.op]} py-1 pl-4`}>
      {/* 左側外推 8px 進色條內距，淡底不貼字、文字位置不變。 */}
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
        className={`-ml-2 flex w-[calc(100%+0.5rem)] min-w-0 cursor-(--cursor-interaction) items-start gap-2 px-2 py-1 text-left ${TOGGLE_HOVER_CLS}`}
      >
        <span data-requirement-label className={`mt-0.5 ${KW_LABEL_CLS}`}>
          {t("sdetail.requirementLabel")}
        </span>
        <h3 data-doc-heading className={`min-w-0 flex-1 ${SECTION_HEADING_CLS}`}>
          {req.title}
        </h3>
        {!open && (
          <span className="flex shrink-0 items-center gap-1.5">
            <Badge variant="secondary">{tn("doc.scenarioCount", req.scenarios.length)}</Badge>
            {removed.length > 0 && (
              <Badge variant="outline" className="text-destructive">
                {tn("doc.removedScenariosChip", removed.length)}
              </Badge>
            )}
          </span>
        )}
      </button>
      {open && (
        <div className="mt-2 flex flex-col gap-3">
          {removed.length > 0 && (
            <Callout
              data-removed-scenarios
              tone="caution"
              title={tn("doc.removedScenarios", removed.length)}
              className="my-0"
            >
              <ul className="my-1 flex flex-col gap-0.5">
                {removed.map((name) => (
                  <li key={name}>
                    <del>{name}</del>
                  </li>
                ))}
              </ul>
              <p className="text-sm text-muted-foreground">{t("doc.removedScenariosHint")}</p>
            </Callout>
          )}
          {shownRows.length > 0 && <RequirementText rows={shownRows} />}
          {paragraphCount > VISIBLE_PARAGRAPHS && !allParagraphs && (
            <div>
              <MoreToggle
                label={tn("doc.moreParagraphs", paragraphCount - VISIBLE_PARAGRAPHS)}
                onExpand={() => setAllParagraphs(true)}
              />
            </div>
          )}
          <Scenarios scenarios={req.scenarios} />
        </div>
      )}
    </section>
  );
}
