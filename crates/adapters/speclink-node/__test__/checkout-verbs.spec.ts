// createEngine runs the verbs the CLI runs in the same folder, the ones that
// need a checkout included (spec node-sdk「createEngine 執行需要 checkout 的動詞」
// 「createEngine 的 worktree 觀察面」「createEngine 的批次封存」「dispatch 的蓋章
// 動詞」「dispatch 的流程設定動詞」). Where both can be asked the same thing, the
// CLI's answer in a copy of the folder is the expected value.
import { execFileSync, spawnSync } from 'node:child_process'
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import type { AddressInfo } from 'node:net'
import { tmpdir } from 'node:os'
import { dirname, join, relative } from 'node:path'
import { afterEach, describe, expect, it, vi } from 'vitest'

import { cliRun, fsEngine, initGitIdentity, projectFiles, rejection } from './helpers'

// Each test runs git and the CLI several times, which takes more than the
// default 5 seconds on a Windows runner.
vi.setConfig({ testTimeout: 60_000 })

const TASKS = '- [ ] 1. Limit the clients <!-- speclink-task:tsk_01MAQF6YS92EXKDC5S565BS7PH -->\n'
const DONE = TASKS.replace('[ ]', '[x]')
const META = 'schema: spec-driven\ncreated: 2026-07-01\n'
/** `app.txt`, forty lines, with some of them replaced. */
const app = (edits: Record<number, string> = {}) =>
  Array.from({ length: 40 }, (_, i) => `${edits[i + 1] ?? `line ${i + 1}`}\n`).join('')
const round = (scope: string, findings = '') => `**Scope**: ${scope}\n\n${findings}`

/** Every folder a test made: each is removed when the test is over. */
const made: string[] = []
afterEach(() => {
  for (const folder of made.splice(0)) rmSync(folder, { recursive: true, force: true, maxRetries: 5 })
})

function write(root: string, path: string, text: string) {
  const file = join(root, ...path.split('/'))
  mkdirSync(dirname(file), { recursive: true })
  writeFileSync(file, text)
}

/** The same author and date everywhere, so the same content is the same commit. */
function git(root: string, ...args: string[]): string {
  const env = {
    ...process.env,
    GIT_AUTHOR_DATE: '2026-07-01T00:00:00Z',
    GIT_COMMITTER_DATE: '2026-07-01T00:00:00Z',
  }
  return execFileSync('git', ['-c', 'commit.gpgsign=false', ...args], { cwd: root, encoding: 'utf8', env, stdio: 'pipe' }).trim()
}

function commit(root: string): string {
  git(root, 'add', '-A')
  git(root, 'commit', '-q', '-m', 'x')
  return git(root, 'rev-parse', 'HEAD')
}

function addChange(root: string, name: string, tasks = TASKS) {
  write(root, `speclink/changes/${name}/.meta.yaml`, META)
  write(root, `speclink/changes/${name}/proposal.md`, '## Why\n\nClients can use up the API.\n')
  write(root, `speclink/changes/${name}/tasks.md`, tasks)
}

/** A folder with change `demo` and two source files, not a git checkout yet. */
function folder(config = 'schema: spec-driven\n'): string {
  // realpath: the CLI prints the real path of its current directory.
  const base = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-node-checkout-')))
  made.push(base)
  const root = join(base, 'repo')
  write(root, '.speclink.yaml', 'tools: []\n')
  write(root, '.gitignore', '.speclink/\n')
  write(root, 'speclink/config.yaml', config)
  write(root, 'src/lib.rs', 'fn a() {}\n')
  write(root, 'app.txt', app())
  addChange(root, 'demo')
  return root
}

/** [`folder`] as a git checkout with everything committed. */
function checkout(config?: string): string {
  const root = folder(config)
  initGitIdentity(root)
  git(root, 'symbolic-ref', 'HEAD', 'refs/heads/main')
  git(root, 'config', 'core.autocrlf', 'false')
  commit(root)
  return root
}

/** A copy of the project for the CLI: what the engine does to the one, the CLI does to the other. */
function twinOf(root: string): string {
  const base = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-node-twin-')))
  made.push(base)
  const twin = join(base, 'repo')
  cpSync(root, twin, { recursive: true })
  return twin
}

/** The project's files without git's own, a point in time in one of them as `<time>`. */
function filesOf(root: string): Record<string, string> {
  return Object.fromEntries(
    Object.entries(projectFiles(root))
      .filter(([path]) => !path.startsWith('.git/'))
      .map(([path, text]) => [path, text.replace(/\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d[\d.]*(Z|[+-]\d\d:\d\d)/g, '<time>')]),
  )
}

