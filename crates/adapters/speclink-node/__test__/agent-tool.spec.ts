// node-sdk「Agent 工具定義的匯出」: agentTool is the tool a host registers in
// its own Agent framework; its input goes to host.dispatch as it is.
import { existsSync } from 'node:fs'
import { describe, expect, it } from 'vitest'

import { agentTool, agentToolDescription, createEngine, createHost } from '../index.js'
import { fsEngine, rejection } from './helpers'
import { memoryPort } from './memory-port'
import { change, codeFolder, hostWith, without } from './remote-host'
import { bracketedFlags, firstChoices, minimalArgv, placeholder, verbLines, words } from './tool-text'

const ALICE = { id: 'u_1', displayName: 'Alice' }
const NEEDS_CHECKOUT = ['drift', 'review prepare', 'review carry', 'review scope', 'verify scope']

describe('agentTool', () => {
  it('takes argv and an optional stdin, nothing else', () => {
    expect(agentTool.name).toBe('speclink')
    const schema = agentTool.inputSchema as Record<string, any>
    expect(schema.type).toBe('object')
    expect(Object.keys(schema.properties)).toEqual(['argv', 'stdin'])
    expect(schema.properties.argv).toMatchObject({ type: 'array', items: { type: 'string' } })
    expect(schema.properties.stdin).toMatchObject({ type: 'string' })
    expect(schema.required).toEqual(['argv'])
    expect(schema.additionalProperties).toBe(false)
    expect(agentTool.description).toContain('--stdin')
    expect(agentTool.description).toContain('--json')
  })

  // node-sdk「說明指出 --help 的結果在 output」
  it('says the help text of a verb comes back as the output of the result', () => {
    const [intro] = agentTool.description.split('\nVerbs:\n')
    expect(intro).toContain(
      'Add --help to a verb to get what each argument does; the help text comes back as the "output" of the result.',
    )
    expect(intro).not.toContain('comes back as the error message')
  })

  // node-sdk「Agent 工具的說明指出 path 是儲存的鍵」
  it('tells the model that a path is a key in the store, and names the verbs that read', () => {
    const [usage] = agentTool.description.split('\nVerbs:\n')
    expect(usage).toContain(
      'A "path" in a result is the document\'s key in the store, not a file you can open. To read a document, use "artifact cat", "show" or "discuss show".',
    )
    const listed = verbLines().map(words)
    for (const verb of ['artifact cat', 'show', 'discuss show']) expect(listed).toContain(verb)
  })

  it('lists only verbs host.dispatch can parse, and none that needs a checkout', async () => {
    const usages = verbLines()
    const listed = usages.map(words)
    for (const verb of NEEDS_CHECKOUT) expect(listed).not.toContain(verb)
    expect(listed).toContain('discuss add-round')
    expect(listed).toContain('workflow-config set')
    expect(listed).toContain('change rank')
    expect(listed).toContain('change landed')
    expect(listed).toContain('evidence show')
    expect(listed).toContain('trace')
    expect(usages.filter((usage) => / stamp /.test(usage)).every((usage) => usage.includes('--stdin'))).toBe(true)

    const host = createHost({ store: memoryPort().store })
    for (const usage of usages) {
      const argv = minimalArgv(usage)
      try {
        await host.dispatch({ identity: ALICE, scope: 's1', argv, stdin: undefined })
      } catch (e) {
        // A missing change or a bad value is the engine's answer; a usage
        // error or a verb that needs a checkout would mean the list is wrong.
        const message = (e as Error).message
        expect(message, argv.join(' ')).not.toMatch(/Usage:|checkout/)
      }
    }
  })

  it('passes the tool input straight to host.dispatch', async () => {
    const host = createHost({ store: memoryPort().store })
    await host.dispatch({ identity: ALICE, scope: 's1', argv: ['discuss', 'new', 'Host kit', '--slug', 'host-kit'] })
    const input = { argv: ['discuss', 'list', '--json'] }
    const result = (await host.dispatch({ identity: ALICE, scope: 's1', ...input })) as {
      discussions: { slug: string }[]
    }
    expect(Array.isArray(result.discussions)).toBe(true)
    expect(result.discussions.map((d) => d.slug)).toEqual(['host-kit'])
  })
})

