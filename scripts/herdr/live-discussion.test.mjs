// hook 查專案裡有沒有某場討論：以排在 PATH 最前面的假 speclink 跑真的子程序。

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { hasDiscussion } from '../../integrations/herdr/mods/speclink/live-discussion.mjs';

const HOOK = fileURLToPath(new URL('../../integrations/herdr/mods/speclink/label-skill.mjs', import.meta.url));
const LIST = JSON.stringify({ discussions: [{ slug: 'export-plan' }, { slug: '提示詞分開' }] });

/** 暫存資料夾裡有專案 `acme-web` 與放假指令的 `bin`；`scripts` 是檔名與 shell 內文。 */
function fake(t, scripts) {
  const root = realpathSync(mkdtempSync(path.join(tmpdir(), 'live-discussion-')));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const [bin, project] = ['bin', 'acme-web'].map((name) => path.join(root, name));
  for (const folder of [bin, project]) mkdirSync(folder);
  for (const [name, body] of Object.entries(scripts)) {
    writeFileSync(path.join(bin, name), `#!/bin/sh\n${body}\n`);
    chmodSync(path.join(bin, name), 0o755);
  }
  return { root, bin, project };
}

/** 測試期間換掉 PATH。 */
function withPath(t, value) {
  const before = process.env.PATH;
  t.after(() => {
    process.env.PATH = before;
  });
  process.env.PATH = value;
}

// 假的 speclink 是 shell 腳本，Windows 不會執行。
const unix = { skip: process.platform === 'win32' };

test('在事件的資料夾查，slug 完全相同才算', unix, (t) => {
  const { root, bin, project } = fake(t, { speclink: `pwd > "$0.cwd"; echo "$@" > "$0.args"; echo '${LIST}'` });
  withPath(t, `${bin}:${process.env.PATH}`);
  assert.equal(hasDiscussion(project)('提示詞分開'), true);
  assert.equal(readFileSync(path.join(root, 'bin/speclink.cwd'), 'utf8').trim(), project);
  assert.equal(readFileSync(path.join(root, 'bin/speclink.args'), 'utf8').trim(), 'discuss list --json');
  for (const slug of ['提示詞', '提示詞分開？', '大量匯出要不要放到背景跑？', '']) assert.equal(hasDiscussion(project)(slug), false, slug);
});

test('事件沒有資料夾時，用程序目前的資料夾', unix, (t) => {
  const { root, bin } = fake(t, { speclink: `pwd > "$0.cwd"; echo '${LIST}'` });
  withPath(t, `${bin}:${process.env.PATH}`);
  assert.equal(hasDiscussion(undefined)('提示詞分開'), true);
  assert.equal(readFileSync(path.join(root, 'bin/speclink.cwd'), 'utf8').trim(), realpathSync(process.cwd()));
});

test('查不到時當成沒有這場討論', unix, (t) => {
  const { bin, project } = fake(t, {});
  const path0 = process.env.PATH;
  withPath(t, bin);
  assert.equal(hasDiscussion(project)('提示詞分開'), false, '找不到 speclink');
  process.env.PATH = `${bin}:${path0}`;
  const speclink = path.join(bin, 'speclink');
  for (const [why, body] of [
    ['輸出不是 JSON', 'echo 提示詞分開'],
    ['沒有 discussions', `echo '{}'`],
    ['discussions 不是清單', `echo '{"discussions":{"slug":"提示詞分開"}}'`],
    ['指令失敗', `echo '${LIST}'; exit 1`],
  ]) {
    writeFileSync(speclink, `#!/bin/sh\n${body}\n`, { mode: 0o755 });
    chmodSync(speclink, 0o755);
    assert.equal(hasDiscussion(project)('提示詞分開'), false, why);
  }
  assert.equal(hasDiscussion(path.join(project, 'gone'))('提示詞分開'), false, '資料夾不在了');
});

test('超過 2 秒就不等，連不理會結束訊號的也一樣', unix, (t) => {
  const { bin, project } = fake(t, { speclink: `trap '' TERM; sleep 8; echo '${LIST}'` });
  withPath(t, `${bin}:${process.env.PATH}`);
  const began = Date.now();
  assert.equal(hasDiscussion(project)('提示詞分開'), false);
  // hook 自己的上限是 5 秒，後面還要留時間貼標籤。
  assert.ok(Date.now() - began < 4000, `等了 ${Date.now() - began} 毫秒`);
});

/** 把事件交給 hook，回傳它交給 hc 的標籤；沒有叫用 hc 時是空的。 */
function hook(t, event, speclink) {
  const scripts = { hc: `printf '%s\\n' "$@" > "$0.args"`, ...(speclink ? { speclink } : {}) };
  const { bin, project } = fake(t, scripts);
  // 不接上使用者的 PATH：不能叫用到真的 hc 與 speclink。
  const env = { PATH: `${bin}:/usr/bin:/bin`, HC_TERMINAL_ID: 't21d' };
  const ran = spawnSync(process.execPath, [HOOK], { input: JSON.stringify({ cwd: project, ...event }), env, encoding: 'utf8' });
  assert.deepEqual([ran.status, ran.stdout, ran.stderr], [0, '', '']);
  return readFileSync(path.join(bin, 'hc.args'), 'utf8').trim().split('\n');
}

test('hook：以網址開討論只標技能，並清掉上一件的那一句', unix, (t) => {
  const labels = hook(t, { hook_event_name: 'UserPromptSubmit', prompt: '/speclink-discuss https://example.com/plan' });
  assert.deepEqual(labels, ['label', 't21d', 'speclink.skill=speclink-discuss', 'speclink.change=', 'speclink.discussion=', 'speclink-herd.task=']);
});

test('hook：中文名稱照專案裡有沒有這場討論決定', unix, (t) => {
  const event = { hook_event_name: 'UserPromptSubmit', prompt: '/speclink-discuss 提示詞分開' };
  assert.equal(hook(t, event, `echo '${LIST}'`)[4], 'speclink.discussion=提示詞分開');
  assert.equal(hook(t, event)[4], 'speclink.discussion=', '電腦上沒有 speclink');
});