/** The CLI's `--json` value, whatever it ended with, and its error text without the prefix. */
function cliValue(root: string, argv: string[]) {
  const { stdout, stderr, code } = cliRun(root, [...argv, '--json'])
  return { value: JSON.parse(stdout), failure: stderr.replace(/^Error: /, '').replace(/\n$/, ''), code }
}

const metaOf = (root: string, name = 'demo') =>
  readFileSync(join(root, 'speclink', 'changes', name, '.meta.yaml'), 'utf8')

const snapshots = (root: string) => Object.keys(projectFiles(root)).filter((path) => path.includes('review-scopes/'))

describe('the verbs that need a checkout', () => {
  // Scenario「需要 checkout 的動詞可以執行」
  it('drift gives what the CLI gives with --json', async () => {
    const root = checkout()
    expect(await fsEngine(root).dispatch(['drift', 'demo'])).toEqual(cliValue(root, ['drift', 'demo']).value)
  })

  // Scenario「凍結第一輪審查範圍」
  it.each(['review', 'verify'])('%s scope freezes the first round as the CLI does', async (station) => {
    const root = checkout()
    const engine = fsEngine(root)
    expect(await engine.dispatch(['review', 'prepare', 'demo'])).toEqual({ output: '' })
    write(root, 'src/lib.rs', 'fn a() {}\nfn limit() {}\n')
    await engine.dispatch(['task', 'done', '1', '--change', 'demo'])
    const twin = twinOf(root)

    const scope = (await engine.dispatch([station, 'scope', 'demo'])) as Record<string, unknown>
    expect(scope).toMatchObject({ change: 'demo', state: 'resolved', paths: ['src/lib.rs'] })
    expect(scope.patch).toContain('+fn limit() {}')
    expect('failure' in scope).toBe(false)
    expect(scope).toEqual(cliValue(twin, [station, 'scope', 'demo']).value)
    expect(filesOf(root)).toEqual(filesOf(twin))
    expect(snapshots(root).length).toBeGreaterThan(1)
  })

  // Scenarios「沒有起點時沒有候選」「範圍需要使用者決定」
  it.each([
    ['no baseline', false, { candidateHash: null, files: [] }],
    [
      'a file that was dirty at the start',
      true,
      { candidateHash: expect.stringMatching(/^sha256:/), files: [expect.objectContaining({ newPath: 'src/lib.rs' })] },
    ],
  ])('a scope that needs a decision (%s) resolves, with the reason in failure', async (_, prepared, candidates) => {
    const root = checkout()
    const engine = fsEngine(root)
    write(root, 'src/lib.rs', 'fn b() {}\n')
    if (prepared) await engine.dispatch(['review', 'prepare', 'demo'])
    await engine.dispatch(['task', 'done', '1', '--change', 'demo'])

    const { failure, ...value } = (await engine.dispatch(['review', 'scope', 'demo'])) as Record<string, unknown>
    const cli = cliValue(root, ['review', 'scope', 'demo'])
    expect(value).toMatchObject({ state: 'needsInput', ...candidates })
    expect(value).toEqual(cli.value)
    expect(failure).toBe(cli.failure)
    expect(cli.code).toBe(1)
  })

  // Scenario「沒有起點而變更已開工」
  it('review prepare on a change that has started gives the CLI warning as stderr', async () => {
    const root = checkout()
    await fsEngine(root).dispatch(['in-progress', 'add', 'demo'])
    const twin = twinOf(root)
    const result = await fsEngine(root).dispatch(['review', 'prepare', 'demo'])
    const cli = cliRun(twin, ['review', 'prepare', 'demo'])
    expect(cli.stderr).toContain('captured late')
    expect(result).toEqual({ output: '', stderr: cli.stderr })
    expect(filesOf(root)).toEqual(filesOf(twin))
  })

  // Scenario「找不到變更」
  it.each([
    ['review', 'scope', 'ghost'],
    ['verify', 'scope', 'ghost'],
    ['review', 'prepare', 'ghost'],
    ['review', 'carry', 'ghost', '--base', 'HEAD', '--stamped', 'HEAD'],
  ])('%s %s %s: no such change is not_found, and nothing is written', async (...argv) => {
    const root = checkout()
    const before = projectFiles(root)
    const err = await rejection(fsEngine(root).dispatch(argv))
    expect([err.code, err.message]).toEqual(['not_found', 'change not found: ghost'])
    expect('output' in err).toBe(false)
    expect(cliRun(root, argv)).toEqual({ code: 1, stdout: '', stderr: `Error: ${err.message}\n` })
    expect(projectFiles(root)).toEqual(before)
  })

  // Scenario「變更名稱是路徑」: each of these names reaches a folder that is
  // there, with the documents of a change, and none of them is a change.
  it.each([
    ['../../../outside', 'error', 'invalid change name'],
    ['archive/2026-01-01-old', 'error', 'invalid change name'],
    ['', 'not_found', 'change not found'],
    ['.', 'not_found', 'change not found'],
    ['archive', 'not_found', 'change not found'],
  ])(
    'a change name that is no change name (%j) is refused with %s, and nothing is written',
    async (name, code, words) => {
      const root = checkout()
      const engine = fsEngine(root)
      await engine.dispatch(['discuss', 'new', 'Topic', '--slug', 'topic'])
      const outside = join(dirname(root), 'outside')
      for (const folder of [outside, join(root, 'speclink', 'changes', 'archive', '2026-01-01-old')]) {
        cpSync(join(root, 'speclink', 'changes', 'demo'), folder, { recursive: true })
      }
      const before = projectFiles(dirname(root))
      const argvs = [
        ['review', 'prepare', name],
        ['review', 'scope', name],
        ['verify', 'scope', name],
      ]
      // These look for a document, which the last three names do not reach.
      if (name.includes('/')) {
        argvs.push(['task', 'done', '1', '--change', name], ['discuss', 'link', 'topic', name])
      }
      for (const argv of argvs) {
        const err = await rejection(engine.dispatch(argv))
        expect([err.code, err.message], argv.join(' ')).toEqual([code, `${words}: ${name}`])
        expect(cliRun(root, argv)).toEqual({ code: 1, stdout: '', stderr: `Error: ${err.message}\n` })
      }
      expect(projectFiles(dirname(root))).toEqual(before)
    },
  )

  // The process's current directory is this package's folder, not the project.
  it('review prepare --from starts from the project folder, as the CLI does there', async () => {
    const root = checkout()
    const source = join(dirname(root), 'wt')
    write(source, '.speclink/review-scopes/demo/snapshots/aaa.json', '{}\n')
    git(source, 'init', '-q')
    const argv = ['review', 'prepare', 'demo', '--base', 'HEAD', '--from', '../wt']
    const twin = twinOf(root)
    cpSync(source, join(dirname(twin), 'wt'), { recursive: true })
    expect(await fsEngine(root).dispatch(argv)).toEqual({ output: '' })
    expect(snapshots(root)).toContain('.speclink/review-scopes/demo/snapshots/aaa.json')
    expect(cliRun(twin, argv)).toEqual({ code: 0, stdout: '', stderr: '' })
    expect(filesOf(root)).toEqual(filesOf(twin))

    const missing = [...argv.slice(0, -1), '../gone']
    const err = await rejection(fsEngine(root).dispatch(missing))
    expect(err.code).toBe('refused')
    expect(cliRun(root, missing).stderr).toBe(`Error: ${err.message}\n`)
  })

  // Scenario「資料夾不是 git checkout」
  it('review carry outside a git checkout is refused', async () => {
    const root = folder()
    const engine = fsEngine(root)
    await engine.dispatch(['task', 'done', '1', '--change', 'demo'])
    await engine.dispatch(['review', 'add-round', 'demo', '--stdin'], { stdin: round('src/lib.rs') })
    await engine.dispatch(['review', 'stamp', 'demo'])
    const before = projectFiles(root)
    const err = await rejection(engine.dispatch(['review', 'carry', 'demo', '--base', 'M', '--stamped', 'S']))
    expect(err.code).toBe('refused')
    expect(err.message).toMatch(/git checkout/)
    expect(projectFiles(root)).toEqual(before)
  })
})

