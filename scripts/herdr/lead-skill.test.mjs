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
/** 主檔、狀態腳本與六份訊息，`[檔名, 內容]`。 */
const all = () => ['SKILL.md', 'state.sh', ...MESSAGES.map((name) => `messages/${name}`)].map((name) => [name, read(name)]);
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

test('狀態腳本與六份訊息都在，而且主檔都提到', () => {
  assert.deepEqual(readdirSync(path.join(DIR, 'messages')).sort(), MESSAGES);
  assert.deepEqual(readdirSync(DIR).sort(), ['SKILL.md', 'messages', 'state.sh']);
  const main = read('SKILL.md');
  for (const name of [...MESSAGES, 'state.sh']) assert.ok(main.includes(name), name);
});

test('手動任務與品質關卡的規則，合併和主資料夾兩份訊息逐字相同', () => {
  const shared = (name) => read(`messages/${name}`).match(/^## Test the `\[M\]` tasks$[\s\S]*?(?=^## Report$)/m)[0];
  assert.match(shared('merge.md'), /^## Run the quality stations$/m);
  assert.equal(shared('implement-main.md'), shared('merge.md'));
});

test('兩份開工訊息：規格差異的補法逐字相同，問答表問題相同時答案也相同', () => {
  const [add, same] = ['implement-worktree.md', 'implement-main.md'].map((name) => read(`messages/${name}`).match(/A change that was archived since then .+/)[0]);
  assert.equal(same, add);
  const answers = (name) => new Map([...read(`messages/${name}`).matchAll(/^\| (.+?) \| (.+) \|$/gm)].map((row) => [row[1], row[2]]));
  const [worktree, main] = ['implement-worktree.md', 'implement-main.md'].map(answers);
  const both = [...worktree.keys()].filter((question) => main.has(question) && !/^(Question|---)$/.test(question));
  assert.ok(both.length >= 4, both.join('\n'));
  for (const question of both) assert.equal(main.get(question), worktree.get(question), question);
});

test('訊息引用的標題與選項，在 speclink 的技能裡都還是同一個名稱', () => {
  const folder = fileURLToPath(new URL('../../crates/engine/speclink-core/assets/skills/', import.meta.url));
  const sources = readdirSync(folder).filter((name) => name.endsWith('.md')).map((name) => readFileSync(path.join(folder, name), 'utf8')).join('\n');
  const mine = all().map(([, text]) => text).join('\n');
  for (const name of [
    'Check the delta specs against the canonical specs',
    '**Fix everything**',
    '**Stamp, archive and commit**',
    '**Go to the closing stamps**',
    '**Archive first, then commit together**',
    '7a-iii',
    '`**Waits for**`',
    'refs/speclink/pre-merge/',
    'merge --ff-only',
    'speclink review discard',
    'speclink verify discard',
  ]) {
    assert.ok(mine.includes(name), `技能沒有用到：${name}`);
    assert.ok(sources.includes(name.replaceAll('**', '').replaceAll('`', '')), `speclink 的技能裡沒有：${name}`);
  }
});

test('先讓出主資料夾的那一行，開頭就是 close.md 認的那個字', () => {
  const line = read('SKILL.md').match(/put the line `(\w+): [^`]+`/);
  assert.equal(line?.[1], 'Hold');
  assert.match(read('messages/close.md'), /this message begins with `Hold`/);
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

const NO_JQ = process.platform === 'win32' || spawnSync('jq', ['--version']).status !== 0;

/**
 * 假的 `hc`，放在 PATH 最前面。`terminals` 是 `hc ls`、`hc get` 看得到的終端機；
 * `run`、`send`、`label` 收到的參數由 `calls` 依序回傳，其他指令什麼都不做。`speclink` 只印出 `plan`，`git` 印出自己的參數。
 */
function fakeHc(t, terminals) {
  const root = mkdtempSync(path.join(tmpdir(), 'lead-skill-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(path.join(root, 'terminals'));
  for (const terminal of terminals) writeFileSync(path.join(root, 'terminals', terminal.address), JSON.stringify(terminal));
  writeFileSync(path.join(root, 'ls'), JSON.stringify({ terminals: terminals.map(({ address }) => ({ address })) }));
  const received = path.join(root, 'received');
  const body = `case "$1" in
    ls) cat '${root}/ls' ;;
    get) cat "${root}/terminals/$2" ;;
    run|send|label) printf '%s\\0' "$@" >> '${received}'; printf '\\0' >> '${received}' ;;
  esac`;
  for (const [name, script] of [['hc', body], ['speclink', `cat '${root}/plan'`], ['git', 'echo "git $*"']]) {
    writeFileSync(path.join(root, name), `#!/bin/sh\n${script}\n`);
    chmodSync(path.join(root, name), 0o755);
  }
  const env = { ...process.env, PATH: `${root}${path.delimiter}${process.env.PATH}`, HC_TERMINAL_ID: 't3', CLAUDE_SKILL_DIR: DIR };
  /** 在 bash 跑一段指令，回傳印出來的字。 */
  const sh = (script) => {
    rmSync(received, { force: true });
    return spawnSync('bash', ['-c', script], { env, encoding: 'utf8' }).stdout;
  };
  const calls = () => (existsSync(received) ? readFileSync(received, 'utf8').split('\0\0').slice(0, -1).map((call) => call.split('\0')) : []);
  const plan = (value) => writeFileSync(path.join(root, 'plan'), JSON.stringify(value));
  return { root, sh, calls, plan };
}

