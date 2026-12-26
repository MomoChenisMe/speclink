'use strict'

// Public entry of @speclink/engine. The generated `binding.js` loads the
// platform-specific native addon; this wrapper shapes the public API:
// createEngine and createHost, Promise-based dispatch, and Error objects
// carrying a semantic `code` property.

const binding = require('./binding.js')

class Engine {
  #native

  constructor(native) {
    this.#native = native
  }

  /**
   * Dispatch one speclink verb. `argv` mirrors the CLI vocabulary
   * (e.g. ['list', '--json']); `options.stdin` carries content for verbs
   * that read stdin in the CLI (e.g. `new artifact --stdin`).
   */
  async dispatch(argv, options) {
    checkArgv(argv, 'dispatch(argv)')
    return unwrap(await this.#native.dispatch(argv, options?.stdin))
  }

  /** The skills for this engine's environment: `{ version, source, skills }`. */
  async skills(options = {}) {
    const refuse = (message) => {
      throw Object.assign(new TypeError(`engine.skills: ${message}`), { code: 'invalid_argv' })
    }
    if (!isPlainObject(options)) refuse(`options must be a plain object ({ ${SKILLS_OPTIONS.join(', ')} })`)
    const unknown = unknownKeys(options, SKILLS_OPTIONS)
    if (unknown.length > 0) refuse(`unknown options: ${unknown.join(', ')} (the options are ${SKILLS_OPTIONS.join(', ')})`)
    // A key that holds `undefined` is refused too: it is often a setting that is missing.
    const values = SKILLS_OPTIONS.map((key) => {
      if (!(key in options)) return undefined
      const value = options[key]
      return typeof value === 'string' ? value : refuse(`${key} must be a string (leave the key out for its default)`)
    })
    return unwrap(await this.#native.skills(...values))
  }

  /** The `speclink` tool for an Agent whose calls go to `dispatch` of this engine. */
  agentTool(options) {
    const description = this.#native.agentToolDescription(excludeOf(options, 'engine.agentTool'))
    return { name: agentTool.name, description, inputSchema: agentTool.inputSchema }
  }

  /** Every document of the local project as a bundle by key, for host.importScope. */
  async exportScope() {
    return JSON.parse(unwrap(await this.#native.exportScope()))
  }
}

function checkArgv(argv, caller) {
  if (!Array.isArray(argv) || argv.some((a) => typeof a !== 'string')) {
    throw new TypeError(`${caller}: argv must be an array of strings`)
  }
}

/** The keys of `object` that are not in `known`: a misspelled key must fail, not read as left out. */
const unknownKeys = (object, known) => Object.keys(object).filter((key) => !known.includes(key))

const SKILLS_OPTIONS = ['target', 'invocation', 'toolName']

/** Whether `value` is an object made with `{}`: a Map or a class instance has no key of its own to check. */
function isPlainObject(value) {
  const proto = value !== null && typeof value === 'object' ? Object.getPrototypeOf(value) : undefined
  return proto === Object.prototype || proto === null
}

/** The native envelope as a value, or an Error carrying its `code`. */
function unwrap(envelope) {
  if (envelope.ok) return envelope.value
  const err = new Error(envelope.message)
  err.code = envelope.code
  // Only an export or an import failure with a code has one: `'reason' in
  // err` is false for every other failure.
  if ('reason' in envelope) err.reason = envelope.reason
  // Only a local export failure about one change has these two: the change's
  // folder name and its data file's path from the project root.
  if ('change' in envelope) err.change = envelope.change
  if ('path' in envelope) err.path = envelope.path
  // Only a bulk archive that failed has these two: the text it had put out by
  // then, and the notes to stderr that go with it, when there are any.
  if ('output' in envelope) err.output = envelope.output
  if ('stderr' in envelope) err.stderr = envelope.stderr
  throw err
}

/**
 * The invoker the native side calls through one ThreadsafeFunction, for the
 * host kit's store port, its hooks and the conformance harness alike: runs
 * `target[method](...args)` (plain values and Promises both accepted,
 * synchronous throws captured) and settles exactly once with `(error, value)`.
 * The error carries the thrown object's `code`, `message`, `key` and `actual`.
 * Every caller builds `target` with the functions the native side names.
 */
function makeInvoker(target) {
  return (method, args, settle) => {
    // The error crosses as JSON text, like an `asJson` result.
    const fail = (fields) => settle(JSON.stringify(fields), null)
    Promise.resolve()
      .then(() => target[method](...args))
      .then(
        (value) => settle(null, value === undefined ? null : value),
        (e) => fail(thrownFields(e)),
      )
      // The settle must happen once, also when the thrown value cannot be read.
      .catch(() => fail({ message: 'the function failed with a value that cannot be read' }))
  }
}

/** Text of any value; a value whose conversion throws gets a fixed text. */
function asText(value) {
  try {
    return String(value)
  } catch {
    return 'a value that cannot be shown as text'
  }
}

function thrownFields(e) {
  const isObject = e !== null && (typeof e === 'object' || typeof e === 'function')
  const actual = isObject ? e.actual : undefined
  return {
    code: isObject && e.code != null ? asText(e.code) : null,
    message: isObject && e.message !== undefined ? asText(e.message) : asText(e),
    key: isObject && typeof e.key === 'string' ? e.key : null,
    // JSON writes NaN and Infinity as null, which reads as "no document":
    // they cross as text instead, so the native side refuses them.
    actual: typeof actual === 'number' && !Number.isFinite(actual) ? String(actual) : (actual ?? null),
  }
}

/** The three forms of `options.store`, for the messages of `createEngine`. */
const STORES =
  "{ type: 'fs', root }, { type: 'remote', root, project, send } or { type: 'remote', root, url, token }"

/**
 * Build an engine over the code in `store.root`, with the specs in that
 * folder or on a Server:
 *
 * - `{ type: 'fs', root, specDir? }`: the folder's own spec folder;
 * - `{ type: 'remote', root, project, repo?, send }`: a Server your function
 *   `send` reaches;
 * - `{ type: 'remote', root, url, repo?, token }`: a Server the engine
 *   connects to.
 *
 * A store of your own goes to `createHost`, as three functions (list, read,
 * commit). Nothing connects, and no function is called, before the first
 * `dispatch`.
 *
 * `options.actor` ("Name <email>") is the operator every stamp an engine over
 * a local folder writes is attributed to; without it the engine uses the
 * project's git identity. A Server records the user it verified.
 */
function createEngine(options) {
  const store = options?.store
  if (!store || typeof store !== 'object') {
    throw new TypeError(
      `createEngine: options.store must be an object — pass ${STORES}, or use createHost for a custom store (list, read, commit)`,
    )
  }
  // `type` is the only property read before this check, so an object of
  // another shape gets none of its methods called.
  const { type } = store
  if (type !== 'fs' && type !== 'remote') {
    throw new TypeError(
      `createEngine: a store is ${STORES} — use createHost for a custom store (list, read, commit)`,
    )
  }
  const actor = options?.actor
  if (type === 'remote') {
    if (actor !== undefined) {
      throw new TypeError(
        "createEngine: options.actor is for a store of type 'fs' — a Server records the user it verified, so leave actor out",
      )
    }
    return new Engine(remoteEngine(store))
  }
  // The operator identity is bound here, once — dispatch never takes one.
  if (actor !== undefined && typeof actor !== 'string') {
    throw new TypeError("createEngine: options.actor must be a string (\"Name <email>\")")
  }
  // Each property is read once: the value that was checked is the value used.
  const { root, specDir } = store
  if (typeof root !== 'string') {
    throw new TypeError("createEngine: fs store requires a string 'root'")
  }
  return new Engine(binding.engineFromFs(root, specDir, actor))
}

const REMOTE_FIELDS = ['type', 'root', 'project', 'repo', 'send', 'url', 'token']

/**
 * The native engine of a remote store. A wrong field throws here: at the first
 * dispatch it would look like a failure of the Server. No message shows a
 * value, which can be a token or a URL with one.
 */
function remoteEngine(store) {
  const refuse = (message) => {
    throw new TypeError(`createEngine: ${message}`)
  }
  const unknown = unknownKeys(store, REMOTE_FIELDS)
  if (unknown.length > 0) {
    refuse(`unknown '${unknown.join("', '")}' in a remote store — its fields are ${REMOTE_FIELDS.join(', ')}`)
  }
  // Each property is read once: the value that was checked is the value used.
  const { root, project, repo, send, url, token } = store
  if (!isLine(root)) refuse("a remote store requires 'root', the path of the folder with the code")
  if (repo !== undefined && !isLine(repo)) refuse("'repo' must be the key of a repo of the project")

  if (send !== undefined) {
    if (url !== undefined) refuse("'send' and 'url' are two ways to one Server — pass one of them")
    if (token !== undefined) refuse("'token' goes with 'url' — with 'send', your function adds the login")
    if (typeof send !== 'function') refuse("'send' must be a function that takes a request and gives the response")
    if (!isLine(project) || project === '.' || project === '..') refuse("'send' requires 'project', the key of the project")
    return binding.engineFromSend(root, encodeURIComponent(project), repo, makeInvoker({ send: sendOf(store, send) }))
  }

  if (url === undefined && token === undefined) {
    refuse(
      project === undefined
        ? "a remote store requires 'project' and 'send', or 'url' and 'token'"
        : "'project' requires 'send', the function that takes a request to the Server",
    )
  }
  if (project !== undefined) refuse("'project' goes with 'send' — with 'url', the project is in the URL")
  // It goes into a header. The connection refuses other text as a Server that
  // cannot be reached.
  if (repo !== undefined && !/^[\x20-\x7e]+$/.test(repo)) refuse("'repo' must be ASCII text with 'url'")
  if (!isProjectUrl(url)) {
    refuse(
      "'url' must be the URL of a project: http:// or https://, ending in /api/speclink/v1/projects/<key>, with no user, query or #",
    )
  }
  if (typeof token === 'function') {
    const ask = asJson((refresh) => token.call(store, { refresh }))
    return binding.engineFromUrl(root, url, repo, makeInvoker({ token: ask }))
  }
  if (typeof token !== 'string' || !binding.isToken(token)) {
    refuse("'url' requires 'token': a text of visible ASCII characters with no space, or a function that gives one")
  }
  return binding.engineFromUrl(root, url, repo, token)
}

/** Whether `value` is text with something in it, and no control character or half of a pair. */
const isLine = (value) => typeof value === 'string' && value.trim() !== '' && !/[\p{Cc}\p{Cs}]/u.test(value)

/**
 * Whether `value` is the URL of one project on a Server. The native side has
 * the rule, which the CLI and Speclink Desktop share. `new URL` adds what
 * would fail at the first dispatch only, a host that is none, and a user.
 */
function isProjectUrl(value) {
  if (!isLine(value) || value !== value.trim() || !binding.isProjectUrl(value)) return false
  try {
    const { username, password } = new URL(value)
    return !username && !password
  } catch {
    return false
  }
}

/**
 * The caller's `send` as the native side calls it. The content crosses as
 * text, and is bytes for the function, as for `host.handleRequest`. An answer
 * that is no response goes back as `{ malformed }`, which says what is wrong:
 * it is a mistake in the function, not a Server that cannot be reached.
 */
function sendOf(store, send) {
  return asJson(async ({ body, ...request }) => {
    const answer = await send.call(store, body === undefined ? request : { ...request, body: new TextEncoder().encode(body) })
    return responseOf(answer)
  })
}

function responseOf(answer) {
  if (answer === null || typeof answer !== 'object') {
    return { malformed: `it gave ${answer === null ? 'null' : `a value of type ${typeof answer}`}` }
  }
  const { status, headers, body } = answer
  if (!Number.isInteger(status) || status < 100 || status > 599) {
    return { malformed: "'status' was not an integer from 100 to 599" }
  }
  if (headers === null || typeof headers !== 'object') return { malformed: "'headers' was not an object" }
  if (!(body instanceof Uint8Array)) return { malformed: "'body' was not a Uint8Array" }
  try {
    return { status, body: new TextDecoder('utf-8', { fatal: true }).decode(body) }
  } catch {
    return { malformed: "'body' was not UTF-8 text" }
  }
}

/**
 * A function whose result crosses to the native side as JSON text. JSON keeps
 * every number exact (a tiny fraction stays a fraction), and a value JSON
 * cannot hold — a cycle, a BigInt — fails here as a thrown error instead of
 * reaching the native conversion.
 */
function asJson(fn) {
  return async (...args) => JSON.stringify(await fn(...args)) ?? 'null'
}

const PORT_FUNCTIONS = ['list', 'read', 'commit']

/** The store port's three functions, checked once; missing names are listed. */
function portFunctions(store, caller) {
  if (!store || typeof store !== 'object') {
    throw new TypeError(`${caller}: store must be an object with list, read and commit`)
  }
  const missing = PORT_FUNCTIONS.filter((name) => typeof store[name] !== 'function')
  if (missing.length > 0) {
    throw new TypeError(`${caller}: store is missing required functions: ${missing.join(', ')}`)
  }
  return {
    list: asJson((...args) => store.list(...args)),
    read: asJson((...args) => store.read(...args)),
    commit: asJson((...args) => store.commit(...args)),
  }
}

/** A store's version conflict: `actual` is the document's current version, or null when it does not exist. */
class StoreConflictError extends Error {
  constructor(key, actual) {
    super(`conflict on ${key}`)
    this.name = 'StoreConflictError'
    this.code = 'conflict'
    this.key = key
    this.actual = actual === undefined ? null : actual
  }
}

/** A temporary store failure; the caller can retry. */
class StoreUnavailableError extends Error {
  constructor(message) {
    super(message)
    this.name = 'StoreUnavailableError'
    this.code = 'unavailable'
  }
}

const HOOK_NAMES = ['beforeCommand', 'afterCommit']

/**
 * Whether `fields` is a plain object whose values are all strings, the one
 * shape of free fields from JS. The check is here because JSON would hide the
 * mistake: it drops a key whose value is `undefined`, a function or a symbol
 * key, and writes a Date as text.
 */
function isFieldObject(fields) {
  return (
    isPlainObject(fields) &&
    Object.getOwnPropertySymbols(fields).length === 0 &&
    Object.values(fields).every((value) => typeof value === 'string')
  )
}

/**
 * The free fields a host attaches to one call, as JSON text for the native
 * side. Absent or null is no field. Anything but a plain object whose values
 * are all strings crosses as `null`, which the native side refuses.
 */
function fieldsText(fields) {
  if (fields === undefined || fields === null) return undefined
  return isFieldObject(fields) ? JSON.stringify(fields) : 'null'
}

class Host {
  #native

  constructor(native) {
    this.#native = native
  }

  /**
   * Run one speclink verb for `identity` on `scope`. `argv`, `stdin`, the
   * result and the errors are those of `engine.dispatch`. `fields` are free
   * fields from your own code: written when the verb creates a change or a
   * discussion, ignored by every other verb.
   */
  async dispatch(call) {
    const argv = call?.argv
    checkArgv(argv, 'host.dispatch')
    return unwrap(await this.#native.dispatch(...whoAndWhere(call), argv, call.stdin, fieldsText(call.fields)))
  }

  /**
   * Answer one HTTP request of the original CLI or Speclink Desktop for
   * `identity` (null when the host could not verify one). Resolves to
   * `{ status, headers, body }`, or to null when the path is not the door's.
   * `extras.fields` are free fields from your own code, as for `dispatch`.
   */
  async handleRequest(request, identity, extras) {
    if (!request || typeof request !== 'object') {
      throw new TypeError('host.handleRequest: request must be an object')
    }
    const { method, path, query, headers, body } = request
    if (typeof method !== 'string' || typeof path !== 'string') {
      throw new TypeError('host.handleRequest: request.method and request.path must be strings')
    }
    if (query !== undefined && query !== null && typeof query !== 'string') {
      throw new TypeError('host.handleRequest: request.query must be a string')
    }
    if (headers === null || typeof headers !== 'object') {
      throw new TypeError('host.handleRequest: request.headers must be an object of strings')
    }
    if (body !== undefined && !(body instanceof Uint8Array)) {
      throw new TypeError('host.handleRequest: request.body must be a Uint8Array')
    }
    const bytes = body === undefined ? Buffer.alloc(0) : Buffer.from(body.buffer, body.byteOffset, body.byteLength)
    const who = identity == null ? [undefined, undefined] : [text(identity.id), text(identity.displayName)]
    if (extras !== undefined && extras !== null && typeof extras !== 'object') {
      throw new TypeError('host.handleRequest: extras must be an object')
    }
    // A misspelled key would drop the fields without a word.
    const unknown = unknownKeys(extras ?? {}, ['fields'])
    if (unknown.length > 0) {
      throw new TypeError(`host.handleRequest: unknown extras: ${unknown.join(', ')} (the only one is fields)`)
    }
    const line = JSON.stringify({ method, path, query: query ?? undefined, headers })
    const response = unwrap(await this.#native.handleRequest(line, bytes, ...who, fieldsText(extras?.fields)))
    if (response === null) return null
    return { status: response.status, headers: response.headers, body: new TextEncoder().encode(response.body) }
  }

  /**
   * Every document of `scope`, for `identity`: `{ formatVersion: 2,
   * scopeVersion, documents: [{ key, content, digest }] }`, in key order.
   */
  async exportScope(call) {
    // The bundle crosses as JSON text: one string, and exact numbers.
    return JSON.parse(unwrap(await this.#native.exportScope(...whoAndWhere(call))))
  }

  /**
   * Write `bundle` (of either version) into `scope` for `identity`. `mode`
   * is `'create'` (the default: the scope must be empty) or `'replace'` (the
   * scope becomes equal to the bundle); `dryRun: true` reports and commits
   * nothing. Resolves to `{ scopeVersion, documents, added, changed, removed }`.
   */
  async importScope(call) {
    const [mode, dryRun] = importOptions(call)
    // What is not a bundle crosses as `null`, which the native side refuses
    // with invalid_argv.
    const bundle = JSON.stringify(call?.bundle) ?? 'null'
    return unwrap(await this.#native.importScope(...whoAndWhere(call), bundle, mode, dryRun))
  }
}

/** Every key a call of `importScope` in the replace mode can have. */
const REPLACE_CALL_KEYS = ['identity', 'scope', 'bundle', 'mode', 'dryRun']

/**
 * `importScope`'s `mode` and `dryRun` as `[mode, dryRun]`, checked here,
 * before anything crosses to the native side: a replace deletes documents, so
 * a value of the wrong type or a misspelled key must not read as a default.
 * `dryRun: 'false'` is not false, and `dryrun: true` next to `mode:
 * 'replace'` would be a real replace. A `dryRun` key that is there must hold
 * a boolean: `dryRun: body.dryRun` with nothing in `body.dryRun` is refused,
 * not run for real. A `mode` that is `undefined` is the create mode, which
 * deletes nothing. The create mode keeps taking other keys, as it always
 * did. A call that can hold no key (not an object and not a function) goes
 * on to the native side, which refuses its identity.
 */
function importOptions(call) {
  const invalid = (message) => Object.assign(new Error(`host.importScope: ${message}`), { code: 'invalid_argv' })
  // A string is shown cut and quoted; any other value by its type only.
  const shown = (value) => (typeof value === 'string' ? JSON.stringify(value.slice(0, 40)) : value === null ? 'null' : typeof value)
  if (call === null || (typeof call !== 'object' && typeof call !== 'function')) return ['create', false]
  const { mode, dryRun } = call
  if (mode !== undefined && mode !== 'create' && mode !== 'replace') {
    throw invalid(`mode must be 'create' or 'replace', got ${shown(mode)}`)
  }
  if ('dryRun' in call && typeof dryRun !== 'boolean') {
    throw invalid(`dryRun must be true or false, got ${shown(dryRun)} (leave the key out for a real run)`)
  }
  if (mode === 'replace') {
    const unknown = unknownKeys(call, REPLACE_CALL_KEYS)
    if (unknown.length > 0) {
      const names = unknown.map(shown).join(', ')
      throw invalid(`unknown key ${names} in a call with mode 'replace' (the keys are ${REPLACE_CALL_KEYS.join(', ')})`)
    }
  }
  return [mode ?? 'create', dryRun === true]
}

/**
 * A field of an identity or a scope as it crosses: one that is not a string
 * reads as empty, which the native side refuses with invalid_argv before any
 * store call.
 */
const text = (value) => (typeof value === 'string' ? value : '')

/** The identity's id and display name and the scope of one call. */
function whoAndWhere(call) {
  return [text(call?.identity?.id), text(call?.identity?.displayName), text(call?.scope)]
}

/**
 * The options of `createHost` that cross to the native side as JSON. It reads
 * each by this name, checks its shape, and throws on one it does not read.
 */
const DOOR_OPTIONS = ['authMethods', 'pushTransports', 'skills', 'limits', 'reservedFieldPrefixes']

const HOST_OPTIONS = ['store', 'hooks', 'scopes', ...DOOR_OPTIONS]

/**
 * `createHost`'s `reservedFieldPrefixes`, checked here for what JSON would
 * hide: it leaves out a value it cannot write (a function, a symbol), and the
 * native side would then keep no key for the host. The native side checks
 * that each prefix is a field key.
 */
function checkReservedFieldPrefixes(prefixes) {
  if (prefixes === undefined) return
  if (!Array.isArray(prefixes) || !prefixes.every((prefix) => typeof prefix === 'string')) {
    throw new TypeError('createHost: reservedFieldPrefixes must be an array of strings')
  }
}

/**
 * `createHost`'s `limits`, checked here for what the native side cannot see:
 * it would read an array as the limits in order, and JSON would write NaN as
 * null, which reads as "no limit given". The native side refuses a limit it
 * does not know.
 */
function checkLimits(limits) {
  if (limits === undefined) return
  if (limits === null || typeof limits !== 'object' || Array.isArray(limits)) {
    throw new TypeError('createHost: limits must be an object')
  }
  const { importBytes } = limits
  if (importBytes !== undefined && !(Number.isSafeInteger(importBytes) && importBytes > 0)) {
    throw new TypeError('createHost: limits.importBytes must be a positive integer (bytes)')
  }
}

/**
 * The before-command answer as one of three plain shapes, so only these
 * cross to the native side: `{ allow: true, fields? }`, `{ allow: false,
 * reason }`, or `{ invalid }` naming what came back. Fields of any other
 * shape than free fields cross as `null`, which the native side refuses.
 */
function decisionOf(answer) {
  if (answer === undefined) return { allow: true }
  if (answer !== null && typeof answer === 'object') {
    if (answer.allow === true) {
      if (answer.fields === undefined) return { allow: true }
      return { allow: true, fields: isFieldObject(answer.fields) ? answer.fields : null }
    }
    if (answer.allow === false && (answer.reason === undefined || typeof answer.reason === 'string')) {
      return { allow: false, reason: answer.reason ?? '' }
    }
    return { invalid: 'an object of another shape' }
  }
  return { invalid: answer === null ? 'null' : typeof answer === 'string' ? JSON.stringify(answer) : asText(answer) }
}

/**
 * The second argument of one `beforeCommand` call, and the function that
 * ends it. `read` runs a verb that writes nothing, as the identity and on the
 * scope of this call, and does not ask the hook again. A `read` kept past the
 * hook's answer is refused here, before the native side.
 */
function readTools(native, info) {
  // Taken before the hook runs: the hook cannot change who reads, or where.
  const who = whoAndWhere(info)
  let open = true
  const read = async (argv) => {
    if (!open) {
      const err = new Error('read works only while its beforeCommand call runs, and that call has ended')
      err.code = 'invalid_argv'
      throw err
    }
    checkArgv(argv, 'read(argv)')
    return unwrap(await native.read(...who, argv))
  }
  return [{ read }, () => (open = false)]
}

/**
 * Build a host kit over a store port (`list`, `read`, `commit`), optional
 * hooks (`beforeCommand`, `afterCommit`) and the HTTP door's optional inputs
 * (`scopes`, `authMethods`, `pushTransports`, `skills`, `limits`), and the
 * free-field keys it keeps for itself (`reservedFieldPrefixes`). One host
 * serves every user: each call brings its own identity.
 */
function createHost(options) {
  const target = portFunctions(options?.store, 'createHost')
  // `actor` belongs to createEngine: a host gets the identity with every call.
  const unknownOptions = unknownKeys(options, HOST_OPTIONS)
  if (unknownOptions.length > 0) {
    throw new TypeError(
      `createHost: unknown options: ${unknownOptions.join(', ')} (the options are ${HOST_OPTIONS.join(', ')}; the identity comes with every call)`,
    )
  }
  const hooks = options.hooks ?? {}
  if (typeof hooks !== 'object') {
    throw new TypeError('createHost: hooks must be an object')
  }
  // A misspelled hook would leave every call allowed without a word.
  const unknown = unknownKeys(hooks, HOOK_NAMES)
  if (unknown.length > 0) {
    throw new TypeError(`createHost: unknown hooks: ${unknown.join(', ')} (the hooks are ${HOOK_NAMES.join(' and ')})`)
  }
  for (const name of HOOK_NAMES) {
    if (hooks[name] !== undefined && typeof hooks[name] !== 'function') {
      throw new TypeError(`createHost: hooks.${name} must be a function`)
    }
  }
  if (options.scopes !== undefined && typeof options.scopes !== 'function') {
    throw new TypeError('createHost: scopes must be a function')
  }
  checkLimits(options.limits)
  checkReservedFieldPrefixes(options.reservedFieldPrefixes)
  // The hooks are called only during a call of the host built below.
  let native
  const hookTarget = {
    beforeCommand: asJson(async (info) => {
      const [tools, close] = readTools(native, info)
      try {
        return decisionOf(await hooks.beforeCommand(info, tools))
      } finally {
        close()
      }
    }),
    // Nothing reads what afterCommit returns, so none of it crosses back.
    afterCommit: async (info) => {
      await hooks.afterCommit(info)
    },
    scopes: asJson(async (identity) => options.scopes(identity)),
  }
  // The native side checks the shapes and throws on a field it does not know,
  // on a skill name the engine does not have, and on a prefix that is not a
  // field key.
  const doorOptions = JSON.stringify(Object.fromEntries(DOOR_OPTIONS.map((name) => [name, options[name]])))
  native = binding.hostFromPort(
    makeInvoker(target),
    makeInvoker(hookTarget),
    typeof hooks.beforeCommand === 'function',
    typeof hooks.afterCommit === 'function',
    typeof options.scopes === 'function',
    doorOptions,
  )
  return new Host(native)
}

function deepFreeze(value) {
  if (value !== null && typeof value === 'object') {
    for (const inner of Object.values(value)) deepFreeze(inner)
    Object.freeze(value)
  }
  return value
}

/**
 * The tool a host registers in its own Agent framework: `name`, the
 * `description` the model reads (with the verb list), and the `inputSchema`
 * (`argv` and an optional `stdin`). Identity and scope are not in it: the host
 * adds them when it calls `host.dispatch`.
 */
const agentTool = deepFreeze(binding.agentToolDefinition())

/**
 * The `speclink` tool's description without the verbs `options.exclude`
 * names (`['archive', 'discuss archive']`): an item leaves out every verb
 * whose words start with its words, so `review` leaves out `review show`
 * and `archive` keeps `discuss archive`. Without options it is
 * `agentTool.description`. An `exclude` key that is there must hold an array
 * of strings: a value read from a missing setting does not list every verb.
 */
const agentToolDescription = (options) => binding.agentToolDescription(excludeOf(options, 'agentToolDescription'))

/** The verbs that the options of a tool description leave out. */
function excludeOf(options, caller) {
  if (options === undefined) return []
  if (!isPlainObject(options)) throw new TypeError(`${caller}: options must be a plain object ({ exclude })`)
  const unknown = unknownKeys(options, ['exclude'])
  if (unknown.length > 0) {
    throw new TypeError(`${caller}: unknown options: ${unknown.join(', ')} (the only one is exclude)`)
  }
  const exclude = 'exclude' in options ? options.exclude : []
  if (!Array.isArray(exclude) || exclude.some((verb) => typeof verb !== 'string')) {
    throw new TypeError(`${caller}: exclude must be an array of verbs (['archive', 'discuss archive'])`)
  }
  return exclude
}

/**
 * Every command name `beforeCommand` and a store's `commit` can be given:
 * the engine's commands and the host kit's own `scope-export`,
 * `scope-import` and `put-board-order`. Taken once at load and frozen.
 */
const commandNames = Object.freeze(binding.commandNames())

/**
 * Every event name `afterCommit` and a store's `commit` can be given: the
 * engine's events and the host kit's own `scope-imported` and
 * `board-order-updated`. Taken once at load and frozen.
 */
const eventNames = Object.freeze(binding.eventNames())

/** The resource an event is about: `{ scope, resourceId }`. */
function eventResource(name, payload) {
  if (typeof name !== 'string') {
    throw new TypeError(`eventResource: name must be an event name string, got ${name === null ? 'null' : typeof name}`)
  }
  // The native side takes JSON values only; a payload left out is no payload.
  return binding.eventResource(name, payload === undefined ? null : payload)
}

/** Run the store contract's conformance checks on a host's JS store port. */
async function runStoreConformance(harness) {
  const target = portFunctions(harness?.store, 'runStoreConformance')
  if (typeof harness.newScope !== 'function') {
    throw new TypeError('runStoreConformance: newScope must be a function')
  }
  const keepsEvents = typeof harness.recordedEvents === 'function'
  target.newScope = asJson(() => harness.newScope())
  if (keepsEvents) target.recordedEvents = asJson((scope) => harness.recordedEvents(scope))
  return binding.runStoreConformance(makeInvoker(target), keepsEvents)
}

const RENDER_OPTIONS = ['target', 'invocation', 'specInCheckout', 'specDir', 'toolName', 'skills', 'checkout', 'gitHistory']

/** What `skills.render` says about a limit key that holds `undefined`. */
const UNDEFINED_LIMIT = {
  skills: 'skills must be an array of skill names, got undefined (leave the key out for every skill)',
  checkout: 'checkout must be true or false, got undefined (leave the key out for true)',
  gitHistory: 'gitHistory must be true or false, got undefined (leave the key out to follow checkout)',
}

/** Skill knowledge: list the registry, render one SKILL.md for a matrix point. */
const skills = {
  list: () => binding.skillsList(),
  render: (name, options) => {
    // The native side drops a key it does not know: a misspelled key would
    // render as if it were not given. What is not an object it refuses itself.
    if (options !== null && typeof options === 'object') {
      const unknown = unknownKeys(options, RENDER_OPTIONS)
      if (unknown.length > 0) {
        throw new TypeError(
          `skills.render: unknown options: ${unknown.join(', ')} (the options are ${RENDER_OPTIONS.join(', ')})`,
        )
      }
      // The native side reads `undefined` as a key that is not there: a limit
      // read from a missing setting would render a skill with no limits.
      for (const [key, message] of Object.entries(UNDEFINED_LIMIT)) {
        if (key in options && options[key] === undefined) throw new TypeError(`skills.render: ${message}`)
      }
    }
    return binding.skillsRender(name, options)
  },
}

module.exports = {
  createEngine,
  createHost,
  agentTool,
  agentToolDescription,
  commandNames,
  eventNames,
  eventResource,
  skills,
  runStoreConformance,
  StoreConflictError,
  StoreUnavailableError,
}
