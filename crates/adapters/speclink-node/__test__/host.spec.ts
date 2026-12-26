// node-sdk「createHost 與 host.dispatch」and「JS 版的儲存接口」: the host kit's
// Agent-tool door over a JS store port of three functions.
import { createHash } from 'node:crypto'
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { afterEach, describe, expect, it, vi } from 'vitest'

import { agentTool, commandNames, createEngine, createHost, eventNames, eventResource, StoreConflictError } from '../index.js'
import { cliJson, rejection, repoRoot } from './helpers'
import { memoryPort, type PortCommit } from './memory-port'

const ALICE = { id: 'u_1', displayName: 'Alice' }
const BOB = { id: 'u_2', displayName: 'Bob' }
const META = 'schema: spec-driven\n'
const PROPOSAL = '## Why\n\nA demo change for the host kit tests, long enough to be a summary.\n'
const OPEN_TASKS = '## 1. Work\n\n- [ ] 1.1 First task\n'
const DONE_TASKS = '## 1. Work\n\n- [x] 1.1 First task\n'
const CONFIG = 'schema: spec-driven\n'
/** Discussion `two`, concluded. */
const TWO =
  '---\ntopic: two\nslug: two\nstatus: concluded\ncreated: 2026-11-01\n---\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n\n**Decision**: x\n'

/** A port with change `demo` in scope `s1`. */
function portWithDemo(tasks = OPEN_TASKS, options: Parameters<typeof memoryPort>[0] = {}) {
  const port = memoryPort(options)
  port.seed('s1', {
    'changes/demo/.meta.yaml': META,
    'changes/demo/proposal.md': PROPOSAL,
    'changes/demo/tasks.md': tasks,
    'config.yaml': CONFIG,
  })
  return port
}

type ScopeEntry = { path: string; hash: string }
type Call = (argv: string[], stdin?: string) => Promise<unknown>

/** Through `call`: one round and one stamp for the review of `demo`, then the same for its verify. */
async function stampBoth(call: Call, reviewScope: ScopeEntry[], verifyScope: ScopeEntry[], headCommit?: string) {
  const round = (scope: ScopeEntry[]) => `**Scope**: ${scope.map((entry) => entry.path).join(', ')}\n`
  await call(['review', 'add-round', 'demo', '--stdin'], round(reviewScope))
  await call(['review', 'stamp', 'demo', '--stdin'], JSON.stringify({ scope: reviewScope, headCommit }))
  await call(['verify', 'add-round', 'demo', '--stdin'], round(verifyScope))
  await call(['verify', 'stamp', 'demo', '--stdin'], JSON.stringify({ scope: verifyScope }))
}

function totalCalls(port: ReturnType<typeof memoryPort>) {
  return port.calls.list + port.calls.read + port.calls.commit
}

const isCamel = (key: string) => /^[a-z][a-zA-Z0-9]*$/.test(key)

let cleanup: (() => void)[] = []
afterEach(() => {
  for (const fn of cleanup) fn()
  cleanup = []
})

