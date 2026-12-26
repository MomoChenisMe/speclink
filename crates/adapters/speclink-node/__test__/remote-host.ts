// A Server for the engine tests: a host of this package over a memory store,
// reached through its `send`, or through an HTTP server in front of it.
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs'
import { createServer, type Server } from 'node:http'
import type { AddressInfo } from 'node:net'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { afterEach } from 'vitest'

import { createHost } from '../index.js'
import type { HostRequest, HostResponse } from '../index'
import { initGitIdentity, projectFiles } from './helpers'
import { memoryPort } from './memory-port'

export const API = '/api/speclink/v1'
export const ACME = `${API}/projects/acme`
export const ALICE = { id: 'u1', displayName: 'Alice' }
export const META = 'schema: spec-driven\ncreated: 2026-07-01\n'
export const PROPOSAL = '## Why\n\nClients can use up the API.\n'
export const TASKS = '- [ ] 1.1 Limit the clients\n'

export type Send = (request: HostRequest) => HostResponse | null | Promise<HostResponse | null>

export const cleanups: (() => unknown)[] = []
afterEach(async () => {
  for (const cleanup of cleanups.splice(0)) await cleanup()
})

export function write(root: string, path: string, text: string) {
  const file = join(root, ...path.split('/'))
  mkdirSync(dirname(file), { recursive: true })
  writeFileSync(file, text)
}

/** A folder with code and nothing of Speclink's. */
export function codeFolder(): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'speclink-node-remote-')))
  cleanups.push(() => rmSync(root, { recursive: true, force: true, maxRetries: 5 }))
  write(root, 'src/lib.rs', 'fn a() {}\n')
  initGitIdentity(root)
  return root
}

/** The files of `root`, git's own left out. */
export const filesOf = (root: string) =>
  Object.fromEntries(Object.entries(projectFiles(root)).filter(([path]) => !path.startsWith('.git/')))

/** The documents of change `name`, by store key. */
export const change = (name: string, tasks = TASKS, proposal = PROPOSAL) => ({
  [`changes/${name}/.meta.yaml`]: META,
  [`changes/${name}/proposal.md`]: proposal,
  [`changes/${name}/tasks.md`]: tasks,
})

export const project = (key: string, scope: string, repos = ['backend'], canWrite = true) => ({
  key,
  name: key,
  repos: repos.map((repo) => ({ key: repo, name: repo, scope, canWrite, canWritePolicy: canWrite })),
})

/**
 * A host with project `acme` (scope `acme`) and its `docs`, and the requests
 * that came through `send`.
 */
export function hostWith(docs: Record<string, string> = {}, options: { projects?: object[]; hooks?: object; skills?: string[] } = {}) {
  const port = memoryPort()
  port.seed('acme', docs)
  const host = createHost({
    store: port.store,
    scopes: () => (options.projects ?? [project('acme', 'acme')]) as never,
    hooks: options.hooks as never,
    ...(options.skills && { skills: options.skills }),
  })
  const requests: HostRequest[] = []
  const send: Send = (request) => {
    requests.push(request)
    return host.handleRequest(request, ALICE)
  }
  return { host, port, requests, send }
}

/** A request as an HTTP server saw it. */
export type Seen = { line: string; authorization?: string; headers: Record<string, unknown>; body: string }

/**
 * An HTTP server in front of `send`. `gate` can answer a request in place of
 * it, by the token that came, with a status.
 */
export async function serve(send: Send, gate: (token: string, line: string) => number | undefined = () => undefined) {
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

/** The Server behind `send` from before the capabilities `names`: its handshake does not declare them. */
export const without = (names: string[], send: Send): Send => async (request) => {
  const answer = await send(request)
  if (!request.path.endsWith('/binding')) return answer
  const binding = JSON.parse(new TextDecoder().decode(answer!.body))
  for (const name of names) {
    if (!(name in binding.capabilities)) throw new Error(`the handshake has no capability '${name}'`)
    delete binding.capabilities[name]
  }
  return { ...answer!, body: new TextEncoder().encode(JSON.stringify(binding)) }
}
