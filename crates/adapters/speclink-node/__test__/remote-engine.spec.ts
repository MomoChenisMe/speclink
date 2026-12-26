// createEngine with the specs on a Server (spec node-sdk「createEngine 接受本機
// 資料夾與 Server 兩種規格位置」「createEngine 經 send 連到 Server」「createEngine
// 經網址與 token 連到 Server」「規格在 Server 時的動詞結果」「規格在 Server 時的
// 錯誤碼」). The Server is a host of this package, in this process: `send` calls
// it, and an HTTP server in front of it serves the engine's own connection.
import { execFileSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs'
import { createServer, type Server } from 'node:http'
import type { AddressInfo } from 'node:net'
import { tmpdir } from 'node:os'
import { dirname, join, posix } from 'node:path'
import { afterEach, describe, expect, it, vi } from 'vitest'

import { createEngine, createHost } from '../index.js'
import type { HostRequest, HostResponse } from '../index'
import { cliRunAsync, initGitIdentity, projectFiles, rejection } from './helpers'
import { memoryPort } from './memory-port'

vi.setConfig({ testTimeout: 60_000 })

const API = '/api/speclink/v1'
const ACME = `${API}/projects/acme`
const URL_OF_ACME = `https://acme.example.com${ACME}`
/** Also when a proxy on the way decodes the path and resolves it: no step is empty or dots, or holds a slash. */
const staysInAcme = (path: string) => path.startsWith(`${ACME}/`) && !/%(2f|5c)|\/\.{0,2}(\/|$)/i.test(path)
const DELTA =
  '## Purpose\n\nThe API keeps its capacity by turning away clients that use more than their share.\n\n' +
  '## ADDED Requirements\n\n### Requirement: Quota\nThe API SHALL reject clients over quota.\n\n' +
  '#### Scenario: over quota\n- **WHEN** a client is over its quota\n- **THEN** the request is rejected\n'
const ALICE = { id: 'u1', displayName: 'Alice' }
const META = 'schema: spec-driven\ncreated: 2026-07-01\n'
const PROPOSAL = '## Why\n\nClients can use up the API.\n'
const TASKS = '- [ ] 1.1 Limit the clients\n'
const DESIGN = '## Context\n\n一個客戶端可以用完 API。\n'
/** Every token of these tests has this text: no message and no file may have it. */
const SECRET = 'top-secret'

type Send = (request: HostRequest) => HostResponse | null | Promise<HostResponse | null>

const cleanups: (() => unknown)[] = []
afterEach(async () => {
  vi.unstubAllEnvs()
  for (const cleanup of cleanups.splice(0)) await cleanup()
})

function write(root: string, path: string, text: string) {
  const file = join(root, ...path.split('/'))
  mkdirSync(dirname(file), { recursive: true })
  writeFileSync(file, text)
}

/** A folder with code and nothing of Speclink's. */
function codeFolder(): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-node-remote-')))
  cleanups.push(() => rmSync(root, { recursive: true, force: true, maxRetries: 5 }))
  write(root, 'src/lib.rs', 'fn a() {}\n')
  initGitIdentity(root)
  return root
}

/** The files of `root`, git's own left out. */
const filesOf = (root: string) =>
  Object.fromEntries(Object.entries(projectFiles(root)).filter(([path]) => !path.startsWith('.git/')))

/** The documents of change `name`, by store key. */
const change = (name: string, tasks = TASKS, proposal = PROPOSAL) => ({
  [`changes/${name}/.meta.yaml`]: META,
  [`changes/${name}/proposal.md`]: proposal,
  [`changes/${name}/tasks.md`]: tasks,
})

const project = (key: string, scope: string, repos = ['backend'], canWrite = true) => ({
  key,
  name: key,
  repos: repos.map((repo) => ({ key: repo, name: repo, scope, canWrite, canWritePolicy: canWrite })),
})

/**
 * A host with project `acme` (scope `acme`) and its `docs`, and the requests
 * that came through `send`.
 */
function hostWith(docs: Record<string, string> = {}, options: { projects?: object[]; hooks?: object } = {}) {
  const port = memoryPort()
  port.seed('acme', docs)
  const host = createHost({
    store: port.store,
    scopes: () => (options.projects ?? [project('acme', 'acme')]) as never,
    hooks: options.hooks as never,
  })
  const requests: HostRequest[] = []
  const send: Send = (request) => {
    requests.push(request)
    return host.handleRequest(request, ALICE)
  }
  return { host, port, requests, send }
}