describe('createHost and host.dispatch', () => {
  it('creates and lists a change through the host kit', async () => {
    const port = memoryPort()
    const host = createHost({ store: port.store })

    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] })
    const listed = (await host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] })) as {
      changes: Record<string, unknown>[]
    }

    expect(listed.changes.map((c) => c.name)).toEqual(['demo'])
    const entry = listed.changes[0]
    expect(Object.keys(entry).every(isCamel)).toBe(true)
    expect(typeof entry.completedTasks).toBe('number')
    expect(typeof entry.totalTasks).toBe('number')
    expect(typeof entry.status).toBe('string')
    expect(port.calls.commit).toBe(1)
    expect(port.commits[0].commit.actor).toEqual({ id: 'u_1', displayName: 'Alice' })
  })

  it('gives the same result as engine.dispatch', async () => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-host-parity-')))
    cleanup.push(() => rmSync(root, { recursive: true, force: true }))
    const dir = join(root, 'speclink', 'changes', 'demo')
    mkdirSync(dir, { recursive: true })
    writeFileSync(join(dir, '.meta.yaml'), META)
    writeFileSync(join(dir, 'proposal.md'), PROPOSAL)
    writeFileSync(join(dir, 'tasks.md'), OPEN_TASKS)
    const argv = ['status', '--change', 'demo', '--json']

    const viaEngine = await createEngine({ store: { type: 'fs', root } }).dispatch(argv)
    const viaHost = await createHost({ store: portWithDemo().store }).dispatch({ identity: ALICE, scope: 's1', argv })

    expect(viaHost).toEqual(viaEngine)
  })

  // spec verb-contract「status 標示必要的文件」：宿主套件的 status 帶布林值的 required。
  it('marks each artifact of status --json as required or not', async () => {
    const host = createHost({ store: portWithDemo().store })
    const report = (await host.dispatch({
      identity: ALICE,
      scope: 's1',
      argv: ['status', '--change', 'demo', '--json'],
    })) as { artifacts: { id: string; required: unknown }[] }

    expect(report.artifacts.map((a) => [a.id, a.required])).toEqual([
      ['proposal', true],
      ['design', false],
      ['specs', true],
      ['tasks', true],
    ])
  })

  // command-runtime「evidence show 經命令層且各入口一致」、verify-evidence「經 SDK 讀取」
  it('reads the evidence of a change the same way as engine.dispatch, and commits nothing', async () => {
    const evidence = JSON.stringify({
      version: 2,
      change: 'demo',
      entries: [
        { taskId: 'tsk_11', taskDesc: '1.1 First', touchedFiles: ['src/b.rs', 'src/a.rs'], recordedAt: '2026-11-12T03:00:00Z' },
        {
          taskId: 'tsk_12',
          taskDesc: '1.2 Second',
          actor: 'Alice',
          touchedFiles: ['src/b.rs', 'src/c.rs'],
          recordedAt: '2026-11-12T04:00:00Z',
        },
      ],
    })
    const archived = JSON.stringify({
      version: 2,
      change: 'old',
      entries: [{ taskId: 'tsk_o1', taskDesc: '1.1 Old', touchedFiles: ['src/old.rs'], recordedAt: '2026-11-10T00:00:00Z' }],
    })
    const root = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-host-evidence-')))
    cleanup.push(() => rmSync(root, { recursive: true, force: true }))
    const demoDir = join(root, 'speclink', 'changes', 'demo')
    const oldDir = join(root, 'speclink', 'changes', 'archive', '2026-11-12-old')
    mkdirSync(demoDir, { recursive: true })
    mkdirSync(oldDir, { recursive: true })
    writeFileSync(join(demoDir, '.meta.yaml'), META)
    writeFileSync(join(demoDir, '.evidence.json'), evidence)
    writeFileSync(join(oldDir, '.meta.yaml'), META)
    writeFileSync(join(oldDir, '.evidence.json'), archived)
    const port = memoryPort()
    port.seed('s1', {
      'changes/demo/.meta.yaml': META,
      'changes/demo/.evidence.json': evidence,
      'archive/changes/2026-11-12-old/.meta.yaml': META,
      'archive/changes/2026-11-12-old/.evidence.json': archived,
      'config.yaml': CONFIG,
    })
    const engine = createEngine({ store: { type: 'fs', root } })
    const host = createHost({ store: port.store })
    const viaHost = (argv: string[]) => host.dispatch({ identity: ALICE, scope: 's1', argv })

    const demo = await viaHost(['evidence', 'show', 'demo', '--json'])
    expect(demo).toEqual(await engine.dispatch(['evidence', 'show', 'demo', '--json']))
    // The CLI's own `--json` on the same files is the third entry point.
    expect(demo).toEqual(cliJson(root, ['evidence', 'show', 'demo', '--json']))
    expect(demo).toMatchObject({ change: 'demo', files: ['src/a.rs', 'src/b.rs', 'src/c.rs'] })
    expect(demo).not.toHaveProperty('archivedAs')
    const entries = (demo as { entries: Record<string, unknown>[] }).entries
    expect(entries.map((e) => e.taskId)).toEqual(['tsk_11', 'tsk_12'])
    expect(entries.every((e) => Object.keys(e).every(isCamel))).toBe(true)
    expect(Object.keys(entries[0]).sort()).toEqual(['recordedAt', 'taskDesc', 'taskId', 'touchedFiles'])
    expect(entries[1].actor).toBe('Alice')

    // An archived change, by its own name and by its archived name.
    for (const name of ['old', '2026-11-12-old']) {
      const old = await viaHost(['evidence', 'show', name, '--json'])
      expect(old).toEqual(await engine.dispatch(['evidence', 'show', name, '--json']))
      expect(old).toEqual(cliJson(root, ['evidence', 'show', name, '--json']))
      expect(old).toMatchObject({ change: 'old', archivedAs: '2026-11-12-old', files: ['src/old.rs'] })
    }

    // The text form is the same too.
    expect(await viaHost(['evidence', 'show', 'demo'])).toEqual(await engine.dispatch(['evidence', 'show', 'demo']))
    expect(port.calls.commit).toBe(0)
  })

  it('rejects evidence show of a name that is no change with not_found, as engine.dispatch does', async () => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-host-evidence-ghost-')))
    cleanup.push(() => rmSync(root, { recursive: true, force: true }))
    mkdirSync(join(root, 'speclink', 'changes'), { recursive: true })
    const argv = ['evidence', 'show', 'ghost', '--json']
    const port = portWithDemo()

    const viaEngine = await rejection(createEngine({ store: { type: 'fs', root } }).dispatch(argv))
    const viaHost = await rejection(createHost({ store: port.store }).dispatch({ identity: ALICE, scope: 's1', argv }))

    expect(viaEngine.code).toBe('not_found')
    expect(viaHost.code).toBe('not_found')
    expect(viaHost.message).toBe(viaEngine.message)
    expect(viaHost.message).toBe("Change 'ghost' not found.")
    expect(port.calls.commit).toBe(0)
  })

  it('answers status with no change at all with the notice, as engine.dispatch does', async () => {
    const result = await createHost({ store: memoryPort().store }).dispatch({
      identity: ALICE,
      scope: 's1',
      argv: ['status'],
    })
    expect(result).toEqual({ output: 'No active changes. Create one with: speclink new change <name>\n' })
  })

  it('serves two identities with one host', async () => {
    const port = memoryPort()
    const host = createHost({ store: port.store })
    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'by-alice'] })
    await host.dispatch({ identity: BOB, scope: 's1', argv: ['new', 'change', 'by-bob'] })
    expect(port.doc('s1', 'changes/by-alice/.meta.yaml')?.content).toContain('created_by: Alice\n')
    expect(port.doc('s1', 'changes/by-bob/.meta.yaml')?.content).toContain('created_by: Bob\n')
  })

  it('runs several calls at once', async () => {
    const port = memoryPort({ async: true })
    const host = createHost({ store: port.store })
    await Promise.all(
      ['a', 'b', 'c'].map((name) =>
        host.dispatch({ identity: ALICE, scope: `scope-${name}`, argv: ['new', 'change', `change-${name}`] }),
      ),
    )
    expect(port.calls.commit).toBe(3)
  })

  it('fails at once when a store function is missing', () => {
    const { list, read } = memoryPort().store
    expect(() => createHost({ store: { list, read } as never })).toThrow(/commit/)
  })

  it('rejects with refused when beforeCommand denies', async () => {
    const port = portWithDemo(DONE_TASKS)
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: (info) => (info.command === 'archive' ? { allow: false, reason: '程式碼還沒合併' } : undefined),
      },
    })
    const before = totalCalls(port)
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['archive', 'demo'] }))
    expect(err.code).toBe('refused')
    expect(err.message).toBe('程式碼還沒合併')
    expect(totalCalls(port)).toBe(before)
  })

  it('refuses a hook name it does not know', () => {
    const port = memoryPort()
    expect(() => createHost({ store: port.store, hooks: { beforecommand: () => undefined } as never })).toThrow(
      /unknown hooks: beforecommand/,
    )
  })

  it('refuses an operator given at creation', () => {
    const port = memoryPort()
    expect(() => createHost({ store: port.store, actor: 'Alice' } as never)).toThrow(/actor/)
  })

  it('does not allow a null answer', async () => {
    const port = memoryPort()
    const host = createHost({ store: port.store, hooks: { beforeCommand: () => null as never } })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] }))
    expect(err.code).toBe('internal')
    expect(err.message).toContain('beforeCommand')
    expect(port.calls.commit).toBe(0)
  })

  it('does not allow when an async beforeCommand rejects', async () => {
    const port = memoryPort()
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: async () => {
          throw new Error('policy service down')
        },
      },
    })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] }))
    expect(err.code).toBe('internal')
    expect(err.message).toContain('beforeCommand')
    expect(port.calls.commit).toBe(0)
  })

  it('waits for an async beforeCommand', async () => {
    const port = memoryPort()
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: () => new Promise((resolve) => setTimeout(() => resolve({ allow: true }), 20)),
      },
    })
    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] })
    expect(port.calls.commit).toBe(1)
  })

  it('does not allow when beforeCommand throws', async () => {
    const port = memoryPort()
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: () => {
          throw new Error('policy service down')
        },
      },
    })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] }))
    expect(err.code).toBe('internal')
    expect(err.message).toContain('beforeCommand')
    expect(port.calls.commit).toBe(0)
  })

  it('does not allow an answer it does not know', async () => {
    const port = memoryPort()
    const host = createHost({
      store: port.store,
      hooks: { beforeCommand: () => ({ allow: 'yes' }) as never },
    })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] }))
    expect(err.code).toBe('internal')
    expect(err.message).toContain('beforeCommand')
    expect(port.calls.commit).toBe(0)
  })

  it('gives beforeCommand the changed keys of a workflow-config write', async () => {
    const asked: { command: string; changedKeys?: string[]; params: unknown }[] = []
    const host = createHost({
      store: portWithDemo().store,
      hooks: {
        beforeCommand: (info) => {
          asked.push({ command: info.command, changedKeys: info.changedKeys, params: info.params })
        },
      },
    })
    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['workflow-config', 'set', 'tdd', 'true'] })
    expect(asked).toHaveLength(1)
    expect(asked[0].command).toBe('workflow-config-edit')
    expect(asked[0].changedKeys).toEqual(['tdd'])
  })

  it('calls afterCommit with the events, and its failure changes nothing', async () => {
    const rejections: unknown[] = []
    const onRejection = (reason: unknown) => rejections.push(reason)
    process.on('unhandledRejection', onRejection)
    cleanup.push(() => process.off('unhandledRejection', onRejection))
    const watched: { command: string; scopeVersion: number; events: { name: string; payload: unknown }[] }[] = []
    const port = memoryPort()
    const host = createHost({
      store: port.store,
      hooks: {
        afterCommit: (info) => {
          watched.push({ command: info.command, scopeVersion: info.scopeVersion, events: info.events })
          throw new Error('the notifier is down')
        },
      },
    })

    const created = await host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] })
    await new Promise((resolve) => setTimeout(resolve, 50))

    expect(created).toBeDefined()
    expect(watched).toHaveLength(1)
    expect(watched[0].command).toBe('new-change')
    expect(typeof watched[0].scopeVersion).toBe('number')
    expect(watched[0].events.map((e) => e.name)).toEqual(['change-created'])
    expect(rejections).toEqual([])
  })

  it('does not wait for afterCommit, and swallows its rejected Promise', async () => {
    const rejections: unknown[] = []
    const onRejection = (reason: unknown) => rejections.push(reason)
    process.on('unhandledRejection', onRejection)
    cleanup.push(() => process.off('unhandledRejection', onRejection))
    let settled = false
    const host = createHost({
      store: memoryPort().store,
      hooks: {
        afterCommit: () =>
          new Promise((_, reject) =>
            setTimeout(() => {
              settled = true
              reject(new Error('late failure'))
            }, 100),
          ),
      },
    })
    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] })
    expect(settled).toBe(false)
    await new Promise((resolve) => setTimeout(resolve, 200))
    expect(settled).toBe(true)
    expect(rejections).toEqual([])
  })

  it('ignores what afterCommit returns, a cyclic object included', async () => {
    const cyclic: Record<string, unknown> = {}
    cyclic.self = cyclic
    const host = createHost({ store: memoryPort().store, hooks: { afterCommit: () => cyclic as never } })
    const created = await host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] })
    await new Promise((resolve) => setTimeout(resolve, 50))
    expect(created).toBeDefined()
  })

  it('reports a store version conflict as revision_conflict', async () => {
    const port = memoryPort()
    const host = createHost({
      store: {
        ...port.store,
        commit: (_scope: string, commit: PortCommit) => {
          throw new StoreConflictError(commit.ops[0].key, 9)
        },
      },
    })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] }))
    expect(err.code).toBe('revision_conflict')
    expect(err.message).toContain('changes/demo/.meta.yaml')
  })

  it('reports an unavailable store as unavailable', async () => {
    const port = portWithDemo()
    const host = createHost({
      store: {
        ...port.store,
        read: () => {
          throw Object.assign(new Error('database offline'), { code: 'unavailable' })
        },
      },
    })
    const err = await rejection(
      host.dispatch({ identity: ALICE, scope: 's1', argv: ['task', 'done', '1', '--change', 'demo'] }),
    )
    expect(err.code).toBe('unavailable')
    expect(port.calls.commit).toBe(0)
  })

  it('refuses a verb that needs a checkout', async () => {
    const port = portWithDemo()
    const host = createHost({ store: port.store })
    const before = totalCalls(port)
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['drift', 'demo'] }))
    expect(err.code).toBe('invalid_argv')
    expect(totalCalls(port)).toBe(before)
  })

  it('refuses review carry and leaves it out of the tool text', async () => {
    // node-sdk「dispatch 的輸入輸出契約」: carry reads git, and a host has no checkout.
    const port = portWithDemo()
    const host = createHost({ store: port.store })
    const before = totalCalls(port)
    const argv = ['review', 'carry', 'demo', '--base', 'main', '--stamped', 'work', '--json']
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv }))
    expect(err.code).toBe('invalid_argv')
    expect(err.message).toBe("'review carry' only runs where a checkout exists — dispatch has none")
    expect(totalCalls(port)).toBe(before)
    expect(agentTool.description).toContain('- review stamp ')
    expect(agentTool.description).not.toContain('review carry')
  })

  it('refuses an empty identity or scope', async () => {
    const port = memoryPort()
    const host = createHost({ store: port.store })
    for (const call of [
      { identity: { id: '', displayName: 'Alice' }, scope: 's1' },
      { identity: { id: 'u_1', displayName: '  ' }, scope: 's1' },
      { identity: ALICE, scope: '' },
      { identity: undefined as never, scope: 's1' },
    ]) {
      const err = await rejection(host.dispatch({ ...call, argv: ['list', '--json'] }))
      expect(err.code, JSON.stringify(call)).toBe('invalid_argv')
    }
    expect(totalCalls(port)).toBe(0)
  })

  it('keeps argv and stdin out of the identity', async () => {
    const port = memoryPort()
    const host = createHost({ store: port.store })
    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo', '--agent', 'Mallory'] })
    expect(port.commits[0].commit.actor).toEqual(ALICE)
    expect(port.doc('s1', 'changes/demo/.meta.yaml')?.content).toContain('created_by: Alice\n')
  })

  it('keeps stdin out of the identity', async () => {
    const port = portWithDemo()
    const host = createHost({ store: port.store })
    await host.dispatch({
      identity: ALICE,
      scope: 's1',
      argv: ['new', 'artifact', 'design', '--change', 'demo', '--stdin'],
      stdin: '## Context\n\nidentity: { id: "u_evil", displayName: "Mallory" }\n',
    })
    expect(port.commits.at(-1)!.commit.actor).toEqual(ALICE)
  })

  it('judges the owner of a claim by the identifier, not the name', async () => {
    const port = portWithDemo()
    const host = createHost({ store: port.store })
    await host.dispatch({ identity: { id: 'u_1', displayName: 'Alice' }, scope: 's1', argv: ['claim', 'demo'] })
    const commits = port.calls.commit

    const err = await rejection(
      host.dispatch({ identity: { id: 'u_2', displayName: 'Alice' }, scope: 's1', argv: ['claim', 'demo'] }),
    )
    expect(err.code).toBe('refused')
    await host.dispatch({ identity: { id: 'u_1', displayName: 'Alice Chen' }, scope: 's1', argv: ['claim', 'demo'] })

    expect(port.calls.commit).toBe(commits)
    expect(port.doc('s1', 'changes/demo/.meta.yaml')?.content).toContain('claimed_by_id: u_1\n')
  })

  it('releases a claim for anyone, and show --json names the holder only while the change is held', async () => {
    // change-lifecycle「釋放認領」「認領記錄的讀取」：dispatch 經共用的解析與輸出取得新旗標。
    const port = portWithDemo()
    const host = createHost({ store: port.store })
    const as = (identity: typeof ALICE, argv: string[]) =>
      host.dispatch({ identity, scope: 's1', argv }) as Promise<Record<string, unknown>>

    expect(await as(ALICE, ['claim', 'demo'])).toEqual({ change: 'demo', claimedBy: 'Alice' })
    const held = await as(BOB, ['show', 'demo', '--json'])
    expect(held.claimed).toMatchObject({ by: 'Alice', byId: 'u_1' })
    expect(Number.isNaN(Date.parse((held.claimed as { at: string }).at))).toBe(false)

    // Bob is not the holder: the engine does not restrict who releases.
    expect(await as(BOB, ['claim', 'demo', '--release'])).toEqual({
      change: 'demo',
      released: true,
      previousHolder: 'Alice',
    })
    expect(await as(BOB, ['show', 'demo', '--json'])).not.toHaveProperty('claimed')
    expect(port.doc('s1', 'changes/demo/.meta.yaml')?.content).toBe(META)

    // Nothing to release: a success that writes nothing.
    const commits = port.calls.commit
    expect(await as(BOB, ['claim', 'demo', '--release', '--json'])).toEqual({ change: 'demo', released: false })
    expect(port.calls.commit).toBe(commits)
    expect(await as(BOB, ['claim', 'demo'])).toEqual({ change: 'demo', claimedBy: 'Bob' })
  })

  it('lets beforeCommand keep a release to the holder, under its own command name', async () => {
    // A holder-only hook: `claim-release` is not `claim`, and the holder is
    // read from `show --json`. The hook of the SDK docs is tested below.
    const port = portWithDemo()
    const asked: { command: string; params: unknown }[] = []
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: async ({ identity, command, params }, { read }) => {
          asked.push({ command, params })
          if (command !== 'claim-release') return
          let change: { claimed?: { by: string; byId?: string } }
          try {
            change = (await read(['show', (params as { name: string }).name, '--json'])) as typeof change
          } catch {
            return // The release reports an unknown change or broken data itself.
          }
          const holder = change.claimed
          if (!holder) return
          // A claim with no identifier is judged by the name, as the engine does.
          const isHolder = holder.byId ? holder.byId === identity.id : holder.by === identity.displayName
          if (!isHolder) return { allow: false, reason: '只有認領的人可以釋放' }
        },
      },
    })
    const release = (identity: typeof ALICE) =>
      host.dispatch({ identity, scope: 's1', argv: ['claim', 'demo', '--release'] })
    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['claim', 'demo'] })
    const meta = port.doc('s1', 'changes/demo/.meta.yaml')?.content

    const err = await rejection(release(BOB))

    expect(err.code).toBe('refused')
    expect(err.message).toBe('只有認領的人可以釋放')
    expect(asked.at(-1)).toEqual({ command: 'claim-release', params: { name: 'demo' } })
    expect(port.doc('s1', 'changes/demo/.meta.yaml')?.content).toBe(meta)
    expect(await release(ALICE)).toEqual({ change: 'demo', released: true, previousHolder: 'Alice' })

    // A claim that recorded no identifier: the holder is judged by the name,
    // so the holder is not locked out of the release.
    port.seed('s1', { 'changes/demo/.meta.yaml': `${META}claimed_at: 2026-11-18T10:00:00+00:00\nclaimed_by: Alice\n` })
    expect((await rejection(release(BOB))).code).toBe('refused')
    expect(await release(ALICE)).toEqual({ change: 'demo', released: true, previousHolder: 'Alice' })

    // A change the hook cannot read: the release itself reports it.
    const ghost = await rejection(host.dispatch({ identity: BOB, scope: 's1', argv: ['claim', 'ghost', '--release'] }))
    expect(ghost.code).toBe('not_found')
    expect(ghost.message).toContain('ghost')
  })

  // host-runtime「經儲存接口寫入時回報儲存的鍵」
  it('reports the store key as the path of new artifact, and keeps the refusal of one that exists', async () => {
    const port = memoryPort()
    port.seed('s1', {
      'config.yaml': CONFIG,
      'specs/user-auth/spec.md': '## Purpose\nAuthentication.\n\n### Requirement: Login\nUsers SHALL log in.\n',
    })
    const host = createHost({ store: port.store })
    const call = (argv: string[], stdin?: string) =>
      host.dispatch({ identity: ALICE, scope: 's1', argv, stdin }) as Promise<{ path: string }>
    const putKeys = () => port.commits.at(-1)!.commit.ops.filter((op) => op.op === 'put').map((op) => op.key)
    await call(['new', 'change', 'demo'])

    const proposal = await call(['new', 'artifact', 'proposal', '--change', 'demo', '--stdin', '--json'], PROPOSAL)
    expect(proposal.path).toBe('changes/demo/proposal.md')
    expect(putKeys()).toEqual(['changes/demo/proposal.md'])

    const delta =
      '## ADDED Requirements\n\n### Requirement: Logout\nUsers SHALL be able to log out.\n\n#### Scenario: logout\n- **WHEN** a user logs out\n- **THEN** the session ends\n'
    const spec = await call(['new', 'artifact', 'spec', 'user-auth', '--change', 'demo', '--stdin', '--json'], delta)
    expect(spec.path).toBe('changes/demo/specs/user-auth/spec.md')
    expect(putKeys()).toEqual(['changes/demo/specs/user-auth/spec.md'])

    const commits = port.calls.commit
    const error = await rejection(call(['new', 'artifact', 'proposal', '--change', 'demo', '--stdin', '--json'], PROPOSAL))
    expect(error.message.startsWith('Artifact already exists:'), error.message).toBe(true)
    expect(port.calls.commit).toBe(commits)
  })

  // host-runtime「經儲存接口寫入時回報儲存的鍵」「內嵌宿主的 discuss promote 回報鍵的開頭」
  it('reports the start of the new change’s keys as the path of discuss promote', async () => {
    const port = memoryPort()
    port.seed('s1', { 'config.yaml': CONFIG })
    const host = createHost({ store: port.store })
    const call = (argv: string[], stdin?: string) =>
      host.dispatch({ identity: ALICE, scope: 's1', argv, stdin }) as Promise<{ path: string }>
    await call(['discuss', 'new', 'Topic one'])
    await call(['discuss', 'conclude', 'topic-one', '--stdin'], '## Conclusion\n\nDo one thing.\n')

    const promoted = await call(['discuss', 'promote', 'topic-one', '--name', 'next-one', '--json'])

    expect(promoted.path).toBe('changes/next-one')
    const keys = port.commits.at(-1)!.commit.ops.map((op) => op.key)
    expect(keys).toContain('changes/next-one/.meta.yaml')
  })

  // node-sdk「匯出與匯入的失敗帶原因代碼」「一般動詞的失敗沒有 reason」
  it('gives no reason to the failure of a plain verb', async () => {
    const host = createHost({ store: portWithDemo().store })

    const error = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['show', 'no-such-change', '--json'] }))

    expect(error.code).toBe('not_found')
    expect('reason' in error).toBe(false)
  })

  // node-sdk「SDK 匯出命令名稱清單」「掛鉤收到的名稱都在清單裡」
  it('asks beforeCommand and commits only under names of commandNames', async () => {
    const port = memoryPort()
    const asked: string[] = []
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: ({ command }) => {
          asked.push(command)
        },
      },
    })
    const call = (argv: string[]) => host.dispatch({ identity: ALICE, scope: 's1', argv })

    await call(['new', 'change', 'demo'])
    await call(['claim', 'demo'])
    await call(['claim', 'demo', '--release'])
    const bundle = await host.exportScope({ identity: ALICE, scope: 's1' })
    await host.importScope({ identity: ALICE, scope: 's2', bundle })

    expect(asked).toEqual(['new-change', 'claim', 'claim-release', 'scope-export', 'scope-import'])
    for (const name of asked) expect(commandNames).toContain(name)
    expect(port.commits.length).toBeGreaterThan(0)
    for (const { commit } of port.commits) expect(commandNames).toContain(commit.command)
  })

  // node-sdk「SDK 匯出事件名稱清單與資源對照」「掛鉤收到的事件名稱都在清單裡」
  it('tells afterCommit and the store only names of eventNames', async () => {
    const port = portWithDemo()
    port.seed('s1', { 'discussions/two.md': TWO })
    const seen: string[] = []
    const host = createHost({
      store: port.store,
      scopes: () => [
        { key: 'alpha', name: 'Alpha', repos: [{ key: 'web', name: 'Web', scope: 's1', canWrite: true, canWritePolicy: true }] },
      ],
      hooks: {
        afterCommit: ({ events }) => {
          for (const { name } of events) seen.push(name)
        },
      },
    })
    const call = (argv: string[]) => host.dispatch({ identity: ALICE, scope: 's1', argv })

    await call(['new', 'change', 'add-two', '--from-discussion', 'two'])
    await call(['task', 'done', '--change', 'demo', '1'])
    await call(['discard', 'add-two'])
    const bundle = await host.exportScope({ identity: ALICE, scope: 's1' })
    await host.importScope({ identity: ALICE, scope: 's2', bundle })
    const boardOrder = `/api/speclink/v1/projects/alpha/board-order`
    const headers = { 'x-speclink-api-version': '1', 'content-type': 'application/json' }
    const read = await host.handleRequest({ method: 'GET', path: boardOrder, headers }, ALICE)
    const body = new TextEncoder().encode(JSON.stringify({ content: '{"changes":{}}' }))
    const put = { method: 'PUT', path: boardOrder, headers: { ...headers, 'if-match': read!.headers.etag }, body }
    expect((await host.handleRequest(put, ALICE))?.status).toBe(200)
    await new Promise((resolve) => setTimeout(resolve, 50))

    for (const name of ['discussion-promoted', 'discussion-unlinked', 'scope-imported', 'board-order-updated']) {
      expect(seen).toContain(name)
    }
    for (const name of seen) expect(eventNames).toContain(name)
    const stored = port.commits.flatMap(({ commit }) => commit.events.map((event) => event.name))
    expect(stored).toEqual(seen)
  })

  // node-sdk「用掛鉤收到的事件直接查資源」
  it('points each event afterCommit is told about at its resource', async () => {
    const port = memoryPort()
    port.seed('s1', { 'config.yaml': CONFIG, 'discussions/two.md': TWO })
    const resources: { scope: string; resourceId: string }[] = []
    const host = createHost({
      store: port.store,
      hooks: {
        afterCommit: ({ events }) => {
          for (const event of events) resources.push(eventResource(event.name, event.payload))
        },
      },
    })

    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'add-two', '--from-discussion', 'two'] })
    await new Promise((resolve) => setTimeout(resolve, 50))

    expect(resources).toEqual([
      { scope: 'change', resourceId: 'add-two' },
      { scope: 'discussion', resourceId: 'two' },
    ])
  })

  it('stamps with the three functions only, in one commit', async () => {
    const port = portWithDemo(DONE_TASKS)
    const host = createHost({ store: port.store })
    await host.dispatch({
      identity: ALICE,
      scope: 's1',
      argv: ['review', 'add-round', 'demo', '--stdin'],
      stdin: '**Scope**: src/lib.rs\n\n- [SUGGESTION] src/lib.rs — rename helper\n',
    })
    const before = port.calls.commit

    await host.dispatch({
      identity: ALICE,
      scope: 's1',
      argv: ['review', 'stamp', 'demo', '--stdin'],
      stdin: JSON.stringify({ scope: [{ path: 'src/lib.rs', hash: '0f9c' }] }),
    })

    expect(port.calls.commit).toBe(before + 1)
    const ops = port.commits.at(-1)!.commit.ops
    expect(ops.some((op) => op.op === 'put' && op.key === 'changes/demo/.meta.yaml')).toBe(true)
    expect(ops.some((op) => op.op === 'delete' && op.key === 'changes/demo/review.md')).toBe(true)
    expect(port.doc('s1', 'changes/demo/.meta.yaml')?.content).toContain('reviewed_by: Alice\n')
  })
})

