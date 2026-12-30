// SPDX-License-Identifier: AGPL-3.0-only
// Starts the spike app once per test phase, kills it where a test needs that, and writes results/.
//   node run.mjs            all tests with the full sizes of ADR-0001
//   node run.mjs quick T5   only the named tests, small sizes
import { spawn } from 'node:child_process'
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createInterface } from 'node:readline'
import { cpus, totalmem, version as osVersion, release } from 'node:os'
import { fileURLToPath } from 'node:url'
import { rng } from './web/rng.js'

const here = p => fileURLToPath(new URL(p, import.meta.url))
const exe = process.env.SPIKE_EXE ?? here('./src-tauri/target/release/editor-crdt-spike.exe')
const results = here('./results')
const work = here('./.run')
const argv = process.argv.slice(2)
const quick = argv[0] === 'quick' && !!argv.shift()
const wanted = argv
const wait = ms => new Promise(r => setTimeout(r, ms))
const save = (name, value) => writeFileSync(`${results}/${name}.json`, JSON.stringify(value, null, 2) + '\n')
const read = name => JSON.parse(readFileSync(`${results}/${name}.json`, 'utf8'))
mkdirSync(results, { recursive: true })
mkdirSync(work, { recursive: true })

// WebView2 profile folders; a new generation is used when an old one stays blocked.
let generation = 0
/** One app process. `lines` are the JSON values it logged; `until(test)` waits for one of them. */
function start(test, args = {}, { db = test, env = {}, profile = 'shared' } = {}) {
  const child = spawn(exe, [], {
    stdio: ['ignore', 'pipe', 'inherit'],
    env: { ...process.env, SPIKE_TEST: test, SPIKE_ARGS: JSON.stringify(args), SPIKE_DB: `${work}/${db}.db`, SPIKE_RESULTS: results, SPIKE_PROFILE: `${work}/profiles/${process.pid}-${generation}-${profile}`, ...env },
  })
  const app = { child, lines: [], waiters: [] }
  app.exited = new Promise(resolve => child.on('close', code => { app.code = code; app.waiters.splice(0).forEach(w => w.resolve(undefined)); resolve(code) }))
  createInterface({ input: child.stdout }).on('line', line => {
    let value
    try { value = JSON.parse(line) } catch { return }
    app.lines.push(value)
    if (process.env.VERBOSE) console.log(JSON.stringify(value).slice(0, 1500))
    if (value?.progress) console.log(value.progress)
    app.waiters = app.waiters.filter(w => !(w.test(value) && (w.resolve(value), true)))
  })
  app.until = test => new Promise(resolve => {
    const seen = app.lines.find(test)
    if (seen !== undefined) resolve(seen)
    else if (app.code !== undefined) resolve(undefined)
    else app.waiters.push({ test, resolve })
  })
  app.kill = async () => { child.kill('SIGKILL'); await app.exited }
  return app
}
const fresh = db => ['', '-wal', '-shm'].forEach(end => rmSync(`${work}/${db}.db${end}`, { force: true }))
/** A phase that ends by itself and writes results/<report>.json. */
async function phase(test, args, options) {
  rmSync(`${results}/${args?.report ?? test}.json`, { force: true })
  await start(test, args, options).exited
  return read(args?.report ?? test)
}
/**
 * After the host process is killed its WebView2 browser process can live on and hold the profile;
 * the next start then fails with ERROR_BUSY. Waits like a user would, up to `patience` ms.
 */
const starts = { ok: 0, failedAttempts: 0, longestWaitMs: 0, profilesGivenUp: 0 }
async function startAfterKill(ready, test, args, options) {
  const since = Date.now()
  for (;;) {
    const app = start(test, args, options)
    const first = await app.until(ready)
    if (first !== undefined) {
      starts.ok++
      if (starts.waited) starts.longestWaitMs = Math.max(starts.longestWaitMs, Date.now() - since)
      starts.waited = false
      return [app, first]
    }
    await app.exited
    starts.failedAttempts++
    starts.waited = true
    if (starts.failedAttempts > 500) throw new Error(`${test} does not start after a kill`)
    if (Date.now() - since > 10_000 * (starts.profilesGivenUp + 1)) { starts.profilesGivenUp++; generation++ }
    await wait(250)
  }
}

