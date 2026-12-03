// 正式規格 spec.md 的分段解析（desktop-readonly-detail-pages design D1）：Purpose 區段、
// 逐條需求的 body／scenarios／段尾 @trace，與 SHALL／MUST 關鍵字的 rehype 標示外掛。
// 逐行掃描且認得 fenced code block——圍欄內的 `## `、`### Requirement:`、`---` 都不是結構。

/** 需求段的一個 Scenario：標題（去掉 `#### Scenario:` 前綴）與內文（含所屬 `##### Example`）。 */
export interface SpecScenario {
  title: string;
  body: string;
}

/** 一條需求：標題、需求文、Scenario 與段尾 @trace（缺席為 null；updated 只取日期部分）。 */
export interface SpecRequirement {
  title: string;
  body: string;
  scenarios: SpecScenario[];
  trace: { source: string; updated: string | null } | null;
}

export interface SpecSections {
  /** `## Purpose` 區段內文；缺席為空字串。 */
  purpose: string;
  /** 第一條需求之前、Purpose 之外的內容（如 `## Requirements` 下的引言）；缺席為空字串。 */
  intro: string;
  requirements: SpecRequirement[];
  /** 第一條需求之後、不屬任何需求段的內容（自 `## ` 標題起的其他區段）；缺席為空字串。 */
  appendix: string;
}

/** 封存流程寫進新規格 Purpose 的佔位前綴；與引擎 `lifecycle::model::PURPOSE_TBD_PREFIX` 逐字一致
 *（specSections.test.ts 讀原始檔對齊）。 */
export const PURPOSE_TBD_PREFIX = "TBD - created by archiving";

const REQUIREMENT_RE = /^### Requirement:\s*(.*?)\s*$/;
const SCENARIO_RE = /^#### Scenario:\s*(.*?)\s*$/;
const DATE_RE = /\d{4}-\d{2}-\d{2}/;

/** 圍欄行：3 個以上 ` 或 ~（容忍前導空白），其後為 info 字串。 */
const FENCE_RE = /^\s*(`{3,}|~{3,})(.*)$/;

/** 逐行標記是否位於 fenced code block（圍欄行自身視為圍欄內）。收尾圍欄須與開頭同字元、
 * 不短於開頭且其後只有空白——較短或另一種字元的圍欄行是內容（巢狀圍欄）。docModel 的
 * 章節與列點解析共用。 */
export function fenceFlags(lines: string[]): boolean[] {
  let open: string | null = null;
  return lines.map((l) => {
    const m = FENCE_RE.exec(l);
    if (open === null) {
      if (m) open = m[1];
      return m !== null;
    }
    if (m && m[1][0] === open[0] && m[1].length >= open.length && m[2].trim() === "") open = null;
    return true;
  });
}

/** `<!-- @trace … -->` 區塊內的 `key: value` 行。 */
function traceField(block: string[], key: string): string | null {
  for (const line of block) {
    const m = new RegExp(`^\\s*${key}:\\s*(\\S.*?)\\s*$`).exec(line);
    if (m) return m[1];
  }
  return null;
}

/** 一條需求的行（標題行之後到段尾）切成 body、scenarios 與 trace。 */
function parseRequirement(title: string, lines: string[], inFence: boolean[]): SpecRequirement {
  const body: string[] = [];
  const scenarios: { title: string; lines: string[] }[] = [];
  let trace: SpecRequirement["trace"] = null;
  let traceBlock: string[] | null = null;
  lines.forEach((line, i) => {
    if (!traceBlock && !inFence[i] && /^\s*<!--\s*@trace\b/.test(line)) traceBlock = [];
    if (traceBlock) {
      traceBlock.push(line);
      if (line.includes("-->")) {
        const source = traceField(traceBlock, "source");
        const updated = traceField(traceBlock, "updated");
        if (source) trace = { source, updated: updated ? (DATE_RE.exec(updated)?.[0] ?? updated) : null };
        traceBlock = null;
      }
      return;
    }
    if (!inFence[i]) {
      if (line.trim() === "---") return;
      // 只認 `#### Scenario:` 為邊界——正式規格的 h4 皆為 Scenario，其他 h4 原樣留在所在段。
      const sc = SCENARIO_RE.exec(line);
      if (sc) {
        scenarios.push({ title: sc[1], lines: [] });
        return;
      }
    }
    (scenarios[scenarios.length - 1]?.lines ?? body).push(line);
  });
  return {
    title,
    body: body.join("\n").trim(),
    scenarios: scenarios.map((s) => ({ title: s.title, body: s.lines.join("\n").trim() })),
    trace,
  };
}