/** 主檔裡含有 `part` 的那一段指令。 */
const block = (part) => commands(read('SKILL.md')).find((text) => text.includes(part));
/** 開 agent 那一段第一行的變數，換上要用的內容。 */
const variables = ({ message = 'implement-worktree.md', notes = '/dev/null' }) =>
  `ROOT=/work/acme-web; SKILL=speclink-apply-with-worktree; CHANGE=add-login; DISCUSSION=; MESSAGE=${message}; NOTES='${notes}'; LANGUAGE="Traditional Chinese (Taiwan)"`;

test('開 agent 的指令：長訊息原樣傳到，訊息或注意事項讀不到時不開', { skip: NO_JQ }, (t) => {
  const [first, ...rest] = block('claude "$PROMPT"').split('\n');
  assert.match(first, /^ROOT=/);
  /** 換上要開的內容跑一次，回傳 `hc run` 收到的參數；沒有開就是 undefined。 */
  const start = (labels, change = {}) => {
    const hc = fakeHc(t, [{ address: 't3', labels }]);
    const notes = path.join(hc.root, 'notes.md');
    writeFileSync(notes, 'Run `npm test`, it costs $5.\n\n"Quotes" and \'single\'.');
    hc.sh([variables({ notes, ...change }), ...rest].join('\n'));
    return hc.calls()[0];
  };

  const args = start({});
  const prompt = args.at(-1);
  assert.equal(args.at(-2), 'claude');
  assert.ok(prompt.startsWith('/speclink-apply-with-worktree add-login\n\n# add-login: implement it'));
  assert.ok(prompt.includes("`hc send t3 '<text>'`") && prompt.includes('in Traditional Chinese (Taiwan)'));
  assert.ok(prompt.endsWith('Run `npm test`, it costs $5.\n\n"Quotes" and \'single\'.'));
  assert.ok(!prompt.includes('{{'));
  assert.ok(!args.join(' ').includes('herdr.space'));
  assert.ok(start({ 'herdr.space': 'sp1' }).includes('--label=herdr.space=sp1'));

  assert.equal(start({}, { message: 'no-such-message.md' }), undefined);
  assert.equal(start({}, { notes: '/no-such-notes.md' }), undefined);
});

test('放行的指令：訊息讀不到時不送，也不換標籤', { skip: NO_JQ }, (t) => {
  const fill = block('claude "$PROMPT"').split('\n').find((line) => line.startsWith('fill()'));
  const release = block('hc send <address>').replaceAll('<address>', 't7');
  const hc = fakeHc(t, []);
  hc.sh([variables({}), fill, release].join('\n'));
  const [send, label] = hc.calls();
  assert.deepEqual(send.slice(0, 2), ['send', 't7']);
  assert.ok(send[2].startsWith('# add-login: merge it') && !send[2].includes('{{'));
  assert.deepEqual(label, ['label', 't7', 'speclink.skill=speclink-worktree-merge']);

  hc.sh([variables({}), fill, release.replace('merge.md', 'no-such-message.md')].join('\n'));
  assert.deepEqual(hc.calls(), []);
});

