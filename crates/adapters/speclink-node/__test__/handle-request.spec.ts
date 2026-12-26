// node-sdk「host.handleRequest 與 createHost 的入口設定」: the host kit's HTTP
// door for a host's one route, over a JS store port.
import { describe, expect, it } from 'vitest'

import { commandNames, createHost, skills } from '../index.js'
import { rejection } from './helpers'
import { memoryPort } from './memory-port'

const API = '/api/speclink/v1'
const ALICE = { id: 'u_42', displayName: 'Alice' }
const META = 'schema: spec-driven\n'
const TASKS = '## 1. Work\n\n- [ ] 1.1 First task\n'

/** Project alpha with one repo, web, on scope s1, writable. */
const ONE_REPO = [
  { key: 'alpha', name: 'Alpha', repos: [{ key: 'web', name: 'Web', scope: 's1', canWrite: true, canWritePolicy: true }] },
]

type Request = { method: string; path: string; query?: string; headers: Record<string, string>; body?: Uint8Array }

function request(method: string, path: string, body?: unknown): Request {
  return {
    method,
    path,
    headers: { 'x-speclink-api-version': '1', 'content-type': 'application/json' },
    body: body === undefined ? undefined : new TextEncoder().encode(JSON.stringify(body)),
  }
}

function alpha(tail: string) {
  return `${API}/projects/alpha/${tail}`
}

function json(response: { body: Uint8Array } | null): any {
  expect(response).not.toBeNull()
  return JSON.parse(new TextDecoder().decode(response!.body))
}

