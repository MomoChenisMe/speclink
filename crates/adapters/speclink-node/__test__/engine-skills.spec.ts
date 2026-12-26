// engine.skills() (spec node-sdk「createEngine 提供符合環境的技能」) and what an
// Agent does with it: the skills name only verbs that engine.agentTool() has,
// and engine.dispatch runs the whole workflow.
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { describe, expect, it, vi } from 'vitest'

import { createEngine, skills } from '../index.js'
import type { Engine, EngineSkill, EngineSkillsOptions } from '../index'
import { cliRun, cliRunAsync, rejection } from './helpers'
import { ACME, codeFolder, filesOf, hostWith, serve, without, write, type Send } from './remote-host'
import { verbLines, words } from './tool-text'

vi.setConfig({ testTimeout: 60_000 })

/** The skills folder of each tool, and the options that ask for its skills. */
const TOOLS: [string, EngineSkillsOptions][] = [
  ['.claude/skills', { target: 'claude' }],
  ['.agents/skills', { target: 'codex' }],
  ['.github/skills', { target: 'copilot' }],
  ['.pi/skills', { target: 'pi' }],
  ['.cursor/skills', { target: 'cursor' }],
  ['.one/skills', { toolName: 'my-agent' }],
  ['.two/skills', { target: 'neutral', invocation: 'cli', toolName: 'my-shell' }],
]
const TOOLS_YAML = `tools:
  - claude
  - codex
  - copilot
  - pi
  - cursor
  - name: my-agent
    skills_dir: .one/skills
    invocation: tool-call
  - name: my-shell
    skills_dir: .two/skills
`
const WORKTREE_SKILLS = ['apply-with-worktree', 'worktree-merge']

const local = (root: string) => createEngine({ store: { type: 'fs', root } })
const overSend = (send: Send, root = codeFolder()) => createEngine({ store: { type: 'remote', root, project: 'acme', send } })
const names = ({ skills }: { skills: EngineSkill[] }) => skills.map(({ name }) => name)

/** The skill files in `folder` of the project, by skill name. */
const installed = (root: string, folder: string) =>
  Object.fromEntries(
    Object.entries(filesOf(root))
      .filter(([path]) => path.startsWith(`${folder}/speclink-`))
      .map(([path, text]) => [path.slice(`${folder}/speclink-`.length, -'/SKILL.md'.length), text]),
  )

/** The skills of `engine` for each tool are the files that `speclink update` wrote in `root`. */
async function sameAsInstalled(engine: Engine, root: string, source: string) {
  for (const [folder, options] of TOOLS) {
    const given = await engine.skills(options)
    const files = installed(root, folder)
    expect(Object.keys(files).length).toBeGreaterThan(10)
    expect([options, Object.fromEntries(given.skills.map(({ name, content }) => [name, content]))]).toEqual([options, files])
    expect(names(given)).toEqual(Object.keys(files).sort())
    expect(given.source).toBe(source)
    for (const { content, description } of given.skills) {
      expect(content).toContain(`description: ${JSON.stringify(description)}\n`)
      expect(content).toContain(`version: "${given.version}"`)
    }
  }
}