/**
 * 以 `### Requirement:` 行切段（design D1）。第一段之前取 `## Purpose` 區段；每段自標題行
 * 到下一個需求標題或 `## ` 標題為止。不屬 Purpose 與需求段的內容不丟：`# ` 標題與
 * `## Requirements` 標題行之外，第一段之前的收進 intro、之後的收進 appendix。沒有任何需求
 * 標題回 null——呼叫端整篇以單一 markdown 檢視退回。
 */
export function parseSpecSections(markdown: string): SpecSections | null {
  const lines = markdown.split(/\r?\n/);
  const inFence = fenceFlags(lines);
  const isRequirement = (i: number) => !inFence[i] && REQUIREMENT_RE.test(lines[i]);
  // 區段終點：下一個需求標題或 `## ` 標題（圍欄外）。
  const sectionEnd = (from: number) => {
    for (let i = from; i < lines.length; i++) {
      if (isRequirement(i) || (!inFence[i] && lines[i].startsWith("## "))) return i;
    }
    return lines.length;
  };
  const starts = lines.flatMap((_, i) => (isRequirement(i) ? [i] : []));
  if (starts.length === 0) return null;
  const p = lines.findIndex((l, i) => !inFence[i] && l.trimEnd() === "## Purpose");
  // 已歸屬的行：文件標題、`## Requirements` 標題行、Purpose 區段與各需求段。
  const used = lines.map((l, i) => !inFence[i] && (/^# /.test(l) || l.trimEnd() === "## Requirements"));
  const claim = (from: number, to: number) => used.fill(true, from, to);
  const purposeEnd = p < 0 ? -1 : sectionEnd(p + 1);
  if (p >= 0) claim(p, purposeEnd);
  const requirements = starts.map((s) => {
    const end = sectionEnd(s + 1);
    claim(s, end);
    const title = REQUIREMENT_RE.exec(lines[s])![1];
    return parseRequirement(title, lines.slice(s + 1, end), inFence.slice(s + 1, end));
  });
  const rest = (from: number, to: number) =>
    lines.slice(from, to).filter((_, i) => !used[from + i]).join("\n").trim();
  return {
    purpose: p < 0 ? "" : lines.slice(p + 1, purposeEnd).join("\n").trim(),
    intro: rest(0, starts[0]),
    requirements,
    appendix: rest(starts[0], lines.length),
  };
}

/** 需求文一列的種類（desktop-requirement-block-readability design D2、D3）：依該列第一個規範關鍵字；
 * 表格、程式碼區塊與其他區塊為 block（無標籤）。 */
export type RequirementRowKind = "must" | "mustNot" | "note" | "block";

export interface RequirementRow {
  kind: RequirementRowKind;
  /** 該列的 markdown 原文（去掉前後空白）。 */
  markdown: string;
  /** 所屬段落（以空行切、圍欄內的空行不切）的序號，自 0 起。 */
  paragraph: number;
}

/** 以空行切段（圍欄內的空行不切），回傳各段的行。 */
function paragraphLines(md: string): string[][] {
  const lines = md.split(/\r?\n/);
  const inFence = fenceFlags(lines);
  const out: string[][] = [[]];
  lines.forEach((line, i) => {
    if (!inFence[i] && line.trim() === "") out.push([]);
    else out[out.length - 1].push(line);
  });
  return out.filter((p) => p.some((l) => l.trim()));
}

const LIST_ITEM_RE = /^ {0,3}([-*+]|\d{1,9}[.)])(\s|$)/;
const TABLE_RE = /^\s*\|/;
const QUOTE_RE = /^ {0,3}>/;
const HEADING_RE = /^ {0,3}#{1,6}(\s|$)/;
const RULE_RE = /^ {0,3}([-*_])(\s*\1){2,}\s*$/;

/** 第一個規範關鍵字（行內程式碼裡的不算）決定標籤。 */
function rowKind(md: string): RequirementRowKind {
  const m = /\b(SHALL NOT|SHALL|MUST NOT|MUST)\b/.exec(md.replace(/(`+)[\s\S]*?\1/g, " "));
  return !m ? "note" : m[1].endsWith("NOT") ? "mustNot" : "must";
}

const OPENERS: Record<string, string> = { "（": "）", "(": ")", "［": "］", "[": "]", "「": "」", "『": "』", "“": "”" };
const CLOSERS = new Set(Object.values(OPENERS));

/**
 * 一般段落逐字切句（design D2 步驟 3）：圓括號、方括號、引號與行內程式碼外的「。」「；」切；半形「.」後接
 * 空白或段尾、半形「;」後接空白才切；標點留在前一句。括號或引號不成對時整段不切。
 */
function sentences(text: string): string[] {
  const chars = Array.from(text);
  const stack: string[] = [];
  const cuts: number[] = [];
  let code = 0;
  let broken = false;
  for (let i = 0; i < chars.length; i++) {
    const ch = chars[i];
    if (ch === "`") {
      let run = 1;
      while (chars[i + run] === "`") run++;
      if (code === 0) code = run;
      else if (code === run) code = 0;
      i += run - 1;
      continue;
    }
    if (code > 0) continue;
    if (ch === '"') {
      if (stack[stack.length - 1] === '"') stack.pop();
      else stack.push('"');
    } else if (OPENERS[ch]) stack.push(OPENERS[ch]);
    else if (CLOSERS.has(ch)) {
      if (stack[stack.length - 1] === ch) stack.pop();
      else broken = true;
    } else if (stack.length === 0) {
      const next = chars[i + 1];
      const spaced = next === undefined || /\s/.test(next);
      if (ch === "。" || ch === "；" || (ch === "." && spaced) || (ch === ";" && next !== undefined && /\s/.test(next))) {
        cuts.push(i + 1);
      }
    }
  }
  if (broken || code > 0 || stack.length > 0) return [text.trim()];
  return [0, ...cuts]
    .map((from, k) => chars.slice(from, cuts[k] ?? chars.length).join("").trim())
    .filter(Boolean);
}

/**
 * 需求文切成列（spec「需求區塊的逐句排列與關鍵字顯示」；design D2、D3）：先以空行切段、在段內辨認圍欄、
 * 表格、引用、標題與清單；清單一項一列（巢狀項目與接續行留在所屬項目），表格、程式碼與其他區塊一個區塊一列
 * （block），一般文字逐句一列。純函式、不碰 DOM。
 */
export function requirementRows(markdown: string): RequirementRow[] {
  return paragraphLines(markdown).flatMap((lines, paragraph) => {
    const inFence = fenceFlags(lines);
    const segs: { kind: "prose" | "item" | "block"; lines: string[]; tag?: string }[] = [];
    lines.forEach((line, i) => {
      const cur = segs[segs.length - 1];
      const startsBlock = inFence[i] || TABLE_RE.test(line) || QUOTE_RE.test(line) || HEADING_RE.test(line);
      // 清單項目的縮排內容（含縮排的圍欄）與不縮排的接續行，都屬於該項目。
      if (cur?.kind === "item" && (/^\s/.test(line) || (!startsBlock && !RULE_RE.test(line) && !LIST_ITEM_RE.test(line)))) {
        cur.lines.push(line);
        return;
      }
      const tag = inFence[i] ? "fence" : TABLE_RE.test(line) ? "table" : QUOTE_RE.test(line) ? "quote" : null;
      if (tag && cur?.tag === tag) cur.lines.push(line);
      else if (tag || HEADING_RE.test(line) || RULE_RE.test(line)) segs.push({ kind: "block", lines: [line], tag: tag ?? undefined });
      else if (LIST_ITEM_RE.test(line)) segs.push({ kind: "item", lines: [line] });
      else if (cur?.kind === "prose") cur.lines.push(line);
      else segs.push({ kind: "prose", lines: [line] });
    });
    return segs.flatMap((seg): RequirementRow[] => {
      const md = seg.lines.join("\n").trim();
      if (seg.kind === "block") return [{ kind: "block", markdown: md, paragraph }];
      if (seg.kind === "item") return [{ kind: rowKind(md), markdown: md, paragraph }];
      return sentences(md).map((s) => ({ kind: rowKind(s), markdown: s, paragraph }));
    });
  });
}

/** 文字含不含中日文字元（漢字、平假名、片假名；design D4：決定句中關鍵字要不要替換）。 */
export function hasCjk(text: string): boolean {
  return /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}]/u.test(text);
}