describe('host.handleRequest', () => {
  it('serves a handshake, a create and a list over a JS store, committing once', async () => {
    const port = memoryPort()
    const host = createHost({ store: port.store, scopes: () => ONE_REPO })

    const handshake = await host.handleRequest(request('GET', alpha('binding')), ALICE)
    const created = await host.handleRequest(request('POST', alpha('changes'), { name: 'demo' }), ALICE)
    const listed = await host.handleRequest(request('GET', alpha('changes')), ALICE)

    expect([handshake?.status, created?.status, listed?.status]).toEqual([200, 200, 200])
    expect(json(handshake).actor).toEqual({ id: 'u_42', name: 'Alice' })
    expect(json(handshake).capabilities.events.polling).toEqual({ url: '/sync-state', etag: true })
    expect(json(created).name).toBe('demo')
    expect(created?.headers.etag).toMatch(/^"\d+"$/)
    expect(created?.headers['content-type']).toBe('application/json')
    expect(json(listed).changes.map((c: { name: string }) => c.name)).toEqual(['demo'])
    expect(created?.body).toBeInstanceOf(Uint8Array)
    expect(port.calls.commit).toBe(1)
  })

  it('answers polling with 304 while the scope is unchanged, and 200 after a commit', async () => {
    const host = createHost({ store: memoryPort().store, scopes: () => ONE_REPO })
    const listed = await host.handleRequest(request('GET', alpha('changes')), ALICE)
    const etag = listed!.headers.etag
    const poll = () => {
      const req = request('GET', alpha('sync-state'))
      req.headers['if-none-match'] = etag
      return host.handleRequest(req, ALICE)
    }

    const unchanged = await poll()
    expect(unchanged?.status).toBe(304)
    expect(unchanged?.headers.etag).toBe(etag)
    expect(unchanged?.body.length).toBe(0)

    await host.handleRequest(request('POST', alpha('changes'), { name: 'demo' }), ALICE)
    const changed = await poll()
    expect(changed?.status).toBe(200)
    expect(changed?.headers.etag).not.toBe(etag)
  })

  it('answers a null identity with 401', async () => {
    const port = memoryPort()
    const host = createHost({ store: port.store, scopes: () => ONE_REPO })

    const response = await host.handleRequest(request('GET', alpha('changes')), null)

    expect(response?.status).toBe(401)
    expect(json(response).reason).toBe('permission_denied')
    expect(port.calls.list + port.calls.read + port.calls.commit).toBe(0)
  })

  it('resolves to null for a path that is not the door’s', async () => {
    const host = createHost({ store: memoryPort().store, scopes: () => ONE_REPO })
    expect(await host.handleRequest(request('GET', '/healthz'), ALICE)).toBeNull()
  })

  it('shares the hooks with host.dispatch, with the same message', async () => {
    const port = memoryPort()
    port.seed('s1', { 'changes/demo/.meta.yaml': META, 'changes/demo/tasks.md': TASKS })
    const host = createHost({
      store: port.store,
      scopes: () => ONE_REPO,
      hooks: {
        beforeCommand: (info: { command: string }) =>
          info.command === 'archive' ? { allow: false, reason: '程式碼還沒合併' } : undefined,
      },
    })

    const viaTool = await rejection(host.dispatch({ identity: ALICE, scope: 's1', argv: ['archive', 'demo'] }))
    const viaDoor = await host.handleRequest(request('POST', alpha('changes/demo/archive')), ALICE)

    expect(viaTool.code).toBe('refused')
    expect(viaDoor?.status).toBe(409)
    expect(json(viaDoor).reason).toBe('refused')
    expect(json(viaDoor).message).toBe(viaTool.message)
    expect(viaTool.message).toBe('程式碼還沒合併')
  })

  // node-sdk「SDK 匯出命令名稱清單」「看板排序的寫入也用清單裡的名稱」
  it('asks beforeCommand about a board order write under a name of commandNames', async () => {
    const port = memoryPort()
    const asked: string[] = []
    const host = createHost({
      store: port.store,
      scopes: () => ONE_REPO,
      hooks: {
        beforeCommand: ({ command }: { command: string }) => {
          asked.push(command)
        },
      },
    })
    const read = await host.handleRequest(request('GET', alpha('board-order')), ALICE)
    // The read asked as get-board-order; only the write is looked at here.
    asked.length = 0
    const put = request('PUT', alpha('board-order'), { content: '{"changes":{}}' })
    put.headers['if-match'] = read!.headers.etag

    const response = await host.handleRequest(put, ALICE)

    expect(response?.status).toBe(200)
    expect(asked).toEqual(['put-board-order'])
    expect(commandNames).toContain('put-board-order')
    expect(port.commits.map(({ commit }) => commit.command)).toEqual(['put-board-order'])
  })

  // node-sdk「SDK 匯出命令名稱清單」「入口的讀取也用清單裡的名稱」
  it('asks beforeCommand about the door’s reads under names of commandNames, committing nothing', async () => {
    const port = memoryPort()
    port.seed('s1', { 'changes/demo/.meta.yaml': META, 'changes/demo/tasks.md': TASKS, 'config.yaml': META })
    const asked: string[] = []
    const host = createHost({
      store: port.store,
      scopes: () => ONE_REPO,
      hooks: {
        beforeCommand: ({ command }: { command: string }) => {
          asked.push(command)
        },
      },
    })
    const search = request('GET', alpha('search'))
    search.query = 'q=auth'
    const commitsBefore = port.calls.commit

    const statuses: (number | undefined)[] = []
    for (const req of [
      request('GET', alpha('board-order')),
      search,
      request('POST', alpha('context'), {}),
      request('GET', alpha('config')),
      request('GET', alpha('archived')),
    ]) {
      statuses.push((await host.handleRequest(req, ALICE))?.status)
    }

    expect(statuses).toEqual([200, 200, 200, 200, 200])
    expect(asked).toEqual(['get-board-order', 'workspace-search', 'context-snapshot', 'workflow-config-show', 'list'])
    for (const name of asked) expect(commandNames).toContain(name)
    expect(port.calls.commit).toBe(commitsBefore)
  })

  // node-sdk「只放行舊名稱的掛鉤擋下新的讀取」
  it('lets a hook that allows only the 57 names from before refuse the search with its reason', async () => {
    // The four names that upgrade added, and the names added after it.
    const added = ['get-board-order', 'workspace-search', 'context-snapshot', 'spec-drift', 'discuss-set-cut', 'stamp-carry']
    const before = new Set(commandNames.filter((name) => !added.includes(name)))
    expect(before.size).toBe(57)
    const port = memoryPort()
    const host = createHost({
      store: port.store,
      scopes: () => ONE_REPO,
      hooks: {
        beforeCommand: ({ command }: { command: string }) =>
          before.has(command) ? undefined : { allow: false, reason: '這個命令還沒有開放' },
      },
    })
    const search = request('GET', alpha('search'))
    search.query = 'q=auth'

    const response = await host.handleRequest(search, ALICE)

    expect(response?.status).toBe(409)
    expect(json(response).reason).toBe('refused')
    expect(json(response).message).toBe('這個命令還沒有開放')
  })

  // 稽核（door-reads-ask-before-command）：掛鉤拋錯時，入口的讀取不放行，儲存沒有收到呼叫。
  it('does not let a door read through when beforeCommand throws', async () => {
    const port = memoryPort()
    port.seed('s1', { 'changes/demo/.meta.yaml': META, 'changes/demo/tasks.md': TASKS })
    const host = createHost({
      store: port.store,
      scopes: () => ONE_REPO,
      hooks: {
        beforeCommand: () => {
          throw new Error('the rules database is down')
        },
      },
    })
    const before = { ...port.calls }

    for (const req of [request('GET', alpha('changes/demo/drift')), request('POST', alpha('context'), {})]) {
      const error = await rejection(host.handleRequest(req, ALICE))
      expect(error.code).toBe('internal')
    }
    expect(port.calls).toEqual(before)
  })

  // node-sdk「beforeCommand 放行時回傳 fields」：經入口的封存，`fields` 的形狀不對時 Promise 以
  // internal 拒絕（和掛鉤拋錯一樣）；形狀對但不合自由欄位的規則時是 500 的回應；欄位合規則但
  // 變更容不下時是 409 的回應。都不封存。
  it('ends an archive request on the fields of a beforeCommand allow, and archives nothing', async () => {
    const DONE = '## 1. Work\n\n- [x] 1.1 First task\n'
    const archiveWith = async (fields: unknown, meta = META) => {
      const port = memoryPort()
      port.seed('s1', { 'changes/demo/.meta.yaml': meta, 'changes/demo/tasks.md': DONE })
      const host = createHost({
        store: port.store,
        scopes: () => ONE_REPO,
        hooks: { beforeCommand: (info) => (info.command === 'archive' ? ({ allow: true, fields } as never) : undefined) },
      })
      const commits = port.calls.commit
      const settled = await host.handleRequest(request('POST', alpha('changes/demo/archive')), ALICE).then(
        (response) => ({ response }),
        (error: Error & { code?: string }) => ({ error }),
      )
      expect(port.calls.commit, JSON.stringify(fields)).toBe(commits)
      expect(port.doc('s1', 'changes/demo/.meta.yaml')?.content, JSON.stringify(fields)).toBe(meta)
      return settled
    }

    for (const fields of [{ n: 1 }, null]) {
      const { error } = (await archiveWith(fields)) as { error: Error & { code?: string } }
      expect(error?.code, JSON.stringify(fields)).toBe('internal')
      expect(error.message, JSON.stringify(fields)).toMatch(/^beforeCommand: fields/)
    }

    const { response } = (await archiveWith({ 'Bad Key': 'x' })) as { response: { status: number; body: Uint8Array } }
    expect(response?.status).toBe(500)
    expect(json(response).reason).toBe('internal')
    expect(json(response).message).toMatch(/^beforeCommand: fields/)

    const full = `${META}fields:\n${Array.from({ length: 32 }, (_, i) => `  k${String(i).padStart(2, '0')}: "v"\n`).join('')}`
    const refused = (await archiveWith({ 'host.archive-basis': 'commit' }, full)) as { response: { status: number; body: Uint8Array } }
    expect(refused.response?.status).toBe(409)
    expect(json(refused.response).reason).toBe('refused')
    expect(json(refused.response).message).toContain("'demo'")
  })

  // host-kit「入口的文件讀取先問執行前掛鉤」：四個新名稱不是引擎命令，掛鉤的 read 不接受它們。
  it('does not let the read function of beforeCommand take the four names of the door’s own reads', async () => {
    const port = memoryPort()
    port.seed('s1', { 'changes/demo/.meta.yaml': META, 'changes/demo/tasks.md': TASKS })
    const codes: Record<string, string> = {}
    const host = createHost({
      store: port.store,
      scopes: () => ONE_REPO,
      hooks: {
        beforeCommand: async (_info, { read }) => {
          for (const name of ['get-board-order', 'workspace-search', 'context-snapshot', 'spec-drift']) {
            codes[name] = (await rejection(read([name]))).code
          }
        },
      },
    })

    const response = await host.handleRequest(request('GET', alpha('board-order')), ALICE)

    expect(response?.status).toBe(200)
    expect(codes).toEqual({
      'get-board-order': 'invalid_argv',
      'workspace-search': 'invalid_argv',
      'context-snapshot': 'invalid_argv',
      'spec-drift': 'invalid_argv',
    })
  })

  // node-sdk「beforeCommand 的讀取函式」「handleRequest 進來的呼叫也有 read」
  it('gives beforeCommand the read function on a request too', async () => {
    const port = memoryPort()
    port.seed('s1', { 'changes/demo/.meta.yaml': META, 'changes/demo/tasks.md': '## 1. Work\n\n- [x] 1.1 First task\n' })
    const host = createHost({
      store: port.store,
      scopes: () => ONE_REPO,
      hooks: {
        beforeCommand: async (info, { read }) => {
          if (info.command !== 'archive') return
          const shown = (await read(['show', info.params.change as string, '--json'])) as { landed?: unknown }
          if (!shown.landed) return { allow: false, reason: '程式碼還沒落地' }
        },
      },
    })

    const viaDoor = await host.handleRequest(request('POST', alpha('changes/demo/archive')), ALICE)

    expect(viaDoor?.status).toBe(409)
    expect(json(viaDoor).reason).toBe('refused')
    expect(json(viaDoor).message).toBe('程式碼還沒落地')
    expect(port.calls.commit).toBe(0)
  })

  it('waits for an async scopes function', async () => {
    const host = createHost({
      store: memoryPort().store,
      scopes: async () => {
        await new Promise((resolve) => setTimeout(resolve, 20))
        return ONE_REPO
      },
    })

    const response = await host.handleRequest(request('GET', alpha('changes')), ALICE)

    expect(response?.status).toBe(200)
    expect(json(response).changes).toEqual([])
  })

  it('answers 503 when scopes throws', async () => {
    const host = createHost({
      store: memoryPort().store,
      scopes: () => {
        throw new Error('db at 10.0.0.7 refused the connection')
      },
    })

    const response = await host.handleRequest(request('GET', alpha('changes')), ALICE)

    expect(response?.status).toBe(503)
    expect(json(response).reason).toBe('unavailable')
    expect(json(response).message).not.toContain('10.0.0.7')
  })

  it('answers the login-method declaration without an identity', async () => {
    const host = createHost({
      store: memoryPort().store,
      authMethods: { methods: ['browser'], browser: { issuer: 'https://id.example.com', clientId: 'speclink' } },
    })

    const response = await host.handleRequest({ method: 'GET', path: `${API}/auth-methods`, headers: {} }, null)

    expect(response?.status).toBe(200)
    expect(json(response)).toEqual({
      methods: ['browser'],
      browser: { issuer: 'https://id.example.com', clientId: 'speclink', scopes: [] },
    })
  })

  it('answers a method it does not take with 405', async () => {
    const port = memoryPort()
    const host = createHost({ store: port.store, scopes: () => ONE_REPO })

    const response = await host.handleRequest(request('PATCH', alpha('changes')), ALICE)

    expect(response?.status).toBe(405)
    expect(port.calls.list + port.calls.read + port.calls.commit).toBe(0)
  })

  it('declares the push streams the host gives in the handshake', async () => {
    const host = createHost({
      store: memoryPort().store,
      scopes: () => ONE_REPO,
      pushTransports: [{ type: 'sse', url: 'https://host.example/events', resume: true }],
    })

    const handshake = await host.handleRequest(request('GET', alpha('binding')), ALICE)

    expect(json(handshake).capabilities.events.transports).toEqual([
      { type: 'sse', url: 'https://host.example/events', resume: true },
    ])
  })

  it('rejects with internal when scopes answers in another shape', async () => {
    const host = createHost({
      store: memoryPort().store,
      // canWritePolicy is missing: a switch has no default.
      scopes: () => [{ key: 'alpha', name: 'Alpha', repos: [{ key: 'web', name: 'Web', scope: 's1', canWrite: true }] }],
    })

    const error = await rejection(host.handleRequest(request('GET', alpha('changes')), ALICE))

    expect(error.code).toBe('internal')
    expect(error.message).toContain('canWritePolicy')
  })

  it('throws at createHost for a declaration of another shape', () => {
    expect(() => createHost({ store: memoryPort().store, authMethods: { method: ['token'] } as never })).toThrow(
      /authMethods/,
    )
    expect(() => createHost({ store: memoryPort().store, scopes: 'alpha' as never })).toThrow(/scopes must be a function/)
  })
})

