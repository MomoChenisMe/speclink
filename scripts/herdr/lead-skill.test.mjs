// 統籌技能 herdr-speclink-lead 的檔案：大小、frontmatter、固定訊息，以及不能寫進去的字與指令。

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const DIR = fileURLToPath(new URL('../../integrations/herdr/skills/herdr-speclink-lead/', import.meta.url));
const MESSAGES = ['close.md', 'implement-main.md', 'implement-worktree.md', 'merge.md', 'propose.md', 'rules.md'];

const read = (name) => readFileSync(path.join(DIR, name), 'utf8');
/** 主檔與六份訊息，`[檔名, 內容]`。 */
const all = () => ['SKILL.md', ...MESSAGES.map((name) => `messages/${name}`)].map((name) => [name, read(name)]);
/** Markdown 裡 sh 區塊的內容。 */
const commands = (text) => [...text.matchAll(/```sh\n([\s\S]*?)```/g)].map((block) => block[1]);

test('主檔不超過 17,500 個位元組，對話壓縮後仍會整份附上', () => {
  assert.ok(Buffer.byteLength(read('SKILL.md')) <= 17_500, `現在是 ${Buffer.byteLength(read('SKILL.md'))}`);
});

test('frontmatter 的名稱正確，說明不搶 herdr-speclink 的觸發句', () => {
  const frontmatter = read('SKILL.md').match(/^---\n([\s\S]*?)\n---\n/)[1];
  assert.match(frontmatter, /^name: herdr-speclink-lead$/m);
  const description = frontmatter.match(/^description: (.+)$/m)[1];
  for (const phrase of ['start the next wave', 'open an agent for', 'dispatch']) {
    assert.ok(!description.toLowerCase().includes(phrase), phrase);
  }
});

test('六份訊息都在，而且主檔都提到', () => {
  assert.deepEqual(readdirSync(path.join(DIR, 'messages')).sort(), MESSAGES);
  const main = read('SKILL.md');
  for (const name of MESSAGES) assert.ok(main.includes(name), name);
});