/** 最小 hast 節點視圖（不引入型別套件相依）。 */
interface HastNode {
  type: string;
  value?: string;
  tagName?: string;
  properties?: Record<string, unknown>;
  children?: HastNode[];
}

const KEYWORD_RE = /\b(SHALL NOT|SHALL|MUST NOT|MUST)\b/g;

/** 替換模式的兩個詞：SHALL／MUST 換成 must，SHALL NOT／MUST NOT 換成 mustNot。 */
export interface SpecKeywordWords {
  must: string;
  mustNot: string;
}

/** 一個文字節點切成文字與關鍵字節點交錯的節點；無關鍵字回 null。標示模式為 `<code class="spec-kw">`；
 * 替換模式為 `<strong class="spec-kw-word" title="原關鍵字">`，並收掉關鍵字前後各一個半形空白。 */
function splitKeywords(value: string, words?: SpecKeywordWords): HastNode[] | null {
  const out: HastNode[] = [];
  let last = 0;
  for (const m of value.matchAll(KEYWORD_RE)) {
    let end = m.index;
    if (words && end > last && value[end - 1] === " ") end--;
    if (end > last) out.push({ type: "text", value: value.slice(last, end) });
    last = m.index + m[0].length;
    if (words) {
      out.push({
        type: "element",
        tagName: "strong",
        properties: { className: ["spec-kw-word"], title: m[0] },
        children: [{ type: "text", value: m[0].endsWith("NOT") ? words.mustNot : words.must }],
      });
      if (value[last] === " ") last++;
    } else {
      out.push({
        type: "element",
        tagName: "code",
        properties: { className: ["spec-kw"] },
        children: [{ type: "text", value: m[0] }],
      });
    }
  }
  if (out.length === 0) return null;
  if (last < value.length) out.push({ type: "text", value: value.slice(last) });
  return out;
}

/**
 * rehype 外掛（design D1）：把文字節點中的 `SHALL NOT`／`SHALL`／`MUST NOT`／`MUST`（整詞）包成
 * `<code class="spec-kw">`；帶 `words` 時改換成粗體的指定詞（desktop-requirement-block-readability design
 * D4）。行內 code 與程式碼區塊內不處理。只改畫面、不改來源。選項以物件傳入：Streamdown 以「外掛函式名＋選項
 * JSON」快取 processor。
 */
export function rehypeSpecKeywords(options?: { words?: SpecKeywordWords }) {
  const walk = (node: HastNode) => {
    if (!node.children) return;
    if (node.type === "element" && (node.tagName === "code" || node.tagName === "pre")) return;
    node.children = node.children.flatMap((child) => {
      if (child.type === "text" && child.value) return splitKeywords(child.value, options?.words) ?? [child];
      walk(child);
      return [child];
    });
  };
  return walk;
}
