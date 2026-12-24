// node-sdk「Agent 工具定義的匯出」: agentTool is the tool a host registers in
// its own Agent framework; its input goes to host.dispatch as it is.
import { describe, expect, it } from 'vitest'

import { agentTool, agentToolDescription, createHost } from '../index.js'
import { memoryPort } from './memory-port'

const ALICE = { id: 'u_1', displayName: 'Alice' }
const NEEDS_CHECKOUT = ['drift', 'review prepare', 'review carry', 'review scope', 'verify scope']

/** The usage of each line of the verb list: `- <usage>: <help>`. */
function verbLines(description: string = agentTool.description): string[] {
  const [, list] = description.split('\nVerbs:\n')
  return list
    .split('\n')
    .filter((line) => line.startsWith('- '))
    .map((line) => line.slice(2).split(': ')[0])
}

/**
 * A usage without its optional parts: every `[...]` group (`[--sort <SORT>]`,
 * `[ITEM]`), with the `...` after one.
 */
function requiredPart(usage: string): string {
  return usage.replace(/ \[[^\]]*\](?:\.\.\.)?/g, '')
}

/** The verb words of a usage: the words before the first `[`, `<` or `-`. */
function words(usage: string): string {
  const out: string[] = []
  for (const word of requiredPart(usage).split(' ')) {
    if (word.startsWith('[') || word.startsWith('<') || word.startsWith('-')) break
    out.push(word)
  }
  return out.join(' ')
}

/** The flags in a usage's square brackets: `--sort <SORT>` for `[--sort <SORT>]`. */
function bracketedFlags(usage: string): string[] {
  return [...usage.matchAll(/\[(--[^\]]+)\]/g)].map((match) => match[1])
}

/**
 * The first of the fixed values of each argument that has them, from the `-h`
 * text of a verb: by `<MODE>` for a positional, by `--sort` for a flag.
 */
function firstChoices(help: string): Map<string, string> {
  const out = new Map<string, string>()
  let name: string | undefined
  for (const line of help.split('\n')) {
    // An argument's own line; a line that goes on with its description keeps the name.
    name = line.match(/^ {2,6}(?:-\w, )?(--[\w-]+|<[^>]+>)/)?.[1] ?? name
    const first = line.match(/\[possible values: ([^,\]]+)/)?.[1]
    if (name && first) out.set(name, first)
  }
  return out
}

/**
 * A value for the argument `name` (`<MODE>` or `--sort`) whose value the usage
 * writes as `valueName`: what `choices` gives for it (see `firstChoices`), a
 * pair for a `<KEY=VALUE>`, else `demo`. The description's own placeholder
 * (`push_placeholder` in tool.rs) follows the same rule.
 */
function placeholder(name: string, valueName: string, choices: Map<string, string>): string {
  return choices.get(name) ?? (valueName.includes('=') ? 'demo=demo' : 'demo')
}

/**
 * The usage with a value for each required argument (see `placeholder`), the
 * optional ones left out. Required options go last: an option that takes
 * several values (`--on <OTHER>...`) would take the positionals after it.
 */
function minimalArgv(usage: string, choices = new Map<string, string>()): string[] {
  // A required group `<--before <OTHER>|--after <OTHER>>` takes its first choice.
  const tokens = requiredPart(usage)
    .replace(/<(--[\w-]+ <[A-Z_]+>)(?:\|--[\w-]+ <[A-Z_]+>)+>/g, '$1')
    .split(' ')
  const [verb, positionals, options]: string[][] = [[], [], []]
  for (let i = 0; i < tokens.length; i++) {
    const token = tokens[i]
    if (token.startsWith('--')) {
      options.push(token)
      if (tokens[i + 1]?.startsWith('<')) {
        options.push(placeholder(token, tokens[i + 1], choices))
        i++
      }
    } else if (token.startsWith('<')) {
      positionals.push(placeholder(token, token, choices))
    } else {
      verb.push(token)
    }
  }
  return [...verb, ...positionals, ...options]
}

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