// node-sdk「Agent 工具說明列出每個動詞的旗標」
describe('the verb list names each verb flags', () => {
  /** The lines of a description's verb list, whole. */
  const listLines = (description: string) => description.split('\nVerbs:\n')[1].split('\n')

  it('writes the four lines of the spec example', () => {
    const lines = listLines(agentTool.description)
    for (const line of [
      '- list [--specs] [--changes] [--sort <SORT>] [--json] [--detail] [--archived]: List changes or specs',
      '- show [--json] [--item-type <type>] [--deltas-only] [--requirements] [--detail] [ITEM]: Show change or spec content',
      '- instructions [--change <CHANGE>] [--schema <SCHEMA>] [--json] [ARTIFACT]: Get instructions for an artifact',
      '- in-progress add <NAME>: Mark a change as in-progress',
    ]) {
      expect(lines).toContain(line)
    }
  })

  it('writes no [OPTIONS], --no-color or --help on any line', () => {
    for (const description of [agentTool.description, agentToolDescription({ exclude: ['review', 'verify'] })]) {
      for (const line of listLines(description)) {
        expect(line).not.toContain('[OPTIONS]')
        expect(line).not.toContain('--no-color')
        expect(line).not.toContain('--help')
      }
    }
  })

  it('keeps a line as it is when another verb is excluded', () => {
    const list = (description: string) => listLines(description).find((line) => line.startsWith('- list '))
    const kept = list(agentToolDescription({ exclude: ['archive'] }))
    expect(kept).toBe(list(agentTool.description))
    expect(kept).toContain('[--specs]')
  })

  it('lists only flags host.dispatch parses, none that makes the verb CLI-only', async () => {
    const host = createHost({ store: memoryPort().store })
    let tried = 0
    for (const usage of verbLines()) {
      // An argument with a fixed set of values refuses `demo` before the
      // conversion, and the CLI-only check would not reach the flag: each
      // such argument gets the first value its help names.
      const asked = [...words(usage).split(' '), '-h']
      const help = await host.dispatch({ identity: ALICE, scope: 's1', argv: asked, stdin: undefined })
      const choices = firstChoices((help as { output: string }).output)
      for (const flag of bracketedFlags(usage)) {
        const [name, valueName] = flag.split(' ')
        const argv = [...minimalArgv(usage, choices), name, ...(valueName ? [placeholder(name, valueName, choices)] : [])]
        tried++
        try {
          await host.dispatch({ identity: ALICE, scope: 's1', argv, stdin: undefined })
        } catch (e) {
          // A usage error of another kind (--detail needs --json) or the
          // engine's refusal is fine: the flag itself is one dispatch knows.
          // `invalid value` is not: the check did not reach the conversion.
          expect((e as Error).message, argv.join(' ')).not.toMatch(
            /unexpected argument|invalid value|checkout|built into the CLI/,
          )
        }
      }
    }
    expect(tried).toBeGreaterThan(100)
  })
})

