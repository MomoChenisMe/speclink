// dispatch 的輸入輸出契約（spec: 壞工作流設定經 dispatch 拒絕 / CLI 與 dispatch
// 的錯誤分類一致）：錯誤碼出自引擎命令層的封閉註冊表，message 與 CLI 訊息相同。
import { execFileSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, utimesSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { describe, expect, it, vi } from 'vitest'

import { createEngine, createHost } from '../index.js'
import { BAD_CONFIG, cliBin, cliJson, cliRun, fsEngine, makeFsFixture, projectFiles, rejection } from './helpers'
import { memoryPort } from './memory-port'

/**
 * A value an inline snapshot can hold on every machine: the fixture root reads
 * `<root>` (a path under it gets forward slashes), and `modifiedAt` — the file
 * times of the fixture — reads `<time>`.
 */
function stable(value: unknown, root: string): unknown {
  const forms = [root, root.split('\\').join('/')]
  const text = (raw: string) => {
    const out = forms.reduce((all, form) => all.split(form).join('<root>'), raw)
    return out === raw ? raw : out.split('\\').join('/')
  }
  return JSON.parse(JSON.stringify(value), (key, v) =>
    key === 'modifiedAt' ? '<time>' : typeof v === 'string' ? text(v) : v,
  )
}

describe('dispatch config fail-closed (invalid_config)', () => {
  /** The fs fixture with a workflow config that is not YAML. */
  const brokenConfigFixture = () => {
    const root = makeFsFixture()
    writeFileSync(join(root, 'speclink', 'config.yaml'), BAD_CONFIG)
    return root
  }

  // spec node-sdk「壞工作流設定經 dispatch 拒絕」
  it('a broken workflow-config text rejects new change with code invalid_config', async () => {
    const root = brokenConfigFixture()
    const before = projectFiles(root)
    const engine = fsEngine(root)
    const err = await rejection(engine.dispatch(['new', 'change', 'demo']))
    expect(err.code).toBe('invalid_config')
    expect(err.message).toContain('speclink/config.yaml')
    expect(err.message).toContain('invalid')
    // Fail-closed: the default-schema path must NOT have created the change.
    expect(projectFiles(root)).toEqual(before)
    const list = (await engine.dispatch(['list', '--sort', 'name', '--json'])) as {
      changes: Array<{ name: string }>
    }
    expect(list.changes.map((c) => c.name)).not.toContain('demo')
  })

  it('an explicit --schema bypasses the workflow-config read and still works', async () => {
    // The config document is only consulted for the DEFAULT schema — an
    // explicit name never reads it, so a broken file cannot block this path.
    const result = (await fsEngine(brokenConfigFixture()).dispatch([
      'new',
      'change',
      'demo-explicit',
      '--schema',
      'spec-driven',
    ])) as { output: string }
    expect(result.output).toContain('Created change: demo-explicit')
  })
})

describe('dispatch error classification matches the CLI', () => {
  it('status of a missing change rejects with not_found and the CLI message text', async () => {
    const err = await rejection(fsEngine().dispatch(['status', '--change', 'ghost', '--json']))
    expect(err.code).toBe('not_found')
    expect(err.message).toBe("Change 'ghost' not found.")
  })

  // spec node-sdk「錯誤以語義化例外傳遞」：claim 和 CLI 在本機專案一樣被拒絕。
  it('claim on a local project rejects with the CLI refusal and writes nothing', async () => {
    const root = makeFsFixture()
    const before = projectFiles(root)
    const engine = fsEngine(root)
    for (const name of ['alpha', 'x']) {
      const err = await rejection(engine.dispatch(['claim', name]))
      expect(err.message).toBe('claim requires a remote store — this project uses the local fs store')
      expect(err.code).toBe('error')
      const run = cliRun(root, ['claim', name])
      expect(run.code).not.toBe(0)
      expect(run.stderr.trim()).toBe(`Error: ${err.message}`)
    }
    expect(projectFiles(root)).toEqual(before)
  })
})

describe('dispatch change-metadata fail-closed (invalid_config)', () => {
  const brokenFixture = () => {
    const root = makeFsFixture()
    writeFileSync(
      join(root, 'speclink', 'changes', 'alpha', '.meta.yaml'),
      ': : :\n\t bad yaml [unclosed\n',
    )
    return root
  }

  it('status of a corrupt-meta change rejects with invalid_config and the CLI message text', async () => {
    const root = brokenFixture()
    const engine = fsEngine(root)
    const err = await rejection(engine.dispatch(['status', '--change', 'alpha', '--json']))
    expect(err.code).toBe('invalid_config')
    expect(err.message).toContain('invalid speclink/changes/alpha/.meta.yaml: ')
    // 與 CLI 訊息文字相同：CLI stderr 為 `Error: <message>`。
    let cliStderr = ''
    try {
      execFileSync(cliBin, ['status', '--change', 'alpha'], {
        cwd: root,
        encoding: 'utf8',
        stdio: 'pipe',
      })
      expect.unreachable('CLI must exit non-zero on corrupt meta')
    } catch (e) {
      cliStderr = (e as { stderr?: string }).stderr ?? ''
    }
    expect(cliStderr.trim()).toBe(`Error: ${err.message}`)
  })

  it('list marks the corrupt item with metaError and keeps valid items clean', async () => {
    const engine = fsEngine(brokenFixture())
    const list = (await engine.dispatch(['list', '--sort', 'name', '--json'])) as {
      changes: Array<Record<string, unknown>>
    }
    expect(list.changes.map((c) => c.name)).toEqual(['alpha', 'beta'])
    const broken = list.changes.find((c) => c.name === 'alpha')!
    expect(typeof broken.metaError).toBe('string')
    expect((broken.metaError as string).length).toBeGreaterThan(0)
    const good = list.changes.find((c) => c.name === 'beta')!
    expect('metaError' in good).toBe(false)
  })
})

describe('fs form honors an explicit spec_dir in .speclink.yaml', () => {
  it('reads the folder .speclink.yaml names when specDir is not given', async () => {
    const root = mkdtempSync(join(tmpdir(), 'speclink-node-specdir-'))
    try {
      writeFileSync(join(root, '.speclink.yaml'), 'spec_dir: docs/specs\n')
      const change = join(root, 'docs', 'specs', 'changes', 'gamma')
      mkdirSync(change, { recursive: true })
      writeFileSync(join(change, '.meta.yaml'), 'schema: spec-driven\n')
      const engine = fsEngine(root)
      const list = (await engine.dispatch(['list', '--json'])) as { changes: Array<{ name: string }> }
      expect(list.changes.map((c) => c.name)).toEqual(['gamma'])
    } finally {
      rmSync(root, { recursive: true, force: true })
    }
  })
})

// dispatch 的 argv 由與 CLI 共用的動詞解析處理（spec node-sdk「dispatch 的輸入輸出
// 契約」）：接受與拒絕和 CLI 相同，錯誤文字取自 CLI 的 stderr（不含 ANSI 色碼）。
describe('dispatch argv goes through the parsing the CLI uses', () => {
  it('an unknown flag rejects with invalid_argv and the CLI error text', async () => {
    const root = makeFsFixture()
    const engine = fsEngine(root)
    const err = await rejection(engine.dispatch(['list', '--no-such-flag']))
    expect(err.code).toBe('invalid_argv')
    const run = cliRun(root, ['list', '--no-such-flag'])
    expect(run.code).not.toBe(0)
    expect(err.message).toBe(run.stderr.trimEnd())
    expect(err.message).not.toContain('\u001b')
  })

  it('extra positionals reject with invalid_argv, as in the CLI', async () => {
    const root = makeFsFixture()
    const engine = fsEngine(root)
    const err = await rejection(engine.dispatch(['status', 'extra-one', 'extra-two']))
    expect(err.code).toBe('invalid_argv')
    const run = cliRun(root, ['status', 'extra-one', 'extra-two'])
    expect(run.code).not.toBe(0)
    expect(err.message).toBe(run.stderr.trimEnd())
  })

  it('--sort=name reads the same as --sort name', async () => {
    const root = makeFsFixture()
    // beta is the newest change, so the default (modified) order differs from name order.
    const later = new Date(Date.now() + 60_000)
    for (const f of ['.meta.yaml', 'proposal.md', 'tasks.md']) {
      utimesSync(join(root, 'speclink', 'changes', 'beta', f), later, later)
    }
    const engine = fsEngine(root)
    const names = (v: unknown) => (v as { changes: Array<{ name: string }> }).changes.map((c) => c.name)
    expect(names(await engine.dispatch(['list']))).toEqual(['beta', 'alpha'])
    const spaced = await engine.dispatch(['list', '--sort', 'name'])
    expect(names(spaced)).toEqual(['alpha', 'beta'])
    expect(await engine.dispatch(['list', '--sort=name'])).toEqual(spaced)
  })

  it('--json does not change the returned shape', async () => {
    const engine = fsEngine()
    expect(await engine.dispatch(['list', '--json'])).toEqual(await engine.dispatch(['list']))
  })

  // spec node-sdk「dispatch 的說明文字請求」
  it('--help resolves to { output } with the CLI help text', async () => {
    const root = makeFsFixture()
    const engine = fsEngine(root)
    const result = (await engine.dispatch(['list', '--help'])) as Record<string, unknown>
    expect(Object.keys(result)).toEqual(['output'])
    const run = cliRun(root, ['list', '--help'])
    expect(run.code).toBe(0)
    expect(result.output).toBe(run.stdout.trimEnd())
    expect(result.output).not.toContain('\u001b')
  })

  // spec node-sdk「CLI 的 --help 不變」「CLI 的 usage 行不變」：說明照舊印到 stdout、
  // exit code 0、stderr 是空的，usage 行照舊寫 [OPTIONS]。
  it('the CLI still prints its help to stdout, with [OPTIONS] in the usage line', () => {
    const root = makeFsFixture()
    const show = cliRun(root, ['show', '--help'])
    expect(show).toMatchObject({ code: 0, stderr: '' })
    expect(show.stdout.startsWith('Show change or spec content')).toBe(true)
    const list = cliRun(root, ['list', '--help'])
    expect(list).toMatchObject({ code: 0, stderr: '' })
    expect(list.stdout).toContain('Usage: speclink list [OPTIONS]\n')
  })

  // spec node-sdk「要求說明文字的幾種寫法」，Example「寫法與結果」逐列。
  it('answers each way of asking for help as the spec example table says', async () => {
    const root = makeFsFixture()
    const engine = fsEngine(root)
    const output = async (argv: string[]) => {
      const result = (await engine.dispatch(argv)) as Record<string, unknown>
      expect(Object.keys(result), argv.join(' ')).toEqual(['output'])
      return result.output as string
    }
    // A verb or a family it names: the CLI's stdout for the same argv.
    const likeCli = async (argv: string[]) => {
      const text = await output(argv)
      expect(text, argv.join(' ')).toBe(cliRun(root, argv).stdout.trimEnd())
      return text
    }

    const show = await likeCli(['show', '--help'])
    expect(show.startsWith('Show change or spec content')).toBe(true)
    expect(await likeCli(['show', '-h'])).toBe(show)
    expect((await likeCli(['help', 'show'])).startsWith('Show change or spec content')).toBe(true)
    expect(await likeCli(['discuss', '--help'])).toContain('Usage: speclink discuss [OPTIONS] <COMMAND>')

    const top = await output(['--help'])
    expect(top.startsWith('Usage: speclink [OPTIONS] <COMMAND>')).toBe(true)
    expect(top).toMatch(/^ {2}list\s/m)
    expect(top).toMatch(/^ {2}discuss\s/m)
    expect(top).not.toMatch(/^ {2}init\s/m)

    // The other ways the requirement names, which the table has no row for.
    expect(await output(['-h'])).toBe(top)
    expect(await output(['help'])).toBe(top)
    expect(await likeCli(['discuss', 'help', 'show'])).toContain('Usage: speclink discuss show')

    expect(await engine.dispatch(['show', '--help', '--json'])).toEqual(await engine.dispatch(['show', '--help']))

    for (const argv of [['discuss'], ['list', '--no-such-flag'], ['--version']]) {
      const err = await rejection(engine.dispatch(argv))
      expect(err.code, argv.join(' ')).toBe('invalid_argv')
    }
    expect(cliRun(root, ['discuss']).code).toBe(2)
  })

  // spec node-sdk「寫入動詞帶 --help 不寫入」
  it('a writing verb with --help writes nothing', async () => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-node-help-')))
    try {
      mkdirSync(join(root, 'speclink', 'changes'), { recursive: true })
      const engine = fsEngine(root)
      const result = (await engine.dispatch(['new', 'change', 'demo', '--help'], { stdin: '內容' })) as {
        output: string
      }
      expect(Object.keys(result)).toEqual(['output'])
      expect(result.output).toContain('Usage: speclink new change [OPTIONS] <NAME>')
      const list = (await engine.dispatch(['list', '--json'])) as { changes: unknown[] }
      expect(list.changes).toEqual([])
    } finally {
      rmSync(root, { recursive: true, force: true })
    }
  })

  it('a verb that needs a checkout fails as the CLI does, not for its kind', async () => {
    const root = makeFsFixture()
    const err = await rejection(fsEngine(root).dispatch(['drift', 'add-x']))
    expect(err.code).toBe('not_found')
    expect(cliRun(root, ['drift', 'add-x']).stderr).toBe(`Error: ${err.message}\n`)
  })

  // spec node-sdk「createEngine 印出技能原稿」
  describe('instructions --skill', () => {
    /** An engine whose `send` fails, and whose folder has no project. */
    const offline = () => {
      const send = vi.fn(() => {
        throw new Error('no network')
      })
      return { engine: createEngine({ store: { type: 'remote', root: tmpdir(), project: 'acme', send } }), send }
    }

    it.each(['tdd', 'audit'])('gives the text of %s as the CLI prints it, for specs in a folder and on a Server', async (name) => {
      const root = makeFsFixture()
      const before = projectFiles(root)
      const { stdout, code } = cliRun(root, ['instructions', '--skill', name])
      expect([code, stdout.length > 1000]).toEqual([0, true])
      const { engine, send } = offline()
      for (const each of [fsEngine(root), engine]) {
        expect(await each.dispatch(['instructions', '--skill', name])).toEqual({ output: stdout })
      }
      expect(send).not.toHaveBeenCalled()
      expect(projectFiles(root)).toEqual(before)
    })

    it('reads no specs: a workflow config that is broken does not matter', async () => {
      const root = makeFsFixture()
      writeFileSync(join(root, 'speclink', 'config.yaml'), BAD_CONFIG)
      expect(await fsEngine(root).dispatch(['instructions', '--skill', 'tdd'])).toHaveProperty('output')
    })

    it('a name that is no skill is not_found, in the words of the CLI', async () => {
      const root = makeFsFixture()
      const argv = ['instructions', '--skill', 'no-such-skill']
      for (const engine of [fsEngine(root), offline().engine]) {
        const err = await rejection(engine.dispatch(argv))
        expect(err.code).toBe('not_found')
        expect(cliRun(root, argv).stderr).toBe(`Error: ${err.message}\n`)
      }
    })

    it('host.dispatch still refuses it', async () => {
      const host = createHost({ store: memoryPort().store })
      const call = { identity: { id: 'u1', displayName: 'Alice' }, scope: 's1', argv: ['instructions', '--skill', 'tdd'] }
      const err = await rejection(host.dispatch(call))
      expect([err.code, err.message]).toEqual(['invalid_argv', expect.stringMatching(/instructions --skill.*built into the CLI/)])
    })
  })

  // spec node-sdk「給了 stdin 卻沒帶 --stdin」
  it('stdin without --stdin rejects a verb that reads stdin only when flagged', async () => {
    const root = makeFsFixture()
    const before = projectFiles(root)
    const err = await rejection(
      fsEngine(root).dispatch(['new', 'artifact', 'proposal', '--change', 'beta'], { stdin: '## Why\n' }),
    )
    expect(err.code).toBe('invalid_argv')
    expect(err.message).toMatch(/--stdin/)
    expect(projectFiles(root)).toEqual(before)
  })

  // spec node-sdk「蓋章的 --stdin 只有 dispatch 接受」
  it('stamp --stdin is accepted by dispatch and rejected by the CLI', async () => {
    const scopeFile = 'crates/b/src/util.rs'
    const stampedRoot = makeFsFixture()
    const engine = fsEngine(stampedRoot)
    await engine.dispatch(['review', 'add-round', 'beta', '--stdin'], {
      stdin: `**Scope**: ${scopeFile}\n\n- [SUGGESTION] ${scopeFile} — rename helper\n`,
    })
    const stamped = await engine.dispatch(['review', 'stamp', 'beta', '--stdin'], {
      stdin: JSON.stringify({ scope: [{ path: scopeFile, hash: '0f9c' }] }),
    })
    expect(stamped).toEqual({ change: 'beta' })
    expect(readFileSync(join(stampedRoot, 'speclink', 'changes', 'beta', '.meta.yaml'), 'utf8')).toContain('reviewed_at:')

    const root = makeFsFixture()
    const meta = join(root, 'speclink', 'changes', 'beta', '.meta.yaml')
    const before = readFileSync(meta, 'utf8')
    const run = cliRun(root, ['review', 'stamp', 'beta', '--stdin'])
    expect(run.code).toBe(2)
    expect(run.stderr).toMatch(/unexpected argument '--stdin'/)
    expect(readFileSync(meta, 'utf8')).toBe(before)
  })

  // spec command-runtime「動詞文字的解析只有一份」的兩個情境，argv 逐字照抄 spec。
  it('speclink list --sort name --json and dispatch list --sort name give the same changes', async () => {
    const root = makeFsFixture()
    const engine = fsEngine(root)
    const names = (v: unknown) => (v as { changes: Array<{ name: string }> }).changes.map((c) => c.name)
    const run = cliRun(root, ['list', '--sort', 'name', '--json'])
    expect(run.code).toBe(0)
    expect(names(await engine.dispatch(['list', '--sort', 'name']))).toEqual(names(JSON.parse(run.stdout)))
  })

  it('status --no-such-flag rejects in both entries with the same text', async () => {
    const root = makeFsFixture()
    const engine = fsEngine(root)
    const err = await rejection(engine.dispatch(['status', '--no-such-flag']))
    expect(err.code).toBe('invalid_argv')
    const run = cliRun(root, ['status', '--no-such-flag'])
    expect(run.code).not.toBe(0)
    expect(err.message).toBe(run.stderr.trimEnd())
    expect(err.message).not.toContain('\u001b')
  })
})