describe('review carry after a rebase', () => {
  /**
   * `demo` changed line 5 of app.txt on branch `work` and has both stamps;
   * `main` then moved on by `onMain`, and `work` was rebased on it. With
   * `resolve`, the rebase stopped on a conflict and that text settled it.
   */
  async function rebased(onMain: (root: string) => void, resolve?: string) {
    const root = checkout()
    const engine = fsEngine(root)
    git(root, 'checkout', '-q', '-b', 'work')
    write(root, 'app.txt', app({ 5: 'ours' }))
    await engine.dispatch(['task', 'done', '1', '--change', 'demo'])
    for (const station of ['review', 'verify']) {
      await engine.dispatch([station, 'add-round', 'demo', '--stdin'], { stdin: round('app.txt, src/lib.rs') })
      await engine.dispatch([station, 'stamp', 'demo'])
    }
    const stamped = commit(root)
    git(root, 'checkout', '-q', 'main')
    onMain(root)
    const base = commit(root)
    git(root, 'checkout', '-q', 'work')
    if (resolve === undefined) {
      git(root, 'rebase', '-q', 'main')
    } else {
      expect(() => git(root, 'rebase', '-q', 'main')).toThrow()
      write(root, 'app.txt', resolve)
      git(root, 'add', '-A')
      git(root, '-c', 'core.editor=true', 'rebase', '--continue')
    }
    return { root, engine, argv: ['review', 'carry', 'demo', '--base', base, '--stamped', stamped] }
  }

  // Scenario「合併後沿用章」
  it('is unchanged when no stamped file changed, and writes nothing', async () => {
    const { root, engine, argv } = await rebased((r) => write(r, 'other.txt', 'new\n'))
    const before = metaOf(root)
    const cli = cliValue(twinOf(root), argv)
    const result = (await engine.dispatch(argv)) as Record<string, unknown>
    expect(result.state).toBe('unchanged')
    expect(result).toEqual(cli.value)
    expect('failure' in result).toBe(false)
    expect(metaOf(root)).toBe(before)
  })

  it('is carried when main only brought its own lines, and writes what the CLI writes', async () => {
    const { root, engine, argv } = await rebased((r) => write(r, 'app.txt', app({ 35: 'theirs' })))
    const twin = twinOf(root)
    const cli = cliValue(twin, argv)
    const before = metaOf(root)
    const result = (await engine.dispatch(argv)) as Record<string, unknown>
    expect(result.state).toBe('carried')
    expect(result).toEqual(cli.value)
    expect('failure' in result).toBe(false)
    expect(metaOf(root)).not.toBe(before)
    expect(filesOf(root)).toEqual(filesOf(twin))
  })

  // Scenario「沿用章需要重新檢查」
  it('resolves with failure when a conflict was settled in a stamped file, and writes nothing', async () => {
    const { root, engine, argv } = await rebased(
      (r) => write(r, 'app.txt', app({ 5: 'theirs' })),
      app({ 5: 'ours and theirs' }),
    )
    const before = metaOf(root)
    const cli = cliValue(root, argv)
    const { failure, ...value } = (await engine.dispatch(argv)) as Record<string, unknown>
    expect(value.state).toBe('needsRecheck')
    expect(value).toEqual(cli.value)
    expect(JSON.stringify(value)).toContain('"status":"changed"')
    expect(failure).toBe(cli.failure)
    expect(failure).toContain('app.txt')
    expect(metaOf(root)).toBe(before)
  })
})