// node-sdk「Agent 工具說明的動詞篩選」
describe('agentToolDescription', () => {
  const verbsOf = (description: string) => verbLines(description).map(words)
  const fullVerbs = () => verbsOf(agentTool.description)

  it('equals agentTool.description without options or with an empty exclude', () => {
    expect(agentToolDescription()).toBe(agentTool.description)
    expect(agentToolDescription({ exclude: [] })).toBe(agentTool.description)
  })

  it('leaves out the top-level archive and keeps discuss archive', () => {
    const description = agentToolDescription({ exclude: ['archive'] })
    const verbs = verbsOf(description)
    expect(verbs).not.toContain('archive')
    expect(verbs).toContain('discuss archive')
    expect(verbs).toEqual(fullVerbs().filter((verb) => verb !== 'archive'))
    expect(description.split('\nVerbs:\n')[0]).toBe(agentTool.description.split('\nVerbs:\n')[0])
  })

  it('leaves out every verb under review and verify', () => {
    const verbs = verbsOf(agentToolDescription({ exclude: ['review', 'verify'] }))
    for (const verb of ['review show', 'review add-round', 'review stamp', 'review discard']) {
      expect(fullVerbs()).toContain(verb)
    }
    expect(verbs.filter((verb) => /^(review|verify)( |$)/.test(verb))).toEqual([])
    expect(verbs).toContain('discuss show')
  })

  it('leaves out a two-word verb and keeps its siblings and the top-level verb', () => {
    const verbs = verbsOf(agentToolDescription({ exclude: ['discuss archive'] }))
    expect(verbs).not.toContain('discuss archive')
    expect(verbs).toContain('discuss list')
    expect(verbs).toContain('archive')
  })

  it('keeps only verbs host.dispatch can parse', async () => {
    const usages = verbLines(agentToolDescription({ exclude: ['archive', 'review'] }))
    expect(usages.map(words)).toEqual(
      fullVerbs().filter((verb) => verb !== 'archive' && verb !== 'review' && !verb.startsWith('review ')),
    )
    const host = createHost({ store: memoryPort().store })
    for (const usage of usages) {
      const argv = minimalArgv(usage)
      try {
        await host.dispatch({ identity: ALICE, scope: 's1', argv, stdin: undefined })
      } catch (e) {
        expect((e as Error).message, argv.join(' ')).not.toMatch(/Usage:|checkout/)
      }
    }
  })

  it('refuses options it cannot use, naming what is wrong', () => {
    expect(() => agentToolDescription({ exclude: 'archive' } as never)).toThrow()
    expect(() => agentToolDescription({ exclude: ['archiv'] })).toThrow(/archiv/)
    expect(() => agentToolDescription({ exclude: ['drift'] })).toThrow(/drift/)
    expect(() => agentToolDescription({ include: ['list'] } as never)).toThrow(/include/)
  })

  it('refuses options that are not a plain object, instead of listing every verb', () => {
    class Settings {
      exclude = ['archive']
    }
    for (const bad of [new Map([['exclude', ['archive']]]), new Date(), new Settings(), ['archive'], null, 'archive']) {
      expect(() => agentToolDescription(bad as never)).toThrow(/options must be a plain object/)
    }
  })

  it('does not change agentTool', () => {
    const before = JSON.stringify(agentTool)
    agentToolDescription({ exclude: ['archive', 'review'] })
    expect(JSON.stringify(agentTool)).toBe(before)
    expect(Object.keys(agentTool).sort()).toEqual(['description', 'inputSchema', 'name'])
    expect(agentTool.name).toBe('speclink')
    expect(Object.isFrozen(agentTool)).toBe(true)
  })
})