const decoded = (path: string) => {
  try {
    return decodeURIComponent(path)
  } catch {
    return path
  }
}
const asUrl = (path: string) => new URL(decoded(path), 'http://proxy').pathname
/** Proxies before the Server that decode the path and resolve it, and what each forwards. */
const PROXIES: [string, (path: string) => string][] = [
  ['as a URL', asUrl],
  ['as a file path', (path) => posix.normalize(decoded(path).split(/[?#]/)[0])],
  ['as a URL, two times', (path) => asUrl(asUrl(path))],
]
const climbing = (step: string, times: number) => Array(times).fill(step).join('/')
/** Names that lead such a proxy out of the project. */
const LEADS_OUT = [
  ...['%2e%2e', '%252E%252e', '.\t.', '%2e%09.'].map((step) =>
    ['new', 'artifact', 'spec', `${climbing(step, 5)}/beta/changes/secret/artifacts/specs/quota`, '--change', 'demo', '--stdin', '--new']),
  ['instructions', `${climbing('%2e%2e', 4)}/beta/changes/secret/instructions/proposal`, '--change', 'demo'],
  ['show', '..%2f..%2fbeta%2fchanges%2fsecret'],
  ['status', '--change', '..#x'],
]

/** Deletions that such a proxy cuts at the name, which leaves the deletion of change `demo`. */
const CUT_TO_THE_CHANGE = [
  ['review', 'discard', 'demo#x'],
  ['verify', 'discard', 'demo?x'],
  ['in-progress', 'remove', 'demo#x'],
  ['discard', 'demo#x', '--force'],
  ['discard', 'demo%23x', '--force'],
]

/**
 * A Server with the projects `acme` and `beta` behind `proxy`, both open to
 * the user. `check` runs these names on an engine for `acme`: none of them
 * leaves the project, and none of them changes a document.
 */
function behind(proxy: (path: string) => string) {
  const { port, requests, send } = hostWith(change('demo'), { projects: [project('acme', 'acme'), project('beta', 'beta')] })
  port.seed('beta', change('secret', TASKS, '## Why\n\nNobody of acme may read this.\n'))
  const before = [port.version('acme'), port.version('beta')]
  const check = async (engine: ReturnType<typeof createEngine>) => {
    for (const argv of [...LEADS_OUT, ...CUT_TO_THE_CHANGE]) {
      const e = await engine.dispatch(argv, { stdin: DELTA }).then((result) => ({ code: `gave ${JSON.stringify(result)}` }), (e) => e)
      expect([argv, e.code]).toEqual([argv, 'not_found'])
    }
    expect(requests.map((request) => request.path).filter((path) => !path.startsWith(`${ACME}/`))).toEqual([])
    expect([port.version('acme'), port.version('beta')]).toEqual(before)
  }
  return { send: ((request) => send({ ...request, path: proxy(request.path) })) as Send, check }
}

const engineOver = (send: Send, root = codeFolder(), rest: object = {}) =>
  createEngine({ store: { type: 'remote', root, project: 'acme', send, ...rest } })

/** What `createEngine({ store })` throws; fails the test when it returns an engine. */
function thrownBy(options: object): Error {
  try {
    createEngine(options as never)
  } catch (e) {
    return e as Error
  }
  return expect.unreachable('createEngine must throw')
}

describe('createEngine with a remote store: what it takes', () => {
  const root = '/any/project'
  /** Neither function may run while an engine is built. */
  const never = () => expect.unreachable('called while the engine was built')
  const remote = (rest: object) => ({ store: { type: 'remote', root, ...rest } })

  it.each([
    [{ project: 'acme', send: never }],
    [{ project: 'acme', repo: 'backend', send: never }],
    [{ project: '專案', repo: '後端', send: never }],
    [{ url: URL_OF_ACME, token: SECRET }],
    [{ url: `${URL_OF_ACME}/`, token: never }],
    [{ url: `HTTPS://Acme.Example.com:443${ACME}`, token: never }],
    [{ url: 'http://127.0.0.1:1/team/api/speclink/v1/projects/a%20b', repo: 'backend', token: never }],
    [{ project: 'acme', send: never, url: undefined, token: undefined, repo: undefined }],
  ])('builds over %j', (rest) => {
    expect(createEngine(remote(rest) as never)).toHaveProperty('dispatch')
  })

  it.each([
    [{}, ['send', 'url']],
    [{ project: 'acme' }, ['send']],
    [{ send: never }, ['project']],
    [{ url: URL_OF_ACME }, ['token']],
    [{ token: SECRET }, ['url']],
    [{ url: URL_OF_ACME, send: never }, ['send', 'url']],
    [{ project: 'acme', send: never, token: SECRET }, ['send', 'token']],
    [{ project: 'acme', url: URL_OF_ACME, token: SECRET }, ['project', 'url']],
    [{ url: 'ftp://acme.example.com', token: SECRET }, ['url']],
    [{ url: 'https://acme.example.com', token: SECRET }, ['url']],
    [{ url: `${URL_OF_ACME}/changes`, token: SECRET }, ['url']],
    [{ url: `${URL_OF_ACME}?x=1`, token: SECRET }, ['url']],
    [{ url: `${URL_OF_ACME}#`, token: SECRET }, ['url']],
    [{ url: `https://me:${SECRET}@acme.example.com${ACME}`, token: never }, ['url']],
    [{ url: 'acme', token: SECRET }, ['url']],
    [{ url: ` ${URL_OF_ACME}`, token: SECRET }, ['url']],
    [{ url: `https://acme example.com${ACME}`, token: SECRET }, ['url']],
    [{ url: `https://acme.example.com${API}/projects/a\nb`, token: SECRET }, ['url']],
    [{ url: `https://acme.example.com${API}/projects/a\\b`, token: SECRET }, ['url']],
    [{ url: `https://acme.example.com${API}/projects/a%2Fb`, token: SECRET }, ['url']],
    [{ url: `https://acme.example.com${API}/projects/%2e%2e`, token: SECRET }, ['url']],
    [{ url: `https://acme.example.com/x/..${ACME}`, token: SECRET }, ['url']],
    [{ url: 1, token: SECRET }, ['url']],
    [{ url: URL_OF_ACME, repo: '後端', token: SECRET }, ['repo']],
    [{ url: URL_OF_ACME, token: '' }, ['token']],
    [{ url: URL_OF_ACME, token: `${SECRET}\n` }, ['token']],
    [{ url: URL_OF_ACME, token: 1 }, ['token']],
    [{ url: URL_OF_ACME, token: null }, ['token']],
    [{ project: 'acme', send: 'https://acme.example.com' }, ['send']],
    [{ project: '', send: never }, ['project']],
    [{ project: '..', send: never }, ['project']],
    [{ project: 'a\nb', send: never }, ['project']],
    [{ project: 1, send: never }, ['project']],
    [{ project: 'acme', repo: '', send: never }, ['repo']],
    [{ project: 'acme', repo: 'a\r\nx: y', send: never }, ['repo']],
    [{ project: 'acme', repo: null, send: never }, ['repo']],
    [{ project: 'acme', repos: 'backend', send: never }, ['repos']],
    [{ project: 'acme', send: never, specDir: 'docs' }, ['specDir']],
  ])('refuses %j and names the field', (rest, fields) => {
    const thrown = thrownBy(remote(rest))
    expect(thrown).toBeInstanceOf(TypeError)
    expect(thrown.message).toMatch(/^createEngine: /)
    for (const field of fields) expect(thrown.message).toContain(`'${field}'`)
    expect(thrown.message).not.toContain(SECRET)
  })

  it.each([[undefined], [''], [' '], [1]])('refuses the root %j', (bad) => {
    const thrown = thrownBy({ store: { type: 'remote', root: bad, project: 'acme', send: never } })
    expect(thrown).toBeInstanceOf(TypeError)
    expect(thrown.message).toContain("'root'")
  })

  it.each([['Alice <alice@example.com>'], [''], [null]])('refuses the actor %j: the Server knows who it is', (actor) => {
    const thrown = thrownBy({ ...remote({ project: 'acme', send: never }), actor })
    expect(thrown).toBeInstanceOf(TypeError)
    expect(thrown.message).toContain('actor')
    expect(thrown.message).toContain('Server')
  })

  it('reads each property of the store once', () => {
    const reads: string[] = []
    const store = new Proxy({ type: 'remote', root, project: 'acme', send: never }, {
      get(inner, key, receiver) {
        reads.push(String(key))
        return Reflect.get(inner, key, receiver)
      },
    })
    createEngine({ store } as never)
    expect(reads.sort()).toEqual(['project', 'repo', 'root', 'send', 'token', 'type', 'url'])
  })
})

describe('createEngine over send', () => {
  it('runs a verb on a host in the same process, as the user of the request', async () => {
    const seen: unknown[] = []
    const { port, send } = hostWith({}, { hooks: { beforeCommand: (info: { identity: unknown }) => void seen.push(info.identity) } })

    const made = await engineOver(send).dispatch(['new', 'change', 'demo'])

    expect(made).toEqual({ output: expect.stringContaining('demo') })
    expect(port.doc('acme', 'changes/demo/.meta.yaml')?.content).toContain('created_by: Alice')
    expect(seen).toEqual([ALICE])
  })

  it('gives send the request of host.handleRequest', async () => {
    const { requests, send } = hostWith(change('demo'))
    const engine = engineOver(send, codeFolder(), { repo: 'backend' })

    await engine.dispatch(['discuss', 'search', 'API & more'])
    await engine.dispatch(['new', 'artifact', 'design', '--change', 'demo', '--stdin'], { stdin: DESIGN })

    for (const request of requests) {
      expect(Object.keys(request.headers).every((name) => name === name.toLowerCase())).toBe(true)
      expect(request.headers).toMatchObject({ 'x-speclink-api-version': '1', 'x-speclink-repo': 'backend' })
      expect(request.headers).not.toHaveProperty('authorization')
      expect('body' in request).toBe(request.method !== 'GET')
      expect(request.path.startsWith(`${ACME}/`)).toBe(true)
    }
    const search = requests.find((request) => request.path === `${ACME}/discussions/search`)
    expect(search).toMatchObject({ method: 'GET', query: 'q=API+%26+more' })
    expect('query' in requests[0]).toBe(false)
    const put = requests.find((request) => request.method === 'PUT')
    expect(put!.body).toBeInstanceOf(Uint8Array)
    expect(JSON.parse(new TextDecoder().decode(put!.body)).content).toBe(DESIGN)
  })

  it('encodes the project in the path', async () => {
    const paths: string[] = []
    const send: Send = (request) => {
      paths.push(request.path)
      return null
    }
    await rejection(createEngine({ store: { type: 'remote', root: codeFolder(), project: 'a/b 專', send } }).dispatch(['list']))
    expect(paths).toEqual([`${API}/projects/a%2Fb%20%E5%B0%88/binding`])
  })

  it('finishes many calls at once and leaves the event loop free', async () => {
    const { port, send } = hostWith(change('demo'))
    // Every answer waits for a timer, which runs only while the loop is free.
    const engine = engineOver(async (request) => {
      await new Promise((resolve) => setTimeout(resolve, 1))
      return send(request)
    })
    const calls = Array.from({ length: 20 }, (_, i) =>
      engine.dispatch(i % 2 === 0 ? ['new', 'change', `made-${i}`] : ['list']),
    )
    await Promise.all(calls)
    for (let i = 0; i < 20; i += 2) expect(port.doc('acme', `changes/made-${i}/.meta.yaml`)).toBeDefined()
  })

  it.each([
    ['rejects', () => Promise.reject(new Error('socket closed'))],
    ['throws', () => { throw new Error('socket closed') }],
    ['throws no Error', () => { throw 'socket closed' }],
  ])('a send that %s is a Server that cannot be reached', async (_label, send) => {
    const e = await rejection(engineOver(send as Send).dispatch(['list']))
    expect(e.code).toBe('unavailable')
    expect(e.message).toContain('socket closed')
    expect(e.message).toContain('send')
  })

  const body = new Uint8Array()
  it.each([
    [null, 'null'],
    [undefined, 'undefined'],
    ['ok', 'string'],
    [{}, 'status'],
    [{ status: '200', headers: {}, body }, 'status'],
    [{ status: 200.5, headers: {}, body }, 'status'],
    [{ status: 70000, headers: {}, body }, 'status'],
    [{ status: 200, body }, 'headers'],
    [{ status: 200, headers: null, body }, 'headers'],
    [{ status: 200, headers: {} }, 'body'],
    [{ status: 200, headers: {}, body: '{}' }, 'body'],
    [{ status: 200, headers: {}, body: { changes: [] } }, 'body'],
    [{ status: 200, headers: {}, body: new Uint8Array([0xff, 0xfe]) }, 'body'],
  ])('a send that gives %j is told what is wrong with it', async (answer, field) => {
    const e = await rejection(engineOver((() => answer) as never).dispatch(['list']))
    expect(e.code).toBe('error')
    expect(e.message).toContain('send')
    expect(e.message).toContain(field)
  })

  it('does not follow a redirect and does not take its content', async () => {
    const paths: string[] = []
    const send: Send = (request) => {
      paths.push(request.path)
      return { status: 302, headers: { location: `${ACME}/changes` }, body: new TextEncoder().encode('{"changes":[]}') }
    }
    expect((await rejection(engineOver(send).dispatch(['list']))).code).toBe('error')
    expect(paths).toEqual([`${ACME}/binding`])
  })

  it('does not leave its project for a name that is a path', async () => {
    const { port, requests, send } = hostWith(change('demo'), {
      projects: [project('acme', 'acme'), project('beta', 'beta')],
    })
    port.seed('beta', change('secret', TASKS, '## Why\n\nNobody of acme may read this.\n'))
    const engine = engineOver(send)
    for (const argv of [
      ['show', '../../beta/changes/secret'],
      ['artifact', 'cat', 'proposal', '--change', '../../beta/changes/secret'],
      ['artifact', 'cat', 'proposal', '--change', '%2e%2e/%2E%2E/beta/changes/secret'],
      ['artifact', 'cat', 'proposal', '--change', '..%2F..%2Fbeta%2Fchanges%2Fsecret'],
      ['artifact', 'cat', 'proposal', '--change', '..\\..\\beta\\changes\\secret'],
      ['claim', '../../beta/changes/secret'],
      ['discard', '../../beta/changes/secret', '--force'],
    ]) {
      const e = await rejection(engine.dispatch(argv))
      expect([argv, e.code]).toEqual([argv, 'not_found'])
      expect(e.message).not.toContain('Nobody')
    }
    expect(requests.filter((request) => !staysInAcme(request.path))).toEqual([])
    expect(port.doc('beta', 'changes/secret/proposal.md')).toBeDefined()
  })

  it.each([
    ['discard', 'demo#x', '--force'],
    ['discard', 'demo?force=true#'],
    ['discard', '../discussions/topic-one', '--force'],
    ['discard', '..', '--force'],
    ['status', '--change', 'demo?x'],
    ['status', '--change', 'demo#x'],
    ['artifact', 'cat', 'proposal', '--change', './demo'],
    ['new', 'artifact', 'proposal', '--change', 'demo?', '--stdin', '--force'],
    ['show', '../changes/demo', '--item-type', 'spec'],
    ['discuss', 'archive', '../changes/demo'],
  ])('%s %s finds nothing, as in a local folder', async (...argv) => {
    const docs = { ...change('demo'), 'discussions/topic-one.md': '# Topic one\n' }
    const { port, requests, send } = hostWith(docs)
    const e = await rejection(engineOver(send).dispatch(argv, { stdin: 'text' }))
    expect([e.code, e.message.includes('.speclink.yaml')]).toEqual(['not_found', false])
    for (const [key, text] of Object.entries(docs)) expect([key, port.doc('acme', key)?.content]).toEqual([key, text])
    expect(requests.filter((request) => !staysInAcme(request.path))).toEqual([])
  })

  it('says which name it did not send', async () => {
    const e = await rejection(engineOver(hostWith().send).dispatch(['discard', '../後端', '--force']))
    expect(e.message).toBe("'../後端' cannot be a name in the project")
  })

  it.each(PROXIES)('acts on nothing else behind a proxy that reads the path %s', async (_label, proxy) => {
    const { send, check } = behind(proxy)
    await check(engineOver(send))
  })

  it('sends no name that is encoded more than five times', async () => {
    const { requests, send } = hostWith()
    const engine = engineOver(send)
    // Each layer is one `25`; without a limit, both names end as `A`.
    for (const [layers, sent] of [[5, true], [6, false], [20_000, false]] as const) {
      const handshake = requests.length + 1
      const e = await rejection(engine.dispatch(['status', '--change', `%${'25'.repeat(layers - 1)}41`]))
      expect([layers, e.code, requests.length > handshake]).toEqual([layers, 'not_found', sent])
    }
  })

  it('leaves a name that is no step of the path to the Server', async () => {
    const { port, requests, send } = hostWith(change('demo'))
    const engine = engineOver(send)
    const before = port.version('acme')
    for (const [argv, name] of [
      [['new', 'change', '../x'], '../x'],
      [['new', 'artifact', 'spec', 'a/b', '--change', 'demo', '--stdin', '--new'], 'specs/a/b'],
      [['status', '--change', 'demo#x'], 'demo#x'],
      [['status', '--change', 'demo?x'], 'demo?x'],
    ] as const) {
      const handshake = requests.length + 1
      const e = await rejection(engine.dispatch([...argv], { stdin: DELTA }))
      expect([argv, e.message]).toEqual([argv, expect.stringContaining(name)])
      expect([argv, requests.length]).toEqual([argv, handshake + 1])
    }
    expect(port.version('acme')).toBe(before)
  })

  it('writes the spec of a capability with such characters', async () => {
    const { port, send } = hostWith(change('demo'))
    const engine = engineOver(send)
    for (const capability of ['c#-api', '100%-off', '50%25', 'what?', '.github', 'v1..2', '後端 api']) {
      await engine.dispatch(['new', 'artifact', 'spec', capability, '--change', 'demo', '--stdin', '--new'], { stdin: DELTA })
      expect(port.doc('acme', `changes/demo/specs/${capability}/spec.md`)?.content).toBe(DELTA)
      expect(await engine.dispatch(['artifact', 'cat', `specs/${capability}`, '--change', 'demo'])).toEqual({ output: DELTA })
    }
  })

  it('sends nothing for argv it can answer itself', async () => {
    const { requests, send } = hostWith()
    const engine = engineOver(send)
    expect(await engine.dispatch(['list', '--help'])).toEqual({ output: expect.stringContaining('Usage: speclink list') })
    for (const [argv, code] of [
      [['list', '--no-such-flag'], 'invalid_argv'],
      [['instructions', '--skill', 'tdd'], 'invalid_argv'],
      [['workflow-config', 'set', 'context', '--stdin'], 'invalid_argv'],
      [['archive', '--all', '-y'], 'refused'],
      [['archive', 'a', 'b', '-y'], 'refused'],
      [['status', '--schema', 'x'], 'refused'],
      [['instructions', 'proposal', '--schema', 'x'], 'refused'],
    ] as const) {
      const e = await rejection(engine.dispatch([...argv]))
      expect([argv, e.code]).toEqual([argv, code])
    }
    expect((await rejection(engine.dispatch(['archive', '--all', '-y']))).message).toBe(
      'bulk archive is not supported in remote mode — archive changes one at a time',
    )
    expect(requests).toEqual([])
  })
})

/** A request as an HTTP server saw it. */
type Seen = { line: string; authorization?: string; headers: Record<string, unknown>; body: string }

/**
 * An HTTP server in front of `send`. `gate` can answer a request in place of
 * it, by the token that came, with a status.
 */
async function serve(send: Send, gate: (token: string, line: string) => number | undefined = () => undefined) {
  const seen: Seen[] = []
  let connections = 0
  const server: Server = createServer(async (request, response) => {
    const chunks: Buffer[] = []
    for await (const chunk of request) chunks.push(chunk as Buffer)
    const { authorization, ...headers } = request.headers
    const body = Buffer.concat(chunks)
    const line = `${request.method} ${request.url}`
    seen.push({ line, authorization, headers, body: body.toString() })
    const refused = gate((authorization ?? '').replace('Bearer ', ''), line)
    if (refused !== undefined) {
      const reason = JSON.stringify({ status: refused, reason: 'permission_denied', message: 'you are a reader' })
      response.writeHead(refused, { 'content-type': 'application/json' }).end(reason)
      return
    }
    const [path, query] = request.url!.split('?')
    const answer = await send({
      method: request.method!,
      path,
      query,
      headers: headers as Record<string, string>,
      body: body.length > 0 ? new Uint8Array(body) : undefined,
    })
    response.writeHead(answer!.status, answer!.headers).end(answer!.body)
  })
  server.on('connection', () => (connections += 1))
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve))
  cleanups.push(() => {
    server.closeAllConnections()
    return new Promise((resolve) => server.close(resolve))
  })
  return {
    url: `http://127.0.0.1:${(server.address() as AddressInfo).port}${ACME}`,
    seen,
    connections: () => connections,
  }
}

type Token = string | ((options: { refresh: boolean }) => string | Promise<string>)
const engineAt = (url: string, token: Token, root = codeFolder(), rest: object = {}) =>
  createEngine({ store: { type: 'remote', root, url, token, ...rest } })

/** A token function that gives `tokens` in turn, and what it was asked. */
function tokens(...given: unknown[]) {
  const asked: { refresh: boolean }[] = []
  const token = async (options: { refresh: boolean }) => {
    asked.push(options)
    return given[asked.length - 1] as string
  }
  return { token, asked }
}

describe('createEngine over a URL and a token', () => {
  it('sends the token with every request and keeps the connection', async () => {
    const server = await serve(hostWith(change('demo')).send)
    const { token, asked } = tokens(`${SECRET}-1`, `${SECRET}-2`)
    const engine = engineAt(server.url, token)

    const first = await engine.dispatch(['list'])
    expect(await engine.dispatch(['list'])).toEqual(first)
    expect(first).toMatchObject({ changes: [{ name: 'demo' }] })

    expect(asked).toEqual([{ refresh: false }, { refresh: false }])
    const bearers = [`Bearer ${SECRET}-1`, `Bearer ${SECRET}-1`, `Bearer ${SECRET}-2`, `Bearer ${SECRET}-2`]
    expect(server.seen.map((request) => request.authorization)).toEqual(bearers)
    expect(server.connections()).toBe(1)
  })

  it('takes a new token after a 401 and sends the same request again', async () => {
    const expired = `${SECRET}-old`
    const server = await serve(hostWith(change('demo')).send, (token) => (token === expired ? 401 : undefined))
    const { token, asked } = tokens(expired, `${SECRET}-new`)

    expect(await engineAt(server.url, token).dispatch(['list'])).toMatchObject({ changes: [{ name: 'demo' }] })

    expect(asked).toEqual([{ refresh: false }, { refresh: true }])
    const [first, again, ...rest] = server.seen
    expect(first.authorization).toBe(`Bearer ${expired}`)
    expect(again).toEqual({ ...first, authorization: `Bearer ${SECRET}-new` })
    expect(rest.every((request) => request.authorization === `Bearer ${SECRET}-new`)).toBe(true)
  })

  it('takes a new token in the middle of a verb, for a write too', async () => {
    const { port, send } = hostWith(change('demo'))
    // The first token stops working when the write comes.
    const server = await serve(send, (token, line) => (token.endsWith('-old') && line.startsWith('PUT ') ? 401 : undefined))
    const { token, asked } = tokens(`${SECRET}-old`, `${SECRET}-new`)
    const engine = engineAt(server.url, token)

    await engine.dispatch(['new', 'artifact', 'design', '--change', 'demo', '--stdin'], { stdin: DESIGN })

    expect(asked).toEqual([{ refresh: false }, { refresh: true }])
    const writes = server.seen.filter((request) => request.line.startsWith('PUT '))
    expect(writes).toHaveLength(2)
    expect({ ...writes[1], authorization: undefined }).toEqual({ ...writes[0], authorization: undefined })
    expect(port.doc('acme', 'changes/demo/design.md')?.content).toBe(DESIGN)
  })

  it('gives up when the new token is refused too', async () => {
    const server = await serve(hostWith().send, () => 401)
    const { token, asked } = tokens(`${SECRET}-1`, `${SECRET}-2`)
    const e = await rejection(engineAt(server.url, token).dispatch(['list']))
    expect(e.code).toBe('permission_denied')
    expect(e.message).toContain("'token'")
    expect(e.message).not.toContain(SECRET)
    expect(e.message).not.toContain('speclink auth login')
    expect([asked.length, server.seen.length]).toEqual([2, 2])
  })

  it('does not ask again for a token that is text', async () => {
    const server = await serve(hostWith().send, () => 401)
    const e = await rejection(engineAt(server.url, SECRET).dispatch(['list']))
    expect([e.code, server.seen.length]).toEqual(['permission_denied', 1])
    expect(e.message).not.toContain(SECRET)
  })

  it('does not try again without the permission', async () => {
    const { send } = hostWith({}, { projects: [project('acme', 'acme', ['backend'], false)] })
    const server = await serve(send)
    const { token, asked } = tokens(SECRET)
    const e = await rejection(engineAt(server.url, token).dispatch(['new', 'change', 'demo']))
    expect(e.code).toBe('permission_denied')
    expect(e.message).toMatch(/^access denied — .+; ask a project admin$/)
    expect(asked).toHaveLength(1)
    expect(server.seen.filter((request) => request.line.startsWith('POST '))).toHaveLength(1)
  })

  it('uses no login of the CLI on this machine', async () => {
    const other = await serve(hostWith().send)
    const server = await serve(hostWith(change('demo')).send)
    vi.stubEnv('SPECLINK_TOKEN', 'another-token')
    vi.stubEnv('SPECLINK_STORE_URL', other.url)
    expect(await engineAt(server.url, SECRET).dispatch(['list'])).toMatchObject({ changes: [{ name: 'demo' }] })
    expect(new Set(server.seen.map((request) => request.authorization))).toEqual(new Set([`Bearer ${SECRET}`]))
    expect(other.seen).toEqual([])
  })

  it('does not take the token along to another host', async () => {
    const other = await serve(hostWith(change('demo')).send)
    const redirecting = createServer((_request, response) => {
      response.writeHead(302, { location: `${other.url}/binding` }).end()
    })
    await new Promise<void>((resolve) => redirecting.listen(0, '127.0.0.1', resolve))
    cleanups.push(() => new Promise((resolve) => redirecting.close(resolve)))
    const { port } = redirecting.address() as AddressInfo
    await engineAt(`http://localhost:${port}${ACME}`, SECRET).dispatch(['list']).catch(() => {})
    expect(other.seen.length).toBeGreaterThan(0)
    for (const request of other.seen) expect(request.authorization).toBeUndefined()
    expect(JSON.stringify(other.seen)).not.toContain(SECRET)
  })

  it('works in a project whose only repo has a name no header can hold', async () => {
    const { send } = hostWith(change('demo'), { projects: [project('acme', 'acme', ['後端'])] })
    const server = await serve(send)
    expect(await engineAt(server.url, SECRET).dispatch(['list'])).toMatchObject({ changes: [{ name: 'demo' }] })
  })

  it('records the same source of the specs as the CLI does', async () => {
    const server = await serve(hostWith(change('demo')).send)
    const url = server.url.replace('http://127', 'HTTP://127')
    const root = codeFolder()
    await engineAt(url, SECRET, root).dispatch(['instructions', 'apply', '--change', 'demo'])
    const manifest = JSON.parse(filesOf(root)['.speclink/context/manifest.json'])
    expect(manifest.source).toMatch(new RegExp(`^${url} `))
  })

  it('says so when no Server answers', async () => {
    const e = await rejection(engineAt(`http://127.0.0.1:1${ACME}`, SECRET).dispatch(['list']))
    expect(e.code).toBe('unavailable')
    expect(e.message).toMatch(/^server unreachable — .*'url'/)
    expect(e.message).not.toMatch(/\.speclink\.yaml|SPECLINK_STORE_URL|top-secret/)
  })

  it.each([
    ['throws', () => { throw new Error('no session') }, 'no session'],
    ['gives undefined', () => undefined, 'token'],
    ['gives a number', () => 1, 'token'],
    ['gives nothing', () => '', 'token'],
    ['gives a line break', () => `${SECRET}\n`, 'token'],
  ])('a token function that %s is told about it', async (_label, token, words) => {
    const server = await serve(hostWith().send)
    const e = await rejection(engineAt(server.url, token as never).dispatch(['list']))
    expect(e.code).toBe('error')
    expect(e.message).toContain('token')
    expect(e.message).toContain(words)
    expect(e.message).not.toContain(SECRET)
    expect(server.seen).toEqual([])
  })

  it('stays in its project for a name that is a path', async () => {
    const { port, send } = hostWith(change('demo'), { projects: [project('acme', 'acme'), project('beta', 'beta')] })
    port.seed('beta', change('secret'))
    const server = await serve(send)
    const e = await rejection(engineAt(server.url, SECRET).dispatch(['show', '../../beta/changes/secret']))
    expect(e.code).toBe('not_found')
    expect(server.seen.filter((request) => !staysInAcme(request.line.split(' ')[1]))).toEqual([])
  })

  it.each(PROXIES)('acts on nothing else behind a proxy that reads the path %s', async (_label, proxy) => {
    const { send, check } = behind(proxy)
    const server = await serve(send)
    await check(engineAt(server.url, SECRET))
  })
})

describe('the verbs of an engine whose specs are on a Server', () => {
  const APPLY = ['instructions', 'apply', '--change', 'demo']

  it('gives files that can be read, in a folder with no connection file', async () => {
    const root = codeFolder()
    const before = filesOf(root)
    const engine = engineOver(hostWith(change('demo')).send, root)

    const given = (await engine.dispatch(APPLY)) as { contextFiles: Record<string, string | string[]> }

    const paths = Object.values(given.contextFiles).flat()
    expect(paths.length).toBeGreaterThan(1)
    for (const path of paths) expect(readFileSync(path, 'utf8').length).toBeGreaterThan(0)
    const after = filesOf(root)
    const added = Object.keys(after).filter((path) => !(path in before))
    expect(added.filter((path) => !path.startsWith('.speclink/'))).toEqual(['.gitignore'])
    expect(after['.gitignore']).toContain('.speclink/')
    for (const path of Object.keys(before)) expect(after[path]).toBe(before[path])
  })

  it('does not look at a connection file or a spec folder that is there', async () => {
    const other = await serve(hostWith().send)
    const root = codeFolder()
    write(root, '.speclink.yaml', `remote:\n  url: ${other.url}\ntools: []\n`)
    write(root, 'speclink/config.yaml', 'schema: spec-driven\n')
    for (const [key, text] of Object.entries(change('local'))) write(root, `speclink/${key}`, text)
    const before = filesOf(root)
    const { port, send } = hostWith()
    const engine = engineOver(send, root)

    await engine.dispatch(['new', 'change', 'demo'])

    expect(port.doc('acme', 'changes/demo/.meta.yaml')).toBeDefined()
    expect(await engine.dispatch(['list'])).toMatchObject({ changes: [{ name: 'demo' }] })
    expect(filesOf(root)).toEqual(before)
    expect(other.seen).toEqual([])
  })

  // The names the CLI finds for a folder linked to a Server.
  it.each([
    ['spec_dir: docs/specs\n', 'docs/specs'],
    ['tools: []\n', 'openspec'],
    ['tools: []\n', 'speclink'],
    [undefined, 'speclink'],
  ])('leaves the spec folder of the checkout out of a review: %j with %s/', async (settings, folder) => {
    const root = codeFolder()
    if (settings !== undefined) write(root, '.speclink.yaml', settings)
    write(root, `${folder}/config.yaml`, 'schema: spec-driven\n')
    execFileSync('git', ['add', '-A'], { cwd: root })
    execFileSync('git', ['-c', 'commit.gpgsign=false', 'commit', '-q', '-m', 'x'], { cwd: root })
    const engine = engineOver(hostWith(change('demo')).send, root)
    await engine.dispatch(['review', 'prepare', 'demo'])
    write(root, 'src/lib.rs', 'fn b() {}\n')
    write(root, `${folder}/config.yaml`, 'schema: spec-driven\ntdd: true\n')

    await engine.dispatch(['task', 'done', '--change', 'demo', '1'])
    expect(await engine.dispatch(['evidence', 'show', 'demo', '--json'])).toMatchObject({ files: ['src/lib.rs'] })
    expect(await engine.dispatch(['review', 'scope', 'demo', '--json'])).toMatchObject({ paths: ['src/lib.rs'] })
  })

  it('a .speclink.yaml that cannot be read stops the engine from being built', () => {
    const root = codeFolder()
    write(root, '.speclink.yaml', 'spec_dir: [\n')
    const { requests, send } = hostWith()
    const e = thrownBy({ store: { type: 'remote', root, project: 'acme', send } })
    expect(e.message).toMatch(/^createEngine: .*\.speclink\.yaml/)
    expect(e.message).toBe(thrownBy({ store: { type: 'fs', root } }).message)
    expect(requests).toEqual([])
  })

  it('syncs the specs of the host it is on, when two hosts take turns in one folder', async () => {
    const root = codeFolder()
    const proposalOf = async (words: string) => {
      const { send } = hostWith(change('demo', TASKS, `## Why\n\n${words}\n`))
      const given = (await engineOver(send, root).dispatch(APPLY)) as { contextFiles: { proposal: string } }
      return readFileSync(given.contextFiles.proposal, 'utf8')
    }
    expect(await proposalOf('The first host.')).toContain('The first host.')
    expect(await proposalOf('The second host.')).toContain('The second host.')
  })

  it('syncs one at a time when calls for the same folder come at once', async () => {
    const root = codeFolder()
    write(root, '.gitignore', '.speclink/\n')
    const names = Array.from({ length: 8 }, (_, i) => `demo-${i}`)
    const { send } = hostWith(Object.assign({}, ...names.map((name) => change(name))))
    const engine = engineOver(send, root)
    const given = await Promise.all(names.map((name) => engine.dispatch(['instructions', 'apply', '--change', name])))
    for (const value of given) expect(value).not.toHaveProperty('stderr')
  })

  it('keeps the token out of what it gives and writes', async () => {
    const server = await serve(hostWith(change('demo')).send)
    const root = codeFolder()
    const engine = engineAt(server.url, async () => SECRET, root)
    const given = [await engine.dispatch(APPLY), await engine.dispatch(['review', 'prepare', 'demo'])]
    expect(JSON.stringify(given)).not.toContain(SECRET)
    const files = filesOf(root)
    expect(Object.keys(files).filter((path) => path.startsWith('.speclink/')).length).toBeGreaterThan(1)
    expect(JSON.stringify(files)).not.toContain(SECRET)
  })

  it('records the fingerprints that stdin gives for a stamp', async () => {
    const { port, send } = hostWith(change('demo', TASKS.replace('[ ]', '[x]')))
    const engine = engineOver(send)
    await engine.dispatch(['review', 'add-round', 'demo', '--stdin'], { stdin: '**Scope**: src/lib.rs\n\n' })
    const hash = 'a'.repeat(64)
    await engine.dispatch(['review', 'stamp', 'demo', '--stdin'], {
      stdin: JSON.stringify({ scope: [{ path: 'src/lib.rs', hash }] }),
    })
    const meta = port.doc('acme', 'changes/demo/.meta.yaml')!.content
    expect(meta).toContain('reviewed_by: Alice')
    expect(meta).toContain(hash)
  })

  it('lists the repos when the project has several and none was given', async () => {
    const { requests, send } = hostWith(change('demo'), { projects: [project('acme', 'acme', ['backend', 'frontend'])] })
    const e = await rejection(engineOver(send).dispatch(['list']))
    expect(e.message).toContain('backend')
    expect(e.message).toContain('frontend')
    expect(e.message).toContain("'repo' of createEngine's store")
    expect(e.message).not.toMatch(/\.speclink\.yaml|X-Speclink-Repo/)
    expect(requests.map((request) => request.path)).toEqual([`${ACME}/binding`])
    expect(await engineOver(send, codeFolder(), { repo: 'frontend' }).dispatch(['list'])).toHaveProperty('changes')
  })

  it('sends the repo that the handshake confirmed with the requests after it', async () => {
    const { requests, send } = hostWith(change('demo'))
    await engineOver(send).dispatch(['list'])
    expect(requests.map((request) => request.headers['x-speclink-repo'])).toEqual([undefined, 'backend'])
  })

  it('has no export: that is for the host', async () => {
    const { requests, send } = hostWith(change('demo'))
    const e = await rejection(engineOver(send).exportScope())
    expect([e.code, e.message.includes('host.exportScope')]).toEqual(['refused', true])
    expect(requests).toEqual([])
  })

  it('puts two writes of one document in order', async () => {
    const { port, send } = hostWith({ 'config.yaml': 'schema: spec-driven\n' })
    const engine = engineOver(send)
    await Promise.all([
      engine.dispatch(['workflow-config', 'set', 'tdd', 'true']),
      engine.dispatch(['workflow-config', 'set', 'audit', 'true']),
      engine.dispatch(['workflow-config', 'set', 'spec_locale', 'ja']),
    ])
    const config = port.doc('acme', 'config.yaml')!.content
    for (const line of ['tdd: true', 'audit: true', 'spec_locale:']) expect(config).toContain(line)
  })
})

describe('the codes of an engine whose specs are on a Server', () => {
  it('a document that somebody else changed first is revision_conflict', async () => {
    const { host, port, send } = hostWith({ 'config.yaml': 'schema: spec-driven\n' })
    const bob = { id: 'u2', displayName: 'Bob' }
    const racing: Send = async (request) => {
      // Bob's write lands between this engine's read and its write.
      if (request.method === 'PUT') {
        await host.dispatch({ identity: bob, scope: 'acme', argv: ['workflow-config', 'set', 'audit', 'true'] })
      }
      return send(request)
    }
    const e = await rejection(engineOver(racing).dispatch(['workflow-config', 'set', 'tdd', 'true']))
    expect(e.code).toBe('revision_conflict')
    const config = port.doc('acme', 'config.yaml')!.content
    expect([config.includes('audit: true'), config.includes('tdd: true')]).toEqual([true, false])
  })

  it('a failure the engine finds itself has the code and the words of a local folder', async () => {
    const local = codeFolder()
    for (const [key, text] of Object.entries({ ...change('a'), ...change('b') })) write(local, `speclink/${key}`, text)
    const onDisk = createEngine({ store: { type: 'fs', root: local } })
    const onServer = engineOver(hostWith({ ...change('a'), ...change('b') }).send)
    for (const [argv, code] of [
      [['status'], 'invalid_argv'],
      [['show', 'missing'], 'not_found'],
      [['show', 'a', '--item-type', 'task'], 'invalid_argv'],
      [['artifact', 'cat', 'notes', '--change', 'a'], 'invalid_argv'],
      [['validate', 'a', '--specs'], 'invalid_argv'],
      [['change', 'landed', 'missing', '--commit', 'zz'], 'invalid_argv'],
    ] as const) {
      const [here, there] = [await rejection(onDisk.dispatch([...argv])), await rejection(onServer.dispatch([...argv]))]
      expect([argv, there.code, there.message]).toEqual([argv, code, here.message])
      expect(here.code).toBe(code)
    }

    const [empty, none] = [codeFolder(), engineOver(hostWith().send)]
    write(empty, 'speclink/config.yaml', 'schema: spec-driven\n')
    const alone = createEngine({ store: { type: 'fs', root: empty } })
    for (const argv of [['archive'], ['artifact', 'cat', 'proposal'], ['task', 'done', '1']]) {
      const [here, there] = [await rejection(alone.dispatch(argv)), await rejection(none.dispatch(argv))]
      expect([argv, there.code, there.message]).toEqual([argv, here.code, here.message])
      expect(there.code).toBe('not_found')
    }
    expect(await none.dispatch(['status'])).toEqual(await alone.dispatch(['status']))
  })

  /** A host whose answer to `line` is replaced. */
  const answering = (line: string, status: number, content: unknown): Send => {
    const { send } = hostWith(change('demo'))
    return (request) =>
      `${request.method} ${request.path}` === line
        ? { status, headers: {}, body: new TextEncoder().encode(typeof content === 'string' ? content : JSON.stringify(content)) }
        : send(request)
  }

  it.each([
    [401, { status: 401, reason: 'permission_denied', message: 'who are you' }, 'permission_denied', /'send'/],
    [500, 'oops', 'unavailable', /'send'/],
    [503, { status: 503, reason: 'unavailable', message: 'back at noon' }, 'unavailable', /back at noon/],
    [500, { status: 500, reason: 'internal', message: 'the disk is full' }, 'error', /^the Server failed — the disk is full$/],
    [500, { status: 500, reason: 'internal', message: '' }, 'unavailable', /'send'/],
    [409, { status: 409, reason: 'refused', message: 'not now' }, 'refused', /^not now$/],
    [418, 'teapot', 'error', /unexpected server response/],
  ])('an answer with status %i has its code, and no advice for the CLI', async (status, content, code, words) => {
    for (const line of [`GET ${ACME}/binding`, `GET ${ACME}/changes`]) {
      const e = await rejection(engineOver(answering(line, status, content)).dispatch(['list']))
      expect([line, e.code]).toEqual([line, code])
      expect(e.message).toMatch(words)
      expect(e.message).not.toMatch(/speclink auth login|\.speclink\.yaml|SPECLINK_STORE_URL|upgrade the CLI/)
    }
  })

  it('a mistake that the Server answers with 500 is not a Server to try again', async () => {
    const engine = engineOver(hostWith(change('demo')).send)
    const e = await rejection(engine.dispatch(['new', 'change', 'demo']))
    expect(e.code).toBe('error')
    expect(e.message).toContain("Change 'demo' already exists")
  })

  it('a Server that refuses the version header says which versions there are', async () => {
    const words = "incompatible api version — this server speaks version '9', client sent '1'"
    const send = answering(`GET ${ACME}/binding`, 409, { status: 409, reason: 'refused', message: words })
    const e = await rejection(engineOver(send).dispatch(['list']))
    expect([e.code, e.message]).toEqual(['refused', words])
  })

  it('a Server of another API version is refused, with the package as the fix', async () => {
    const binding = {
      actor: { id: 'u1', name: 'Alice' },
      project: { id: 'p', key: 'acme', name: 'Acme' },
      repo: { id: 'r', key: 'backend', name: 'Backend' },
      apiVersion: '99',
      engineVersion: '9.0.0',
    }
    const e = await rejection(engineOver(answering(`GET ${ACME}/binding`, 200, binding)).dispatch(['list']))
    expect(e.code).toBe('refused')
    expect(e.message).toContain('@speclink/engine')
    expect(e.message).not.toContain('CLI')
  })

  it('a note on stderr has no advice for the CLI', async () => {
    const send = answering(`POST ${ACME}/context`, 401, { status: 401, reason: 'permission_denied', message: 'x' })
    const given = (await engineOver(send).dispatch(['instructions', 'apply', '--change', 'demo'])) as { stderr: string }
    expect(given.stderr).toContain('context projection not refreshed')
    expect(given.stderr).toContain("'send'")
    expect(given.stderr).not.toContain('speclink auth login')
  })
})

// Scenario「和 CLI 連到同一個宿主」: one host serves the CLI over HTTP and the
// engine through `send`, as the same user, each on its own copy of the specs
// and of the checkout.
describe('the same host for the CLI and for an engine', () => {
  // The id is there already: one that is made is another one on each side.
  const WITH_ID = TASKS.replace('\n', ' <!-- speclink-task:tsk_01MAQF6YS92EXKDC5S565BS7PH -->\n')

  /** A committed checkout linked to `url`. The same content gives the same commit. */
  function linkedCheckout(url: string): string {
    const root = codeFolder()
    write(root, '.speclink.yaml', `remote:\n  url: ${url}\ntools: []\n`)
    write(root, '.gitignore', '.speclink/\n')
    const env = { ...process.env, GIT_AUTHOR_DATE: '2026-07-01T00:00:00Z', GIT_COMMITTER_DATE: '2026-07-01T00:00:00Z' }
    const git = (...args: string[]) => execFileSync('git', ['-c', 'commit.gpgsign=false', ...args], { cwd: root, env })
    git('add', '-A')
    git('commit', '-q', '-m', 'x')
    return root
  }

  /** The differences there may be: the folder and the times. */
  const comparable = (root: string, value: unknown): unknown =>
    JSON.parse(
      JSON.stringify(value)
        .replaceAll(JSON.stringify(root).slice(1, -1), '<root>')
        .replace(/\d{4}-\d{2}-\d{2}T[\d:.]+(Z|[+-]\d{2}:\d{2})/g, '<time>')
        .replace(/"modifiedAt":\d+/g, '"modifiedAt":0'),
    )

  it('gives the same results, documents and files', async () => {
    const port = memoryPort()
    const both = [project('acme', 'cli'), project('twin', 'sdk')]
    const host = createHost({ store: port.store, scopes: () => both as never })
    const send: Send = (request) => host.handleRequest(request, ALICE)
    const server = await serve(send)
    const [cliRoot, sdkRoot] = [linkedCheckout(server.url), linkedCheckout(server.url)]
    const engine = createEngine({ store: { type: 'remote', root: sdkRoot, project: 'twin', send } })

    /** One verb on both sides: the results must be the same. */
    const same = (argv: string[], stdin?: string, gives?: object) => compared(argv, stdin, 0, gives)
    /** One verb that fails on both sides, with the same words. */
    const sameFailure = (argv: string[]) => compared(argv, undefined, 1)
    /** `gives`: the object of a verb that the CLI has no --json for. */
    async function compared(argv: string[], stdin: string | undefined, code: number, gives?: object) {
      const cli = await cliRunAsync(cliRoot, argv, stdin, { SPECLINK_TOKEN: SECRET })
      const sdk: any = await engine.dispatch(argv, { stdin }).catch((e) => e)
      const [here, there] = [(value: unknown) => comparable(cliRoot, value), (value: unknown) => comparable(sdkRoot, value)]
      const failure = sdk instanceof Error ? `Error: ${sdk.message}\n` : undefined
      expect([argv, cli.code, failure]).toEqual([argv, code, code === 0 ? undefined : cli.stderr])
      if (failure !== undefined) return
      const { output, stderr, ...rest } = sdk
      const value = Array.isArray(sdk) ? sdk : rest
      expect([argv, there(stderr ?? '')]).toEqual([argv, here(cli.stderr)])
      if (argv.includes('--json')) expect([argv, there(value)]).toEqual([argv, here(JSON.parse(cli.stdout))])
      else if (gives !== undefined) expect([argv, there(value)]).toEqual([argv, gives])
      else expect([argv, there(sdk)]).toEqual([argv, { ...(cli.stderr && { stderr: here(cli.stderr) }), output: here(cli.stdout) }])
    }

    await same(['list', '--json'])
    await same(['new', 'change', 'demo'])
    await same(['new', 'artifact', 'proposal', '--change', 'demo', '--stdin', '--json'], `${PROPOSAL}\n## Impact\n\n- Affected code:\n  - \`src/lib.rs\`\n`)
    await same(['new', 'artifact', 'spec', 'api-quota', '--new', '--change', 'demo', '--stdin', '--json'], DELTA)
    await same(['new', 'artifact', 'tasks', '--change', 'demo', '--stdin', '--json'], WITH_ID)
    await same(['validate', 'demo', '--json'])
    await same(['claim', 'demo', '--json'])
    await same(['review', 'prepare', 'demo'])
    await same(['in-progress', 'add', 'demo'])
    await same(['instructions', 'apply', '--change', 'demo', '--json'])
    for (const root of [cliRoot, sdkRoot]) write(root, 'src/lib.rs', 'fn a() {}\nfn quota() {}\n')
    await same(['task', 'done', '--change', 'demo', '1', '--json'])
    await same(['evidence', 'show', 'demo', '--json'])
    await same(['drift', 'demo', '--json'])
    await same(['review', 'scope', 'demo', '--json'])
    await same(['review', 'add-round', 'demo', '--stdin'], '**Scope**: src/lib.rs\n\n', { change: 'demo', round: 1 })
    await same(['review', 'show', 'demo', '--json'])
    await same(['review', 'stamp', 'demo'], undefined, { change: 'demo' })
    await same(['status', '--change', 'demo', '--json'])
    await sameFailure(['status', '--change', 'missing'])
    await same(['archive', 'demo', '-y'])
    await same(['list', '--archived', '--json'])
    await same(['show', 'api-quota', '--item-type', 'spec', '--json'])
    await sameFailure(['task', 'done', '1'])
    await sameFailure(['archive', '--all', '-y'])

    const documents = async (scope: string) =>
      (await host.exportScope({ identity: ALICE, scope })).documents.map(({ key, content }) => [key, content])
    const [cliDocs, sdkDocs] = [await documents('cli'), await documents('sdk')]
    expect(cliDocs.length).toBeGreaterThan(4)
    expect(comparable(sdkRoot, sdkDocs)).toEqual(comparable(cliRoot, cliDocs))
    const [cliFiles, sdkFiles] = [filesOf(cliRoot), filesOf(sdkRoot)]
    // An engine over `send` does not know which Server it is on, so it leaves
    // this line out, and downloads the specs at every sync.
    const MANIFEST = '.speclink/context/manifest.json'
    const source = /\n *"source": .*/
    expect(cliFiles[MANIFEST]).toMatch(source)
    cliFiles[MANIFEST] = cliFiles[MANIFEST].replace(source, '')
    expect(comparable(sdkRoot, sdkFiles)).toEqual(comparable(cliRoot, cliFiles))
  })
})
