// 安裝腳本：以暫存資料夾當家目錄與 Claude Code 的設定資料夾，跑真的子程序。

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const SCRIPT = fileURLToPath(new URL('./install-skill.mjs', import.meta.url));
const SOURCE = fileURLToPath(new URL('../../integrations/herdr/skills/', import.meta.url));
const NAMES = ['herdr-speclink', 'herdr-speclink-lead'];

/** 暫存的家目錄 `home` 與設定資料夾 `claude`，裡面已經有使用者自己的技能 `my-notes`。 */
function folders(t) {
  const root = realpathSync(mkdtempSync(path.join(tmpdir(), 'install-skill-')));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const [home, claude] = ['home', 'claude'].map((name) => path.join(root, name));
  mkdirSync(home);
  mkdirSync(path.join(claude, 'skills', 'my-notes'), { recursive: true });
  writeFileSync(path.join(claude, 'skills', 'my-notes', 'SKILL.md'), 'mine');
  return { root, home, claude, skills: path.join(claude, 'skills') };
}

/** 跑一次安裝，回傳印出來的每一行。 */
function install({ root, home, claude }, config = claude) {
  const env = { ...process.env, HOME: home, USERPROFILE: home, CLAUDE_CONFIG_DIR: config };
  const run = spawnSync(process.execPath, [SCRIPT], { cwd: root, env, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  return run.stdout.trimEnd().split('\n');
}

test('第一次安裝：兩個技能都在，別的技能與家目錄沒有變', (t) => {
  const at = folders(t);
  assert.deepEqual(install(at), [
    `已安裝：${path.join(at.skills, 'herdr-speclink')}`,
    `已安裝：${path.join(at.skills, 'herdr-speclink-lead')}`,
    '新開的 Claude Code session 會載入它。',
  ]);
  assert.deepEqual(readdirSync(at.skills).sort(), [...NAMES, 'my-notes']);
  for (const name of NAMES) {
    for (const file of readdirSync(path.join(SOURCE, name), { recursive: true }).filter((entry) => entry.endsWith('.md'))) {
      assert.equal(readFileSync(path.join(at.skills, name, file), 'utf8'), readFileSync(path.join(SOURCE, name, file), 'utf8'), file);
    }
  }
  assert.equal(readFileSync(path.join(at.skills, 'my-notes', 'SKILL.md'), 'utf8'), 'mine');
  assert.deepEqual(readdirSync(at.home), []);
});

test('再跑一次：兩個都是最新', (t) => {
  const at = folders(t);
  install(at);
  assert.deepEqual(install(at), NAMES.map((name) => `已是最新：${path.join(at.skills, name)}`));
});

test('只有一份固定訊息不同：只更新那個技能，已經移除的檔案不留下', (t) => {
  const at = folders(t);
  install(at);
  const lead = path.join(at.skills, 'herdr-speclink-lead');
  writeFileSync(path.join(lead, 'messages', 'merge.md'), 'old');
  const updated = [`已是最新：${path.join(at.skills, 'herdr-speclink')}`, `已更新：${lead}`, '新開的 Claude Code session 會載入它。'];
  assert.deepEqual(install(at), updated);
  assert.equal(
    readFileSync(path.join(lead, 'messages', 'merge.md'), 'utf8'),
    readFileSync(path.join(SOURCE, 'herdr-speclink-lead', 'messages', 'merge.md'), 'utf8'),
  );

  writeFileSync(path.join(lead, 'messages', 'gone.md'), 'old');
  assert.deepEqual(install(at), updated);
  assert.ok(!existsSync(path.join(lead, 'messages', 'gone.md')));
});

test('裝過的地方是檔案，或裡面有失效的連結時，整個換成新的', { skip: process.platform === 'win32' }, (t) => {
  const at = folders(t);
  writeFileSync(path.join(at.skills, 'herdr-speclink'), 'not a folder');
  mkdirSync(path.join(at.skills, 'herdr-speclink-lead'));
  symlinkSync('/nowhere', path.join(at.skills, 'herdr-speclink-lead', 'SKILL.md'));
  assert.deepEqual(install(at).slice(0, 2), NAMES.map((name) => `已更新：${path.join(at.skills, name)}`));
  assert.deepEqual(install(at), NAMES.map((name) => `已是最新：${path.join(at.skills, name)}`));
});

test('來源不完整時報錯，裝好的技能不會不見', (t) => {
  const at = folders(t);
  install(at);
  const copy = path.join(at.root, 'copy', 'scripts', 'herdr', 'install-skill.mjs');
  mkdirSync(path.dirname(copy), { recursive: true });
  copyFileSync(SCRIPT, copy);
  const env = { ...process.env, HOME: at.home, USERPROFILE: at.home, CLAUDE_CONFIG_DIR: at.claude };
  assert.notEqual(spawnSync(process.execPath, [copy], { env }).status, 0);
  assert.deepEqual(readdirSync(at.skills).sort(), [...NAMES, 'my-notes']);
});

test('CLAUDE_CONFIG_DIR 是空字串時當成沒有設，裝到家目錄的 .claude，不碰目前的資料夾', (t) => {
  const at = folders(t);
  mkdirSync(path.join(at.root, 'skills', 'herdr-speclink'), { recursive: true });
  writeFileSync(path.join(at.root, 'skills', 'herdr-speclink', 'keep.md'), 'mine');
  install(at, '');
  assert.deepEqual(readdirSync(path.join(at.home, '.claude', 'skills')).sort(), NAMES);
  assert.deepEqual(readdirSync(path.join(at.root, 'skills', 'herdr-speclink')), ['keep.md']);
});

test('CLAUDE_CONFIG_DIR 是相對路徑時，印出完整的路徑', (t) => {
  const at = folders(t);
  assert.equal(install(at, 'claude')[0], `已安裝：${path.join(at.skills, 'herdr-speclink')}`);
});