// dispatch 涵蓋全部有引擎命令的動詞（spec node-sdk「dispatch 的輸入輸出契約」、
// command-runtime「動詞的輸出只有一份」）：回傳內容和 CLI 出自同一份輸出定義。
describe('dispatch covers every verb that has an engine command', () => {
  /** The fs fixture plus a change named `demo`, the name the spec scenarios use. */
  function demoFixture(): string {
    const root = makeFsFixture()
    const demo = join(root, 'speclink', 'changes', 'demo')
    mkdirSync(join(demo, 'specs', 'user-auth'), { recursive: true })
    writeFileSync(join(demo, '.meta.yaml'), 'schema: spec-driven\ncreated: "2026-07-03"\ncreated_by: tester\n')
    writeFileSync(join(demo, 'proposal.md'), '## Why\n\nA demo change for the dispatch tests.\n')
    writeFileSync(join(demo, 'tasks.md'), '## 1. Work\n\n- [ ] 1.1 First task\n- [ ] 1.2 Second task\n')
    writeFileSync(
      join(demo, 'specs', 'user-auth', 'spec.md'),
      '## ADDED Requirements\n\n### Requirement: Logout\nUsers SHALL be able to log out.\n\n#### Scenario: logout\n- **WHEN** the user logs out\n- **THEN** the session ends\n',
    )
    return root
  }

  /**
   * A value two runs can compare: every mention of the fixture root is
   * replaced, and so is every date (a run across midnight writes two days).
   * `modifiedAt` is each fixture's own file time, so it reads `<time>` as in
   * `stable` above.
   */
  const portable = (value: unknown, root: string): unknown => {
    // On Windows the root has backslashes: path fields print it with forward
    // slashes, and JSON escapes the backslashes of every other mention.
    const forms = [root.split('\\').join('/'), JSON.stringify(root).slice(1, -1)]
    const text = forms.reduce((all, form) => all.split(form).join('<root>'), JSON.stringify(value))
    return JSON.parse(text.replace(/\d{4}-\d{2}-\d{2}/g, '<date>'), (key, v) =>
      key === 'modifiedAt' ? '<time>' : v,
    )
  }

  it('show resolves to what speclink show --json prints', async () => {
    const root = demoFixture()
    const sdk = await fsEngine(root).dispatch(['show', 'demo'])
    expect(sdk).toEqual(JSON.parse(cliRun(root, ['show', 'demo', '--json']).stdout))
    expect((sdk as { name: string }).name).toBe('demo')
  })

  it('validate resolves to what speclink validate --json prints', async () => {
    const root = demoFixture()
    const sdk = await fsEngine(root).dispatch(['validate', 'demo'])
    const run = cliRun(root, ['validate', 'demo', '--json'])
    expect(sdk).toEqual(JSON.parse(run.stdout))
    expect(sdk).toEqual([{ change: 'demo', errors: [], valid: true, warnings: [] }])
  })

  it('validate of an invalid change resolves to the same value the CLI prints before it fails', async () => {
    const root = demoFixture()
    // A MODIFIED requirement that drops a scenario of the canonical spec does not validate.
    writeFileSync(
      join(root, 'speclink', 'changes', 'demo', 'specs', 'user-auth', 'spec.md'),
      '## MODIFIED Requirements\n\n### Requirement: Login\nUsers SHALL be able to log in fast.\n\n#### Scenario: fast login\n- **WHEN** credentials are valid\n- **THEN** a session is created at once\n',
    )
    const sdk = (await fsEngine(root).dispatch(['validate', 'demo'])) as Array<{ valid: boolean }>
    const run = cliRun(root, ['validate', 'demo', '--json'])
    expect(run.code).not.toBe(0)
    expect(sdk).toEqual(JSON.parse(run.stdout))
    expect(sdk[0].valid).toBe(false)
  })

  it('artifact cat resolves to { output } with the CLI stdout', async () => {
    const root = demoFixture()
    const sdk = await fsEngine(root).dispatch(['artifact', 'cat', 'proposal', '--change', 'demo'])
    const run = cliRun(root, ['artifact', 'cat', 'proposal', '--change', 'demo'])
    expect(sdk).toEqual({ output: run.stdout })
    expect(run.stdout).toBe('## Why\n\nA demo change for the dispatch tests.\n')
  })

  it('task done resolves to what speclink task done --json prints, and an already-done task rejects', async () => {
    const [sdkRoot, cliRoot] = [demoFixture(), demoFixture()]
    const engine = fsEngine(sdkRoot)
    const sdk = await engine.dispatch(['task', 'done', '1', '--change', 'demo'])
    expect(sdk).toEqual(JSON.parse(cliRun(cliRoot, ['task', 'done', '1', '--change', 'demo', '--json']).stdout))
    expect(sdk).toEqual({ change: 'demo', status: 'done', task_desc: '1.1 First task', task_id: '1' })
    expect(readFileSync(join(sdkRoot, 'speclink', 'changes', 'demo', 'tasks.md'), 'utf8')).toContain('- [x] 1.1')
    const err = await rejection(engine.dispatch(['task', 'done', '1', '--change', 'demo']))
    expect(err.message).toBe('Task 1 is already done')
    expect(err.code).toBe('error')
  })

  // spec「stderr 的提示經 stderr 欄位回傳」：beta 的任務全完成、沒有任務證據。
  it('archive resolves to { output, stderr } with the CLI stdout and stderr', async () => {
    const [sdkRoot, cliRoot] = [demoFixture(), demoFixture()]
    const sdk = (await fsEngine(sdkRoot).dispatch(['archive', 'beta', '-y'])) as {
      output: string
      stderr: string
    }
    const run = cliRun(cliRoot, ['archive', 'beta', '-y'])
    expect(run.code).toBe(0)
    expect(portable(sdk, sdkRoot)).toEqual(portable({ output: run.stdout, stderr: run.stderr }, cliRoot))
    expect(sdk.output).toMatch(/^✓ Archived: beta → \d{4}-\d{2}-\d{2}-beta\n/)
    expect(sdk.stderr).toBe(
      "note: no task evidence recorded for change 'beta' — fine for spec-only changes; otherwise check that tasks went through apply\n",
    )
    expect(sdk.output + sdk.stderr).not.toContain('\u001b')
  })

  // spec「沒有 stderr 文字時不帶 stderr 欄位」
  it('a verb with no stderr text resolves to an object with output only', async () => {
    const created = await fsEngine().dispatch(['new', 'change', 'demo'])
    expect(Object.keys(created as object)).toEqual(['output'])
  })

  // spec「結論已寫入但收尾封存失敗」：記錄已轉出的變更不在進行中，封存資料夾寫不進去。
  it('conclude resolves with closingError when the closing step cannot archive the record', async () => {
    const closingFixture = () => {
      const root = makeFsFixture()
      const discussions = join(root, 'speclink', 'discussions')
      mkdirSync(discussions, { recursive: true })
      writeFileSync(
        join(discussions, 'demo-topic.md'),
        '---\ntopic: Demo topic\nslug: demo-topic\nstatus: promoted\ncreated: 2026-07-01\npromoted_to: gone-change\n---\n\n# Discussion: Demo topic\n\n## Context\n\nx\n\n## Rounds\n\n## Conclusion\n',
      )
      // The archive folder's place is taken by a file, so the record cannot move there.
      writeFileSync(join(discussions, 'archive'), 'not a directory\n')
      return root
    }
    const [sdkRoot, cliRoot] = [closingFixture(), closingFixture()]
    const conclusion = '**Decision**: do A\n'
    const argv = ['discuss', 'conclude', 'demo-topic', '--stdin']

    const sdk = (await fsEngine(sdkRoot).dispatch(argv, { stdin: conclusion })) as {
      slug: string
      status: string
      closingError: string
    }
    const run = cliRun(cliRoot, [...argv, '--json'], conclusion)
    expect(run.code).not.toBe(0)

    // The CLI says the same two things: the result on stdout, the reason in its error line.
    const { closingError, ...value } = sdk
    expect(value).toEqual(JSON.parse(run.stdout))
    expect(value).toEqual({ slug: 'demo-topic', status: 'concluded' })
    expect(closingError.length).toBeGreaterThan(0)
    expect(run.stderr.trim()).toBe(
      `Error: conclude closing step failed to archive the record: ${closingError}`,
    )
    // The conclusion landed and the record is still live.
    expect(readFileSync(join(sdkRoot, 'speclink', 'discussions', 'demo-topic.md'), 'utf8')).toContain(
      '**Decision**: do A',
    )
  })

  it('the discuss verbs resolve to what the CLI prints with --json', async () => {
    const [sdkRoot, cliRoot] = [demoFixture(), demoFixture()]
    const engine = fsEngine(sdkRoot)
    const round = '**Focus**: which way\n\n**Position**: way A\n\n**Ruled out**: way B\n\n**Open**: none\n'
    const conclusion =
      '**Decision**: do A\n\n**Rationale**: simple\n\n**Rejected alternatives**: B\n\n**Deferred**: none\n\n**Capture to**: a change\n\n**Next**: propose\n'
    const steps: Array<{ argv: string[]; stdin?: string }> = [
      { argv: ['discuss', 'new', 'Rate limits'] },
      { argv: ['discuss', 'add-round', 'rate-limits', '--stdin'], stdin: round },
      { argv: ['discuss', 'list'] },
      { argv: ['discuss', 'show', 'rate-limits'] },
      { argv: ['discuss', 'conclude', 'rate-limits', '--stdin'], stdin: conclusion },
    ]
    for (const { argv, stdin } of steps) {
      if (argv[1] === 'list') {
        // The two fixtures' records carry their own file times; a run that crosses a second
        // writes two different ones (Windows CI, 2026-11-26), so make them differ on purpose.
        const earlier = new Date(Date.now() - 3_600_000)
        utimesSync(join(cliRoot, 'speclink', 'discussions', 'rate-limits.md'), earlier, earlier)
      }
      const sdk = await engine.dispatch(argv, stdin === undefined ? undefined : { stdin })
      const out = execFileSync(cliBin, [...argv, '--json'], { cwd: cliRoot, encoding: 'utf8', input: stdin ?? '' })
      expect(portable(sdk, sdkRoot), argv.join(' ')).toEqual(portable(JSON.parse(out), cliRoot))
    }
    expect(await engine.dispatch(['discuss', 'list'])).toMatchObject({
      discussions: [{ slug: 'rate-limits', status: 'concluded', rounds: 1 }],
    })
  })

  // spec node-sdk「dispatch 執行 change rank」、change-plan「change rank 動詞寫入看板順序鍵」：
  // 順序鍵寫進變更自己的 .meta.yaml，plan 跟著改順序。
  it('change rank runs and the plan follows it', async () => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-node-rank-')))
    for (const [name, meta] of [
      ['a', 'schema: spec-driven\ncreated: 2026-09-01\nboard_rank: n\n'],
      ['c', 'schema: spec-driven\ncreated: 2026-09-02\n'],
    ]) {
      mkdirSync(join(root, 'speclink', 'changes', name), { recursive: true })
      writeFileSync(join(root, 'speclink', 'changes', name, '.meta.yaml'), meta)
    }
    try {
      const engine = fsEngine(root)
      expect(await engine.dispatch(['change', 'rank', 'c', '--before', 'a', '--json'])).toEqual({
        change: 'c',
        anchor: 'a',
        position: 'before',
      })
      // The rank lands in c's own metadata; the anchor's file is not touched.
      const metaOf = (name: string) => readFileSync(join(root, 'speclink', 'changes', name, '.meta.yaml'), 'utf8')
      // The key without the quotes YAML may put around it: a quote sorts before every letter.
      const written = /^board_rank: "?([^"\s]+)"?$/m.exec(metaOf('c'))?.[1]
      expect(written !== undefined && written < 'n', `c's rank ${written}`).toBe(true)
      expect(metaOf('a')).toBe('schema: spec-driven\ncreated: 2026-09-01\nboard_rank: n\n')
      const plan = (await engine.dispatch(['plan', '--json'])) as { changes: { name: string }[] }
      expect(plan.changes.map((c) => c.name)).toEqual(['c', 'a'])
    } finally {
      rmSync(root, { recursive: true, force: true })
    }
  })

  // The verbs with no engine command run too, in a folder without git here;
  // checkout-verbs.spec.ts has them in a git checkout.
  it('the verbs that need a checkout run in a folder that is no git checkout, as the CLI runs them', async () => {
    const root = makeFsFixture()
    const engine = fsEngine(root)
    expect(await engine.dispatch(['drift', 'alpha'])).toEqual(cliJson(root, ['drift', 'alpha', '--json']))
    expect(await engine.dispatch(['review', 'prepare', 'beta'])).toEqual({
      output: '',
      stderr: expect.stringContaining('no git checkout found'),
    })
    for (const station of ['review', 'verify']) {
      expect(await engine.dispatch([station, 'scope', 'beta'])).toMatchObject({
        state: 'needsInput',
        failure: cliRun(root, [station, 'scope', 'beta']).stderr.replace(/^Error: /, '').trimEnd(),
      })
    }
  })
})