test('手動任務與品質關卡的規則，合併和主資料夾兩份訊息逐字相同', () => {
  const shared = (name) => read(`messages/${name}`).match(/^## Test the `\[M\]` tasks$[\s\S]*?(?=^## Report$)/m)[0];
  assert.match(shared('merge.md'), /^## Run the quality stations$/m);
  assert.equal(shared('implement-main.md'), shared('merge.md'));
});

test('可替換的字只有四種，主檔每一種都會換掉', () => {
  const words = ['change', 'discussion', 'language', 'lead'];
  const used = all().flatMap(([, text]) => [...text.matchAll(/\{\{(.*?)\}\}/g)].map((word) => word[1]));
  assert.deepEqual([...new Set(used)].sort(), words);
  const main = commands(read('SKILL.md')).join('\n');
  for (const word of words) assert.ok(main.includes(`s/{{${word}}}/`), word);
});

test('不含中文、本專案的資料夾與個人的路徑', () => {
  for (const [name, text] of all()) {
    assert.doesNotMatch(text, /\p{Script=Han}/u, name);
    for (const word of ['apps/', 'crates/', 'packages/', 'scripts/', '/Users/']) assert.ok(!text.includes(word), `${name}: ${word}`);
  }
});

test('開 agent 的指令帶標籤、不跟著統籌者結束，而且會通知統籌者', () => {
  const starts = commands(read('SKILL.md')).filter((block) => /hc run[\s\S]*\bclaude "/.test(block));
  assert.equal(starts.length, 1);
  for (const part of ['--bg', '--outlive-parent', '--label speclink.change=', '--label speclink.skill=']) {
    assert.ok(starts[0].includes(part), part);
  }
  assert.ok(!starts[0].includes('--no-notify'));
});

// 假的 `hc` 只接住 `hc run` 的參數；假的 `jq` 印出 space 的編號。
test('開 agent 的指令：長訊息原樣傳到，訊息或注意事項讀不到時不開', { skip: process.platform === 'win32' }, (t) => {
  const root = mkdtempSync(path.join(tmpdir(), 'lead-skill-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const [received, notes] = ['received', 'notes.md'].map((name) => path.join(root, name));
  for (const [name, body] of [
    ['hc', `if [ "$1" = run ]; then printf '%s\\0' "$@" > '${received}'; fi`],
    ['jq', 'cat > /dev/null; echo "$SPACE_ID"'],
  ]) {
    writeFileSync(path.join(root, name), `#!/bin/sh\n${body}\n`);
    chmodSync(path.join(root, name), 0o755);
  }
  writeFileSync(notes, 'Run `npm test`, it costs $5.\n\n"Quotes" and \'single\'.');
  const [first, ...rest] = commands(read('SKILL.md')).find((block) => block.includes('claude "$PROMPT"')).split('\n');
  assert.match(first, /^ROOT=/);
  /** 換上要開的內容跑一次，回傳 `hc run` 收到的參數；沒有開就是 null。 */
  const start = ({ message = 'implement-worktree.md', from = notes, space = '' }) => {
    rmSync(received, { force: true });
    const set = `ROOT=/work/acme-web; SKILL=speclink-apply-with-worktree; CHANGE=add-login; DISCUSSION=; MESSAGE=${message}; NOTES='${from}'; LANGUAGE="Traditional Chinese (Taiwan)"`;
    const env = { ...process.env, PATH: `${root}${path.delimiter}${process.env.PATH}`, HC_TERMINAL_ID: 't3', CLAUDE_SKILL_DIR: DIR, SPACE_ID: space };
    spawnSync('bash', ['-c', [set, ...rest].join('\n')], { env });
    return existsSync(received) ? readFileSync(received, 'utf8').split('\0').slice(0, -1) : null;
  };

  const args = start({});
  const prompt = args.at(-1);
  assert.equal(args.at(-2), 'claude');
  assert.ok(prompt.startsWith('/speclink-apply-with-worktree add-login\n\n# add-login: implement it'));
  assert.ok(prompt.includes("`hc send t3 '<text>'`") && prompt.includes('in Traditional Chinese (Taiwan)'));
  assert.ok(prompt.endsWith(readFileSync(notes, 'utf8')));
  assert.ok(!prompt.includes('{{'));
  assert.ok(!args.join(' ').includes('herdr.space'));
  assert.ok(start({ space: 'sp1' }).includes('--label=herdr.space=sp1'));

  assert.equal(start({ message: 'no-such-message.md' }), null);
  assert.equal(start({ from: path.join(root, 'no-such-notes.md') }), null);
});

test('開工前的檢查看得出資料夾有沒有信任過，而且不改設定檔', { skip: process.platform === 'win32' || spawnSync('jq', ['--version']).status !== 0 }, (t) => {
  const line = commands(read('SKILL.md')).join('\n').split('\n').find((text) => text.includes('hasTrustDialogAccepted'));
  assert.ok(line);
  const home = mkdtempSync(path.join(tmpdir(), 'lead-trust-'));
  t.after(() => rmSync(home, { recursive: true, force: true }));
  const file = path.join(home, '.claude.json');
  /** `projects` 是設定檔裡的內容，null 是沒有設定檔；回傳印出來的字。 */
  const check = (projects, env = { HOME: home }) => {
    rmSync(file, { force: true });
    const content = JSON.stringify({ projects });
    if (projects) writeFileSync(file, content);
    const { CLAUDE_CONFIG_DIR: _, ...rest } = process.env;
    const out = spawnSync('bash', ['-c', `ROOT=/work/acme-web\n${line}`], { env: { ...rest, ...env }, encoding: 'utf8' }).stdout.trim();
    if (projects) assert.equal(readFileSync(file, 'utf8'), content);
    return out;
  };
  const [yes, no] = [true, false].map((hasTrustDialogAccepted) => ({ hasTrustDialogAccepted }));

  assert.equal(check({ '/work/acme-web': yes }), '');
  assert.equal(check({ '/work': yes }), '');
  assert.equal(check({ '/work/acme-web': yes }, { HOME: '/nowhere', CLAUDE_CONFIG_DIR: home }), '');
  for (const projects of [{ '/work/acme-web': no }, { '/work/acme': yes, '/work/acme-web/docs': yes }, {}, null]) {
    assert.equal(check(projects), 'not trusted: /work/acme-web', JSON.stringify(projects));
  }
});

test('合併前的檢查：只有新增、又不同名的檔案不擋住合併', { skip: process.platform === 'win32' }, (t) => {
  const block = commands(read('messages/merge.md')).find((text) => text.includes('--diff-filter=A'));
  assert.ok(block);
  const root = mkdtempSync(path.join(tmpdir(), 'lead-merge-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const git = (...args) => {
    const run = spawnSync('git', ['-c', 'user.name=Ann', '-c', 'user.email=ann@example.com', ...args], { cwd: root, encoding: 'utf8' });
    assert.equal(run.status, 0, run.stderr);
  };
  const write = (name, body) => {
    mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
    writeFileSync(path.join(root, name), body);
  };
  write('README.md', 'acme\n');
  write('.gitignore', 'local/\n');
  git('init', '-q', '-b', 'main');
  git('add', '-A');
  git('commit', '-qm', 'start');
  git('checkout', '-qb', 'speclink/add-search');
  for (const name of ['docs/search.md', 'docs/搜尋.md', 'local/index.md']) write(name, 'branch\n');
  write('README.md', 'acme with search\n');
  git('add', '-A', '-f');
  git('commit', '-qm', 'search');
  git('checkout', '-q', 'main');

  const sh = block.replaceAll('<main folder>', `'${root}'`).replaceAll('{{change}}', 'add-search');
  /** 主資料夾多了這些還沒提交的檔案時，檢查印出來的每一行。 */
  const check = (files) => {
    for (const name of files) write(name, 'mine\n');
    const out = spawnSync('bash', ['-c', sh], { encoding: 'utf8' });
    assert.equal(out.stderr, '');
    git('checkout', '-q', '--', '.');
    git('clean', '-qfdx');
    return out.stdout.trim().split('\n').filter(Boolean);
  };
  assert.deepEqual(check([]), []);
  assert.deepEqual(check(['speclink/changes/add-chart/proposal.md', 'docs/notes.md']), []);
  assert.deepEqual(check(['README.md', 'docs/notes.md']), ['M README.md']);
  assert.deepEqual(check(['docs/search.md']), ['docs/search.md']);
  assert.deepEqual(check(['docs/搜尋.md']), ['docs/搜尋.md']);
  assert.deepEqual(check(['local/index.md']), ['local/index.md']);
});

test('任何指令都不代按權限視窗', () => {
  for (const [name, text] of all()) {
    for (const block of commands(text)) assert.doesNotMatch(block, /hc keys|--force/, name);
  }
});

test('主檔沒有會被 Claude Code 先換掉或先執行的寫法', () => {
  assert.doesNotMatch(read('SKILL.md'), /\$\d|\$ARGUMENTS|!`/);
});
