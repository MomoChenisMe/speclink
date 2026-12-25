// hook 查專案裡有沒有某場討論，與這個終端機是不是剛重新打開：以排在 PATH 最前面的假指令跑真的子程序。

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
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
    const file = path.join(bin, name);
    writeFileSync(file, `#!/bin/sh\n[ "$1" = --warm ] && exit\n${body}\n`);
    chmodSync(file, 0o755);
    // macOS 第一次執行新的檔案前會掃描它，忙的時候超過 hook 等的時間，所以先空跑一次。
    if (process.platform !== 'win32') spawnSync(file, ['--warm']);
  }
  return { bin, project };
}

/** 測試期間換掉 PATH。 */
function withPath(t, value) {
  const before = process.env.PATH;
  t.after(() => {
    process.env.PATH = before;
  });
  process.env.PATH = value;
}

/** 測試期間用假的 `speclink`，回傳它的 `bin` 與專案。 */
function withSpeclink(t, body) {
  const { bin, project } = fake(t, { speclink: body });
  withPath(t, `${bin}:${process.env.PATH}`);
  return { bin, project };
}

// 假的指令是 shell 腳本，Windows 不會執行。
const unix = { skip: process.platform === 'win32' };

test('在事件的資料夾查，slug 完全相同才算', unix, (t) => {
  const { bin, project } = withSpeclink(t, `pwd -P > "$0.cwd"; echo "$@" > "$0.args"; echo '${LIST}'`);
  assert.equal(hasDiscussion(project)('提示詞分開'), true);
  assert.equal(readFileSync(path.join(bin, 'speclink.cwd'), 'utf8').trim(), project);
  assert.equal(readFileSync(path.join(bin, 'speclink.args'), 'utf8').trim(), 'discuss list --json');
  for (const slug of ['提示詞', '提示詞分開？', '大量匯出要不要放到背景跑？', '']) assert.equal(hasDiscussion(project)(slug), false, slug);
});

test('事件沒有資料夾時，用程序目前的資料夾', unix, (t) => {
  const { bin } = withSpeclink(t, `pwd -P > "$0.cwd"; echo '${LIST}'`);
  assert.equal(hasDiscussion(undefined)('提示詞分開'), true);
  assert.equal(readFileSync(path.join(bin, 'speclink.cwd'), 'utf8').trim(), realpathSync(process.cwd()));
});

for (const [why, body] of [
  ['輸出不是 JSON', 'echo 提示詞分開'],
  ['沒有 discussions', `echo '{}'`],
  ['discussions 不是清單', `echo '{"discussions":{"slug":"提示詞分開"}}'`],
  ['指令失敗', `echo '${LIST}'; exit 1`],
]) {
  test(`當成沒有這場討論：${why}`, unix, (t) => {
    const { project } = withSpeclink(t, body);
    assert.equal(hasDiscussion(project)('提示詞分開'), false);
  });
}

test('當成沒有這場討論：找不到 speclink', unix, (t) => {
  const { bin, project } = fake(t, {});
  withPath(t, bin);
  assert.equal(hasDiscussion(project)('提示詞分開'), false);
});

test('當成沒有這場討論：資料夾不在了', unix, (t) => {
  const { project } = withSpeclink(t, `echo '${LIST}'`);
  assert.equal(hasDiscussion(path.join(project, 'gone'))('提示詞分開'), false);
});

test('超過 2 秒就不等，連不理會結束訊號的也一樣', unix, (t) => {
  const { project } = withSpeclink(t, `trap '' TERM; sleep 8; echo '${LIST}'`);
  const began = Date.now();
  assert.equal(hasDiscussion(project)('提示詞分開'), false);
  // hook 自己的上限是 5 秒，後面還要留時間貼標籤。
  assert.ok(Date.now() - began < 4000, `等了 ${Date.now() - began} 毫秒`);
});

/** 把事件交給 hook，回傳它要 `hc label` 貼的標籤；沒有貼時是 null。`found` 是 `hc get` 執行的內文。 */
function hook(t, event, { speclink, found = 'exit 1' } = {}) {
  const hc = `case "$1" in get) ${found};; *) printf '%s\\n' "$@" > "$0.args";; esac`;
  const { bin, project } = fake(t, speclink ? { hc, speclink } : { hc });
  // 不接上使用者的 PATH：不能叫用到真的 hc 與 speclink。
  const env = { PATH: `${bin}:/usr/bin:/bin`, HC_TERMINAL_ID: 't21d' };
  const ran = spawnSync(process.execPath, [HOOK], { input: JSON.stringify({ cwd: project, ...event }), env, encoding: 'utf8' });
  assert.deepEqual([ran.status, ran.stdout, ran.stderr], [0, '', '']);
  const args = path.join(bin, 'hc.args');
  if (!existsSync(args)) return null;
  const [verb, terminal, ...labels] = readFileSync(args, 'utf8').trim().split('\n');
  assert.deepEqual([verb, terminal], ['label', 't21d']);
  return labels;
}

test('hook：以網址開討論只標技能，並清掉上一件的那一句', unix, (t) => {
  const labels = hook(t, { hook_event_name: 'UserPromptSubmit', prompt: '/speclink-discuss https://example.com/plan' });
  assert.deepEqual(labels, ['speclink.skill=speclink-discuss', 'speclink.change=', 'speclink.discussion=', 'speclink-herd.task=']);
});

test('hook：中文名稱照專案裡有沒有這場討論決定', unix, (t) => {
  const event = { hook_event_name: 'UserPromptSubmit', prompt: '/speclink-discuss 提示詞分開' };
  assert.equal(hook(t, event, { speclink: `echo '${LIST}'` })[2], 'speclink.discussion=提示詞分開');
  assert.equal(hook(t, event)[2], 'speclink.discussion=', '電腦上沒有 speclink');
});

test('hook：剛接回這個終端機原本的對話時保留標籤，換了對話才清掉', unix, (t) => {
  const cleared = ['speclink.change=', 'speclink.discussion=', 'speclink.skill=', 'speclink-herd.task='];
  const found = (terminal) => ({ found: `[ "$2 $3" = "t21d --json" ] && echo '${JSON.stringify(terminal)}'` });
  const resume = { hook_event_name: 'SessionStart', source: 'resume', session_id: 's1' };
  const labels = { 'speclink-herd.session': 's1', 'speclink-herd.task': '修登入頁的錯字' };
  assert.equal(hook(t, resume, found({ turn: 0, labels })), null, 'Speclink Herd 重新打開');
  assert.deepEqual(hook(t, { ...resume, source: 'clear' }, found({ turn: 0, labels })), cleared);
  assert.deepEqual(hook(t, { ...resume, session_id: 's2' }, found({ turn: 0, labels })), cleared, '別段對話');
  assert.deepEqual(hook(t, resume, found({ turn: 3, labels })), cleared, '做過別的事之後才換回來');
  assert.deepEqual(hook(t, { ...resume, session_id: undefined }, found({ turn: 0 })), cleared, '兩邊都沒有編號');
  for (const [why, body] of [['查不到', 'exit 1'], ['讀不懂', 'echo t21d'], ['卡住', 'sleep 8']]) {
    assert.deepEqual(hook(t, resume, { found: body }), cleared, why);
  }
});
