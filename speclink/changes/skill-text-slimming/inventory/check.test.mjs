// check.mjs 的測試：在暫存 git repo 放一份小原稿與清單，實際執行 check.mjs。
//   node --test speclink/changes/skill-text-slimming/inventory/check.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { ASSETS, SOURCES, splitParagraphs, splitSentences } from './check.mjs';

const SCRIPT = path.join(path.dirname(fileURLToPath(import.meta.url)), 'check.mjs');
const HEADER = '| 段落編號 | 去向 | 新稿原文或理由 | 保留段落編號 | 原文開頭 |\n| --- | --- | --- | --- | --- |\n';

// 段落：1 標題、2 規則甲（兩句）、3 規則乙、4 規則甲的重複、5 只在 checkout 的段落。
const OLD = `# Title

Ask before you delete. The user decides.

- Never push.

Remember: ask before deleting anything.

{{#SPEC_IN_CHECKOUT}}
Read the file on disk.
{{/SPEC_IN_CHECKOUT}}
`;

/// 以 discuss.md 當受測原稿（它不和別的原稿共用），其他原稿內容固定不變。
function runCheck({ next = OLD, rows = null }) {
  const root = realpathSync(mkdtempSync(path.join(os.tmpdir(), 'inventory-check-')));
  try {
    const git = (...args) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@example.com', ...args], { cwd: root, stdio: 'ignore' });
    const inventory = path.join(root, 'speclink/changes/x/inventory');
    mkdirSync(path.join(root, ASSETS), { recursive: true });
    mkdirSync(inventory, { recursive: true });
    for (const name of Object.keys(SOURCES)) writeFileSync(path.join(root, ASSETS, name), name === 'discuss.md' ? OLD : `# ${name}\n`);
    copyFileSync(SCRIPT, path.join(inventory, 'check.mjs'));
    git('init', '-q');
    git('add', '-A');
    git('commit', '-qm', 'base');
    writeFileSync(path.join(root, ASSETS, 'discuss.md'), next);
    if (rows) writeFileSync(path.join(inventory, 'discuss.md'), HEADER + rows.map((row) => `| ${row.join(' | ')} |\n`).join(''));
    return spawnSync(process.execPath, [path.join(inventory, 'check.mjs'), '--base', 'HEAD'], { cwd: root, encoding: 'utf8' });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

const WITHOUT_4 = OLD.replace('Remember: ask before deleting anything.\n\n', '');
const ROW_4 = ['4', 'removed', 'repeat', '2', 'Remember: ask'];

test('原稿沒有改動：exit 0，全部是 kept', () => {
  const child = runCheck({});
  assert.equal(child.status, 0, child.stderr);
  assert.match(child.stdout, /discuss\.md\s+5\s+0\s+0\s/);
});

test('刪掉重複的段落並指向保留處：exit 0，removed 1', () => {
  const child = runCheck({ next: WITHOUT_4, rows: [ROW_4] });
  assert.equal(child.status, 0, child.stderr);
  assert.match(child.stdout, /discuss\.md\s+4\s+0\s+1\s/);
});

test('少一段：exit 1，指出段落 4', () => {
  const child = runCheck({ next: WITHOUT_4 });
  assert.equal(child.status, 1);
  assert.match(child.stderr, /discuss\.md 4：.*沒有去向/);
});

test('merged 引用不存在的句子：exit 1，指出段落 4', () => {
  const child = runCheck({ next: WITHOUT_4, rows: [['4', 'merged', 'This sentence is nowhere.', '', 'Remember: ask']] });
  assert.equal(child.status, 1);
  assert.match(child.stderr, /discuss\.md 4：.*不在新稿/);
});

test('理由不在三種之內：exit 1，指出段落 4', () => {
  const child = runCheck({ next: WITHOUT_4, rows: [['4', 'removed', 'too long', '2', 'Remember: ask']] });
  assert.equal(child.status, 1);
  assert.match(child.stderr, /discuss\.md 4：.*理由/);
});

test('removed 指向已不存在的段落：exit 1，指出段落 4', () => {
  const next = WITHOUT_4.replace('- Never push.\n\n', '');
  const child = runCheck({
    next,
    rows: [
      ['3', 'removed', 'repeat', '2', '- Never push.'],
      ['4', 'removed', 'repeat', '3', 'Remember: ask'],
    ],
  });
  assert.equal(child.status, 1);
  assert.match(child.stderr, /discuss\.md 4：.*3.*不在新稿/);
  assert.doesNotMatch(child.stderr, /discuss\.md 3：/);
});

test('一段裡只少一句：exit 1，指出是哪一句', () => {
  const child = runCheck({ next: OLD.replace(' The user decides.', '') });
  assert.equal(child.status, 1);
  assert.match(child.stderr, /discuss\.md 2\.2：.*沒有去向/);
});

// 段落 2 第 1 句「Ask before you delete.」刪成「Ask before.」，刪掉的字另寫一列。
const SHORTER_2 = OLD.replace('Ask before you delete.', 'Ask before.');
const MERGED_2 = ['2.1', 'merged', 'Ask before.', '', 'Ask before'];

test('句中刪字附上理由：exit 0，不算改寫', () => {
  const child = runCheck({ next: SHORTER_2, rows: [MERGED_2, ['2.1a', 'removed', 'repeat', '4', 'you delete']] });
  assert.equal(child.status, 0, child.stderr);
  assert.match(child.stdout, /改寫（不是單純刪字）的 merged：0/);
});

test('句中刪字沒寫出來：exit 0，但列成改寫並印出新舊兩句', () => {
  const child = runCheck({ next: SHORTER_2, rows: [MERGED_2] });
  assert.equal(child.status, 0, child.stderr);
  assert.match(child.stdout, /merged：1\n- discuss\.md 2\.1\n    舊：Ask before you delete\.\n    新：Ask before\./);
});

test('句中刪字寫了原句沒有的字：exit 1', () => {
  const child = runCheck({ next: SHORTER_2, rows: [MERGED_2, ['2.1a', 'removed', 'repeat', '4', 'you erase']] });
  assert.equal(child.status, 1);
  assert.match(child.stderr, /discuss\.md 2\.1a：原句沒有這些字/);
});

test('空的 merged 引用不算通過', () => {
  const child = runCheck({ next: WITHOUT_4, rows: [['4', 'merged', '', '', 'Remember: ask']] });
  assert.equal(child.status, 1);
  assert.match(child.stderr, /discuss\.md 4：/);
});

test('編號對錯段（原文開頭不符）：exit 1', () => {
  const child = runCheck({ next: WITHOUT_4, rows: [['4', 'removed', 'repeat', '2', '- Never push.']] });
  assert.equal(child.status, 1);
  assert.match(child.stderr, /discuss\.md 4：.*原文開頭/);
});

test('段落還在新稿卻寫成 removed：exit 1（清單過期）', () => {
  const child = runCheck({ rows: [ROW_4] });
  assert.equal(child.status, 1);
  assert.match(child.stderr, /discuss\.md 4：.*仍逐字在新稿/);
});

test('搬進條件區塊等於在另一種渲染消失：exit 1', () => {
  const next = OLD.replace('- Never push.\n\n', '').replace('Read the file on disk.', '- Never push.\n\nRead the file on disk.');
  const child = runCheck({ next });
  assert.equal(child.status, 1);
  assert.match(child.stderr, /discuss\.md 3：/);
});

test('CRLF 與 LF 的原稿結果相同', () => {
  const child = runCheck({ next: OLD.replaceAll('\n', '\r\n') });
  assert.equal(child.status, 0, child.stderr);
});

test('切段落：空行、條列項、表格列各算一段，程式碼區塊整塊一段', () => {
  const text = 'Intro line\nsame paragraph\n\n- a\n  more a\n- b\n\n| x |\n| - |\n\n```\n- not an item\n\nstill code\n```\n';
  assert.deepEqual(
    splitParagraphs(text).map((paragraph) => paragraph.text),
    ['Intro line same paragraph', '- a more a', '- b', '| x |', '| - |', '```\n- not an item\n\nstill code\n```'],
  );
});

test('切句子：句號、問號、驚嘆號後的空白', () => {
  assert.deepEqual(splitSentences('**A.** Do it. Why? (Because.) End'), ['**A.**', 'Do it.', 'Why?', '(Because.)', 'End']);
});