describe('review carry at the same time as another write', () => {
  // A carry writes the whole metadata from what it read before it compared
  // the files with git, which takes a while.
  it('keeps a stamp the same engine makes meanwhile', async () => {
    const root = checkout()
    const engine = fsEngine(root)
    const [first, second] = ['review', 'verify']
    await engine.dispatch(['task', 'done', '1', '--change', 'demo'])
    await engine.dispatch([first, 'add-round', 'demo', '--stdin'], { stdin: round('app.txt') })
    await engine.dispatch([first, 'stamp', 'demo'])
    const stamped = commit(root)
    // The same edit of this change on top of a line main brought.
    write(root, 'app.txt', app({ 35: 'theirs' }))
    const base = commit(root)
    await engine.dispatch([first, 'add-round', 'demo', '--stdin'], { stdin: round('app.txt') })
    await engine.dispatch([second, 'add-round', 'demo', '--stdin'], { stdin: round('src/lib.rs') })
    commit(root)
    const [carried, stamp] = await Promise.all([
      engine.dispatch(['review', 'carry', 'demo', '--base', base, '--stamped', stamped]),
      engine.dispatch([second, 'stamp', 'demo']),
    ])
    expect([carried, stamp]).toMatchObject([{ state: 'carried' }, { change: 'demo' }])
    expect(metaOf(root)).toContain('reviewed_carried_at: ')
    expect(metaOf(root)).toContain('verified_at: ')
  })
})