// node-sdk「beforeCommand 的讀取函式」: the second parameter of the hook.
describe('the read function of beforeCommand', () => {
  type Read = (argv: string[]) => Promise<unknown>
  type Shown = { name: string; review?: { state: string } }
  const LIST = { identity: ALICE, scope: 's1', argv: ['list', '--json'] }

  it('reads the state of a change and refuses its archive', async () => {
    const port = portWithDemo(DONE_TASKS)
    let asked = 0
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: async (info, { read }) => {
          asked += 1
          if (info.command !== 'archive') return
          const shown = (await read(['show', info.params.change as string, '--json'])) as Shown
          if (shown.review?.state !== 'stamped') return { allow: false, reason: '還沒通過審查' }
        },
      },
    })

    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['archive', 'demo'] }))

    expect(err.code).toBe('refused')
    expect(err.message).toBe('還沒通過審查')
    expect(port.calls.commit).toBe(0)
    expect(asked).toBe(1)
  })

  // The archive hook of docs/sdk-node: an archive without a name and an
  // archive of a change that does not exist do not end as `internal`.
  it('lets the archive hook of the docs give a clear answer without a name and for an unknown change', async () => {
    const port = portWithDemo(DONE_TASKS)
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: async ({ command, params }, { read }) => {
          if (command !== 'archive') return
          if (typeof params.change !== 'string') return { allow: false, reason: 'Give the name of the change to archive' }
          const shown = (await read(['show', params.change, '--json']).catch((err) => {
            if (err.code === 'not_found') return null
            throw err
          })) as Shown | null
          if (shown === null) return
          if (shown.review?.state !== 'stamped') return { allow: false, reason: 'The change did not pass the review' }
        },
      },
    })
    const archive = (...name: string[]) => rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['archive', ...name] }))

    const unnamed = await archive()
    const unknown = await archive('ghost')
    const unreviewed = await archive('demo')

    expect([unnamed.code, unnamed.message]).toEqual(['refused', 'Give the name of the change to archive'])
    expect(unknown.code).toBe('not_found')
    expect([unreviewed.code, unreviewed.message]).toEqual(['refused', 'The change did not pass the review'])
    expect(port.calls.commit).toBe(0)
  })

  it('gives the value host.dispatch gives for the same argv', async () => {
    const argv = ['show', 'demo', '--json']
    let viaRead: unknown
    const host = createHost({
      store: portWithDemo().store,
      hooks: {
        beforeCommand: async (info, { read }) => {
          if (info.command === 'list') viaRead = await read(argv)
        },
      },
    })

    await host.dispatch(LIST)
    const direct = await host.dispatch({ identity: ALICE, scope: 's1', argv })

    expect(viaRead).toEqual(direct)
    expect(viaRead).toMatchObject({ name: 'demo' })
  })

  // show-task-counts-and-archived: after the archive, `show` reads the change
  // back by its archived name, with the free field written before and the task counts.
  it('reads an archived change back by its archived name, the same through host.dispatch and read', async () => {
    let argv: string[] = []
    let viaRead: unknown
    const host = createHost({
      store: portWithDemo(DONE_TASKS).store,
      hooks: {
        beforeCommand: async (info, { read }) => {
          if (info.command === 'list' && argv.length > 0) viaRead = await read(argv)
        },
      },
    })
    const run = (args: string[]) => host.dispatch({ identity: ALICE, scope: 's1', argv: args })
    await run(['change', 'field', 'set', 'demo', 'archive-reason=elsewhere'])
    await run(['archive', 'demo'])
    const { archived } = (await run(['list', '--archived', '--json'])) as { archived: { datedName: string }[] }
    const datedName = archived[0].datedName
    expect(datedName).toMatch(/^\d{4}-\d{2}-\d{2}-demo$/)

    argv = ['show', datedName, '--json']
    const shown = (await run(argv)) as {
      name: string
      archivedAs: string
      fields?: Record<string, string>
      completedTasks: unknown
      totalTasks: unknown
      stage?: string
    }
    expect(shown.name).toBe('demo')
    expect(shown.archivedAs).toBe(datedName)
    expect(shown.fields).toEqual({ 'archive-reason': 'elsewhere' })
    expect([typeof shown.completedTasks, typeof shown.totalTasks]).toEqual(['number', 'number'])
    expect([shown.completedTasks, shown.totalTasks]).toEqual([1, 1])
    expect(shown).not.toHaveProperty('stage')

    await run(['list', '--json'])
    expect(viaRead).toEqual(shown)
  })

  it('refuses a verb that writes, before the store gets a call', async () => {
    const port = portWithDemo(DONE_TASKS)
    const refused: { verb: string; code?: string; message: string; storeCalls: number }[] = []
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: async (_info, { read }) => {
          // The task of `task done` is checked already: the verb decides, not this result.
          for (const argv of [['new', 'change', 'other'], ['task', 'done', '1', '--change', 'demo'], ['archive', 'demo'], ['claim', 'demo']]) {
            const before = totalCalls(port)
            const err = await rejection(read(argv))
            refused.push({ verb: argv[0], code: err.code, message: err.message, storeCalls: totalCalls(port) - before })
          }
        },
      },
    })

    await host.dispatch(LIST)

    expect(refused.map((r) => r.verb)).toEqual(['new', 'task', 'archive', 'claim'])
    for (const r of refused) expect(r, r.verb).toMatchObject({ code: 'invalid_argv', storeCalls: 0 })
    expect(refused[0].message).toBe("read accepts only verbs that write nothing; 'new change' is not one of them")
    expect(refused[1].message).toContain("'task done'")
    expect(port.doc('s1', 'changes/other/.meta.yaml')).toBeUndefined()
    expect(port.calls.commit).toBe(0)
  })

  it('names a verb that takes content as a verb that writes, not as one that lacks its content', async () => {
    const port = portWithDemo()
    const messages: string[] = []
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: async (_info, { read }) => {
          for (const argv of [
            ['workflow-config', 'context', '--stdin'],
            ['new', 'artifact', 'proposal', '--change', 'demo', '--stdin'],
            ['discuss', 'add-round', 'talk'],
            // A stamp's content is JSON: it converts with no placeholder content.
            ['review', 'stamp', 'demo', '--stdin'],
            ['verify', 'stamp', 'demo', '--stdin'],
          ]) {
            const err = await rejection(read(argv))
            messages.push(`${err.code}: ${err.message}`)
          }
        },
      },
    })

    await host.dispatch(LIST)

    const refusal = (verb: string) => `invalid_argv: read accepts only verbs that write nothing; '${verb}' is not one of them`
    expect(messages).toEqual(
      ['workflow-config context', 'new artifact', 'discuss add-round', 'review stamp', 'verify stamp'].map(refusal),
    )
    expect(port.calls.commit).toBe(0)
  })

  it('rejects as host.dispatch does when the change does not exist, and the call goes on', async () => {
    const argv = ['show', 'ghost', '--json']
    let caught: (Error & { code?: string }) | undefined
    const host = createHost({
      store: portWithDemo().store,
      hooks: {
        beforeCommand: async (info, { read }) => {
          if (info.command === 'list') caught = await rejection(read(argv))
        },
      },
    })

    const listed = (await host.dispatch(LIST)) as { changes: { name: string }[] }
    const direct = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv }))

    expect(listed.changes.map((c) => c.name)).toEqual(['demo'])
    expect(caught?.code).toBe('not_found')
    expect(caught?.message).toBe(direct.message)
  })

  it('ends the call as internal when the hook lets a read failure out', async () => {
    const port = portWithDemo()
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: async (_info, { read }) => {
          await read(['show', 'ghost', '--json'])
        },
      },
    })

    const err = await rejection(host.dispatch(LIST))

    expect(err.code).toBe('internal')
    expect(err.message).toContain('beforeCommand')
    expect(port.calls.commit).toBe(0)
  })

  it('stops working when the hook has answered', async () => {
    const port = portWithDemo()
    let kept: Read | undefined
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: (_info, { read }) => {
          kept = read
        },
      },
    })

    await host.dispatch(LIST)
    const before = totalCalls(port)
    const err = await rejection(kept!(['list', '--json']))

    expect(err.code).toBe('invalid_argv')
    expect(totalCalls(port)).toBe(before)
  })

  it('reads as the caller and on the scope of the call, whatever the hook does to its info', async () => {
    const port = portWithDemo()
    port.seed('s2', { 'changes/other/.meta.yaml': META })
    let listed: { changes: { name: string }[] } | undefined
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: async (info, { read }) => {
          info.scope = 's2'
          info.identity = BOB
          listed = (await read(['list', '--json'])) as typeof listed
        },
      },
    })

    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['show', 'demo', '--json'] })

    expect(listed?.changes.map((c) => c.name)).toEqual(['demo'])
  })

  it('reads in the hook of a workflow-config write too', async () => {
    const port = portWithDemo()
    let shown: unknown
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: async (info, { read }) => {
          if (info.command !== 'workflow-config-edit') return
          shown = await read(['workflow-config', 'show', '--json'])
          return { allow: false, reason: 'frozen' }
        },
      },
    })

    const err = await rejection(
      host.dispatch({ identity: ALICE, scope: 's1', argv: ['workflow-config', 'set', 'tdd', 'true'] }),
    )

    expect(err.code).toBe('refused')
    expect(shown).toMatchObject({ schema: 'spec-driven' })
    expect(port.calls.commit).toBe(0)
  })

  // The verbs `read` takes are written out in three texts. A read kind added
  // to `is_read`, or a text that falls behind, fails here.
  it('names the same read verbs in the typings, in both docs and in is_read', () => {
    const between = (file: string, from: string, to: string) => {
      const text = readFileSync(join(repoRoot, file), 'utf8')
      const start = text.indexOf(from)
      const end = text.indexOf(to, start)
      expect(start, `${file}: "${from}"`).toBeGreaterThan(-1)
      expect(end, `${file}: "${to}"`).toBeGreaterThan(start)
      return text.slice(start, end)
    }
    const quoted = (text: string) => [...text.matchAll(/`([^`]+)`/g)].map((match) => match[1]).sort()
    const typings = quoted(between('crates/adapters/speclink-node/index.d.ts', 'The verbs are', 'Any'))
    const english = quoted(between('docs/sdk-node.md', 'It accepts only the verbs that write nothing:', 'All other verbs'))
    const chinese = quoted(between('docs/sdk-node.zh-TW.md', '它只接受不寫入任何文件的動詞：', '其他動詞'))
    // The read kinds of `is_read`, as verb text without spaces and hyphens.
    // `PlanStrict` is the verb `plan` with a flag.
    const kinds = [...between('crates/host/speclink-host/src/read_only.rs', 'match command {', '=> true').matchAll(/Command::(\w+)/g)]
      .map((match) => match[1].toLowerCase())
      .filter((kind) => kind !== 'planstrict')
      .sort()

    // `workflow-config conversation` runs the command of `workflow-config show`
    // (workflow-config design D3): two verbs, one read kind.
    const kindOf = (verb: string) => (verb === 'workflow-config conversation' ? 'workflowconfigshow' : verb.replace(/[ -]/g, ''))

    expect(typings).toHaveLength(18)
    expect(english).toEqual(typings)
    expect(chinese).toEqual(typings)
    expect([...new Set(typings.map(kindOf))].sort()).toEqual(kinds)
  })

  it('is not on the host object', () => {
    const host = createHost({ store: memoryPort().store, hooks: { beforeCommand: () => undefined } })
    expect((host as unknown as { read?: unknown }).read).toBeUndefined()
  })

  it('leaves a hook that declares one parameter as it was', async () => {
    const port = memoryPort()
    const argv = ['new', 'change', 'demo']
    const host = createHost({ store: port.store, hooks: { beforeCommand: (_info) => undefined } })

    const created = await host.dispatch({ identity: ALICE, scope: 's1', argv })

    expect(created).toEqual(await createHost({ store: memoryPort().store }).dispatch({ identity: ALICE, scope: 's1', argv }))
    expect(port.doc('s1', 'changes/demo/.meta.yaml')).toBeDefined()
    expect(port.calls.commit).toBe(1)
  })

  it('takes several reads at once, as the caller and on the scope of the call', async () => {
    const port = portWithDemo(OPEN_TASKS, { async: true })
    port.seed('s2', { 'changes/other/.meta.yaml': META })
    let asked = 0
    let results: unknown[] = []
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: async (_info, { read }) => {
          asked += 1
          results = await Promise.all([
            read(['list', '--json']),
            read(['show', 'demo', '--json']),
            read(['status', '--change', 'demo', '--json']),
          ])
        },
      },
    })

    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['show', 'demo', '--json'] })

    const [listed, shown] = results as [{ changes: { name: string }[] }, Shown]
    expect(results).toHaveLength(3)
    expect(listed.changes.map((c) => c.name)).toEqual(['demo'])
    expect(shown.name).toBe('demo')
    expect(asked).toBe(1)
    expect(port.calls.commit).toBe(0)
  })
})

// node-sdk「dispatch 的說明文字請求」, on the host's side.
describe('a help request through host.dispatch and read', () => {
  const SHOW_HELP = ['show', '--help']

  it('resolves to { output } and calls no hook and no store function', async () => {
    const port = portWithDemo()
    const hooked = { before: 0, after: 0 }
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: () => {
          hooked.before += 1
        },
        afterCommit: () => {
          hooked.after += 1
        },
      },
    })

    const result = (await host.dispatch({ identity: ALICE, scope: 's1', argv: SHOW_HELP })) as Record<string, unknown>

    expect(Object.keys(result)).toEqual(['output'])
    const output = result.output as string
    expect(output.startsWith('Show change or spec content')).toBe(true)
    expect(output).toContain('Usage: speclink show [OPTIONS] [ITEM]')
    expect(hooked).toEqual({ before: 0, after: 0 })
    expect(port.calls).toEqual({ list: 0, read: 0, commit: 0 })
  })

  it('gives read the same value as host.dispatch, without another beforeCommand or store call', async () => {
    const port = portWithDemo()
    let asked = 0
    let fromRead: unknown
    let storeCallsOfRead = -1
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: async (info, { read }) => {
          asked += 1
          if (info.command !== 'list') return
          const before = totalCalls(port)
          fromRead = await read(SHOW_HELP)
          storeCallsOfRead = totalCalls(port) - before
        },
      },
    })

    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] })
    const fromDispatch = await host.dispatch({ identity: ALICE, scope: 's1', argv: SHOW_HELP })

    expect(fromRead).toEqual(fromDispatch)
    expect(asked).toBe(1)
    expect(storeCallsOfRead).toBe(0)
  })

  it('still refuses an empty identity or fields of a wrong shape first', async () => {
    const port = memoryPort()
    const host = createHost({ store: port.store })
    const empty = await rejection(
      host.dispatch({ identity: { id: '', displayName: 'Alice' }, scope: 's1', argv: SHOW_HELP }),
    )
    expect(empty.code).toBe('invalid_argv')
    const fields = await rejection(
      host.dispatch({ identity: ALICE, scope: 's1', argv: SHOW_HELP, fields: { n: 1 } as never }),
    )
    expect(fields.code).toBe('invalid_argv')
    expect(totalCalls(port)).toBe(0)
  })

  it('still refuses a help request through a read kept past the hook', async () => {
    let kept: ((argv: string[]) => Promise<unknown>) | undefined
    const host = createHost({
      store: portWithDemo().store,
      hooks: {
        beforeCommand: (_info, { read }) => {
          kept = read
        },
      },
    })

    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] })

    expect((await rejection(kept!(SHOW_HELP))).code).toBe('invalid_argv')
  })
})

// change-landing「change landed 動詞回報落地的 commit」and the two stations'
// 「蓋章記錄程式碼的 commit」: a host has no checkout, so it names the commit itself.
describe('the landing report and the stamp commit through host.dispatch', () => {
  const SHA = '0123456789abcdef0123456789abcdef01234567'

  it('records a landing in one commit with its event, and the hooks see it', async () => {
    const asked: { command: string; params: unknown }[] = []
    const watched: { command: string; events: { name: string; payload: unknown }[] }[] = []
    const port = portWithDemo()
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: (info) => {
          asked.push({ command: info.command, params: info.params })
        },
        afterCommit: (info) => {
          watched.push({ command: info.command, events: info.events })
        },
      },
    })

    const landed = await host.dispatch({
      identity: ALICE,
      scope: 's1',
      argv: ['change', 'landed', 'demo', '--commit', SHA, '--json'],
    })
    await new Promise((resolve) => setTimeout(resolve, 50))

    expect(landed).toEqual({ change: 'demo', commit: SHA })
    expect(port.calls.commit).toBe(1)
    const { commit } = port.commits[0]
    expect(commit.command).toBe('change-landed')
    expect(commit.ops.map((op) => `${op.op} ${op.key}`)).toEqual(['put changes/demo/.meta.yaml'])
    expect(commit.events).toEqual([{ name: 'change-landed', payload: { change: 'demo', commit: SHA } }])
    expect(asked).toEqual([{ command: 'change-landed', params: { name: 'demo', commit: SHA, branch: null } }])
    expect(watched.map((w) => [w.command, w.events.map((e) => e.name)])).toEqual([['change-landed', ['change-landed']]])
    const meta = port.doc('s1', 'changes/demo/.meta.yaml')?.content ?? ''
    expect(meta).toContain(`landed_commit: ${SHA}\n`)
    expect(meta).toContain('landed_by: Alice\n')
  })

  it('rejects a landing with no --commit as invalid_argv, and commits nothing', async () => {
    const port = portWithDemo()
    const host = createHost({ store: port.store })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['change', 'landed', 'demo'] }))
    expect(err.code).toBe('invalid_argv')
    expect(err.message).toContain('--commit')
    expect(port.calls.commit).toBe(0)
  })

  it('lets beforeCommand refuse a landing', async () => {
    const port = portWithDemo()
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: (info) =>
          info.command === 'change-landed' ? { allow: false, reason: 'the commit is not on main' } : undefined,
      },
    })
    const err = await rejection(
      host.dispatch({ identity: ALICE, scope: 's1', argv: ['change', 'landed', 'demo', '--commit', SHA] }),
    )
    expect(err.code).toBe('refused')
    expect(port.doc('s1', 'changes/demo/.meta.yaml')?.content).toBe(META)
  })

  it('records the headCommit a stamp names on stdin, and show --json reports the records', async () => {
    const port = portWithDemo(DONE_TASKS)
    const host = createHost({ store: port.store })
    const call = (argv: string[], stdin?: string) => host.dispatch({ identity: ALICE, scope: 's1', argv, stdin })
    const keysBefore = Object.keys((await call(['show', 'demo', '--json'])) as object)
    for (const key of ['review', 'verify', 'branch', 'landed']) expect(keysBefore).not.toContain(key)

    await call(['in-progress', 'add', 'demo'])
    await call(['review', 'add-round', 'demo', '--stdin'], '**Scope**: src/lib.rs\n')
    await call(
      ['review', 'stamp', 'demo', '--stdin'],
      JSON.stringify({ scope: [{ path: 'src/lib.rs', hash: '0f9c' }], headCommit: '0123456789ab' }),
    )
    await call(['verify', 'add-round', 'demo', '--stdin'], '**Scope**: src/lib.rs\n')
    await call(['change', 'landed', 'demo', '--commit', SHA, '--branch', 'speclink/demo'])

    expect(port.doc('s1', 'changes/demo/.meta.yaml')?.content).toContain('reviewed_commit: 0123456789ab\n')
    const shown = (await call(['show', 'demo', '--json'])) as Record<string, any>
    expect(shown.review).toMatchObject({ state: 'stamped', commit: '0123456789ab', rounds: 1, tasksTotal: 1, stampedBy: 'Alice' })
    expect(typeof shown.review.stampedAt).toBe('string')
    expect(shown.review.scope).toBeUndefined()
    expect(shown.verify).toEqual({ state: 'inProgress' })
    expect(shown.branch).toBe('speclink/demo')
    expect(shown.landed).toMatchObject({ commit: SHA, by: 'Alice' })
    expect(typeof shown.landed.at).toBe('string')
    for (const key of Object.keys(shown)) expect(isCamel(key)).toBe(true)
  })

  // command-runtime「蓋章事件帶 commit 與流程設定變動的事件」: the store's commit and
  // afterCommit get the commit the stamp recorded, and no commit when it recorded none.
  it('gives the commit function and afterCommit the commit a stamp recorded', async () => {
    const watched: { command: string; events: { name: string; payload: unknown }[] }[] = []
    const port = portWithDemo(DONE_TASKS)
    const host = createHost({
      store: port.store,
      hooks: {
        afterCommit: (info) => {
          watched.push({ command: info.command, events: info.events })
        },
      },
    })
    const call = (argv: string[], stdin?: string) => host.dispatch({ identity: ALICE, scope: 's1', argv, stdin })
    const scope = [{ path: 'src/lib.rs', hash: '0f9c' }]

    await stampBoth(call, scope, scope, SHA)

    const stamps = port.commits
      .filter(({ commit }) => commit.command.endsWith('-stamp'))
      .map(({ commit }) => [commit.command, commit.events])
    expect(stamps).toEqual([
      ['review-stamp', [{ name: 'review-stamped', payload: { change: 'demo', commit: SHA } }]],
      ['verify-stamp', [{ name: 'verify-stamped', payload: { change: 'demo' } }]],
    ])
    // afterCommit runs after dispatch resolves: wait for it, not for a fixed time.
    await vi.waitFor(() =>
      expect(watched.filter((w) => w.command.endsWith('-stamp')).map((w) => [w.command, w.events])).toEqual(stamps),
    )
  })

  // A store has no folder that these names could reach.
  it.each(['archive', '.', ''])('a ticket verb on the name %j says that there is no such change', async (name) => {
    const host = createHost({ store: portWithDemo().store })
    for (const verb of ['show', 'add-round']) {
      const argv = verb === 'show' ? ['review', verb, name] : ['review', verb, name, '--stdin']
      const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv, stdin: '**Scope**: src/lib.rs\n' }))
      expect([err.code, err.message], verb).toEqual(['not_found', `change not found: ${name}`])
    }
  })

  // Spec「宿主的蓋章不帶 --stdin」: a host has no folder to take the files' hashes from.
  it('refuses a stamp with no --stdin on a scope that has files, and writes nothing', async () => {
    const port = portWithDemo(DONE_TASKS)
    const host = createHost({ store: port.store })
    const call = (argv: string[], stdin?: string) => host.dispatch({ identity: ALICE, scope: 's1', argv, stdin })
    await call(['review', 'add-round', 'demo', '--stdin'], '**Scope**: src/lib.rs\n')
    const meta = port.doc('s1', 'changes/demo/.meta.yaml')
    const err = await rejection(call(['review', 'stamp', 'demo']))
    expect(err.code).toBe('refused')
    expect(err.message).toContain("provided scope does not match the ticket's scope union (missing: [src/lib.rs]")
    expect(port.doc('s1', 'changes/demo/.meta.yaml')).toEqual(meta)
    expect(port.doc('s1', 'changes/demo/review.md')).toBeDefined()
  })

  it('stamps without a commit when the stdin JSON names none, and refuses a malformed one', async () => {
    const port = portWithDemo(DONE_TASKS)
    const host = createHost({ store: port.store })
    const call = (argv: string[], stdin?: string) => host.dispatch({ identity: ALICE, scope: 's1', argv, stdin })
    await call(['verify', 'add-round', 'demo', '--stdin'], '**Scope**: src/lib.rs\n')
    const bad = JSON.stringify({ scope: [{ path: 'src/lib.rs', hash: '0f9c' }], headCommit: 'not-a-sha' })
    const err = await rejection(call(['verify', 'stamp', 'demo', '--stdin'], bad))
    expect(err.code).toBe('invalid_argv')
    expect(port.doc('s1', 'changes/demo/verify.md')).toBeDefined()

    await call(['verify', 'stamp', 'demo', '--stdin'], JSON.stringify({ scope: [{ path: 'src/lib.rs', hash: '0f9c' }] }))
    const meta = port.doc('s1', 'changes/demo/.meta.yaml')?.content ?? ''
    expect(meta).toContain('verified_at: ')
    expect(meta).not.toContain('verified_commit')
  })

  // stamp-recorded-facts: a stamp with --accept and a declared `missing` records the
  // must-fix findings left and the paths gone; without headCommit it has no commit.
  it('records the outstanding count and the declared missing paths, and show --json --detail reports them', async () => {
    const port = portWithDemo(DONE_TASKS)
    const host = createHost({ store: port.store })
    const call = (argv: string[], stdin?: string) => host.dispatch({ identity: ALICE, scope: 's1', argv, stdin })
    const round = '**Scope**: src/lib.rs, src/old.rs\n\n- [WARNING] src/lib.rs — fragile\n'
    const stamp = JSON.stringify({ scope: [{ path: 'src/lib.rs', hash: '0f9c' }], missing: ['src/old.rs'] })
    for (const station of ['review', 'verify']) {
      await call([station, 'add-round', 'demo', '--stdin'], round)
      await call([station, 'stamp', 'demo', '--accept', '--stdin'], stamp)
    }
    const detailed = (await call(['show', 'demo', '--json', '--detail'])) as Record<string, any>
    const plain = (await call(['show', 'demo', '--json'])) as Record<string, any>
    for (const station of ['review', 'verify']) {
      const recorded = detailed[station]
      expect(recorded.outstanding).toBe(1)
      expect(recorded.missing).toEqual(['src/old.rs'])
      expect(typeof recorded.stampedAtTime).toBe('string')
      expect(recorded.stampedAt).toBe(recorded.stampedAtTime.slice(0, 10))
      expect(recorded.commit).toBeUndefined()
      expect(plain[station].outstanding).toBe(1)
      expect(plain[station].missing).toBeUndefined()
    }
  })
})

describe('the JS store port', () => {
  it('commits a write verb once, with its events', async () => {
    const port = portWithDemo()
    const host = createHost({ store: port.store })
    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['task', 'done', '1', '--change', 'demo'] })
    expect(port.calls.commit).toBe(1)
    const { commit } = port.commits[0]
    expect(commit.command).toBe('task-done')
    expect(commit.ops.some((op) => op.op === 'put' && op.key === 'changes/demo/tasks.md')).toBe(true)
    expect(commit.events.map((e) => e.name)).toEqual(['task-completed'])
  })

  it('expects null for a new document', async () => {
    const port = memoryPort()
    await createHost({ store: port.store }).dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] })
    const meta = port.commits[0].commit.ops.find((op) => op.key === 'changes/demo/.meta.yaml')
    expect(meta).toMatchObject({ op: 'put', expected: null })
  })

  it('expects the version it read for an existing document', async () => {
    const port = memoryPort()
    port.seed(
      's1',
      { 'changes/demo/.meta.yaml': META, 'changes/demo/proposal.md': PROPOSAL, 'changes/demo/tasks.md': OPEN_TASKS },
      { version: 7 },
    )
    await createHost({ store: port.store }).dispatch({
      identity: ALICE,
      scope: 's1',
      argv: ['task', 'done', '1', '--change', 'demo'],
    })
    const tasks = port.commits[0].commit.ops.find((op) => op.key === 'changes/demo/tasks.md')
    expect(tasks).toMatchObject({ op: 'put', expected: 7 })
  })

  it('does not commit for a query', async () => {
    const port = portWithDemo()
    await createHost({ store: port.store }).dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] })
    expect(port.calls.commit).toBe(0)
  })

  it('fails when read returns the wrong number of results', async () => {
    const port = portWithDemo()
    const host = createHost({
      store: {
        ...port.store,
        read: async (scope: string, keys: string[]) => ((await port.store.read(scope, keys)) as unknown[]).slice(1),
      },
    })
    const err = await rejection(
      host.dispatch({ identity: ALICE, scope: 's1', argv: ['task', 'done', '1', '--change', 'demo'] }),
    )
    expect(err.code).toBe('internal')
    expect(err.message).toContain('read')
    expect(err.message).toContain('length')
    expect(port.calls.commit).toBe(0)
  })

  it('fails when a version is not an integer', async () => {
    const port = portWithDemo()
    const host = createHost({
      store: { ...port.store, list: () => ({ version: 1.5, entries: [] }) },
    })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] }))
    expect(err.code).toBe('internal')
    expect(err.message).toContain('list')
    expect(err.message).toContain('version')
  })

  it('refuses a version past 2^53 − 1 instead of rounding it', async () => {
    for (const version of [Number.MAX_SAFE_INTEGER + 1, -1]) {
      const host = createHost({
        store: { ...portWithDemo().store, list: () => ({ version, entries: [] }) },
      })
      const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] }))
      expect(err.code, String(version)).toBe('internal')
      expect(err.message).toContain('version')
    }
  })

  it('reads a conflict from a plain object', async () => {
    const port = memoryPort()
    const host = createHost({
      store: {
        ...port.store,
        commit: (_scope: string, commit: PortCommit) => {
          throw { code: 'conflict', key: commit.ops[0].key, actual: 9 }
        },
      },
    })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] }))
    expect(err.code).toBe('revision_conflict')
    expect(err.message).toContain('changes/demo/.meta.yaml')
    expect(err.message).toContain('9')
  })

  it('reads a conflict on a key outside the commit as another failure', async () => {
    const port = memoryPort()
    const host = createHost({
      store: {
        ...port.store,
        commit: () => {
          throw { code: 'conflict', key: 'changes/other/.meta.yaml', actual: 1 }
        },
      },
    })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] }))
    expect(err.code).toBe('internal')
  })

  it('refuses a tiny fraction instead of rounding it to 0', async () => {
    const host = createHost({
      store: { ...portWithDemo().store, list: () => ({ version: 1e-20, entries: [] }) },
    })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] }))
    expect(err.code).toBe('internal')
    expect(err.message).toContain('version')
  })

  it('reads -0 as 0, which it equals', async () => {
    const host = createHost({
      store: { ...portWithDemo().store, list: () => ({ version: -0, entries: [] }) },
    })
    const listed = (await host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] })) as {
      changes: unknown[]
    }
    expect(listed.changes).toEqual([])
  })

  it('refuses a listed key outside the prefix or out of byte order', async () => {
    const entry = (key: string) => ({ key, version: 1, modifiedAt: 1 })
    for (const entries of [
      [entry('discussions/a.md')],
      [entry('changes/b/.meta.yaml'), entry('changes/a/.meta.yaml')],
      [entry('changes/a/.meta.yaml'), entry('changes/a/.meta.yaml')],
    ]) {
      const port = portWithDemo()
      const host = createHost({
        store: {
          ...port.store,
          list: (scope: string, prefix: string) =>
            prefix === 'changes/' ? { version: 1, entries } : port.store.list(scope, prefix),
        },
      })
      const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] }))
      expect(err.code, JSON.stringify(entries)).toBe('internal')
      expect(err.message).toContain('list')
    }
  })

  it('refuses a cyclic value from a store function', async () => {
    const port = portWithDemo()
    const host = createHost({
      store: {
        ...port.store,
        read: async (scope: string, keys: string[]) => {
          const docs = (await port.store.read(scope, keys)) as Record<string, unknown>[]
          return docs.map((doc) => (doc ? Object.assign(doc, { self: doc }) : doc))
        },
      },
    })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] }))
    expect(err.code).toBe('internal')
    expect(err.message).toContain('read')
  })

  it('refuses a conflict whose actual is not a number or null', async () => {
    for (const actual of ['7', Number.NaN, Number.POSITIVE_INFINITY, 1e-20, { version: 7 }]) {
      const port = memoryPort()
      const host = createHost({
        store: {
          ...port.store,
          commit: (_scope: string, commit: PortCommit) => {
            throw { code: 'conflict', key: commit.ops[0].key, actual }
          },
        },
      })
      const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'demo'] }))
      expect(err.code, String(actual)).toBe('internal')
      expect(err.message).toContain('actual')
    }
  })

  it('settles even when the thrown value cannot be read', async () => {
    const host = createHost({
      store: {
        ...memoryPort().store,
        list: () => {
          throw Object.create(null)
        },
      },
    })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] }))
    expect(err.code).toBe('internal')
  }, 5_000)
})

// verb-contract「內嵌宿主的人眼輸出不印路徑行」「清單的詳細輸出」: a host's
// documents are in its store, so the output names no local path, and a list
// with --detail carries what each change has on record.
describe('host output for a store with no local folder', () => {
  const COMMIT = '0123456789abcdef0123456789abcdef01234567'
  const DETAIL_KEYS = ['review', 'verify', 'claimed', 'branch', 'landed']
  const RECORDED_META = [
    'schema: spec-driven',
    'created: 2026-07-01',
    'reviewed_at: 2026-08-01',
    'reviewed_by: Rev <r@example.com>',
    'reviewed_with: claude',
    'reviewed_tasks_total: 1',
    'reviewed_scope:',
    '  - path: src/lib.rs',
    '    hash: 0f9c',
    'branch: speclink/demo',
    `landed_commit: ${COMMIT}`,
    'landed_at: 2026-11-18T11:00:00+00:00',
    '',
  ].join('\n')
  const CLAIM = 'claimed_by: Alice\nclaimed_by_id: u_1\nclaimed_at: 2026-11-18T10:00:00+00:00\n'
  const VERIFY_TICKET = '# Verify — demo\n\n## Round 1\n\n**Scope**: src/lib.rs\n'
  const PLAIN_META = 'schema: spec-driven\ncreated: 2026-07-01\n'

  const dispatcher = (host: ReturnType<typeof createHost>) => (argv: string[], stdin?: string) =>
    host.dispatch({ identity: ALICE, scope: 's1', argv, stdin })

  it('prints no Path line for new change and keeps its other lines', async () => {
    const run = dispatcher(createHost({ store: memoryPort().store }))
    await run(['discuss', 'new', 'Topic', '--slug', 'topic'])

    expect(await run(['new', 'change', 'demo'])).toEqual({ output: '✓ Created change: demo\n  Schema: spec-driven\n' })
    expect(await run(['new', 'change', 'from-topic', '--from-discussion', 'topic'])).toEqual({
      output: '✓ Created change: from-topic\n  Schema: spec-driven\n  From discussion: topic\n',
    })
  })

  // These two verbs have a structured value, and dispatch returns that value
  // with or without --json: there is no text for a Path line to be in. What a
  // host can see is the `path` key, which stays. The text form of the two
  // verbs is pinned where it exists: speclink-verbs' render tests.
  it('returns discuss new and discuss promote as structured values that keep path, with no text output', async () => {
    const run = dispatcher(createHost({ store: memoryPort().store }))

    const created = (await run(['discuss', 'new', 'Topic', '--slug', 'topic'])) as Record<string, unknown>
    expect(created).toMatchObject({ slug: 'topic', topic: 'Topic' })
    expect(created).not.toHaveProperty('output')
    expect(String(created.path)).toContain('topic')
    const viaJson = (await run(['discuss', 'new', 'Other', '--slug', 'other', '--json'])) as Record<string, unknown>
    expect(Object.keys(viaJson).sort()).toEqual(Object.keys(created).sort())
    expect(String(viaJson.path)).toContain('other')

    await run(['discuss', 'conclude', 'topic', '--stdin', '--hold'], '**Decision**: ship it\n')
    const promoted = (await run(['discuss', 'promote', 'topic'])) as Record<string, unknown>
    expect(Object.keys(promoted).sort()).toEqual(['change', 'path', 'slug', 'status'])
    expect(promoted).toMatchObject({ slug: 'topic', change: 'topic', status: 'promoted' })
    expect(String(promoted.path)).toContain('topic')
  })

  it('still prints the Path line for an engine on a local folder', async () => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-host-path-line-')))
    cleanup.push(() => rmSync(root, { recursive: true, force: true }))
    mkdirSync(join(root, 'speclink', 'changes'), { recursive: true })

    const created = (await createEngine({ store: { type: 'fs', root } }).dispatch(['new', 'change', 'demo'])) as {
      output: string
    }

    expect(created.output.split('\n')).toEqual([
      '✓ Created change: demo',
      `  Path: ${join(root, 'speclink', 'changes', 'demo')}`,
      '  Schema: spec-driven',
      '',
    ])
  })

  it('lists what each change has on record with --detail, and nothing more without it', async () => {
    const port = memoryPort()
    port.seed('s1', {
      'changes/demo/.meta.yaml': RECORDED_META + CLAIM,
      'changes/demo/tasks.md': OPEN_TASKS,
      'changes/demo/verify.md': VERIFY_TICKET,
      'changes/plain/.meta.yaml': PLAIN_META,
      'config.yaml': CONFIG,
    })
    const run = dispatcher(createHost({ store: port.store }))
    type Listed = { changes: Record<string, any>[] }

    const detailed = (await run(['list', '--json', '--detail', '--sort', 'name'])) as Listed
    const [demo, plain] = detailed.changes
    expect(demo.review).toEqual({
      state: 'stamped',
      stampedAt: '2026-08-01',
      stampedBy: 'Rev <r@example.com>',
      stampedWith: 'claude',
      rounds: 0,
      tasksTotal: 1,
    })
    // archived-list-and-detail-reads: an open station carries its ticket's rounds with --detail.
    expect(demo.verify).toEqual({ state: 'inProgress', rounds: 1 })
    expect(demo.claimed).toEqual({ by: 'Alice', byId: 'u_1', at: '2026-11-18T10:00:00+00:00' })
    expect(demo.branch).toBe('speclink/demo')
    expect(demo.landed).toEqual({ commit: COMMIT })
    expect(Object.keys(demo).every(isCamel)).toBe(true)
    for (const key of DETAIL_KEYS) expect(plain, key).not.toHaveProperty(key)

    const listed = (await run(['list', '--json', '--sort', 'name'])) as Listed
    for (const change of listed.changes) for (const key of DETAIL_KEYS) expect(change, key).not.toHaveProperty(key)
    // The fields that were there before are the same with and without --detail.
    for (const [i, change] of listed.changes.entries()) expect(detailed.changes[i]).toMatchObject(change)
  })

  it('lists the same detail as an engine on a local folder with the same documents', async () => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-host-detail-')))
    cleanup.push(() => rmSync(root, { recursive: true, force: true }))
    const docs: Record<string, string> = {
      'changes/demo/.meta.yaml': RECORDED_META,
      'changes/demo/tasks.md': OPEN_TASKS,
      'changes/demo/verify.md': VERIFY_TICKET,
      'changes/plain/.meta.yaml': PLAIN_META,
    }
    for (const [key, content] of Object.entries(docs)) {
      mkdirSync(join(root, 'speclink', key, '..'), { recursive: true })
      writeFileSync(join(root, 'speclink', key), content)
    }
    const port = memoryPort()
    port.seed('s1', { ...docs, 'config.yaml': CONFIG })
    const argv = ['list', '--json', '--detail', '--sort', 'name']
    // The last-modified time is the store's own: a file time on one side.
    const changes = (listed: unknown) =>
      (listed as { changes: Record<string, unknown>[] }).changes.map(({ modifiedAt: _, ...rest }) => rest)

    const viaEngine = await createEngine({ store: { type: 'fs', root } }).dispatch(argv)
    const viaHost = await createHost({ store: port.store }).dispatch({ identity: ALICE, scope: 's1', argv })

    expect(changes(viaHost)).toEqual(changes(viaEngine))
    expect(changes(viaHost)[0]).toMatchObject({ branch: 'speclink/demo', landed: { commit: COMMIT } })
  })

  // verb-contract「show 與清單的詳細輸出帶待決問題數」(design-open-questions-count).
  it('counts the open questions of a written design in the detailed list and in show', async () => {
    const port = memoryPort()
    port.seed('s1', {
      'changes/demo/.meta.yaml': PLAIN_META,
      'changes/demo/proposal.md': PROPOSAL,
      'changes/plain/.meta.yaml': PLAIN_META,
      'config.yaml': CONFIG,
    })
    const run = dispatcher(createHost({ store: port.store }))
    const design = '## Context\n\nx\n\n## Open Questions\n\n- 匯出要不要分頁？\n- 權限跟誰走？\n'
    await run(['new', 'artifact', 'design', '--change', 'demo', '--stdin'], design)

    const detailed = (await run(['list', '--json', '--detail', '--sort', 'name'])) as { changes: Record<string, unknown>[] }
    const [demo, plain] = detailed.changes
    expect(demo.openQuestions).toBe(2)
    expect(plain).not.toHaveProperty('openQuestions')
    const shown = (await run(['show', 'demo', '--json'])) as Record<string, unknown>
    expect(shown.openQuestions).toBe(2)
    expect((await run(['show', 'plain', '--json'])) as Record<string, unknown>).not.toHaveProperty('openQuestions')
  })

  it('refuses --detail without --json as invalid_argv, with no store call', async () => {
    const port = portWithDemo()
    const run = dispatcher(createHost({ store: port.store }))
    const before = totalCalls(port)

    const alone = await rejection(run(['list', '--detail']))
    expect(alone.code).toBe('invalid_argv')
    expect(alone.message).toContain('--json')
    expect(totalCalls(port)).toBe(before)
  })

  // verb-contract「正式規格清單的詳細輸出」(spec-list-detail-fields): --detail goes
  // with --specs, and the keys are the ones the CLI prints for the same documents.
  it('lists the summary of every spec with --specs --json --detail, as the CLI does', async () => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-host-spec-detail-')))
    cleanup.push(() => rmSync(root, { recursive: true, force: true }))
    const docs: Record<string, string> = {
      'specs/auth/spec.md': [
        '# auth',
        '',
        '## Purpose',
        '',
        '登入與工作階段的行為契約。',
        '',
        '## Requirements',
        '',
        '### Requirement: 登入',
        '',
        '<!-- @trace',
        'source: add-login',
        'updated: 2026-08-22',
        '-->',
        '',
        '### Requirement: 單一登入',
        '',
        '<!-- @trace',
        'source: add-sso',
        'updated: 2026-11-20T10:00:00+08:00',
        '-->',
        '',
      ].join('\n'),
      'specs/search/spec.md': '# search\n\n### Requirement: a\n\n### Requirement: b\n\n### Requirement: c\n',
    }
    for (const [key, content] of Object.entries(docs)) {
      mkdirSync(join(root, 'speclink', key, '..'), { recursive: true })
      writeFileSync(join(root, 'speclink', key), content)
    }
    writeFileSync(join(root, 'speclink', 'config.yaml'), CONFIG)
    const port = memoryPort()
    port.seed('s1', { ...docs, 'config.yaml': CONFIG })
    type Listed = { specs: Record<string, unknown>[] }
    // The path is the store's own: a folder on one side, a key on the other.
    const specs = (listed: unknown) => (listed as Listed).specs.map(({ path: _, ...rest }) => rest)
    const argv = ['list', '--specs', '--json', '--detail']

    const reads = port.calls.read
    const viaHost = await dispatcher(createHost({ store: port.store }))(argv)

    expect(viaHost).not.toHaveProperty('changes')
    expect(specs(viaHost)).toEqual([
      {
        id: 'auth',
        lastChange: 'add-sso',
        lastChangeDate: '2026-11-20',
        purposeExcerpt: '登入與工作階段的行為契約。',
        requirementCount: 2,
      },
      { id: 'search', requirementCount: 3 },
    ])
    for (const spec of (viaHost as Listed).specs) expect(Number.isInteger(spec.requirementCount)).toBe(true)
    expect(specs(viaHost)).toEqual(specs(cliJson(root, argv)))
    // Every spec document comes in one read of the store.
    expect(port.calls.read - reads).toBe(1)

    const plain = (await dispatcher(createHost({ store: port.store }))(['list', '--specs', '--json'])) as Listed
    for (const spec of plain.specs) expect(Object.keys(spec).sort()).toEqual(['id', 'path'])
  })
})

// verb-contract「詞彙文件的寫入動詞」、discussion-docs「討論以 restore 動詞搬回進行中」:
// the two verbs run in a host with no local spec files, and ask beforeCommand first.
describe('language replace and discuss restore through host.dispatch', () => {
  type Asked = { command: string; params: unknown }

  function hostThatRecords(port: ReturnType<typeof memoryPort>, deny: Record<string, string> = {}) {
    const asked: Asked[] = []
    const events: { command: string; names: string[] }[] = []
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: ({ command, params }) => {
          asked.push({ command, params })
          return command in deny ? { allow: false, reason: deny[command] } : undefined
        },
        afterCommit: (info) => {
          events.push({ command: info.command, names: info.events.map((e) => e.name) })
        },
      },
    })
    const run = (argv: string[], stdin?: string) => host.dispatch({ identity: ALICE, scope: 's1', argv, stdin })
    return { run, asked, events }
  }

  it('writes the LANGUAGE document from stdin, and language show reads the same content back', async () => {
    const port = memoryPort()
    const { run, asked, events } = hostThatRecords(port)
    const second = '# Language\n\n## 詞彙\n'

    expect(await run(['language', 'replace', '--stdin'], '# Language\n')).toEqual({ created: true })
    expect(await run(['language', 'show'])).toEqual({ output: '# Language\n' })
    expect(await run(['language', 'replace', '--stdin', '--json'], second)).toEqual({ created: false })
    expect(await run(['language', 'show'])).toEqual({ output: second })
    expect(port.doc('s1', 'LANGUAGE.md')?.content).toBe(second)

    // The hook is asked under the command's own name, and sees the size of the
    // text, never the text.
    expect(asked.filter((a) => a.command === 'language-replace')).toEqual([
      { command: 'language-replace', params: { bytes: 11 } },
      { command: 'language-replace', params: { bytes: 22 } },
    ])
    // afterCommit runs after dispatch resolves: wait for it, not for a fixed time.
    await vi.waitFor(() =>
      expect(events).toEqual([
        { command: 'language-replace', names: ['language-replaced'] },
        { command: 'language-replace', names: ['language-replaced'] },
      ]),
    )
  })

  it('rejects empty content as invalid_argv and leaves the document as it was', async () => {
    const port = memoryPort()
    port.seed('s1', { 'LANGUAGE.md': '# Old\n' })
    const { run } = hostThatRecords(port)
    const commits = port.calls.commit

    for (const stdin of ['', '   \n\n', undefined]) {
      const err = await rejection(run(['language', 'replace', '--stdin'], stdin))
      expect(err.code).toBe('invalid_argv')
      expect(err.message).toContain('empty')
    }
    // Without --stdin the verb is a usage error.
    expect((await rejection(run(['language', 'replace'], '# New\n'))).code).toBe('invalid_argv')

    expect(port.doc('s1', 'LANGUAGE.md')?.content).toBe('# Old\n')
    expect(port.calls.commit).toBe(commits)
  })

  it('restores an archived discussion, and the discussion is in the list again', async () => {
    const port = memoryPort()
    const { run, asked, events } = hostThatRecords(port)
    await run(['discuss', 'new', 'Topic', '--slug', 'topic'])
    await run(['discuss', 'conclude', 'topic', '--stdin', '--hold'], '**Decision**: ship it\n')
    const record = port.doc('s1', 'discussions/topic.md')?.content
    const archived = (await run(['discuss', 'archive', 'topic'])) as { archived_to: string }
    const file = archived.archived_to.replace('discussions/archive/', '')
    expect(port.doc('s1', 'discussions/topic.md')).toBeUndefined()
    const commits = port.calls.commit

    const restored = await run(['discuss', 'restore', 'topic', '--json'])

    expect(restored).toEqual({ slug: 'topic', restoredFrom: file })
    expect(file).toMatch(/^\d{4}-\d{2}-\d{2}-topic\.md$/)
    expect(port.doc('s1', 'discussions/topic.md')?.content).toBe(record)
    expect(port.doc('s1', `archive/discussions/${file}`)).toBeUndefined()
    // One commit carries the two writes.
    expect(port.calls.commit).toBe(commits + 1)
    expect(port.commits.at(-1)!.commit.ops.map((op) => op.op).sort()).toEqual(['delete', 'put'])
    const listed = (await run(['discuss', 'list', '--json'])) as { discussions: { slug: string }[] }
    expect(listed.discussions.map((d) => d.slug)).toEqual(['topic'])
    expect(await run(['discuss', 'list', '--archived', '--json'])).toEqual({ discussions: [] })
    expect(asked.filter((a) => a.command === 'discuss-restore')).toEqual([
      { command: 'discuss-restore', params: { slug: 'topic' } },
    ])
    await vi.waitFor(() =>
      expect(events.at(-1)).toEqual({ command: 'discuss-restore', names: ['discussion-restored'] }),
    )

    // A live record blocks a second restore; a slug with no archived record is not found.
    expect((await rejection(run(['discuss', 'restore', 'topic']))).code).toBe('refused')
    const ghost = await rejection(run(['discuss', 'restore', 'ghost']))
    expect(ghost.code).toBe('not_found')
    expect(ghost.message).toContain('ghost')
  })

  it('lets beforeCommand refuse both verbs under their own command names', async () => {
    const port = memoryPort()
    port.seed('s1', { 'LANGUAGE.md': '# Old\n', 'archive/discussions/2026-11-10-topic.md': 'an archived record\n' })
    const { run, asked } = hostThatRecords(port, {
      'language-replace': '只有維護者可以改詞彙表',
      'discuss-restore': '封存的討論不開放搬回',
    })
    const commits = port.calls.commit

    const language = await rejection(run(['language', 'replace', '--stdin'], '# New\n'))
    const restore = await rejection(run(['discuss', 'restore', 'topic']))

    expect([language.code, language.message]).toEqual(['refused', '只有維護者可以改詞彙表'])
    expect([restore.code, restore.message]).toEqual(['refused', '封存的討論不開放搬回'])
    expect(asked).toEqual([
      { command: 'language-replace', params: { bytes: 6 } },
      { command: 'discuss-restore', params: { slug: 'topic' } },
    ])
    expect(port.doc('s1', 'LANGUAGE.md')?.content).toBe('# Old\n')
    expect(port.doc('s1', 'discussions/topic.md')).toBeUndefined()
    expect(port.calls.commit).toBe(commits)
  })
})

// verb-contract「單筆變更的詳細輸出」and the two stations' commit requirements: a
// stamped station's scope through host.dispatch and the read function of beforeCommand.
describe('show --json --detail through the host kit', () => {
  const REVIEW_SCOPE = [
    { path: 'src/a.rs', hash: 'aa01' },
    { path: 'src/b.rs', hash: 'bb01' },
  ]
  const VERIFY_SCOPE = [{ path: 'src/a.rs', hash: 'aa02' }]
  const DETAIL = ['show', 'demo', '--json', '--detail']
  type Shown = { review?: Record<string, unknown>; verify?: Record<string, unknown> }

  async function stamped(hooks: Parameters<typeof createHost>[0]['hooks'] = {}) {
    const port = portWithDemo(DONE_TASKS)
    const host = createHost({ store: port.store, hooks })
    const call = (argv: string[], stdin?: string) => host.dispatch({ identity: ALICE, scope: 's1', argv, stdin })
    await stampBoth(call, REVIEW_SCOPE, VERIFY_SCOPE)
    return { port, call }
  }

  it('gives the scope of both stamps with --detail, and none without it', async () => {
    const { call } = await stamped()

    const detailed = (await call(DETAIL)) as Shown
    const plain = (await call(['show', 'demo', '--json'])) as Shown

    expect(detailed.review).toMatchObject({ state: 'stamped', scope: REVIEW_SCOPE })
    expect(detailed.verify).toMatchObject({ state: 'stamped', scope: VERIFY_SCOPE })
    expect(plain.review?.scope).toBeUndefined()
    expect(plain.verify?.scope).toBeUndefined()
    const { scope: _review, ...reviewRest } = detailed.review ?? {}
    expect(reviewRest).toEqual(plain.review)
  })

  it('keeps the order the metadata records, not path order', async () => {
    // A stamp writes its scope in path order, so this metadata is written directly.
    const port = portWithDemo(DONE_TASKS)
    port.seed('s1', {
      'changes/demo/.meta.yaml': `${META}reviewed_at: 2026-11-02\nreviewed_tasks_total: 1\nreviewed_scope:\n  - path: src/b.rs\n    hash: bb01\n  - path: src/a.rs\n    hash: aa01\n`,
    })
    const host = createHost({ store: port.store })

    const shown = (await host.dispatch({ identity: ALICE, scope: 's1', argv: DETAIL })) as Shown

    expect(shown.review?.scope).toEqual([
      { path: 'src/b.rs', hash: 'bb01' },
      { path: 'src/a.rs', hash: 'aa01' },
    ])
  })

  it('gives the same scope to read in beforeCommand', async () => {
    let viaRead: Shown | undefined
    const { call } = await stamped({
      beforeCommand: async (info, { read }) => {
        if (info.command === 'list') viaRead = (await read(DETAIL)) as Shown
      },
    })

    await call(['list', '--json'])

    expect(viaRead?.review?.scope).toEqual(REVIEW_SCOPE)
    expect(viaRead?.verify?.scope).toEqual(VERIFY_SCOPE)
  })

  it('refuses --detail without --json as invalid_argv, in dispatch and in read', async () => {
    let fromRead: { code?: string } | undefined
    const { port, call } = await stamped({
      beforeCommand: async (info, { read }) => {
        if (info.command === 'list') fromRead = await rejection(read(['show', 'demo', '--detail']))
      },
    })
    const commits = port.calls.commit

    const direct = await rejection(call(['show', 'demo', '--detail']))
    await call(['list', '--json'])

    expect(direct.code).toBe('invalid_argv')
    expect(direct.message).toContain('--json')
    expect(fromRead?.code).toBe('invalid_argv')
    expect(port.calls.commit).toBe(commits)
  })
})

// user-documentation「SDK 文件說明伺服端匯入、釋放認領的掛鉤與蓋章指紋」: the fingerprint
// function of docs/sdk-node (both languages), taken from the docs and run as it is, gives
// the values the engine's stamp gives (crates/engine/speclink-core/src/quality/station/tests.rs
// pins the same table).
describe('the fingerprint function of the SDK docs', () => {
  /** The `fingerprint` function of `file`, from its declaration to its closing brace. */
  function fingerprintOf(file: string): (bytes: Uint8Array) => string {
    const text = readFileSync(join(repoRoot, file), 'utf8')
    const start = text.indexOf('function fingerprint(bytes) {')
    const end = text.indexOf('\n}\n', start)
    expect(start, `${file}: the fingerprint function`).toBeGreaterThan(-1)
    expect(end, `${file}: the end of the fingerprint function`).toBeGreaterThan(start)
    const source = text.slice(start, end + 2)
    return new Function('createHash', 'Buffer', 'TextDecoder', 'TypeError', `${source}\nreturn fingerprint`)(
      createHash,
      Buffer,
      TextDecoder,
      TypeError,
    )
  }
  const docs = ['docs/sdk-node.md', 'docs/sdk-node.zh-TW.md']

  it.each([
    ['UTF-8 with a BOM', [0xef, 0xbb, 0xbf, ...Buffer.from('hello\n')], '42c1e65b2c948bb754efb6ac171319d6e97ecb3d9afd4f20bd91b3ded25183c0'],
    ['text with CRLF line endings', [...Buffer.from('line one\r\nline two\r\n')], 'e9024f1a07d29d52ad3aa5e1a18e94db1f3a9fd32b89e39d47c472cd99071e13'],
    ['bytes that are not UTF-8', [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0xff, 0x00], 'dbe1f5fa9495a8b8cfbc43377e7436cd26c273696b8807d3737633994c9760d2'],
  ])('gives the engine value for %s', (_, bytes, want) => {
    for (const file of docs) expect(fingerprintOf(file)(Uint8Array.from(bytes)), file).toBe(want)
  })

  it('refuses a value that is not the bytes of a file, and does not hash it as raw bytes', () => {
    for (const file of docs) expect(() => fingerprintOf(file)('line one\r\n' as never), file).toThrow(TypeError)
  })
})

// user-documentation「SDK 文件說明伺服端匯入、釋放認領的掛鉤與蓋章指紋」: the release hook of
// docs/sdk-node (both languages), taken from the docs and run as it is, for each row of the
// Example「釋放範例對各種情況的結果」.
describe('the release hook of the SDK docs', () => {
  const CAROL = { id: 'u_3', displayName: 'Carol' }
  const HEAD = "async function beforeCommand({ identity, command, params }, { read }) {\n  if (command !== 'claim-release') return"
  type Hook = (info: unknown, context: unknown) => Promise<unknown>

  /** The release hook of `file`, from its declaration to its closing brace. */
  function sourceOf(file: string): string {
    const text = readFileSync(join(repoRoot, file), 'utf8')
    const start = text.indexOf(HEAD)
    const end = text.indexOf('\n}\n', start)
    expect(start, `${file}: the release hook as a function declaration`).toBeGreaterThan(-1)
    expect(end, `${file}: the end of the release hook`).toBeGreaterThan(start)
    return text.slice(start, end + 2)
  }

  /**
   * A host whose `demo` Alice claimed, with the release hook of `file` and an
   * `isAdmin` that knows Carol. While `failReads` is set, every store read the
   * hook makes throws.
   */
  async function claimedHost(file: string, failReads = false) {
    const port = portWithDemo()
    const isAdmin = async (identity: { id: string }) => identity.id === CAROL.id
    const hook = new Function('isAdmin', `${sourceOf(file)}\nreturn beforeCommand`)(isAdmin) as Hook
    let failing = false
    const store = {
      ...port.store,
      read: (scope: string, keys: string[]) => {
        if (failing) throw new Error('the store is down')
        return port.store.read(scope, keys)
      },
    }
    const host = createHost({
      store,
      hooks: {
        beforeCommand: async (info, context) => {
          failing = failReads
          try {
            return (await hook(info, context)) as never
          } finally {
            failing = false
          }
        },
      },
    })
    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['claim', 'demo'] })
    const release = (identity: typeof ALICE, name = 'demo') =>
      host.dispatch({ identity, scope: 's1', argv: ['claim', name, '--release', '--json'] })
    return { port, release }
  }

  const docs = ['docs/sdk-node.md', 'docs/sdk-node.zh-TW.md']

  it.each(docs)('lets the holder and an admin release, in %s', async (file) => {
    const released = { change: 'demo', released: true, previousHolder: 'Alice' }
    expect(await (await claimedHost(file)).release(ALICE)).toEqual(released)
    expect(await (await claimedHost(file)).release(CAROL)).toEqual(released)
  })

  it.each(docs)('refuses anyone else with the reason of the example, in %s', async (file) => {
    const reason = /reason: '([^']+)'/.exec(sourceOf(file))?.[1]
    const err = await rejection((await claimedHost(file)).release(BOB))
    expect([err.code, err.message]).toEqual(['refused', reason])
  })

  it.each(docs)('lets the release report a change that does not exist, in %s', async (file) => {
    const err = await rejection((await claimedHost(file)).release(BOB, 'ghost'))
    expect(err.code).toBe('not_found')
  })

  it.each(docs)('does not release when its read fails, in %s', async (file) => {
    const { port, release } = await claimedHost(file, true)
    const commits = port.calls.commit

    const err = await rejection(release(BOB))

    // The hook failed on the read: a refusal would mean the read error never happened.
    expect(err.code).toBe('internal')
    expect(port.calls.commit).toBe(commits)
    expect(port.doc('s1', 'changes/demo/.meta.yaml')?.content).toContain('claimed_by: Alice\n')
  })
})

// archived-list-and-detail-reads：宿主畫面要的五項資料都經 host.dispatch 讀得到。
describe('the reads a host screen needs, through host.dispatch', () => {
  const STAMPS =
    'reviewed_at: 2026-11-20\nreviewed_tasks_total: 3\nreviewed_scope:\n  - path: src/a.rs\n    hash: 0f9c\n' +
    'verified_at: 2026-11-21\nverified_tasks_total: 3\nverified_scope:\n  - path: src/a.rs\n    hash: 0f9c\n'
  const TWO_ROUNDS = '# Review — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n\n## Round 2\n\n**Scope**: src/a.rs\n'
  // archived-list-why-excerpt：已封存變更的提案 Why 第一行。
  const ARCHIVED_WHY = '看板搜尋列缺席，跨卡找東西只能逐欄翻。'

  function portWithRecords() {
    const port = memoryPort()
    port.seed('s1', {
      'changes/demo/.meta.yaml': 'schema: spec-driven\ncreated_by: Ann <ann@example.com>\nfrom_discussion: two\n',
      'changes/demo/proposal.md': PROPOSAL,
      'changes/demo/tasks.md': OPEN_TASKS,
      'changes/demo/review.md': TWO_ROUNDS,
      'archive/changes/2026-11-22-add-two/.meta.yaml': `schema: spec-driven\ncreated_by: Ann <ann@example.com>\nfrom_discussion: two\n${STAMPS}`,
      'archive/changes/2026-11-22-add-two/tasks.md': '- [x] 1.1 a\n- [x] 1.2 b\n- [x] 1.3 c\n',
      'archive/changes/2026-11-22-add-two/proposal.md': `## Why\n\n${ARCHIVED_WHY}\n\n## What Changes\n\n- 加搜尋列。\n`,
      'archive/changes/2026-11-22-add-two/specs/auth/spec.md': '## ADDED Requirements\n',
      'archive/changes/2026-11-10-old-one/.meta.yaml': META,
      'discussions/two.md': '---\ntopic: Two\nslug: two\nstatus: promoted\npromoted_to: demo, add-two\ncreated: 2026-11-01\n---\n',
      'discussions/idea.md': '---\ntopic: Idea\nslug: idea\nstatus: open\ncreated: 2026-11-02\n---\n',
      'config.yaml': CONFIG,
    })
    return port
  }

  it('lists the archived changes, newest first', async () => {
    const port = portWithRecords()
    const asked: { command: string; archived: unknown }[] = []
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: (info) => {
          asked.push({ command: info.command, archived: info.params.archived })
          return { allow: true }
        },
      },
    })
    const before = { ...port.calls }
    const listed = (await host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--archived', '--json'] })) as {
      archived: Record<string, unknown>[]
    }
    // The hook sees the `list` command with `archived` set.
    expect(asked).toEqual([{ command: 'list', archived: true }])
    // The proposal comes in the one read the list had.
    expect([port.calls.list - before.list, port.calls.read - before.read]).toEqual([1, 1])
    // The item with a proposal has the why line as a string; the item with no proposal has no key.
    expect(typeof listed.archived[0].whyExcerpt).toBe('string')
    expect(listed.archived[1]).not.toHaveProperty('whyExcerpt')
    expect(listed).toEqual({
      archived: [
        {
          datedName: '2026-11-22-add-two',
          date: '2026-11-22',
          name: 'add-two',
          reviewOutcome: 'stamped',
          verifyOutcome: 'stamped',
          tasksTotal: 3,
          tasksDone: 3,
          createdBy: 'Ann <ann@example.com>',
          fromDiscussions: ['two'],
          deltaCapabilities: ['auth'],
          whyExcerpt: ARCHIVED_WHY,
        },
        { datedName: '2026-11-10-old-one', date: '2026-11-10', name: 'old-one', reviewOutcome: 'none', verifyOutcome: 'none' },
      ],
    })
    expect(port.calls.commit).toBe(0)
  })

  it('reads the proposals of three archived changes in the one read of the list', async () => {
    // verb-contract「已封存變更清單的說明那一行」Scenario「宿主套件對儲存的呼叫數不變」。
    const port = memoryPort()
    const names = ['2026-11-03-c', '2026-11-02-b', '2026-11-01-a']
    port.seed(
      's1',
      Object.fromEntries(
        names.flatMap((name) => [
          [`archive/changes/${name}/.meta.yaml`, META],
          [`archive/changes/${name}/proposal.md`, `## Why\n\n${name} 的理由。\n`],
        ]),
      ),
    )
    const asked: { command: string; archived: unknown }[] = []
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: (info) => {
          asked.push({ command: info.command, archived: info.params.archived })
          return { allow: true }
        },
      },
    })
    const before = { ...port.calls }
    const listed = (await host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--archived', '--json'] })) as {
      archived: Record<string, unknown>[]
    }
    expect(listed.archived.map((item) => item.whyExcerpt)).toEqual(names.map((name) => `${name} 的理由。`))
    expect([port.calls.list - before.list, port.calls.read - before.read, port.calls.commit - before.commit]).toEqual([1, 1, 0])
    expect(asked).toEqual([{ command: 'list', archived: true }])
  })

  it('gives the creator, the source discussions and the rounds of an open station with --detail', async () => {
    const host = createHost({ store: portWithRecords().store })
    const listed = (await host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json', '--detail'] })) as {
      changes: Record<string, unknown>[]
    }
    const demo = listed.changes.find((c) => c.name === 'demo')!
    expect(demo.createdBy).toBe('Ann <ann@example.com>')
    expect(demo.fromDiscussions).toEqual(['two'])
    expect(demo.review).toEqual({ state: 'inProgress', rounds: 2 })
    const plain = (await host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] })) as {
      changes: Record<string, unknown>[]
    }
    expect(Object.keys(plain.changes[0])).not.toContain('createdBy')
  })

  it('gives the changes a discussion was promoted to', async () => {
    const host = createHost({ store: portWithRecords().store })
    const listed = (await host.dispatch({ identity: ALICE, scope: 's1', argv: ['discuss', 'list', '--json'] })) as {
      discussions: Record<string, unknown>[]
    }
    expect(listed.discussions.find((d) => d.slug === 'two')!.promotedTo).toEqual(['demo', 'add-two'])
    expect(Object.keys(listed.discussions.find((d) => d.slug === 'idea')!)).not.toContain('promotedTo')
  })

  it('refuses --archived without --json, and beside --detail, with invalid_argv', async () => {
    const port = portWithRecords()
    const host = createHost({ store: port.store })
    const before = totalCalls(port)
    for (const argv of [
      ['list', '--archived'],
      ['list', '--archived', '--json', '--detail'],
    ]) {
      const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv }))
      expect(err.code, argv.join(' ')).toBe('invalid_argv')
    }
    expect(totalCalls(port)).toBe(before)
  })
})