describe('engine.skills', () => {
  it.each([true, false])('gives what the CLI installs in a local project, with worktree: %s', async (worktree) => {
    const root = codeFolder()
    write(root, '.speclink.yaml', `spec_dir: docs/specs\n${TOOLS_YAML}`)
    write(root, 'docs/specs/config.yaml', `schema: spec-driven\nworktree: ${worktree}\n`)
    expect(cliRun(root, ['update'])).toMatchObject({ code: 0 })
    const before = filesOf(root)

    await sameAsInstalled(local(root), root, 'builtin')

    expect(names(await local(root).skills()).filter((name) => WORKTREE_SKILLS.includes(name))).toEqual(worktree ? WORKTREE_SKILLS : [])
    expect(filesOf(root)).toEqual(before)
  })

  it.each([true, false])('gives what the CLI installs in a checkout linked to a Server, with worktree: %s', async (worktree) => {
    const { requests, send } = hostWith({ 'config.yaml': `schema: spec-driven\nworktree: ${worktree}\n` })
    const server = await serve(send)
    const root = codeFolder()
    write(root, '.speclink.yaml', `remote:\n  url: ${server.url}\n${TOOLS_YAML}`)
    expect(await cliRunAsync(root, ['update'], '', { SPECLINK_TOKEN: 'any' })).toMatchObject({ code: 0, stderr: '' })
    const before = filesOf(root)

    await sameAsInstalled(overSend(send, root), root, 'server')
    const byUrl = createEngine({ store: { type: 'remote', root, url: server.url, token: 'any' } })
    await sameAsInstalled(byUrl, root, 'server')

    expect(names(await overSend(send).skills()).filter((name) => WORKTREE_SKILLS.includes(name))).toEqual(worktree ? WORKTREE_SKILLS : [])
    expect(filesOf(root)).toEqual(before)
    // It keeps nothing: each call asks again.
    const asked = requests.length
    await overSend(send, root).skills()
    expect(requests.slice(asked).map(({ method, path }) => `${method} ${path}`)).toEqual([`GET ${ACME}/binding`, `POST ${ACME}/skills`])
  })

  it('gives the skills the host lists, at the version of the Server, written for a tool call', async () => {
    const { send } = hostWith({}, { skills: ['discuss', 'propose', 'apply'] })
    const given = await overSend(send).skills()
    expect(Object.keys(given).sort()).toEqual(['skills', 'source', 'version'])
    expect([given.source, names(given)]).toEqual(['server', ['apply', 'discuss', 'propose']])
    const binding = await send({ method: 'GET', path: `${ACME}/binding`, headers: { 'x-speclink-api-version': '1' } })
    expect(given.version).toBe(JSON.parse(new TextDecoder().decode(binding!.body)).capabilities.skills.version)
    for (const { name, content } of given.skills) {
      expect(content).toBe(skills.render(name, { target: 'neutral', invocation: 'tool-call', specInCheckout: false }))
      expect(content).toContain('calling the speclink tool')
      expect(content).not.toMatch(/speclink\/(changes|specs)/)
    }
  })

  it('gives its own skills when the Server is from before them, and does not ask for any', async () => {
    const { requests, send } = hostWith()
    const old = without(['skills'], send)
    const server = await serve(old)
    const linked = codeFolder()
    write(linked, '.speclink.yaml', `remote:\n  url: ${server.url}\n${TOOLS_YAML}`)
    expect(await cliRunAsync(linked, ['update'], '', { SPECLINK_TOKEN: 'any' })).toMatchObject({ code: 0 })
    await sameAsInstalled(overSend(old, linked), linked, 'builtin')

    // The worktree policy of a spec folder that is still in the checkout is not the Server's.
    const root = codeFolder()
    write(root, 'speclink/config.yaml', 'schema: spec-driven\nworktree: true\n')
    expect(await overSend(old, root).skills()).toEqual(await overSend(old).skills())
    expect(requests.filter(({ path }) => path.endsWith('/skills'))).toEqual([])
  })

  it.each([
    ['openspec', ''],
    ['docs/specs', 'spec_dir: docs/specs\n'],
  ])('writes the name of a spec folder %s that is still in the checkout as the CLI does', async (folder, setting) => {
    const old = without(['skills'], hostWith().send)
    const server = await serve(old)
    const root = codeFolder()
    write(root, '.speclink.yaml', `${setting}remote:\n  url: ${server.url}\n${TOOLS_YAML}`)
    write(root, `${folder}/config.yaml`, 'schema: spec-driven\n')
    expect(await cliRunAsync(root, ['update'], '', { SPECLINK_TOKEN: 'any' })).toMatchObject({ code: 0 })
    await sameAsInstalled(overSend(old, root), root, 'builtin')
    expect((await overSend(old, root).skills()).skills.some(({ content }) => content.includes(`${folder}/config.yaml`))).toBe(true)
  })

  it('gives what speclink init installs', async () => {
    const root = codeFolder()
    expect(cliRun(root, ['init', '--tools', 'claude'])).toMatchObject({ code: 0 })
    const { skills } = await local(root).skills({ target: 'claude' })
    expect(Object.fromEntries(skills.map(({ name, content }) => [name, content]))).toEqual(installed(root, '.claude/skills'))
  })

  it('leaves every other skill as it is when the worktree policy changes', async () => {
    for (const engineWith of [
      (config: string) => {
        const root = codeFolder()
        write(root, 'speclink/config.yaml', config)
        return local(root)
      },
      (config: string) => overSend(hostWith({ 'config.yaml': config }).send),
    ]) {
      const [on, off] = await Promise.all([true, false].map((worktree) => engineWith(`schema: spec-driven\nworktree: ${worktree}\n`).skills()))
      expect(on.skills.filter(({ name }) => !WORKTREE_SKILLS.includes(name))).toEqual(off.skills)
      expect(on.skills.length).toBe(off.skills.length + WORKTREE_SKILLS.length)
    }
  })

  it('without options is the neutral tool that calls speclink', async () => {
    const engine = local(codeFolder())
    const given = await engine.skills()
    expect(await engine.skills({})).toEqual(given)
    expect(await engine.skills({ target: 'neutral', invocation: 'tool-call', toolName: 'speclink' })).toEqual(given)
    expect(await engine.skills({ target: 'codex' })).not.toEqual(given)
  })

  it.each([
    [{ target: 'github-copilot' }, ['github-copilot', 'claude', 'codex', 'copilot', 'pi', 'cursor', 'neutral']],
    [{ target: 'Claude' }, ['Claude']],
    [{ target: 'agents' }, ['agents']],
    [{ target: '' }, ['target']],
    [{ target: undefined }, ['target']],
    [{ target: ['claude'] }, ['target']],
    [{ invocation: 'shell' }, ['invocation', 'shell']],
    [{ invocation: null }, ['invocation']],
    [{ toolName: '../spec' }, ['toolName', '../spec']],
    [{ toolName: 'claude' }, ['toolName', 'claude']],
    [{ toolName: 'agents' }, ['toolName', 'agents', 'another name for codex']],
    [{ toolName: 'a--b' }, ['toolName', 'a--b']],
    [{ toolName: '-ab' }, ['toolName', '-ab']],
    [{ toolName: 'ab-' }, ['toolName', 'ab-']],
    [{ toolName: 'a' }, ['toolName']],
    [{ toolName: 'a'.repeat(51) }, ['toolName']],
    [{ toolName: '' }, ['toolName']],
    [{ toolName: 1 }, ['toolName']],
    [{ target: 'claude', toolName: 'spec' }, ['toolName', 'neutral']],
    [{ target: 'claude', invocation: 'cli' }, ['invocation', 'neutral']],
    [{ specInCheckout: false }, ['specInCheckout']],
    [{ Target: 'claude' }, ['Target']],
    [{ [Symbol('target')]: 'claude' }, ['Symbol(target)']],
    [null, ['options']],
    ['claude', ['options']],
    [new Map([['target', 'claude']]), ['options']],
  ])('refuses %j, and connects to nothing', async (options, words) => {
    const { requests, send } = hostWith()
    for (const engine of [local(codeFolder()), overSend(send)]) {
      const e = await rejection(engine.skills(options as never))
      expect(e.code).toBe('invalid_argv')
      expect(e.message).toMatch(/^engine\.skills: /)
      for (const word of words) expect(e.message).toContain(word)
    }
    expect(requests).toEqual([])
  })

  it('gets a new token when the Server refuses the old one in between', async () => {
    const server = await serve(hostWith().send, (token, line) => (line.endsWith('/skills') && token !== 'new' ? 401 : undefined))
    const token = vi.fn(({ refresh }: { refresh: boolean }) => (refresh ? 'new' : 'old'))
    const store = { type: 'remote', root: codeFolder(), url: server.url } as const
    expect((await createEngine({ store: { ...store, token } }).skills()).source).toBe('server')
    expect(token.mock.calls).toEqual([[{ refresh: false }], [{ refresh: true }]])

    const e = await rejection(createEngine({ store: { ...store, token: 'old' } }).skills())
    expect([e.code, e.message]).toEqual(['permission_denied', expect.stringMatching(/'token' of createEngine's store/)])
  })

  /** A host whose answer to the request for the skills is `answer`. */
  const answering = (answer: (body: string) => object): Send => {
    const { send } = hostWith()
    return async (request) => {
      const given = await send(request)
      if (!request.path.endsWith('/skills')) return given
      return { ...given!, ...answer(new TextDecoder().decode(given!.body)) }
    }
  }
  const saying = (text: string) => ({ body: new TextEncoder().encode(text) })
  const refusal = (status: number, reason: string) => ({ status, ...saying(JSON.stringify({ status, reason, message: 'the words' })) })
  /** An answer with one change in its skill `apply`. */
  const editing = (edit: (skill: Record<string, unknown>) => void) => (body: string) => {
    const answer = JSON.parse(body)
    edit(answer.targets[0].skills.find((skill: { name: string }) => skill.name === 'apply'))
    return saying(JSON.stringify(answer))
  }

  it.each<[string, (body: string) => object, string, RegExp]>([
    ['a name that is a path', editing((skill) => (skill.name = '../../escape')), 'error', /\.\.\/\.\.\/escape/],
    ['a name with a backslash', editing((skill) => (skill.name = 'a\\b')), 'error', /name/],
    ['a name that comes twice', editing((skill) => (skill.name = 'discuss')), 'error', /'discuss'/],
    ['a skill without its text', editing((skill) => delete skill.content), 'error', /'apply'/],
    ['a skill without a description', editing((skill) => (skill.content = '---\nname: x\n---\n')), 'error', /'apply'/],
    ['the skills of another tool', (body) => saying(body.replace('"tool":"speclink"', '"tool":"other"')), 'error', /'speclink'/],
    ['a page of HTML', () => saying('<html></html>'), 'error', /unexpected server response/],
    ['a login that ended', () => refusal(401, 'permission_denied'), 'permission_denied', /'send' of createEngine's store/],
    ['no permission', () => refusal(403, 'permission_denied'), 'permission_denied', /the words/],
    ['a Server that is down', () => refusal(503, 'unavailable'), 'unavailable', /the words/],
    ['no answer at all', () => { throw new Error('socket closed') }, 'unavailable', /socket closed/],
  ])('%s fails the whole call, with no skills of its own in their place', async (_label, answer, code, words) => {
    const root = codeFolder()
    const before = filesOf(root)
    const e = await rejection(overSend(answering(answer), root).skills())
    expect([e.code, e.message]).toEqual([code, expect.stringMatching(words)])
    expect(e.message).not.toMatch(/speclink auth login|\.speclink\.yaml/)
    expect(filesOf(root)).toEqual(before)
  })
})

/** The `speclink …` commands of a skill's text: its inline code and the lines of its code blocks. */
function commandsOf(text: string): string[] {
  let inBlock = false
  return text.split('\n').flatMap((line) => {
    if (line.trim().startsWith('```')) {
      inBlock = !inBlock
      return []
    }
    const code = inBlock ? [line.trim()] : line.split('`').filter((_, i) => i % 2 === 1)
    return code.filter((each) => each.startsWith('speclink ')).map((each) => each.slice('speclink '.length))
  })
}

/** Whether `argv` is of a verb of the list with flags its line has. */
function isListed(usages: string[], argv: string[]): boolean {
  return usages.some((usage) => {
    const verb = words(usage).split(' ')
    return (
      verb.every((word, i) => argv[i] === word) &&
      argv.filter((word) => word.startsWith('--')).every((flag) => new RegExp(`${flag}[\\]> ]|${flag}$`).test(usage))
    )
  })
}

describe('an Agent with engine.skills, engine.agentTool and engine.dispatch', () => {
  // node-sdk「技能用到的動詞都在清單裡」
  it('finds every verb the skills tell it to run in the tool description', async () => {
    /** What sets up a machine or a checkout, which is not for an Agent of a host. */
    const SETUP = ['init', 'update', 'link', 'unlink', 'auth']
    const { send } = hostWith({ 'config.yaml': 'schema: spec-driven\nworktree: true\n' })
    const engine = overSend(send)
    const verbs = verbLines(engine.agentTool().description).map(words)
    const [seen, missing] = [new Set<string>(), [] as string[][]]
    for (const { name, content } of (await engine.skills()).skills) {
      for (const command of commandsOf(content)) {
        // `speclink <verb> [arguments]` tells how to read the others.
        if (command.startsWith('<') || SETUP.includes(command.split(' ')[0])) continue
        const verb = verbs.find((verb) => `${command} `.startsWith(`${verb} `))
        if (verb) seen.add(verb)
        // `speclink workflow-config review <list>` names a family by the words before the placeholder.
        else if (!verbs.some((verb) => verb.startsWith(`${command.split(/ (?=[^a-z])/)[0]} `))) missing.push([name, command])
      }
    }
    expect(missing).toEqual([])
    expect(seen.size).toBeGreaterThan(30)
    for (const verb of ['drift', 'review prepare', 'review scope', 'verify scope', 'instructions']) expect(seen).toContain(verb)
  })

  it('goes from a new change to its archive with dispatch alone', async () => {
    const { port, send } = hostWith({ 'config.yaml': 'schema: spec-driven\ntdd: true\n' })
    const root = codeFolder()
    write(root, '.gitignore', '.speclink/\n')
    const commit = () => {
      execFileSync('git', ['add', '-A'], { cwd: root })
      execFileSync('git', ['-c', 'commit.gpgsign=false', 'commit', '-q', '-m', 'x'], { cwd: root })
    }
    commit()
    const engine = overSend(send, root)
    const usages = verbLines(engine.agentTool().description)
    const run = async (argv: string[], stdin?: string): Promise<any> => {
      expect([argv, isListed(usages, argv)]).toEqual([argv, true])
      return engine.dispatch(argv, { stdin })
    }
    const artifact = ['--change', 'demo', '--stdin', '--json']

    await run(['new', 'change', 'demo'])
    await run(['new', 'artifact', 'proposal', ...artifact], '## Why\n\nClients can use up the API.\n\n## Impact\n\n- Affected code:\n  - `src/lib.rs`\n')
    await run(
      ['new', 'artifact', 'spec', 'api-quota', '--new', ...artifact],
      '## Purpose\n\nThe API keeps its capacity by turning away clients that use more than their share.\n\n## ADDED Requirements\n\n### Requirement: Quota\nThe API SHALL reject clients over quota.\n\n#### Scenario: over quota\n- **WHEN** a client is over its quota\n- **THEN** the request is rejected\n',
    )
    await run(['new', 'artifact', 'tasks', ...artifact], '- [ ] 1.1 Limit the clients\n')
    expect(await run(['validate', 'demo', '--json'])).toMatchObject([{ valid: true }])
    await run(['analyze', 'demo', '--json'])
    await run(['claim', 'demo'])
    expect(await run(['plan', '--json'])).toMatchObject({ next: 'demo' })
    await run(['review', 'prepare', 'demo'])
    await run(['in-progress', 'add', 'demo'])
    const apply = await run(['instructions', 'apply', '--change', 'demo', '--json'])
    expect(apply).toMatchObject({ state: 'ready', tdd: true })
    // A context file of the specs is a pattern; the others are paths.
    expect(readFileSync(apply.contextFiles.tasks, 'utf8')).toContain('Limit the clients')
    for (const name of ['tdd', 'audit']) expect((await run(['instructions', '--skill', name])).output.length).toBeGreaterThan(1000)

    write(root, 'src/lib.rs', 'fn a() {}\nfn quota() {}\n')
    await run(['task', 'done', '--change', 'demo', '1', '--json'])
    expect(await run(['evidence', 'show', 'demo', '--json'])).toMatchObject({ files: ['src/lib.rs'] })
    for (const station of ['review', 'verify']) {
      expect(await run([station, 'scope', 'demo', '--json'])).toMatchObject({ state: 'resolved', paths: ['src/lib.rs'] })
      await run([station, 'add-round', 'demo', '--stdin'], '**Scope**: src/lib.rs\n\n')
      await run([station, 'stamp', 'demo'])
    }
    commit()
    await run(['drift', 'demo', '--json'])
    await run(['archive', 'demo', '--yes'])

    expect(port.doc('acme', 'specs/api-quota/spec.md')?.content).toContain('### Requirement: Quota')
    expect(await run(['list', '--json'])).toMatchObject({ changes: [] })
    // The Agent never had the specs in the folder it works in.
    expect(Object.keys(filesOf(root)).filter((path) => !path.startsWith('.speclink/')).sort()).toEqual(['.gitignore', 'src/lib.rs'])
  })
})