describe('stamps from the folder’s own files', () => {
  async function reviewed(scope = 'src/lib.rs') {
    const root = checkout()
    const engine = fsEngine(root)
    await engine.dispatch(['review', 'prepare', 'demo'])
    write(root, 'src/lib.rs', 'fn b() {}\n')
    await engine.dispatch(['task', 'done', '1', '--change', 'demo'])
    await engine.dispatch(['review', 'scope', 'demo'])
    commit(root)
    const content = round(scope, '- [SUGGESTION] src/lib.rs — a name\n')
    expect(await engine.dispatch(['review', 'add-round', 'demo', '--stdin'], { stdin: content })).toEqual({
      change: 'demo',
      round: 1,
    })
    return { root, engine }
  }

  // Scenario「蓋章不帶 --stdin」
  it('a stamp without --stdin is the stamp the CLI makes, the commit included', async () => {
    const { root, engine } = await reviewed()
    const twin = twinOf(root)
    expect(cliRun(twin, ['review', 'stamp', 'demo']).code).toBe(0)
    expect(await engine.dispatch(['review', 'stamp', 'demo'])).toEqual({ change: 'demo' })
    expect(metaOf(root)).toContain(git(root, 'rev-parse', 'HEAD'))
    expect(metaOf(root)).toContain('src/lib.rs')
    expect(filesOf(root)).toEqual(filesOf(twin))
  })

  it.each([
    ['stamp without --stdin', ['review', 'stamp', 'demo'], undefined],
    ['stamp with --stdin', ['review', 'stamp', 'demo', '--stdin'], '{"scope":[{"path":"src/lib.rs","hash":"0f9c"}]}'],
    ['discard', ['review', 'discard', 'demo'], undefined],
  ])('%s clears the snapshots of the station', async (_, argv, stdin) => {
    const { root, engine } = await reviewed()
    const before = snapshots(root)
    await engine.dispatch(argv, { stdin })
    // The Apply baseline stays; the frozen round is gone.
    expect(snapshots(root)).toEqual(before.filter((path) => path.endsWith('baseline.json')))
    expect(snapshots(root).length).toBeLessThan(before.length)
  })

  it('a stamp whose snapshots cannot be cleared stands, with the CLI warning as stderr', async () => {
    const root = checkout()
    const engine = fsEngine(root)
    await engine.dispatch(['task', 'done', '1', '--change', 'demo'])
    await engine.dispatch(['review', 'add-round', 'demo', '--stdin'], { stdin: round('src/lib.rs') })
    // A file where the folder of the snapshots would be.
    write(root, '.speclink/review-scopes/demo/snapshots', 'not a folder\n')
    const twin = twinOf(root)
    const cli = cliRun(twin, ['review', 'stamp', 'demo'])
    expect(cli.stderr).toContain("could not clear review snapshots for 'demo'")
    expect(await engine.dispatch(['review', 'stamp', 'demo'])).toEqual({ change: 'demo', stderr: cli.stderr })
    expect(metaOf(root)).toContain('reviewed_at: ')
    expect(filesOf(root)).toEqual(filesOf(twin))
  })

  // Scenario「finding 的檔案路徑不在範圍內」
  it('a finding outside the scope is refused by name, and no ticket is made', async () => {
    const root = checkout()
    const stdin = round('src/lib.rs', '- [WARNING] src/other.rs — a thing\n')
    const err = await rejection(fsEngine(root).dispatch(['review', 'add-round', 'demo', '--stdin'], { stdin }))
    expect(err.code).toBe('invalid_argv')
    expect(err.message).toContain('src/other.rs')
    expect(cliRun(root, ['review', 'add-round', 'demo', '--stdin'], stdin).stderr).toBe(`Error: ${err.message}\n`)
    expect(existsSync(join(root, 'speclink', 'changes', 'demo', 'review.md'))).toBe(false)
  })
})