/** Chrome DevTools Protocol to the WebView, for key events that go through the browser's input pipeline. */
async function devtools(port) {
  let target
  for (let i = 0; !target && i < 100; i++) {
    await wait(100)
    target = await fetch(`http://127.0.0.1:${port}/json`).then(r => r.json()).then(list => list.find(t => t.type === 'page'), () => undefined)
  }
  const socket = new WebSocket(target.webSocketDebuggerUrl)
  await new Promise(r => { socket.onopen = r })
  let id = 0
  const open = new Map()
  socket.onmessage = ({ data }) => { const m = JSON.parse(data); open.get(m.id)?.(m); open.delete(m.id) }
  const call = (method, params = {}) => new Promise((resolve, reject) => {
    open.set(++id, m => (m.error ? reject(new Error(m.error.message)) : resolve(m.result)))
    socket.send(JSON.stringify({ id, method, params }))
  })
  const evaluate = async expression => {
    const { result, exceptionDetails } = await call('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text)
    return result.value
  }
  const key = async char => {
    const enter = char === '\n'
    const base = enter ? { key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 } : { key: char, windowsVirtualKeyCode: char.toUpperCase().charCodeAt(0) & 0xff }
    await call('Input.dispatchKeyEvent', { type: 'keyDown', text: enter ? '\r' : char, ...base })
    await call('Input.dispatchKeyEvent', { type: 'keyUp', ...base })
  }
  return { call, evaluate, key, close: () => socket.close() }
}
const PORT = 9347
const driven = (extra = {}) => ({ SPIKE_VISIBLE: '1', SPIKE_DEBUG_PORT: String(PORT), ...extra })

const tests = {
  async T12() {
    await phase('T12', { seeds: quick ? 2 : 50, edits: quick ? 500 : 2000, report: 'T12' })
    await phase('T12', { seeds: quick ? 2 : 20, edits: quick ? 500 : 2000, emoji: true, report: 'T12-emoji' })
    await phase('T12raw', { seeds: quick ? 10 : 300, edits: 1000, report: 'T12-raw' })
    await phase('T12raw', { seeds: quick ? 10 : 100, edits: 1000, splitSurrogates: true, report: 'T12-raw-split-surrogates' })
  },
  async T10() {
    // 500 seeds in four processes at once; the parts are added up afterwards.
    const shards = quick ? 1 : 4, seeds = quick ? 5 : 500 / shards, edits = quick ? 200 : 1000
    const parts = await Promise.all(Array.from({ length: shards }, (_, n) => phase('T10', { from: 1 + n * seeds, seeds, edits, report: `T10-part-${n + 1}` }, { db: `T10-${n}`, profile: `T10-${n}` })))
    const merge = key => parts.reduce((all, p) => { for (const [k, n] of Object.entries(p[key])) all[k] = (all[k] ?? 0) + n; return all }, {})
    const sum = key => parts.reduce((n, p) => n + p[key], 0)
    save('T10', { test: 'T10', pass: parts.every(p => p.pass), seeds: sum('seeds'), editsPerReplica: edits, failed: sum('failed'), updates: sum('updates'), viewShowsRepairedTable: sum('viewDiffers'),
      openingWrote: sum('openingWrote'), openingChangedText: sum('openingChangedText'), maxRounds: Math.max(...parts.map(p => p.maxRounds)), parts: parts.length,
      editErrors: merge('editErrors'), commandsThatChangedSomething: merge('done') })
    await phase('T10', { seeds: quick ? 5 : 100, edits: quick ? 200 : 1000, stock: true, report: 'T10-stock-ids' })
  },
  async T11() {
    fresh('T11')
    await phase('T11gen', { seeds: quick ? 4 : 40, edits: 300, report: 'T11-operations' }, { db: 'T11' })
    const phases = 5
    for (let n = 0; n < phases; n++) {
      const last = n === phases - 1
      const [app] = await startAfterKill(v => v?.started !== undefined, 'T11deliver', { phase: n, phases, last, report: 'T11' }, { db: 'T11' })
      if (last) await app.exited
      else { await app.until(v => v === 'phase done'); await app.kill() }
    }
  },
  async T1() {
    const text = longText(quick ? 300 : 5000)
    const run = async (name, env) => {
      fresh(name)
      const app = start('T1type', { note: 'T1' }, { db: name, env: driven(env), profile: 'driven' })
      await app.until(v => v === 'ready')
      const page = await devtools(PORT)
      // Pauses let "Saved" appear many times, not just once at the end.
      for (const [i, char] of [...text].entries()) { await page.key(char); if (i % 100 === 99) await wait(250) }
      const typed = await page.evaluate('spike.finish()')
      page.close()
      await app.kill()
      const reopened = await phase('T1check', { note: 'T1', report: name }, { db: name })
      return { sent: text.length, newlines: text.split('\n').length - 1, typed, reopened }
    }
    const plain = await run('T1-reopen', {})
    // Slow and failing storage: "Saved" must still never come first.
    const faulty = await run('T1-reopen-faults', { SPIKE_COMMIT_DELAY_MS: '40', SPIKE_FAIL_EVERY: '7' })
    const ok = r => r.reopened.pass && r.typed.savedBeforeCommit === 0 && !r.typed.json && r.typed.characters === r.sent - r.newlines && r.reopened.characters === r.typed.characters
    save('T1', { test: 'T1', pass: ok(plain) && ok(faulty) && faulty.typed.notSavedShown > 0, plain, faulty })
  },
  async T2() {
    fresh('T2')
    const random = rng(2026), rounds = quick ? 5 : 200, problems = [], late = []
    let sent = new Set(), acked = new Set(), kills = 0, previousOps = new Set(), lostUnacked = 0, committedUnacked = 0
    const inspect = (opened, round) => {
      if (opened.integrity !== 'ok') problems.push({ round, integrity: opened.integrity })
      if (opened.detail) problems.push({ round, detail: opened.detail })
      const present = new Set(opened.ops)
      for (const op of acked) if (!present.has(op)) problems.push({ round, acknowledgedButMissing: op })
      for (const op of previousOps) if (!present.has(op)) problems.push({ round, disappeared: op })
      for (const op of present) if (!previousOps.has(op) && !sent.has(op)) late.push({ round, op })
      for (const op of sent) if (!acked.has(op)) present.has(op) ? committedUnacked++ : lostUnacked++
      previousOps = present
    }
    let snapshots = 0
    for (let round = 0; round < rounds; round++) {
      const [app, { opened }] = await startAfterKill(v => v?.opened, 'T2', { round }, { db: 'T2' })
      inspect(opened, round)
      sent = new Set(); acked = new Set()
      await app.until(v => v === 'editing')
      await wait(random.int(1500))
      await app.kill()
      kills++
      for (const v of app.lines) { if (v.sent) sent.add(v.sent); if (v.acked) acked.add(v.acked); if (v.snapshot) snapshots++ }
      if (round % 20 === 0) console.log(`T2 round ${round}, problems ${problems.length}`)
    }
    const [app, { opened }] = await startAfterKill(v => v?.opened, 'T2', { round: rounds, last: true }, { db: 'T2' })
    inspect(opened, rounds)
    await app.kill()
    // Row and operation of /homework: abort inside the command at every step.
    const steps = {}
    for (const step of ['begin', 'row', 'op', 'commit']) {
      fresh('T2-task')
      const [first] = await startAfterKill(v => v === 'ready', 'T2task', { step }, { db: 'T2-task' })
      await first.exited
      const [check, { tasks, ops }] = await startAfterKill(v => v?.tasks !== undefined, 'T2task', { step: 'check' }, { db: 'T2-task' })
      await check.kill()
      steps[step] = { tasks, ops, ok: step === 'commit' ? tasks === 1 && ops === 1 : tasks === 0 && ops === 0 }
    }
    save('T2', { test: 'T2', pass: !problems.length && kills === rounds && Object.values(steps).every(s => s.ok), kills, operationsAtEnd: previousOps.size, snapshotsTaken: snapshots, startsAfterKill: starts,
      sentButNotAcknowledged: { committed: committedUnacked, lost: lostUnacked }, seenWithoutLogLine: late.length, problems: problems.slice(0, 20), homeworkCommandAborts: steps, note: 'process kill, not power loss' })
  },
  async T3() { fresh('T3'); await phase('T3') },
  async T4() { fresh('T4'); await phase('T4', { report: 'T4' }); await phase('T4', { check: true, report: 'T4' }) },
  async T5() {
    fresh('T5')
    await phase('T5', { stock: true, report: 'T5-stock-ids' })
    fresh('T5')
    await phase('T5', { report: 'T5' }); await phase('T5', { check: true, report: 'T5-after-restart' })
  },
  T6: () => phase('T6'),
  T7: () => phase('T7'),
  invalidMerge: () => phase('invalidMerge', { report: 'T7-extra-invalid-merges' }),
  lossRate: () => phase('lossRate', { report: 'T7-extra-loss-rate', seeds: quick ? 100 : 500 }),
  async T8() { fresh('T8'); await phase('T8') },
  T9: () => phase('T9', { seeds: quick ? 10 : 200 }),
  async T13() { fresh('T13'); await phase('T13') },
  T14: () => phase('T14'),
  async T16() { fresh('T16'); await phase('T16') },
  async P6() { fresh('P6'); await phase('P6', { report: 'P6-save-acknowledgement' }) },
  T15: () => typing('T15', { words: 10_000, tables: 10 }, quick ? 60 : 1000, [['paragraph', 'middle'], ['table', 'table']]),
  async P1() {
    for (const blocks of quick ? [1000] : [1000, 3000, 10_000]) {
      for (const contentVisibility of [false, true]) {
        await typing(`P1-${blocks}-blocks${contentVisibility ? '-content-visibility' : ''}`, { blocks, contentVisibility }, quick ? 30 : 200, [['start', 'start'], ['middle', 'middle'], ['end', 'end']], true)
      }
    }
  },
}
function longText(length) {
  const random = rng(5), words = ['tide', 'šťastie', 'harbour', 'ľad', 'moon', 'kôň', 'record', 'a', 'the', '1984']
  let out = ''
  while (out.length < length) out += random.pick(words) + (random() < 0.02 ? '\n' : ' ')
  return out.slice(0, length).trimEnd().padEnd(length, '.')
}
async function typing(name, args, keys, places, scroll) {
  fresh(name)
  const app = start('T15', args, { db: name, env: driven(), profile: 'driven' })
  await app.until(v => v === 'ready')
  const page = await devtools(PORT)
  const out = { test: name, info: await page.evaluate('spike.info'), keysPerPlace: keys, places: {} }
  const text = longText(keys + 20).replaceAll('\n', ' ')
  for (const [label, where] of places) {
    const focused = await page.evaluate(`spike.place('${where}')`)
    await wait(500)
    await page.evaluate(`spike.place('${where}')`)
    for (const char of text.slice(0, keys)) { await page.key(char); await wait(25) }
    await wait(200)
    out.places[label] = { focused, ...(await page.evaluate('spike.results()')) }
    await page.evaluate('spike.settle()')
  }
  if (scroll) { out.scroll = await page.evaluate('spike.scroll()'); out.commands = await page.evaluate('spike.commands()') }
  if (name === 'T15') out.pass = Object.values(out.places).every(p => p.painted.n === keys && p.painted.p95 < 16)
  save(name, out)
  page.close()
  await app.kill()
}

/** `node run.mjs record <folder> <seeds> <edits>` writes recordings for crates/tabula-notes. */
if (wanted[0] === 'record') {
  const [, folder, seeds, edits] = wanted
  mkdirSync(folder, { recursive: true })
  const app = start('record', { seeds: Number(seeds), edits: Number(edits), report: 'record' })
  await app.exited
  for (const { recording, base64 } of app.lines) if (recording) writeFileSync(`${folder}/${recording}.yjs`, Buffer.from(base64, 'base64'))
  rmSync(`${results}/record.json`)
  process.exit()
}

/** T12 has several reports; the first alone must not speak for the others. */
function t12Verdict() {
  const [editor, emoji, raw, split] = ['T12', 'T12-emoji', 'T12-raw', 'T12-raw-split-surrogates'].map(read)
  for (const [label, part] of Object.entries({ editor, emoji, raw, 'raw, split surrogates (control)': split })) {
    console.log(`  ${label}: ${part.refused ? 'REFUSED' : `pass=${part.pass}`}, compared ${part.comparisons}, mismatches ${part.mismatchCount}, refused ${part.refused ?? 0}`)
  }
  if (!editor.pass || !emoji.pass || raw.mismatchCount) return false
  return raw.refused ? 'editor parts only; the raw part was refused' : raw.pass
}

const order = ['T12', 'T10', 'T11', 'T1', 'T14', 'T13', 'T5', 'T9', 'T4', 'T16', 'T2', 'T3', 'T6', 'T7', 'invalidMerge', 'lossRate', 'T8', 'P6', 'T15', 'P1']
for (const name of wanted.length ? wanted : order) {
  const t = Date.now()
  try { await tests[name]() } catch (error) { console.log(name, 'runner error:', error); save(`${name}-runner-error`, { error: String(error.stack) }) }
  let verdict = ''
  try { verdict = read(name).pass } catch { /* reported under other names */ }
  if (name === 'T12') verdict = t12Verdict()
  console.log(`${name}: pass=${verdict} (${Math.round((Date.now() - t) / 1000)} s)`)
}
save('environment', { os: `${osVersion()} ${release()}`, cpu: cpus()[0].model.trim(), threads: cpus().length, ramGiB: Math.round(totalmem() / 2 ** 30), node: process.version, arch: process.arch })