// discussion-docs「以 set-cut 動詞改寫結論一刀的變更名稱」: the verb runs in a host
// with no local spec files, and asks beforeCommand first.
describe('discuss set-cut through host.dispatch', () => {
  const RECORD =
    '---\nslug: talk-a\nstatus: promoted\npromoted_to: b\ncreated: 2026-11-10\n---\n\n# Discussion: talk\n\n' +
    '## Context\n\nx\n\n## Rounds\n\n## Conclusion\n\n**Decision**: 分刀。\n\n- **cut 1 `a`**: 第一刀\n- **cut 3 `name-a`**: 第三刀\n'

  it('rewrites the cut line, returns the six keys, and asks beforeCommand under discuss-set-cut', async () => {
    const port = memoryPort()
    port.seed('s1', { 'discussions/talk-a.md': RECORD })
    const asked: { command: string; params: unknown }[] = []
    const events: { command: string; names: string[] }[] = []
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: ({ command, params }) => {
          asked.push({ command, params })
          return undefined
        },
        afterCommit: (info) => {
          events.push({ command: info.command, names: info.events.map((e) => e.name) })
        },
      },
    })
    const commits = port.calls.commit

    const set = await host.dispatch({
      identity: ALICE,
      scope: 's1',
      argv: ['discuss', 'set-cut', 'talk-a', 'cut 3', 'b', 'c', '--json'],
    })

    expect(set).toEqual({
      slug: 'talk-a',
      cut: 'cut 3',
      changes: ['b', 'c'],
      previousChanges: ['name-a'],
      unpromoted: ['c'],
      changed: true,
    })
    expect(port.doc('s1', 'discussions/talk-a.md')?.content).toBe(
      RECORD.replace('**cut 3 `name-a`**', '**cut 3 `b` `c`**'),
    )
    expect(port.calls.commit).toBe(commits + 1)
    expect(asked).toEqual([
      { command: 'discuss-set-cut', params: { slug: 'talk-a', cut: 'cut 3', changes: ['b', 'c'] } },
    ])
    await vi.waitFor(() => expect(events).toEqual([{ command: 'discuss-set-cut', names: ['discussion-cut-set'] }]))
  })

  // Scenario「remote 模式與宿主套件同語意」的宿主這一邊，用情境的名單 b、c、d。這個動詞有
  // `--json` 形式，所以 dispatch 帶不帶 `--json` 都回同一個物件（宿主沒有人眼輸出）。
  it('returns the same object without --json, for the scenario\u2019s list', async () => {
    const port = memoryPort()
    port.seed('s1', { 'discussions/talk-a.md': RECORD })
    const host = createHost({ store: port.store })

    const set = await host.dispatch({
      identity: ALICE,
      scope: 's1',
      argv: ['discuss', 'set-cut', 'talk-a', 'cut 3', 'b', 'c', 'd'],
    })

    expect(set).toEqual({
      slug: 'talk-a',
      cut: 'cut 3',
      changes: ['b', 'c', 'd'],
      previousChanges: ['name-a'],
      unpromoted: ['c', 'd'],
      changed: true,
    })
    expect(port.doc('s1', 'discussions/talk-a.md')?.content).toBe(
      RECORD.replace('**cut 3 `name-a`**', '**cut 3 `b` `c` `d`**'),
    )
  })

  it('refuses a cut that is not there and writes nothing', async () => {
    const port = memoryPort()
    port.seed('s1', { 'discussions/talk-a.md': RECORD })
    const host = createHost({ store: port.store })
    const commits = port.calls.commit

    const err = await rejection(
      host.dispatch({ identity: ALICE, scope: 's1', argv: ['discuss', 'set-cut', 'talk-a', 'cut 9', 'b'] }),
    )

    expect(err.code).toBe('not_found')
    expect(err.message).toContain('cut 1, cut 3')
    expect(port.doc('s1', 'discussions/talk-a.md')?.content).toBe(RECORD)
    expect(port.calls.commit).toBe(commits)
  })
})