// 原本就有的動詞的回傳值全文（spec node-sdk：回傳形狀維持不變）。路徑與檔案時間
// 隨機器改變，先經 `stable` 換成固定的字。claim 在本機專案只有拒絕，見上方的
// 「claim on a local project」。
describe('the verbs dispatch served before keep their return values', () => {
  const SCOPE_FILE = 'crates/b/src/util.rs'
  const ROUND = `**Scope**: ${SCOPE_FILE}\n\n- [SUGGESTION] ${SCOPE_FILE} — rename helper\n`
  const STAMP = JSON.stringify({ scope: [{ path: SCOPE_FILE, hash: '0f9c' }] })
  /** A function that dispatches on a new fixture project and returns the stable value. */
  const runner = () => {
    const root = makeFsFixture()
    const engine = fsEngine(root)
    return async (argv: string[], stdin?: string) =>
      stable(await engine.dispatch(argv, stdin === undefined ? undefined : { stdin }), root)
  }

  // One deliberate addition (change remote-read-verbs): each change carries
  // `created` and `modifiedAt`.
  it('list', async () => {
    const run = runner()
    expect(await run(['list', '--sort', 'name'])).toMatchInlineSnapshot(`
      {
        "changes": [
          {
            "completedTasks": 1,
            "created": "2026-07-01",
            "deltaCapabilities": [
              "api-quota",
            ],
            "modifiedAt": "<time>",
            "name": "alpha",
            "status": "in-progress",
            "summary": "Add rate limiting to the publi…",
            "totalTasks": 3,
          },
          {
            "completedTasks": 1,
            "created": "2026-07-02",
            "modifiedAt": "<time>",
            "name": "beta",
            "status": "done",
            "summary": "Small cleanup change with ever…",
            "totalTasks": 1,
          },
        ],
      }
    `)
    expect(await run(['list', '--specs', '--changes', '--sort', 'name'])).toMatchInlineSnapshot(`
      {
        "changes": [
          {
            "completedTasks": 1,
            "created": "2026-07-01",
            "deltaCapabilities": [
              "api-quota",
            ],
            "modifiedAt": "<time>",
            "name": "alpha",
            "status": "in-progress",
            "summary": "Add rate limiting to the publi…",
            "totalTasks": 3,
          },
          {
            "completedTasks": 1,
            "created": "2026-07-02",
            "modifiedAt": "<time>",
            "name": "beta",
            "status": "done",
            "summary": "Small cleanup change with ever…",
            "totalTasks": 1,
          },
        ],
        "specs": [
          {
            "id": "user-auth",
            "path": "<root>/speclink/specs/user-auth",
          },
        ],
      }
    `)
    expect(await run(['list', '--specs'])).toMatchInlineSnapshot(`
      {
        "specs": [
          {
            "id": "user-auth",
            "path": "<root>/speclink/specs/user-auth",
          },
        ],
      }
    `)
  })

  it('status', async () => {
    expect(await runner()(['status', '--change', 'alpha'])).toMatchInlineSnapshot(`
      {
        "applyRequires": [
          "tasks",
        ],
        "artifacts": [
          {
            "id": "proposal",
            "outputPath": "proposal.md",
            "required": true,
            "status": "done",
          },
          {
            "id": "design",
            "outputPath": "design.md",
            "required": false,
            "status": "ready",
          },
          {
            "id": "specs",
            "outputPath": "specs/**/*.md",
            "required": true,
            "status": "done",
          },
          {
            "id": "tasks",
            "outputPath": "tasks.md",
            "required": true,
            "status": "done",
          },
        ],
        "changeName": "alpha",
        "isComplete": false,
        "schemaName": "spec-driven",
      }
    `)
  })

  /** A project with a spec folder and no change. */
  const emptyProject = () => {
    const root = mkdtempSync(join(tmpdir(), 'speclink-node-empty-'))
    mkdirSync(join(root, 'speclink', 'changes'), { recursive: true })
    return root
  }

  // 沒有任何變更時 status 和 CLI 一樣只印提示：同一句、同一個尾端換行。
  it('status with no change at all', async () => {
    const root = emptyProject()
    try {
      expect(await fsEngine(root).dispatch(['status'])).toEqual({
        output: 'No active changes. Create one with: speclink new change <name>\n',
      })
    } finally {
      rmSync(root, { recursive: true, force: true })
    }
  })

  it('status with no change at all matches the CLI stdout', async () => {
    const root = emptyProject()
    try {
      const sdk = await fsEngine(root).dispatch(['status'])
      const cli = execFileSync(cliBin, ['status', '--no-color'], { cwd: root, encoding: 'utf8' })
      expect(sdk).toEqual({ output: cli })
    } finally {
      rmSync(root, { recursive: true, force: true })
    }
  })

  it('new change', async () => {
    expect(await runner()(['new', 'change', 'demo'])).toEqual({
      output: '✓ Created change: demo\n  Path: <root>/speclink/changes/demo\n  Schema: spec-driven\n',
    })
  })

  it('new artifact', async () => {
    const run = runner()
    expect(await run(['new', 'artifact', 'design', '--change', 'alpha', '--stdin'], '## Context\n\nA design.\n'))
      .toMatchInlineSnapshot(`
      {
        "artifact": "design",
        "change": "alpha",
        "path": "<root>/speclink/changes/alpha/design.md",
        "status": "created",
        "validated": true,
        "warnings": [],
      }
    `)
    expect(await run(['new', 'artifact', 'spec', 'user-auth', '--change', 'beta'])).toMatchInlineSnapshot(`
      {
        "artifact": "spec",
        "change": "beta",
        "path": "<root>/speclink/changes/beta/specs/user-auth/spec.md",
        "status": "created",
        "validated": false,
        "warnings": [],
      }
    `)
  })

  it('review add-round and review stamp', async () => {
    const run = runner()
    expect(await run(['review', 'add-round', 'beta', '--stdin'], ROUND)).toMatchInlineSnapshot(`
      {
        "change": "beta",
        "round": 1,
      }
    `)
    expect(await run(['review', 'stamp', 'beta', '--stdin'], STAMP)).toMatchInlineSnapshot(`
      {
        "change": "beta",
      }
    `)
  })

  it('verify add-round and verify stamp', async () => {
    const run = runner()
    expect(await run(['verify', 'add-round', 'beta', '--stdin'], ROUND)).toMatchInlineSnapshot(`
      {
        "change": "beta",
        "round": 1,
      }
    `)
    expect(await run(['verify', 'stamp', 'beta', '--stdin'], STAMP)).toMatchInlineSnapshot(`
      {
        "change": "beta",
      }
    `)
  })
})

