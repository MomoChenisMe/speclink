#!/usr/bin/env node
// 精簡技能原稿的對照清單檢查（design D1、D2）。
//
//   node speclink/changes/skill-text-slimming/inventory/check.mjs --base <改寫前的 commit>
//
// 每份原稿一份清單 inventory/<原稿檔名>，只列沒有逐字留下的內容：
//
//   | 段落編號 | 去向 | 新稿原文或理由 | 保留段落編號 | 原文開頭 |
//
// - 段落編號：改寫前原稿的第幾段；`17.3` 是第 17 段的第 3 句。整段都不見用 `17`，
//   只改掉或刪掉其中幾句時逐句寫。
// - 去向：`merged`（第三欄寫新稿中承接它的原文）或 `removed`（第三欄寫三種理由之一，
//   第四欄寫仍保留的段落；在別的原稿時寫成 `station-shared.md#12`）。
// - 一句裡只刪掉幾個字時，除了 `17.3` 的 merged，再為每一處刪字寫一列 `17.3a`、`17.3b`…，
//   去向 removed，「原文開頭」寫刪掉的全文。新句等於原句去掉這些字（標點不計）才算單純刪字；
//   其他的 merged 算改寫，會逐筆印出來給人看。
// - 儲存格裡的 `|` 寫成 `\|`。
//
// 逐字還在新稿的段落自動算 `kept`，不用寫。全部通過 exit 0 並印出統計；有問題 exit 1，
// stderr 逐行列出原稿與段落編號。
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { parseArgs } from 'node:util';

export const ASSETS = 'crates/engine/speclink-core/assets/skills';

/// 原稿 → 承接內容可以放在哪些原稿。只列「凡是產生這份原稿的技能都會一起產生」的檔：
/// station-shared.md 的內容不能只留在 review.md（verify 會看不到），apply.md 的不能只留在
/// 兩份 worktree 片段（單獨的 apply 技能沒有它們）。
export const SOURCES = {
  'review.md': ['review.md', 'station-shared.md'],
  'verify.md': ['verify.md', 'station-shared.md'],
  'station-shared.md': ['station-shared.md'],
  'propose.md': ['propose.md'],
  'discuss.md': ['discuss.md'],
  'apply.md': ['apply.md'],
  'apply-worktree-pre.md': ['apply-worktree-pre.md', 'apply.md', 'apply-worktree-post.md'],
  'apply-worktree-post.md': ['apply-worktree-post.md', 'apply.md', 'apply-worktree-pre.md'],
};

const SKILLS = {
  review: ['review.md', 'station-shared.md'],
  verify: ['verify.md', 'station-shared.md'],
  propose: ['propose.md'],
  discuss: ['discuss.md'],
  apply: ['apply.md'],
  'apply-with-worktree': ['apply-worktree-pre.md', 'apply.md', 'apply-worktree-post.md'],
};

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
  flush();
  return paragraphs;
}