describe('worktree copies', () => {
  /** `demo` has a worktree where its task is done; `base` is in the main folder only. */
  function withWorktree(policy = true) {
    const root = checkout(`schema: spec-driven\n${policy ? 'worktree: true\n' : ''}`)
    addChange(root, 'base')
    commit(root)
    const copy = join(dirname(root), 'repo.worktrees', 'demo')
    git(root, 'worktree', 'add', '-q', '-b', 'speclink/demo', copy)
    write(copy, 'speclink/changes/demo/tasks.md', DONE)
    return { root, copy }
  }
  type Listed = { changes: { name: string; completedTasks: number; worktree?: { path: string; branch: string } }[] }
  const demoOf = async (root: string) =>
    ((await fsEngine(root).dispatch(['list'])) as Listed).changes.find((c) => c.name === 'demo')!

  // Scenario「list 帶 worktree 欄位」
  it('list has the worktree and its progress, as the CLI lists it', async () => {
    const { root, copy } = withWorktree()
    const demo = await demoOf(root)
    expect(demo).toMatchObject({ completedTasks: 1, worktree: { branch: 'speclink/demo' } })
    // The native form: on Windows it also opens up a short name in the temp path.
    expect(realpathSync.native(demo.worktree!.path)).toBe(realpathSync.native(copy))
    expect(await fsEngine(root).dispatch(['list'])).toEqual(cliValue(root, ['list']).value)
  })

  it('list has it for a root given as a relative path too', async () => {
    const { root } = withWorktree()
    const demo = await demoOf(relative(process.cwd(), root))
    expect(demo.worktree?.branch).toBe('speclink/demo')
    expect(demo).toEqual(await demoOf(root))
  })

  it.each([[['show', 'demo']], [['plan']]])('%j reads the copy the CLI reads', async (argv) => {
    const { root } = withWorktree()
    expect(await fsEngine(root).dispatch(argv)).toEqual(cliValue(root, argv).value)
  })

  // Scenario「寫入落在 worktree 的副本」
  it.each([
    [['change', 'depends', 'demo', '--on', 'base'], 'base'],
    [['change', 'field', 'set', 'demo', 'size=big'], 'big'],
  ])('%j writes to the worktree', async (argv, written) => {
    const { root, copy } = withWorktree()
    const before = projectFiles(root)
    await fsEngine(root).dispatch(argv)
    expect(metaOf(copy)).toContain(written)
    expect(projectFiles(root)).toEqual(before)
  })

  it('change landed writes to the main folder', async () => {
    const { root, copy } = withWorktree()
    const before = metaOf(copy)
    await fsEngine(root).dispatch(['change', 'landed', 'demo'])
    // Without --commit it is the HEAD of the checkout, as in the CLI.
    expect(metaOf(root)).toContain(git(root, 'rev-parse', 'HEAD'))
    expect(metaOf(copy)).toBe(before)
  })

  // Scenario「政策關閉時不變」
  it('with the policy off, list has no worktree and reads the main folder', async () => {
    const { root } = withWorktree(false)
    const demo = await demoOf(root)
    expect(demo.completedTasks).toBe(0)
    expect('worktree' in demo).toBe(false)
  })

  // Scenario「環境變數蓋過設定」
  it('SPECLINK_WORKTREE of the Node process wins over the config', async () => {
    const { root } = withWorktree(false)
    const saved = process.env.SPECLINK_WORKTREE
    process.env.SPECLINK_WORKTREE = 'true'
    try {
      expect((await demoOf(root)).worktree?.branch).toBe('speclink/demo')
    } finally {
      if (saved === undefined) delete process.env.SPECLINK_WORKTREE
      else process.env.SPECLINK_WORKTREE = saved
    }
  })

  // Scenario「還有 worktree 開著時拒絕關閉」
  it('the policy cannot be turned off while a worktree is open', async () => {
    const { root } = withWorktree()
    const before = projectFiles(root)
    const err = await rejection(fsEngine(root).dispatch(['workflow-config', 'set', 'worktree', 'false']))
    expect(err.code).toBe('refused')
    // git gives the path with forward slashes on Windows too.
    for (const named of ['- demo ', '(speclink/demo)', 'repo.worktrees/demo']) {
      expect(err.message.split('\\').join('/')).toContain(named)
    }
    expect(projectFiles(root)).toEqual(before)
  })
})