// node-sdk「beforeCommand 放行時回傳 fields」.
describe('the fields of a beforeCommand allow', () => {
  type Archived = { name: string; datedName: string; fields?: Record<string, string> }

  async function archivedDemo(host: ReturnType<typeof createHost>) {
    const { archived } = (await host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--archived', '--json'] })) as {
      archived: Archived[]
    }
    return archived.find((entry) => entry.name === 'demo')
  }

  it('writes the fields an archive allow gives, and list --archived --json reads them back', async () => {
    const host = createHost({
      store: portWithDemo(DONE_TASKS).store,
      reservedFieldPrefixes: ['host.'],
      hooks: {
        beforeCommand: (info) =>
          info.command === 'archive' ? { allow: true, fields: { 'host.archive-basis': 'fingerprint' } } : undefined,
      },
    })
    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['archive', 'demo'] })
    expect((await archivedDemo(host))?.fields).toEqual({ 'host.archive-basis': 'fingerprint' })
  })

  it('ends the call as internal and archives nothing when the fields are not strings or break the rules', async () => {
    for (const fields of [{ n: 1 }, null, ['x'], { 'Bad Key': 'x' }]) {
      const port = portWithDemo(DONE_TASKS)
      const host = createHost({
        store: port.store,
        hooks: { beforeCommand: (info) => (info.command === 'archive' ? ({ allow: true, fields } as never) : undefined) },
      })
      const commits = port.calls.commit
      const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['archive', 'demo'] }))
      expect(err.code, JSON.stringify(fields)).toBe('internal')
      expect(err.message, JSON.stringify(fields)).toMatch(/^beforeCommand: fields/)
      expect(port.calls.commit, JSON.stringify(fields)).toBe(commits)
      expect(port.doc('s1', 'changes/demo/.meta.yaml')?.content, JSON.stringify(fields)).toBe(META)
    }
  })

  it('refuses the archive of a change that cannot take the fields, and archives nothing', async () => {
    // Scenario「變更容不下欄位」：欄位合規則，變更已經有 32 個鍵。
    const full = `${META}fields:\n${Array.from({ length: 32 }, (_, i) => `  k${String(i).padStart(2, '0')}: "v"\n`).join('')}`
    const port = portWithDemo(DONE_TASKS)
    port.seed('s1', { 'changes/demo/.meta.yaml': full })
    const host = createHost({
      store: port.store,
      hooks: {
        beforeCommand: (info) =>
          info.command === 'archive' ? { allow: true, fields: { 'host.archive-basis': 'commit' } } : undefined,
      },
    })
    const commits = port.calls.commit
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['archive', 'demo'] }))
    expect(err.code).toBe('refused')
    expect(err.message).toContain("'demo'")
    expect(err.message).toContain('at most 32')
    expect(port.calls.commit).toBe(commits)
    expect(port.doc('s1', 'changes/demo/.meta.yaml')?.content).toBe(full)
  })

  it('keeps the three answers it had', async () => {
    for (const answer of [undefined, { allow: true as const }, { allow: true as const, fields: {} }]) {
      const port = portWithDemo(DONE_TASKS)
      const host = createHost({ store: port.store, hooks: { beforeCommand: () => answer } })
      await host.dispatch({ identity: ALICE, scope: 's1', argv: ['archive', 'demo'] })
      const datedName = (await archivedDemo(host))!.datedName
      expect(port.doc('s1', `archive/changes/${datedName}/.meta.yaml`)?.content).toMatch(
        /^schema: spec-driven\narchived_at: [^\n]+\narchived_by: Alice\n$/,
      )
    }
    const host = createHost({
      store: portWithDemo(DONE_TASKS).store,
      hooks: { beforeCommand: () => ({ allow: false, reason: '還沒合併' }) },
    })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['archive', 'demo'] }))
    expect([err.code, err.message]).toEqual(['refused', '還沒合併'])
  })

  it('ignores the fields of an allow for every other command', async () => {
    const port = memoryPort()
    const host = createHost({
      store: port.store,
      hooks: { beforeCommand: () => ({ allow: true, fields: { 'host.seen': '1' } }) },
    })
    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['new', 'change', 'add-x'] })
    const shown = (await host.dispatch({ identity: ALICE, scope: 's1', argv: ['show', 'add-x', '--json'] })) as {
      fields?: Record<string, string>
    }
    expect(shown.fields).toBeUndefined()
    expect(port.doc('s1', 'changes/add-x/.meta.yaml')?.content).not.toContain('host.seen')
  })

  it('checks the shape of the fields for every command, null included', async () => {
    const port = portWithDemo()
    const host = createHost({ store: port.store, hooks: { beforeCommand: () => ({ allow: true, fields: null }) as never } })
    const err = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] }))
    expect(err.code).toBe('internal')
    expect(err.message).toMatch(/^beforeCommand: fields/)
  })
})