// 新開放的寫入動詞沿用引擎的守門，fs 形式留下的記錄和 CLI 相同（sharp-edges 稽核）。
describe('the write verbs dispatch now serves keep the gates and records of the CLI', () => {
  const git = (cwd: string, ...args: string[]) =>
    execFileSync('git', args, { cwd, encoding: 'utf8', stdio: 'pipe' })

  /** The fs fixture as a git repo with one uncommitted source edit. */
  function dirtyRepoFixture(): string {
    const root = makeFsFixture()
    mkdirSync(join(root, 'src'))
    writeFileSync(join(root, 'src', 'lib.rs'), 'fn a() {}\n')
    git(root, 'init', '-q')
    git(root, 'config', 'user.name', 'Fixture User')
    git(root, 'config', 'user.email', 'fixture@example.com')
    git(root, 'add', '-A')
    git(root, 'commit', '-q', '-m', 'init')
    writeFileSync(join(root, 'src', 'lib.rs'), 'fn a() {}\nfn b() {}\n')
    return root
  }

  it('task done on the fs form records the same evidence fields the CLI records', async () => {
    const [sdkRoot, cliRoot] = [dirtyRepoFixture(), dirtyRepoFixture()]
    await fsEngine(sdkRoot).dispatch(['task', 'done', '2', '--change', 'alpha'])
    execFileSync(cliBin, ['task', 'done', '2', '--change', 'alpha'], { cwd: cliRoot, encoding: 'utf8' })
    const entry = (root: string) => {
      const record = JSON.parse(
        readFileSync(join(root, 'speclink', 'changes', 'alpha', '.evidence.json'), 'utf8'),
      ) as { entries: Array<Record<string, unknown>> }
      expect(record.entries).toHaveLength(1)
      return record.entries[0]
    }
    const [sdk, cli] = [entry(sdkRoot), entry(cliRoot)]
    expect(Object.keys(sdk).sort()).toEqual(Object.keys(cli).sort())
    for (const field of ['taskDesc', 'actor', 'repo', 'touchedFiles']) {
      expect(sdk[field], field).toEqual(cli[field])
    }
    expect(sdk.repo).toBe('main')
    expect(sdk.touchedFiles).toEqual(['src/lib.rs'])
    // 建兩個 git repo 再各跑一次 SDK 與 CLI，Windows runner 上超過預設的 5 秒
    // （v0.14.0、v0.17.0 的 engine-npm-build 都因此逾時）。
  }, 60_000)

  it('archive of a change with open tasks is refused with the CLI message', async () => {
    const root = makeFsFixture()
    const err = await rejection(fsEngine(root).dispatch(['archive', 'alpha', '-y']))
    expect(err.code).toBe('refused')
    let cliStderr = ''
    try {
      execFileSync(cliBin, ['archive', 'alpha', '-y'], { cwd: root, encoding: 'utf8', stdio: 'pipe' })
      expect.unreachable('the CLI must refuse too')
    } catch (e) {
      cliStderr = (e as { stderr?: string }).stderr ?? ''
    }
    expect(cliStderr.trim()).toBe(`Error: ${err.message}`)
    expect(err.message).toMatch(/1\/3 tasks complete/)
  })

  // The bulk form is the CLI's (checkout-verbs.spec.ts has the rest): a change
  // whose tasks are open is left out, named or not, and the others go.
  it.each([[['archive', '--all', '-y']], [['archive', 'alpha', 'beta', '-y']]])(
    '%j archives what is ready and says what it left out, as the CLI does',
    async (argv) => {
      const [root, cliRoot] = [makeFsFixture(), makeFsFixture()]
      const result = (await fsEngine(root).dispatch(argv)) as { output: string }
      const { code, stdout, stderr } = cliRun(cliRoot, argv)
      expect(code).toBe(0)
      expect(result).toEqual(stderr === '' ? { output: stdout } : { output: stdout, stderr })
      expect(result.output).toContain('Bulk archive: 1 archived, 1 skipped')
      const left = Object.keys(projectFiles(root))
      expect(left).toEqual(Object.keys(projectFiles(cliRoot)))
      expect(left).toContain('speclink/changes/alpha/tasks.md')
      expect(left).not.toContain('speclink/changes/beta/tasks.md')
    },
  )

  it('a stamp on a change with open tasks is refused before any write', async () => {
    const root = makeFsFixture()
    const engine = fsEngine(root, 'Rev <rev@example.com>')
    await engine.dispatch(['review', 'add-round', 'alpha', '--stdin'], { stdin: '**Scope**: src/lib.rs\n' })
    const before = projectFiles(root)
    const err = await rejection(engine.dispatch(['review', 'stamp', 'alpha']))
    expect(err.code).toBe('refused')
    expect(err.message).toMatch(/review stamp requires every code task done/)
    expect(projectFiles(root)).toEqual(before)
    expect(before['speclink/changes/alpha/review.md']).toContain('## Round 1')
    expect(before['speclink/changes/alpha/.meta.yaml']).not.toContain('reviewed_')
  })

  it('{ output } carries no color codes, whatever the process environment says', async () => {
    const saved = { force: process.env.CLICOLOR_FORCE, no: process.env.NO_COLOR }
    process.env.CLICOLOR_FORCE = '1'
    delete process.env.NO_COLOR
    try {
      const root = makeFsFixture()
      const engine = fsEngine(root)
      const created = (await engine.dispatch(['new', 'change', 'demo'])) as { output: string }
      expect(stable(created, root)).toEqual({
        output: '✓ Created change: demo\n  Path: <root>/speclink/changes/demo\n  Schema: spec-driven\n',
      })
      const removed = (await engine.dispatch(['in-progress', 'remove', 'demo'])) as { output: string }
      expect(removed.output).toBe("Change 'demo' has no in-progress marker — already proposed\n")
      for (const text of [created.output, removed.output]) {
        expect(text).not.toContain('\u001b')
      }
    } finally {
      if (saved.force === undefined) delete process.env.CLICOLOR_FORCE
      else process.env.CLICOLOR_FORCE = saved.force
      if (saved.no !== undefined) process.env.NO_COLOR = saved.no
    }
  })
})