describe('the skill files after a workflow-config write', () => {
  // Scenario「開啟 worktree 政策時同步技能」
  it('turning the worktree policy on installs its two skills, as the CLI does', async () => {
    const root = checkout()
    write(root, '.speclink.yaml', 'tools:\n  - claude\n')
    expect(cliRun(root, ['update']).code).toBe(0)
    const twin = twinOf(root)
    const cli = cliRun(twin, ['workflow-config', 'set', 'worktree', 'true'])
    const result = await fsEngine(root).dispatch(['workflow-config', 'set', 'worktree', 'true'])
    expect(result).toEqual({ output: cli.stdout })
    expect((result as { output: string }).output).toContain('skills synced')
    for (const skill of ['speclink-apply-with-worktree', 'speclink-worktree-merge']) {
      expect(existsSync(join(root, '.claude', 'skills', skill, 'SKILL.md')), skill).toBe(true)
    }
    expect(filesOf(root)).toEqual(filesOf(twin))
  })

  it('a sync that fails rejects, and says that the setting is written', async () => {
    const root = checkout()
    write(root, '.speclink.yaml', 'tools:\n  - claude\n')
    write(root, '.claude', 'not a folder\n')
    const twin = twinOf(root)
    const argv = ['workflow-config', 'set', 'worktree', 'true']
    const err = await rejection(fsEngine(root).dispatch(argv))
    expect(err.message).toContain('config.yaml written, but the skill footprint did not sync')
    expect(err.message).toContain('re-run `speclink update`')
    expect(cliRun(twin, argv).stderr).toBe(`Error: ${err.message}\n`)
    expect(readFileSync(join(root, 'speclink', 'config.yaml'), 'utf8')).toContain('worktree: true')
    expect(filesOf(root)).toEqual(filesOf(twin))
  })

  it.each([
    [['workflow-config', 'review', 'baseline', 'replace']],
    [['workflow-config', 'subagent-model', 'review', 'claude', 'opus']],
  ])('%j with skill files older than the engine gives the CLI warning as stderr', async (argv) => {
    const root = checkout()
    write(root, '.speclink.yaml', 'tools:\n  - claude\n')
    expect(cliRun(root, ['update']).code).toBe(0)
    for (const path of Object.keys(projectFiles(join(root, '.claude', 'skills')))) {
      const skill = readFileSync(join(root, '.claude', 'skills', path), 'utf8')
      write(root, `.claude/skills/${path}`, skill.replace(/version: "v[\d.]+"/, 'version: "v1.0.0"'))
    }
    const cli = cliRun(twinOf(root), argv)
    expect(cli.stderr).toContain('skill files are older than this engine (claude v1.0.0;')
    expect(await fsEngine(root).dispatch(argv)).toEqual({ output: cli.stdout, stderr: cli.stderr })
  })
})

describe('a bulk archive', () => {
  // Scenario「封存全部變更」
  it('--all gives the CLI text and archives what is ready', async () => {
    const root = checkout()
    addChange(root, 'a', DONE)
    addChange(root, 'b', DONE)
    const twin = twinOf(root)
    const cli = cliRun(twin, ['archive', '--all', '-y'])
    const result = await fsEngine(root).dispatch(['archive', '--all', '-y'])
    expect(result).toEqual({ output: cli.stdout, stderr: cli.stderr })
    expect(cli.stdout).toContain('Bulk archive: 2 archived, 1 skipped')
    expect(cli.stdout).toContain('demo')
    expect(filesOf(root)).toEqual(filesOf(twin))
  })

  // Scenario「中途失敗」: an open ticket stops b, after a is archived.
  it('that stops half-way rejects with what it had done in output', async () => {
    const root = checkout()
    for (const name of ['a', 'b', 'c']) addChange(root, name, DONE)
    const engine = fsEngine(root)
    await engine.dispatch(['review', 'add-round', 'b', '--stdin'], { stdin: round('src/lib.rs') })
    const twin = twinOf(root)
    const cli = cliRun(twin, ['archive', 'a', 'b', 'c', '-y'])
    const err = await rejection(engine.dispatch(['archive', 'a', 'b', 'c', '-y']))
    expect([err.code, err.message]).toEqual(['refused', "bulk archive failed at 'b'"])
    expect(err.output).toBe(cli.stdout)
    expect(err.output).toMatch(/Archived: a\n/)
    expect(err.output).toMatch(/Untouched: c\n/)
    // The note about a, which has no evidence record: no second run gives it.
    expect(cli.stderr).toContain("no task evidence recorded for change 'a'")
    expect(`${err.stderr}Error: ${err.message}\n`).toBe(cli.stderr)
    expect(filesOf(root)).toEqual(filesOf(twin))
  })

  it('that fails before the first archive has an output too: the empty text', async () => {
    const root = checkout()
    const err = await rejection(fsEngine(root).dispatch(['archive', 'demo', 'ghost', '-y']))
    expect([err.code, err.message, err.output]).toEqual(['not_found', "Change 'ghost' not found.", ''])
    expect('stderr' in err).toBe(false)
  })

  it('no other verb puts an output or a stderr on its Error', async () => {
    const engine = fsEngine(checkout())
    for (const argv of [['archive', 'demo', '-y'], ['show', 'ghost'], ['claim', 'demo'], ['list', '--nope']]) {
      const err = await rejection(engine.dispatch(argv))
      expect(['output', 'stderr'].filter((key) => key in err), argv.join(' ')).toEqual([])
    }
  })
})