/// 切成句子；程式碼區塊不切。
export function splitSentences(text) {
  return text.startsWith('```') ? [text] : text.split(/(?<=[.!?][)"”*_`]*)\s+/);
}

/// 一組原稿在某種渲染下的全文（段落以換行相接）。
const renderedText = (files, names, rendering) =>
  names.flatMap((name) => files[name].filter((entry) => entry.renderings.includes(rendering)).map((entry) => entry.text)).join('\n');

const count = (haystack, needle) => haystack.split(needle).length - 1;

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

/// 只留字母與數字，用來比較「原句去掉刪字後」與新句。
const letters = (text) => text.replace(/[^\p{L}\p{N}]+/gu, '').toLowerCase();

/// 對照一份原稿：回傳每個段落的狀態與問題。狀態是 `kept`，或逐句的
/// `present`（逐字還在）、`merged`、`removed`、`missing`。
function resolveSource(name, oldFiles, newFiles, rows) {
  const errors = [];
  const fail = (id, message) => errors.push(`${name} ${id}：${message}`);
  const paragraphs = oldFiles[name];
  const names = SOURCES[name];
  const byId = new Map();
  for (const row of rows) {
    if (byId.has(row.id)) fail(row.id, '同一個編號寫了兩列');
    byId.set(row.id, row);
  }

  const key = (entry) => `${entry.renderings.join()}\n${entry.text}`;
  const left = new Map();
  for (const entry of newFiles[name]) left.set(key(entry), (left.get(key(entry)) ?? 0) + 1);

  const hasRow = (number) => rows.some((row) => row.id === `${number}` || row.id.startsWith(`${number}.`));
  const states = paragraphs.map((entry, index) => {
    const number = index + 1;
    const available = left.get(key(entry)) ?? 0;
    // 同樣的段落出現多次時，把有寫清單列的那幾次視為刪掉的，其餘依序配對。
    const spare = paragraphs.slice(index + 1).filter((other, offset) => key(other) === key(entry) && !hasRow(number + 1 + offset)).length;
    if (available > (hasRow(number) ? spare : 0)) {
      left.set(key(entry), available - 1);
      if (hasRow(number)) fail(number, '清單寫了去向，但這一段仍逐字在新稿');
      return 'kept';
    }
    return null;
  });

  const checkRow = (row, text) => {
    if (row.fate !== 'merged' && row.fate !== 'removed') fail(row.id, `去向只能是 merged 或 removed：${row.fate}`);
    if (row.opening === '' || !collapse(text).startsWith(row.opening)) fail(row.id, `原文開頭不符，原文是「${collapse(text).slice(0, 60)}」`);
  };
  const sentenceStates = paragraphs.map((entry, index) => {
    if (states[index] === 'kept') return null;
    const number = index + 1;
    const whole = byId.get(`${number}`);
    const sentences = splitSentences(entry.text);
    if (whole) {
      checkRow(whole, entry.text);
      if (whole.fate === 'merged' && sentences.length > 1) fail(number, `這一段有 ${sentences.length} 句，merged 要逐句寫（${number}.1、${number}.2…）`);
      return sentences.map(() => whole.fate);
    }
    return sentences.map((sentence, offset) => {
      const id = `${number}.${offset + 1}`;
      const row = byId.get(id);
      const present = entry.renderings.every(
        (rendering) => count(renderedText(newFiles, names, rendering), sentence) >= count(renderedText(oldFiles, names, rendering), sentence),
      );
      if (row) {
        if (present) fail(id, '清單寫了去向，但這一句仍逐字在新稿');
        checkRow(row, sentence);
        return row.fate;
      }
      if (present) return 'present';
      return 'missing';
    });
  });

  sentenceStates.forEach((sentences, index) => {
    if (!sentences) return;
    if (sentences.every((state) => state === 'missing')) {
      fail(index + 1, `沒有去向：「${paragraphs[index].text.slice(0, 80)}」`);
      return;
    }
    sentences.forEach((state, offset) => {
      if (state === 'missing') fail(`${index + 1}.${offset + 1}`, `沒有去向：「${splitSentences(paragraphs[index].text)[offset].slice(0, 80)}」`);
    });
  });
  const reworded = [];
  for (const row of rows) {
    const { number, sentence, clause } = parseId(row.id);
    const entry = paragraphs[number - 1];
    const text = entry && (sentence === undefined ? entry.text : splitSentences(entry.text)[sentence - 1]);
    if (!text) {
      fail(row.id, '原稿沒有這個編號');
      continue;
    }
    if (clause) {
      const whole = byId.get(`${number}.${sentence}`);
      if (row.fate !== 'removed') fail(row.id, '句中刪字的去向只能是 removed');
      if (whole?.fate !== 'merged') fail(row.id, `句中刪字要有 ${number}.${sentence} 的 merged 列`);
      else if (whole.detail.includes(row.opening)) fail(row.id, `這些字仍在新句：「${row.opening}」`);
      if (row.opening === '' || !collapse(text).includes(row.opening)) fail(row.id, `原句沒有這些字：「${row.opening}」`);
    } else if (row.fate === 'merged') {
      const cut = rows.filter((other) => parseId(other.id).clause && other.id.startsWith(row.id)).reduce((rest, other) => rest.replace(other.opening, ''), collapse(text));
      if (letters(cut) !== letters(row.detail)) reworded.push({ name, id: row.id, before: collapse(text), after: row.detail });
    }
  }
  return { errors, states, sentenceStates, reworded };
}

/// 檢查 merged 的引用與 removed 的理由、保留段落（保留段落可能在別的原稿，所以要等全部原稿對照完）。
function checkRows(name, rows, oldFiles, newFiles, resolved) {
  const errors = [];
  const fail = (id, message) => errors.push(`${name} ${id}：${message}`);
  for (const row of rows) {
    const entry = oldFiles[name][parseId(row.id).number - 1];
    if (!entry) continue;
    if (row.fate === 'merged') {
      const quoted = row.detail !== '' && entry.renderings.every((rendering) => collapse(renderedText(newFiles, SOURCES[name], rendering)).includes(row.detail));
      if (!quoted) fail(row.id, `merged 引用的句子不在新稿：「${row.detail}」`);
    } else if (row.fate === 'removed') {
      if (!REASONS.includes(row.detail)) fail(row.id, `刪除的理由不是 ${REASONS.join('、')} 之一：「${row.detail}」`);
      const [file, target] = row.kept.includes('#') ? row.kept.split('#') : [name, row.kept];
      const [number, sentence] = target.split('.').map(Number);
      const keptEntry = SOURCES[name].includes(file) ? oldFiles[file][number - 1] : undefined;
      const state = keptEntry && (resolved[file].states[number - 1] ?? resolved[file].sentenceStates[number - 1]?.[(sentence ?? 0) - 1]);
      const stands = ['kept', 'present', 'merged'].includes(state) && entry.renderings.every((rendering) => keptEntry.renderings.includes(rendering));
      if (!stands) fail(row.id, `保留段落 ${row.kept || '（沒寫）'} 不在新稿`);
    }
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
  const resolved = Object.fromEntries(Object.keys(SOURCES).map((name) => [name, resolveSource(name, oldFiles, newFiles, rows[name])]));
  const errors = Object.keys(SOURCES).flatMap((name) => [...resolved[name].errors, ...checkRows(name, rows[name], oldFiles, newFiles, resolved)]);
  if (errors.length > 0) {
    for (const error of errors) console.error(error);
    return 1;
  }

  const print = (label, names) => {
    const total = (pick) => names.reduce((sum, name) => sum + pick(name), 0);
    const fates = (fate) => total((name) => rows[name].filter((row) => row.fate === fate).length);
    const before = total((name) => words(oldSource[name]));
    const after = total((name) => words(newSource[name]));
    const cells = [total((name) => resolved[name].states.filter((state) => state === 'kept').length), fates('merged'), fates('removed')];
    console.log(`${label.padEnd(26)}${cells.map((cell) => String(cell).padStart(8)).join('')}   ${before} → ${after}（${after - before}）`);
  };
  console.log(`${'原稿'.padEnd(24)}${['kept', 'merged', 'removed'].map((cell) => cell.padStart(8)).join('')}   字數`);
  for (const name of Object.keys(SOURCES)) print(name, [name]);
  console.log('\n技能（共用的原稿會重複計入）');
  for (const [skill, names] of Object.entries(SKILLS)) print(skill, names);
  console.log('\nkept 以段落計，merged 與 removed 以清單列計。');
  const reworded = Object.values(resolved).flatMap((entry) => entry.reworded);
  console.log(`改寫（不是單純刪字）的 merged：${reworded.length}`);
  for (const entry of reworded) console.log(`- ${entry.name} ${entry.id}\n    舊：${entry.before}\n    新：${entry.after}`);
  return 0;
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  process.exit(main(process.argv.slice(2)));
}