// node-sdk「createEngine 提供自己的 Agent 工具定義」
describe('engine.agentTool', () => {
  const onServer = (send = hostWith(change('demo')).send, root = codeFolder()) =>
    createEngine({ store: { type: 'remote', root, project: 'acme', send } })
  /** Both engines, each with a name. */
  const engines = () => [['in the folder', fsEngine()], ['on a Server', onServer()]] as const
  const usageOf = (description: string, verb: string) => verbLines(description).find((usage) => words(usage) === verb)!
  const listed = (description: string) => verbLines(description).map(words)

  it('is the tool of the package with another description, and connects to nothing', () => {
    const { requests, send } = hostWith()
    for (const engine of [fsEngine(), onServer(send)]) {
      const { description, ...rest } = engine.agentTool()
      expect(rest).toEqual({ name: agentTool.name, inputSchema: agentTool.inputSchema })
      expect(description).not.toBe(agentTool.description)
      expect(engine.agentTool({ exclude: [] }).description).toBe(description)
    }
    expect(requests).toEqual([])
  })

  it('lists the verbs that need a checkout, which agentTool does not have', () => {
    for (const [, engine] of engines()) expect(listed(engine.agentTool().description)).toEqual(expect.arrayContaining(NEEDS_CHECKOUT))
    for (const verb of NEEDS_CHECKOUT) expect(listed(agentTool.description)).not.toContain(verb)
  })

  it('leaves out what this engine refuses', () => {
    const [local, remote] = engines().map(([, engine]) => engine.agentTool().description)
    expect(listed(local)).not.toContain('claim')
    expect(listed(remote)).toContain('claim')
    expect(usageOf(local, 'archive')).toMatch(/\[--all\].* \[CHANGE\]\.\.\.$/)
    expect(usageOf(remote, 'archive')).toMatch(/^archive \[--yes\] \[--skip-specs\].* \[CHANGE\]$/)
    for (const description of [local, remote]) {
      expect(usageOf(description, 'instructions')).toContain('[--skill <SKILL>]')
      for (const verb of ['review stamp', 'verify stamp']) expect(usageOf(description, verb)).not.toContain('--stdin')
    }
  })

  it('says of a path what the model can do with it', async () => {
    const root = codeFolder()
    const [local, remote] = [fsEngine(root), onServer()]
    const [ofFiles, ofKeys] = [local, remote].map((engine) => engine.agentTool().description.split('\nVerbs:\n')[0])
    expect(ofFiles).toContain('is a file you can read')
    expect(ofKeys).toContain('not a file you can open')
    expect(ofKeys).toContain('"contextFiles" of "instructions apply" are files you can open')
    // And it is so.
    const argv = ['discuss', 'new', 'Topic one', '--slug', 'topic-one', '--json']
    const [file, key] = await Promise.all([local, remote].map(async (engine) => ((await engine.dispatch(argv)) as { path: string }).path))
    expect([existsSync(file), existsSync(key)]).toEqual([true, false])
  })

  // Several hundred calls.
  it('lists only what dispatch runs', { timeout: 60_000 }, async () => {
    // A flag that needs another one (--detail needs --json) is a usage error of another kind.
    const refused = /unexpected argument|invalid value|not supported in remote mode|requires a remote store|only runs where/
    for (const [name, engine] of engines()) {
      let tried = 0
      const runs = async (argv: string[]) => {
        tried++
        const message = await engine.dispatch(argv).then(() => '', (e: Error) => e.message)
        expect(message, `${name}: ${argv.join(' ')}`).not.toMatch(refused)
      }
      for (const usage of verbLines(engine.agentTool().description)) {
        const help = (await engine.dispatch([...words(usage).split(' '), '-h'])) as { output: string }
        const choices = firstChoices(help.output)
        const argv = minimalArgv(usage, choices)
        await runs(argv)
        for (const flag of bracketedFlags(usage)) {
          const [long, valueName] = flag.split(' ')
          await runs([...argv, long, ...(valueName ? [placeholder(long, valueName, choices)] : [])])
        }
      }
      expect(tried).toBeGreaterThan(150)
    }
  })

  // What a Server can do is known after a handshake only, and this makes none.
  it('lists what an older Server refuses, and dispatch says that the Server is too old', async () => {
    const old = onServer(without(['stampCarry', 'archiveFlags'], hostWith(change('demo', '- [x] 1.1 Done\n')).send))
    expect(old.agentTool().description).toBe(onServer().agentTool().description)
    expect(usageOf(old.agentTool().description, 'archive')).toContain('[--skip-specs]')
    for (const argv of [['review', 'carry', 'demo', '--base', 'HEAD', '--stamped', 'HEAD'], ['archive', 'demo', '--yes', '--skip-specs']]) {
      const err = await rejection(old.dispatch(argv))
      expect([err.code, err.message]).toEqual(['refused', expect.stringContaining('this server does not support')])
    }
  })

  it('leaves out the verbs of exclude, matched against its own list', () => {
    for (const [, engine] of engines()) {
      const full = engine.agentTool().description
      const kept = full.split('\n').filter((line) => !/^- (drift|archive) /.test(line))
      expect(engine.agentTool({ exclude: ['drift', 'archive'] }).description).toBe(kept.join('\n'))
      expect(listed(kept.join('\n'))).toContain('discuss archive')
    }
    expect(() => fsEngine().agentTool({ exclude: ['claim'] })).toThrow(/claim/)
  })

  it('throws for options it cannot use, naming what is wrong', () => {
    for (const [, engine] of engines()) {
      expect(() => engine.agentTool({ exclude: ['drfit'] })).toThrow(/drfit/)
      expect(() => engine.agentTool({ include: ['list'] } as never)).toThrow(/^engine\.agentTool: .*include/)
      expect(() => engine.agentTool({ exclude: undefined })).toThrow(/exclude/)
      expect(() => engine.agentTool(null as never)).toThrow(/plain object/)
    }
  })
})