describe('the folder is the caller’s choice', () => {
  // Design D8: createEngine names a folder; a `remote` in it is the CLI's.
  it('works on the folder when .speclink.yaml and the environment name a server, and connects to nothing', async () => {
    let requests = 0
    const server = createServer((_, response) => {
      requests += 1
      response.writeHead(500).end()
    })
    await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve))
    const saved = process.env.SPECLINK_STORE_URL
    try {
      const root = checkout()
      const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}/projects/p`
      write(root, '.speclink.yaml', `tools: []\nremote:\n  url: ${url}\n  repo: r\n`)
      process.env.SPECLINK_STORE_URL = url
      const engine = fsEngine(root)
      const listed = (await engine.dispatch(['list'])) as { changes: { name: string }[] }
      expect(listed.changes.map((c) => c.name)).toEqual(['demo'])
      await engine.dispatch(['task', 'done', '1', '--change', 'demo'])
      expect(readFileSync(join(root, 'speclink', 'changes', 'demo', 'tasks.md'), 'utf8')).toBe(DONE)
      expect(requests).toBe(0)
    } finally {
      if (saved === undefined) delete process.env.SPECLINK_STORE_URL
      else process.env.SPECLINK_STORE_URL = saved
      await new Promise((resolve) => server.close(resolve))
    }
  })

  it.each([[['status']], [['analyze']], [['drift']], [['instructions', 'proposal']]])(
    '%j with no name in a project with no change gives the CLI notice',
    async (argv) => {
      const root = checkout()
      rmSync(join(root, 'speclink', 'changes', 'demo'), { recursive: true })
      const { code, stdout } = cliRun(root, argv)
      expect(code).toBe(0)
      expect(await fsEngine(root).dispatch(argv)).toEqual({ output: stdout })
    },
  )

  // Scenarios「不依賴程序的目前目錄」「執行時不印出任何內容」: a process of its
  // own, in a folder that is no project, with an engine on each of two folders.
  it('two engines at once give their own folder’s results, and the process prints nothing', () => {
    const roots = ['one', 'two'].map((name) => {
      const root = checkout()
      addChange(root, name, DONE)
      commit(root)
      return root
    })
    const elsewhere = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-node-elsewhere-')))
    made.push(elsewhere)
    const script = `
      const { createEngine } = require(${JSON.stringify(join(__dirname, '..', 'index.js'))})
      const { appendFileSync, writeFileSync } = require('node:fs')
      const { join } = require('node:path')
      const run = async (root, name) => {
        const engine = createEngine({ store: { type: 'fs', root } })
        const warned = await engine.dispatch(['in-progress', 'add', name])
          .then(() => engine.dispatch(['review', 'prepare', name]))
        await engine.dispatch(['review', 'prepare', name, '--base', 'HEAD'])
        appendFileSync(join(root, 'src', 'lib.rs'), '// ' + name + '\\n')
        await engine.dispatch(['task', 'undone', '1', '--change', name])
        await engine.dispatch(['task', 'done', '1', '--change', name])
        const [list, scope] = await Promise.all([
          engine.dispatch(['list']),
          engine.dispatch(['review', 'scope', name]),
        ])
        const stdin = '**Phase**: discovery\\n**Patch**: ' + scope.patchHash + '\\n**Scope**: src/lib.rs\\n'
        await engine.dispatch(['review', 'add-round', name, '--stdin'], { stdin })
        const [again, stamp] = await Promise.all([
          engine.dispatch(['list']),
          engine.dispatch(['review', 'stamp', name]),
        ])
        return { warned, names: list.changes.map((c) => c.name).sort(), patch: scope.patch, again: again.changes.length, stamp }
      }
      const [one, two] = ${JSON.stringify(roots)}
      Promise.all([run(one, 'one'), run(two, 'two')]).then((r) => writeFileSync('results.json', JSON.stringify(r)))
    `
    const { status, stdout, stderr } = spawnSync(process.execPath, ['-e', script], { cwd: elsewhere, encoding: 'utf8' })
    expect({ status, stdout, stderr }).toEqual({ status: 0, stdout: '', stderr: '' })
    const results = JSON.parse(readFileSync(join(elsewhere, 'results.json'), 'utf8'))
    for (const [i, name] of ['one', 'two'].entries()) {
      expect(results[i]).toMatchObject({ names: ['demo', name].sort(), again: 2, stamp: { change: name } })
      expect(results[i].warned.stderr).toContain(`baseline for '${name}'`)
      expect(results[i].patch).toContain(`+// ${name}`)
      expect(metaOf(roots[i], name)).toContain('reviewed_')
    }
  })
})
