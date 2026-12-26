// Reads the verb list of a `speclink` tool description, and makes argv from it.
import { agentTool } from '../index.js'

/** The usage of each line of the verb list: `- <usage>: <help>`. */
export function verbLines(description: string = agentTool.description): string[] {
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
export function words(usage: string): string {
  const out: string[] = []
  for (const word of requiredPart(usage).split(' ')) {
    if (word.startsWith('[') || word.startsWith('<') || word.startsWith('-')) break
    out.push(word)
  }
  return out.join(' ')
}

/** The flags in a usage's square brackets: `--sort <SORT>` for `[--sort <SORT>]`. */
export function bracketedFlags(usage: string): string[] {
  return [...usage.matchAll(/\[(--[^\]]+)\]/g)].map((match) => match[1])
}

/**
 * The first of the fixed values of each argument that has them, from the `-h`
 * text of a verb: by `<MODE>` for a positional, by `--sort` for a flag.
 */
export function firstChoices(help: string): Map<string, string> {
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
export function placeholder(name: string, valueName: string, choices: Map<string, string>): string {
  return choices.get(name) ?? (valueName.includes('=') ? 'demo=demo' : 'demo')
}

/**
 * The usage with a value for each required argument (see `placeholder`), the
 * optional ones left out. Required options go last: an option that takes
 * several values (`--on <OTHER>...`) would take the positionals after it.
 */
export function minimalArgv(usage: string, choices = new Map<string, string>()): string[] {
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