test('狀態分得出自己的、別人的，以及統籌者已經不在的 agent', { skip: NO_JQ }, (t) => {
  const agent = (address, parent, change, more = {}) => ({
    address, parent, state: 'live', status: { state: 'done' }, turn: 1, cwd: '/work', labels: { 'speclink.change': change, 'speclink.skill': 'speclink-apply' }, ...more,
  });
  const hc = fakeHc(t, [
    { address: 't3', parent: null, state: 'live', status: null, turn: 0, cwd: '/work', labels: {} },
    agent('t4', 't3', 'add-login', { foreground: { cwd: '/work/acme-web' } }),
    agent('t5', 't3', 'add-search', { state: 'finished', status: null }),
    agent('t6', null, 'fix-export'),
    agent('t7', 't1', 'add-report'),
    agent('t8', 't2', 'add-chart', { state: 'finished' }),
    { ...agent('t9', 't3', undefined), labels: { 'speclink.discussion': 'export-plan', 'speclink.skill': 'speclink-propose' } },
    { ...agent('t11', 't1', undefined), labels: { 'speclink.discussion': 'old-plan', 'speclink.skill': 'speclink-propose' } },
    { ...agent('t12', null, undefined), labels: { 'speclink.discussion': 'new-plan', 'speclink.skill': 'speclink-discuss' } },
    { address: 't10', parent: null, state: 'live', status: null, turn: 0, cwd: '/work', labels: { where: 'acme' } },
  ]);
  const change = (name, dependsOn = []) => ({ name, stage: 'proposed', dependsOn, blockedBy: dependsOn });
  hc.plan({
    changes: [change('add-login'), change('add-search', ['add-login']), change('add-report', ['add-search'])],
    unpromotedCuts: [{ discussion: 'export-plan', cut: 'pdf', unpromoted: ['add-pdf', 'add-print'] }],
    skipped: ['broken'],
  });
  const out = hc.sh(block('state.sh').replace('cd <main folder> && ', ''));
  const [, plan, agents, git] = out.split(/^== .+\n/m).map((part) => part.trimEnd().split('\n').map((row) => row.split('\t')));
  assert.deepEqual(plan, [
    ['add-login', 'proposed', 'blockedBy=', 'holdsUp=2'],
    ['add-search', 'proposed', 'blockedBy=add-login', 'holdsUp=1'],
    ['add-report', 'proposed', 'blockedBy=add-search', 'holdsUp=0'],
    ['cut left: export-plan', 'pdf', 'add-pdf,add-print'],
    ['skipped: broken'],
  ]);
  assert.deepEqual(agents, [
    ['mine', 't4', 'add-login', 'speclink-apply', 'live', 'done', 'turn=1', '/work/acme-web'],
    ['mine', 't5', 'add-search', 'speclink-apply', 'finished', '', 'turn=1', '/work'],
    ['other', 't6', 'fix-export', 'speclink-apply', 'live', 'done', 'turn=1', '/work'],
    ['orphan', 't7', 'add-report', 'speclink-apply', 'live', 'done', 'turn=1', '/work'],
    ['mine', 't9', 'export-plan', 'speclink-propose', 'live', 'done', 'turn=1', '/work'],
    ['orphan', 't11', 'old-plan', 'speclink-propose', 'live', 'done', 'turn=1', '/work'],
  ]);
  assert.deepEqual(git, [['git status --porcelain'], ['git log --oneline -5'], ['git worktree list']]);
});

test('找得到同一個專案的另一個統籌者，看的是它現在的資料夾', { skip: NO_JQ }, (t) => {
  const lead = (address, cwd, now) => ({ address, cwd, foreground: { cwd: now }, labels: { 'speclink.skill': 'herdr-speclink-lead' } });
  const hc = fakeHc(t, [lead('t3', '/work/acme-web', '/work/acme-web'), lead('t8', '/home/ann', '/work/acme-web')]);
  const line = block('missing: $tool').split('\n').find((text) => text.includes('"lead: '));
  assert.equal(hc.sh(line), 'lead: t8\t/work/acme-web\n');
});

