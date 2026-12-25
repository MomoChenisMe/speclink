#!/usr/bin/env node
// 精簡技能原稿的對照清單檢查（design D1、D2）。
//
//   node speclink/changes/skill-text-slimming/inventory/check.mjs --base <改寫前的 commit>
//
// 每份原稿一份清單 inventory/<原稿檔名>，只列沒有逐字留下的內容：
//
//   | 段落編號 | 去向 | 新稿原文或理由 | 保留段落編號 | 原文開頭 |
//
// - 段落編號：改寫前原稿的第幾段；`17.3` 是第 17 段的第 3 句。只有一句的段落寫 `17` 或
//   `17.1` 都可以，好幾句的段落逐句寫。
// - 去向：`merged`（第三欄寫新稿中承接它的原文，留在原來的位置）或 `removed`（第三欄寫三種
//   理由之一，第四欄寫仍逐字保留的那一處；在別的原稿時寫成 `station-shared.md#12`）。
// - 一句裡只刪掉幾個字時，除了 `17.3` 的 merged，再為每一處刪字寫一列 `17.3a`、`17.3b`…，
//   去向 removed，「原文開頭」寫刪掉的全文。新句等於原句去掉這些字（空白、`.,;:—()` 與句首
//   大小寫不計）才算單純刪字；其他的 merged 算改寫，會逐筆印出來給人看。
// - 儲存格裡的 `|` 寫成 `\|`。
//
// 沒有寫的句子就是 `kept`。照清單把舊稿套一遍，得到的句子必須和新稿逐句相同、順序也相同，
// 所以漏寫、對調順序、新稿多寫了內容都會被抓到。其他原稿（SKILLS 沒有列的）不可以有改動。
// 不檢查步驟編號與交叉引用是否仍然對得上，那要靠人讀。
// 全部通過 exit 0 並印出統計；有問題 exit 1，stderr 逐行列出原稿與段落編號。
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { parseArgs } from 'node:util';

export const ASSETS = 'crates/engine/speclink-core/assets/skills';

const SKILLS = {
  review: ['review.md', 'station-shared.md'],
  verify: ['verify.md', 'station-shared.md'],
  propose: ['propose.md'],
  discuss: ['discuss.md'],
  apply: ['apply.md'],
  'apply-with-worktree': ['apply-worktree-pre.md', 'apply.md', 'apply-worktree-post.md'],
};

/// 原稿 → 刪掉的內容可以保留在哪些原稿：凡是產生這份原稿的技能都會一起產生的檔。
/// 例如 station-shared.md 的內容不能只留在 review.md，verify 會看不到。
export const SOURCES = Object.fromEntries(
  [...new Set(Object.values(SKILLS).flat())].map((name) => {
    const skills = Object.values(SKILLS).filter((names) => names.includes(name));
    return [name, skills[0].filter((other) => skills.every((names) => names.includes(other)))];
  }),
);

const REASONS = ['repeat', 'extra-example', 'extra-explanation'];
/// 兩種渲染：規格資料夾在這個 checkout、不在這個 checkout。
const RENDERINGS = ['in', 'out'];

const collapse = (text) => text.replace(/\s+/g, ' ').trim();