// node-sdk「createHost 的技能清單」: the host chooses which skills the door
// gives a client; it has no way to change their text.
describe('createHost skills', () => {
  type TestHost = ReturnType<typeof createHost>

  /** The names of the skills the door gives `tool`. */
  async function skillNames(host: TestHost, tool = 'claude'): Promise<string[]> {
    const response = await host.handleRequest(request('POST', alpha('skills'), { targets: [{ tool }] }), ALICE)
    expect(response?.status).toBe(200)
    return json(response).targets[0].skills.map((s: { name: string }) => s.name)
  }

  it('gives only the two skills the host lists', async () => {
    const host = createHost({ store: memoryPort().store, scopes: () => ONE_REPO, skills: ['discuss', 'propose'] })
    expect(await skillNames(host)).toEqual(['discuss', 'propose'])
  })

  it('gives every skill of the engine when the list is absent, the worktree two by the scope’s config', async () => {
    const host = createHost({ store: memoryPort().store, scopes: () => ONE_REPO })
    const worktree = ['apply-with-worktree', 'worktree-merge']
    const all = skills.list().map((s: { name: string }) => s.name).sort()

    expect(await skillNames(host)).toEqual(all.filter((name: string) => !worktree.includes(name)))

    const revision = json(await host.handleRequest(request('GET', alpha('config')), ALICE)).revision
    const written = await host.handleRequest(
      request('PUT', alpha('config'), { content: 'schema: spec-driven\nworktree: true\n', expectedRevision: revision }),
      ALICE,
    )
    expect(written?.status).toBe(200)
    expect(await skillNames(host)).toEqual(all)
  })

  it('declares the skill version in the handshake', async () => {
    const host = createHost({ store: memoryPort().store, scopes: () => ONE_REPO, skills: ['discuss'] })
    const handshake = json(await host.handleRequest(request('GET', alpha('binding')), ALICE))
    expect(handshake.capabilities.skills.version).toMatch(/^v\d+\.\d+\.\d+$/)

    const withText = await host.handleRequest(
      request('POST', alpha('skills'), { targets: [{ tool: 'claude' }], contents: true }),
      ALICE,
    )
    expect(json(withText).version).toBe(handshake.capabilities.skills.version)
    expect(json(withText).targets[0].skills[0].content).toContain(`version: "${handshake.capabilities.skills.version}"`)
  })

  it('throws at createHost, at once, for a name the engine does not have', () => {
    const port = memoryPort()
    expect(() => createHost({ store: port.store, skills: ['discuss', 'no-such-skill'] })).toThrow(/no-such-skill/)
    expect(() => createHost({ store: port.store, skills: ['discuss', 'no-such-skill'] })).not.toThrow(/'discuss'/)
    expect(port.calls.list + port.calls.read + port.calls.commit).toBe(0)
  })

  it('throws at createHost for an empty list', () => {
    // No skill for any checkout is not what leaving the list out means.
    expect(() => createHost({ store: memoryPort().store, skills: [] })).toThrow(/empty/)
  })

  it('throws at createHost for a list of another shape', () => {
    expect(() => createHost({ store: memoryPort().store, skills: 'discuss' as never })).toThrow(/skills/)
    expect(() => createHost({ store: memoryPort().store, skills: [{ name: 'discuss', body: 'mine' }] as never })).toThrow(
      /skills/,
    )
  })

  it('leaves skills.render and host.dispatch as they are', async () => {
    const before = skills.render('archive', { target: 'claude', invocation: 'cli' })
    const host = createHost({ store: memoryPort().store, scopes: () => ONE_REPO, skills: ['discuss'] })
    expect(skills.render('archive', { target: 'claude', invocation: 'cli' })).toBe(before)
    expect(before).toContain('speclink-archive')

    const listed = (await host.dispatch({ identity: ALICE, scope: 's1', argv: ['list', '--json'] })) as {
      changes: unknown[]
    }
    expect(listed.changes).toEqual([])
  })
})
