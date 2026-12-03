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

/** 規範關鍵字；SHALL／MUST 與 NOT 之間可以是多個空白或換行（仍是同一個關鍵字）。 */
const KEYWORD_RE = /\b(SHALL\s+NOT|SHALL|MUST\s+NOT|MUST)\b/g;

/** 關鍵字是不是禁止（SHALL NOT／MUST NOT）。 */
const isProhibition = (keyword: string) => keyword.endsWith("NOT");

/** 第一個規範關鍵字（行內程式碼裡的不算）決定標籤。 */
function rowKind(md: string): RequirementRowKind {
  const [first] = md.replace(/(`+)[\s\S]*?\1/g, " ").match(KEYWORD_RE) ?? [];
  return !first ? "note" : isProhibition(first) ? "mustNot" : "must";
}

const OPENERS: Record<string, string> = { "（": "）", "(": ")", "［": "］", "[": "]", "「": "」", "『": "』", "“": "”" };
const CLOSERS = new Set(Object.values(OPENERS));

/** 句點前是幾乎只出現在句中的縮寫（e.g.、i.e.、vs.、cf.）。 */
const ABBREVIATION_RE = /(^|[^A-Za-z])(e\.g|i\.e|vs|cf)$/i;
/** 分號前是 HTML 字元參照（`&lt;`、`&#60;`、`&#x3c;`）。 */
const CHAR_REF_RE = /&(#\d+|#x[0-9a-f]+|[a-z][a-z0-9]*)$/i;
const PUNCTUATION_RE = /[\p{P}\p{S}]/u;
/** 空白，或段落的開頭與結尾（強調標記的貼字規則把兩者都當空白）。 */
const isBlank = (ch: string | undefined): ch is undefined => ch === undefined || /\s/.test(ch);
const HTML_COMMENT_RE = /<!--[\s\S]*?(-->|$)/g;
/** 去掉 HTML 註解後還有沒有字（只含註解的一列不輸出）。 */
const hasVisibleText = (md: string) => md.replace(HTML_COMMENT_RE, "").trim() !== "";

/**
 * 一般段落逐字切句（design D2 步驟 3）：圓括號、方括號、引號與行內程式碼外的「。」「；」切；半形「.」後接
 * 空白或段尾、半形「;」後接空白才切；標點留在前一句。括號或引號不成對時整段不切。成對的強調標記與 HTML
 * 註解裡的標點不切；縮寫的句點、句中編號的句點、字元參照的分號不是斷句點；只含註解的一句不輸出。
 */
function sentences(text: string): string[] {
  const chars = Array.from(text);
  const stack: string[] = [];
  /** 開著的強調標記；成對收尾時，範圍內記下的斷句點作廢。沒有收尾的照字面，不影響斷句。 */
  const emphasis: { mark: string; cutsBefore: number }[] = [];
  const cuts: number[] = [];
  /** 目前開著的行內程式碼的反引號數；0 表示不在行內程式碼裡。 */
  let openTicks = 0;
  /** 出現過對不上的收尾括號或引號。 */
  let mismatched = false;
  const before = (i: number) => chars.slice(Math.max(0, i - 12), i).join("");
  /** 句點前是一串數字，而這串數字在段落開頭、前一個斷句點之後或冒號之後（句中編號）。 */
  const isEnumerator = (i: number) => {
    let digits = i;
    while (digits > 0 && /\d/.test(chars[digits - 1])) digits--;
    if (digits === i) return false;
    let k = digits;
    while (k > 0 && /\s/.test(chars[k - 1])) k--;
    return k <= (cuts[cuts.length - 1] ?? 0) || chars[k - 1] === ":" || chars[k - 1] === "：";
  };
  for (let i = 0; i < chars.length; i++) {
    const ch = chars[i];
    if (ch === "`") {
      let run = 1;
      while (chars[i + run] === "`") run++;
      if (openTicks === 0) openTicks = run;
      else if (openTicks === run) openTicks = 0;
      i += run - 1;
      continue;
    }
    if (openTicks > 0) continue;
    if (ch === "<" && chars[i + 1] === "!" && chars[i + 2] === "-" && chars[i + 3] === "-") {
      let end = i + 4;
      while (end < chars.length && !(chars[end] === "-" && chars[end + 1] === "-" && chars[end + 2] === ">")) end++;
      i = end + 2;
      continue;
    }
    if (ch === "*" || ch === "_" || ch === "~") {
      if (chars[i - 1] === "\\") continue;
      let run = 1;
      while (chars[i + run] === ch) run++;
      const prev = chars[i - 1];
      const next = chars[i + run];
      i += run - 1;
      if (ch === "~" && run !== 2) continue;
      // CommonMark 的貼字規則：左貼字的能開、右貼字的能收；底線另外不能夾在字中間。
      const leftFlanking = !isBlank(next) && (!PUNCTUATION_RE.test(next) || isBlank(prev) || PUNCTUATION_RE.test(prev));
      const rightFlanking = !isBlank(prev) && (!PUNCTUATION_RE.test(prev) || isBlank(next) || PUNCTUATION_RE.test(next));
      // 單個星號緊貼在英數字或底線後面是萬用字元（如 started_*），不是強調標記的開頭。
      const wildcard = ch === "*" && run === 1 && prev !== undefined && /[A-Za-z0-9_]/.test(prev);
      const canOpen = !wildcard && leftFlanking && (ch !== "_" || !rightFlanking || PUNCTUATION_RE.test(prev));
      const canClose = rightFlanking && (ch !== "_" || !leftFlanking || PUNCTUATION_RE.test(next));
      const mark = ch.repeat(run);
      const open = emphasis[emphasis.length - 1];
      if (canClose && open?.mark === mark) {
        emphasis.pop();
        cuts.length = open.cutsBefore;
      } else if (canOpen) emphasis.push({ mark, cutsBefore: cuts.length });
      continue;
    }
    if (ch === '"') {
      if (stack[stack.length - 1] === '"') stack.pop();
      else stack.push('"');
    } else if (OPENERS[ch]) stack.push(OPENERS[ch]);
    else if (CLOSERS.has(ch)) {
      if (stack[stack.length - 1] === ch) stack.pop();
      else mismatched = true;
    } else if (stack.length === 0) {
      const next = chars[i + 1];
      const spaced = next === undefined || /\s/.test(next);
      if (
        ch === "。" ||
        ch === "；" ||
        (ch === "." && spaced && !ABBREVIATION_RE.test(before(i)) && !isEnumerator(i)) ||
        (ch === ";" && next !== undefined && spaced && !CHAR_REF_RE.test(before(i)))
      ) {
        cuts.push(i + 1);
      }
    }
  }
  const pieces =
    mismatched || openTicks > 0 || stack.length > 0
      ? [text]
      : [0, ...cuts].map((from, k) => chars.slice(from, cuts[k] ?? chars.length).join(""));
  return pieces.map((piece) => piece.trim()).filter(hasVisibleText);
}

/** 一行在段落裡的種類。 */
type LineKind = "fence" | "table" | "quote" | "heading" | "rule" | "item" | "text";

function lineKind(line: string, fenced: boolean): LineKind {
  if (fenced) return "fence";
  if (TABLE_RE.test(line)) return "table";
  if (QUOTE_RE.test(line)) return "quote";
  if (HEADING_RE.test(line)) return "heading";
  if (RULE_RE.test(line)) return "rule";
  return LIST_ITEM_RE.test(line) ? "item" : "text";
}

/**
 * 需求文切成列（spec「需求區塊的逐句排列與關鍵字顯示」；design D2、D3）：先以空行切段、在段內辨認圍欄、
 * 表格、引用、標題與清單；清單一項一列（巢狀項目與接續行留在所屬項目），表格、程式碼與其他區塊一個區塊一列
 * （block），一般文字逐句一列。純函式、不碰 DOM。
 */
export function requirementRows(markdown: string): RequirementRow[] {
  return paragraphLines(markdown).flatMap((lines, paragraph) => {
    const inFence = fenceFlags(lines);
    /** `joins`：連續同種類的行併成同一個區塊（圍欄、表格、引用）。 */
    const segs: { kind: "prose" | "item" | "block"; lines: string[]; joins?: LineKind }[] = [];
    lines.forEach((line, i) => {
      const cur = segs[segs.length - 1];
      const kind = lineKind(line, inFence[i]);
      // 清單項目的縮排內容、項目裡已經開始的圍欄（含圍欄內的空行）與不縮排的接續行，都屬於該項目。
      if (cur?.kind === "item" && (/^\s/.test(line) || kind === "text" || (kind === "fence" && inFence[i - 1]))) {
        cur.lines.push(line);
      } else if (kind === "fence" || kind === "table" || kind === "quote") {
        if (cur?.joins === kind) cur.lines.push(line);
        else segs.push({ kind: "block", lines: [line], joins: kind });
      } else if (kind === "heading" || kind === "rule") segs.push({ kind: "block", lines: [line] });
      else if (kind === "item") segs.push({ kind: "item", lines: [line] });
      else if (cur?.kind === "prose") cur.lines.push(line);
      else segs.push({ kind: "prose", lines: [line] });
    });
    return segs.flatMap((seg): RequirementRow[] => {
      const md = seg.lines.join("\n").trim();
      if (seg.kind === "block") return [{ kind: "block", markdown: md, paragraph }];
      if (seg.kind === "item") {
        // 項目符號後面只有註解的清單項目，畫出來是一個空的項目，不輸出；沒有註解的空項目照舊是一列。
        const content = md.replace(LIST_ITEM_RE, "");
        return content.trim() !== "" && !hasVisibleText(content) ? [] : [{ kind: rowKind(md), markdown: md, paragraph }];
      }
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
    const keyword = m[0].replace(/\s+/g, " ");
    if (words) {
      out.push({
        type: "element",
        tagName: "strong",
        properties: { className: ["spec-kw-word"], title: keyword },
        children: [{ type: "text", value: isProhibition(keyword) ? words.mustNot : words.must }],
      });
      if (value[last] === " ") last++;
    } else {
      out.push({
        type: "element",
        tagName: "code",
        properties: { className: ["spec-kw"] },
        children: [{ type: "text", value: keyword }],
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