/// 切成段落：空行、條列項、表格列各算一段，程式碼區塊整塊一段；標題自成一段。
/// 每段記下出現在哪些渲染（條件區塊的記號行本身不算內容）。
export function splitParagraphs(source) {
  const paragraphs = [];
  let renderings = RENDERINGS;
  let lines = [];
  let fence = null;
  const flush = () => {
    if (lines.length > 0) paragraphs.push({ text: collapse(lines.join(' ')), renderings });
    lines = [];
  };
  for (const line of source.replaceAll('\r\n', '\n').split('\n')) {
    const mark = line.match(/^\s*(`{3,})/)?.[1];
    if (fence) {
      fence.lines.push(line);
      if (mark && mark.length >= fence.mark.length && line.trim() === mark) {
        const indent = fence.lines[0].length - fence.lines[0].trimStart().length;
        const text = fence.lines.map((entry) => entry.slice(Math.min(indent, entry.length - entry.trimStart().length)).trimEnd()).join('\n');
        paragraphs.push({ text, renderings });
        fence = null;
      }
      continue;
    }
    const block = line.trim().match(/^\{\{([#^/])SPEC_IN_CHECKOUT\}\}$/)?.[1];
    if (block || mark) flush();
    if (block) {
      renderings = { '#': ['in'], '^': ['out'], '/': RENDERINGS }[block];
    } else if (mark) {
      fence = { mark, lines: [line] };
    } else if (line.trim() === '') {
      flush();
    } else {
      if (/^\s*([-*+]\s|\d+\.\s|\||#{1,6}\s)/.test(line)) flush();
      lines.push(line);
      if (/^\s*(\||#{1,6}\s)/.test(line)) flush();
    }
  }
  // 沒有收尾的程式碼區塊也是內容，整塊算一段。
  if (fence) paragraphs.push({ text: fence.lines.join('\n').trimEnd(), renderings });
  flush();
  return paragraphs;
}

/// 切成句子；程式碼區塊不切。
export function splitSentences(text) {
  return text.startsWith('```') ? [text] : text.split(/(?<=[.!?][)"”*_`]*)\s+/);
}

function parseInventory(markdown) {
  return markdown
    .replaceAll('\r\n', '\n')
    .split('\n')
    .filter((line) => /^\|\s*\d/.test(line))
    .map((line) => {
      const [id, fate, detail = '', kept = '', opening = ''] = line
        .trim()
        .replace(/^\||(?<!\\)\|$/g, '')
        .split(/(?<!\\)\|/)
        .map((cell) => collapse(cell.replaceAll('\\|', '|')));
      return { id, fate, detail, kept, opening };
    });
}

/// 編號 `17`、`17.3`、`17.3a` → 段落、句子、句中刪字。
const parseId = (id) => {
  const [, number, sentence, clause] = id.match(/^(\d+)(?:\.(\d+)([a-z])?)?$/) ?? [];
  return { number: Number(number), sentence: sentence && Number(sentence), clause };
};

/// 比較「原句去掉刪字後」與新句：刪字後可以調整的只有空白、`.,;:—()` 與句首大小寫。
const comparable = (text) => {
  const rest = text.replace(/[\s.,;:—()]+/g, '');
  return rest.charAt(0).toLowerCase() + rest.slice(1);
};

/// 一個段落 → 每一句的編號與內容。程式碼區塊保留換行與縮排：併行或少縮排都會改變意思。
const sentencesOf = (entry, index) =>
  splitSentences(entry.text).map((text, offset) => ({ id: `${index + 1}.${offset + 1}`, number: index + 1, text, renderings: entry.renderings }));

const same = (a, b) => a.text === b.text && a.renderings.join() === b.renderings.join();

/// 兩串句子的最長共同子序列以外的部分：expected 裡新稿沒有的、actual 裡多出來的。
function difference(expected, actual) {
  const length = Array.from({ length: expected.length + 1 }, () => new Uint16Array(actual.length + 1));
  for (let i = expected.length - 1; i >= 0; i -= 1) {
    for (let j = actual.length - 1; j >= 0; j -= 1) {
      length[i][j] = same(expected[i], actual[j]) ? length[i + 1][j + 1] + 1 : Math.max(length[i + 1][j], length[i][j + 1]);
    }
  }
  const lost = [];
  const extra = [];
  let [i, j] = [0, 0];
  while (i < expected.length || j < actual.length) {
    if (i < expected.length && j < actual.length && same(expected[i], actual[j])) [i, j] = [i + 1, j + 1];
    else if (j === actual.length || (i < expected.length && length[i + 1][j] >= length[i][j + 1])) lost.push(expected[i++]);
    else extra.push(actual[j++]);
  }
  return { lost, extra };
}

/// 把一份原稿的清單套到舊稿，和新稿比對。回傳每一句的去向（沒有寫的是 `kept`）、問題，
/// 以及不是單純刪字的 merged。
function applyInventory(name, paragraphs, next, rows) {
  const errors = [];
  const fail = (id, message) => errors.push(`${name} ${id}：${message}`);
  const sentences = paragraphs.flatMap(sentencesOf);
  const fates = new Map(sentences.map(({ id }) => [id, { fate: 'kept' }]));
  const cuts = new Map();
  for (const row of rows) {
    const { number, sentence, clause } = parseId(row.id);
    const inParagraph = sentences.filter((entry) => entry.number === number);
    const target = inParagraph[(sentence ?? 1) - 1];
    if (!target) {
      fail(row.id, '原稿沒有這個編號');
    } else if (sentence === undefined && inParagraph.length > 1) {
      fail(row.id, `這一段有 ${inParagraph.length} 句，要逐句寫（${number}.1、${number}.2…）`);
    } else if (clause) {
      if (row.fate !== 'removed') fail(row.id, '句中刪字的去向只能是 removed');
      if (row.opening === '' || !target.text.includes(row.opening)) fail(row.id, `原句沒有這些字：「${row.opening}」`);
      cuts.set(target.id, [...(cuts.get(target.id) ?? []), row]);
    } else {
      if (row.fate !== 'merged' && row.fate !== 'removed') fail(row.id, `去向只能是 merged 或 removed：${row.fate}`);
      if (row.fate === 'merged' && row.detail === '') fail(row.id, 'merged 要寫新稿中承接它的原文');
      if (row.opening === '' || !collapse(target.text).startsWith(row.opening)) fail(row.id, `原文開頭不符，原文是「${collapse(target.text).slice(0, 60)}」`);
      if (fates.get(target.id).fate !== 'kept') fail(row.id, '同一句寫了兩列');
      fates.set(target.id, row);
    }
  }

  const reworded = [];
  for (const [id, clauses] of cuts) {
    const row = fates.get(id);
    if (row.fate !== 'merged') fail(clauses[0].id, `句中刪字要有 ${id} 的 merged 列`);
    for (const cut of clauses) if (row.detail?.includes(cut.opening)) fail(cut.id, `這些字仍在新句：「${cut.opening}」`);
  }
  for (const { id, text } of sentences) {
    const row = fates.get(id);
    if (row.fate !== 'merged') continue;
    const cut = (cuts.get(id) ?? []).reduce((rest, clause) => rest.replace(clause.opening, ''), text);
    if (comparable(cut) !== comparable(row.detail)) reworded.push({ name, id: row.id, before: text, after: row.detail });
  }

  const expected = sentences.flatMap((entry) => {
    const row = fates.get(entry.id);
    if (row.fate === 'kept') return [entry];
    return row.fate === 'merged' ? splitSentences(row.detail).map((text) => ({ ...entry, id: row.id, text })) : [];
  });
  const { lost, extra } = difference(expected, next.flatMap(sentencesOf));
  for (const entry of lost) {
    const row = rows.find(({ id }) => id === entry.id);
    fail(row ? entry.id : shortId(entry, sentences), row ? `merged 引用的句子不在新稿：「${entry.text}」` : `沒有去向，新稿的原來位置也沒有：「${entry.text.slice(0, 80)}」`);
  }
  for (const entry of extra) {
    const stale = sentences.find((old) => fates.get(old.id).fate === 'removed' && same(old, entry));
    if (stale) fail(fates.get(stale.id).id, '清單寫了 removed，但這一句仍逐字在新稿');
    else errors.push(`${name}：新稿多出「${entry.text.slice(0, 80)}」`);
  }
  return { errors, fates, reworded, kept: paragraphs.filter((_, index) => sentences.every(({ id, number }) => number !== index + 1 || fates.get(id).fate === 'kept')).length };
}

/// 只有一句的段落，編號只寫段落。
const shortId = (entry, sentences) => (sentences.filter(({ number }) => number === entry.number).length > 1 ? entry.id : `${entry.number}`);

/// 檢查 removed 的理由與保留處。保留處必須整句沒有動過：自己也刪了字的句子不能當保留處，
/// 否則兩處可以互相指，結果都不見。
function checkRemoved(name, rows, oldFiles, applied) {
  const errors = [];
  for (const row of rows) {
    const entry = oldFiles[name][parseId(row.id).number - 1];
    if (row.fate !== 'removed' || !entry) continue;
    if (!REASONS.includes(row.detail)) errors.push(`${name} ${row.id}：刪除的理由不是 ${REASONS.join('、')} 之一：「${row.detail}」`);
    const [file, target] = row.kept.includes('#') ? row.kept.split('#') : [name, row.kept];
    const { number, sentence } = parseId(target);
    const keeper = SOURCES[name].includes(file) ? oldFiles[file][number - 1] : undefined;
    const ids = keeper ? sentencesOf(keeper, number - 1).map(({ id }) => id).filter((id) => sentence === undefined || id === `${number}.${sentence}`) : [];
    const stands = ids.length > 0 && ids.every((id) => applied[file].fates.get(id).fate === 'kept') && entry.renderings.every((rendering) => keeper.renderings.includes(rendering));
    if (!stands) errors.push(`${name} ${row.id}：保留段落 ${row.kept || '（沒寫）'} 不在新稿，或自己也改過`);
  }
  return errors;
}

const words = (text) => text.split(/\s+/).filter(Boolean).length;

function main(argv) {
  const { values } = parseArgs({ args: argv, options: { base: { type: 'string' } } });
  if (!values.base) {
    console.error('用法：node check.mjs --base <改寫前的 commit>');
    return 1;
  }
  const here = path.dirname(fileURLToPath(import.meta.url));
  const git = (...args) => execFileSync('git', args, { cwd: here, encoding: 'utf8', maxBuffer: 1 << 26 });
  const root = git('rev-parse', '--show-toplevel').trim();
  const oldSource = {};
  const newSource = {};
  const rows = {};
  for (const name of Object.keys(SOURCES)) {
    oldSource[name] = git('show', `${values.base}:${ASSETS}/${name}`);
    newSource[name] = readFileSync(path.join(root, ASSETS, name), 'utf8');
    const inventory = path.join(here, name);
    rows[name] = existsSync(inventory) ? parseInventory(readFileSync(inventory, 'utf8')) : [];
  }
  const parse = (sources) => Object.fromEntries(Object.entries(sources).map(([name, text]) => [name, splitParagraphs(text)]));
  const oldFiles = parse(oldSource);
  const newFiles = parse(newSource);
  const applied = Object.fromEntries(Object.keys(SOURCES).map((name) => [name, applyInventory(name, oldFiles[name], newFiles[name], rows[name])]));
  const outside = git('-C', root, 'diff', '--name-only', values.base, '--', ASSETS)
    .split('\n')
    .filter((file) => file !== '' && !(path.posix.basename(file) in SOURCES));
  const errors = [
    ...Object.keys(SOURCES).flatMap((name) => [...applied[name].errors, ...checkRemoved(name, rows[name], oldFiles, applied)]),
    ...outside.map((file) => `${path.posix.basename(file)}：不在這次的範圍，不可以有改動`),
  ];
  if (errors.length > 0) {
    for (const error of errors) console.error(error);
    return 1;
  }

  const print = (label, names) => {
    const total = (pick) => names.reduce((sum, name) => sum + pick(name), 0);
    const fates = (fate) => total((name) => rows[name].filter((row) => row.fate === fate).length);
    const before = total((name) => words(oldSource[name]));
    const after = total((name) => words(newSource[name]));
    const cells = [total((name) => applied[name].kept), fates('merged'), fates('removed')];
    console.log(`${label.padEnd(26)}${cells.map((cell) => String(cell).padStart(8)).join('')}   ${before} → ${after}（${after - before}）`);
  };
  console.log(`${'原稿'.padEnd(24)}${['kept', 'merged', 'removed'].map((cell) => cell.padStart(8)).join('')}   字數`);
  for (const name of Object.keys(SOURCES)) print(name, [name]);
  console.log('\n技能（共用的原稿會重複計入）');
  for (const [skill, names] of Object.entries(SKILLS)) print(skill, names);
  console.log('\nkept 以段落計，merged 與 removed 以清單列計。');
  const reworded = Object.values(applied).flatMap((entry) => entry.reworded);
  console.log(`改寫（不是單純刪字）的 merged：${reworded.length}`);
  for (const entry of reworded) console.log(`- ${entry.name} ${entry.id}\n    舊：${entry.before}\n    新：${entry.after}`);
  return 0;
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  process.exit(main(process.argv.slice(2)));
}