test('開工前的檢查看得出資料夾有沒有信任過，而且不改設定檔', { skip: NO_JQ }, (t) => {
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

test('合併：不相干的新檔案留著照樣合併，會蓋掉使用者的檔案時什麼都不動', { skip: process.platform === 'win32' }, (t) => {
  const [look, land] = commands(read('messages/merge.md'));
  const root = mkdtempSync(path.join(tmpdir(), 'lead-merge-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const git = (...args) => {
    const run = spawnSync('git', ['-c', 'user.name=Ann', '-c', 'user.email=ann@example.com', ...args], { cwd: root, encoding: 'utf8' });
    assert.equal(run.status, 0, run.stderr);
    return run.stdout.trim();
  };
  const write = (name, body) => {
    mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
    writeFileSync(path.join(root, name), body);
  };
  for (const name of ['README.md', 'guide/a.md', 'i.md']) write(name, 'acme\n');
  write('.gitignore', 'local/\nprivate\nguide/secret\n\\[id\\].md\n');
  git('init', '-q', '-b', 'main');
  git('add', '-A');
  git('commit', '-qm', 'start');
  const start = git('rev-parse', 'HEAD');
  git('checkout', '-qb', 'speclink/add-search');
  git('rm', '-rq', 'guide');
  for (const name of ['guide', 'docs/search.md', 'local/index.md', 'private/a/b.md', '[id].md', 'local/Case.md', 'local/nested/a.md']) write(name, 'branch\n');
  git('add', '-A', '-f');
  git('commit', '-qm', 'search');
  const branch = git('rev-parse', 'HEAD');
  git('checkout', '-q', 'main');

  const sh = (block) => spawnSync('bash', ['-c', block.replaceAll('<main folder>', `'${root}'`).replaceAll('{{change}}', 'add-search')], { encoding: 'utf8' });
  /** 主資料夾有這個還沒提交的檔案時，合併前看到的、合併有沒有成功，以及 git 說的話。檔案的內容一律不能變。 */
  const merge = (name, add = false) => {
    write(name, 'mine\n');
    if (add) git('add', name);
    const seen = sh(look).stdout.trim();
    const run = sh(land);
    assert.equal(readFileSync(path.join(root, name), 'utf8'), 'mine\n', name);
    const landed = git('rev-parse', 'HEAD') === branch;
    assert.equal(run.status === 0, landed, name);
    git('reset', '-q', '--hard', start);
    git('clean', '-qffdx');
    return { seen, landed, said: run.stderr };
  };
  for (const name of ['speclink/changes/add-chart/proposal.md', 'docs/notes.md', 'local/notes.md']) {
    const { seen, landed } = merge(name);
    assert.deepEqual({ name, seen, landed }, { name, seen: '', landed: true });
  }
  for (const [name, named = name] of [['docs/search.md'], ['local/index.md'], ['private'], ['[id].md'], ['guide/secret', 'guide'], ['guide/notes.md', 'guide']]) {
    const { seen, landed, said } = merge(name);
    assert.deepEqual({ name, seen, landed }, { name, seen: '', landed: false });
    assert.ok(said.includes(`\t${named}\n`), said);
  }
  git('init', '-q', 'local/nested');
  assert.equal(merge('local/nested/a.md').landed, false, '別的 git 專案裡的檔案');
  // 只差大小寫的檔名，只有在不分大小寫的磁碟上才是同一個檔案。
  if (existsSync(path.join(root, 'readme.MD'))) assert.equal(merge('local/case.md').landed, false);
  assert.equal(merge('README.md').seen, 'M README.md');
  assert.equal(merge('docs/notes.md', true).seen, 'A  docs/notes.md');
});

test('別人的終端機只認得一種可以照常開工，其他一律當成有人在做', () => {
  const rows = read('SKILL.md').match(/^\| Its line \| .+\n\| --- .+\n((?:\|.+\n)+)/m)[1].trimEnd().split('\n').map((row) => row.split(' | '));
  assert.deepEqual(rows.map(([line]) => line), [
    '| `done`, skill `speclink-propose` or `speclink-commit`, and the change is still `proposed` with its documents committed',
    '| `orphan`, not `working`',
    '| Any other line',
  ]);
  assert.match(rows[1][1], /Ask the user/);
  assert.match(rows[2][1], /start no agent/);
});

test('任何指令都不代按權限視窗', () => {
  for (const [name, text] of all()) {
    for (const block of commands(text)) assert.doesNotMatch(block, /hc keys|--force/, name);
  }
});

test('主檔沒有會被 Claude Code 先換掉或先執行的寫法', () => {
  assert.doesNotMatch(read('SKILL.md'), /\$\d|\$ARGUMENTS|!`/);
});
