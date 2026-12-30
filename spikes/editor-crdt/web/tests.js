// SPDX-License-Identifier: AGPL-3.0-only
// T1–T16 of ADR-0001. Each export is one test (or one phase of it) and returns { pass, … }.
// Tests that end by being killed or driven from outside return nothing and talk through `log`.
import { invoke } from '@tauri-apps/api/core'
import { TextSelection } from '@tiptap/pm/state'
import { CellSelection, TableMap } from '@tiptap/pm/tables'
import * as Y from 'yjs'
import {
  FIELD, NoteSession, REMOTE, SCHEMA, closeEditor, difference, loadNote, makeEditor, receiveOp, sameDoc, send, storedAsEditorJSON,
  undoManager, frame, joinRuns, yClock, yContent, yPending, yrs, yrsDifference,
} from './editor.js'
import { START, blockStart, callout, moveBlock, para, peer, randomEdit, rng, sync, table, toggle } from './random.js'
import { lostText } from './recovery.js'

const log = value => invoke('log', { line: JSON.stringify(value) })
const query = sql => invoke('query', { sql })
const exec = sql => invoke('exec', { sql })
const wait = ms => new Promise(resolve => setTimeout(resolve, ms))
/** Row reads by node views are asynchronous; give them up to 5 s on a busy machine. */
const eventually = async test => { for (let i = 0; i < 100 && !test(); i++) await wait(50) }
const rustDoc = note => invoke('rust_note', { note })
const valid = editor => { try { editor.state.doc.check(); return null } catch (e) { return String(e) } }
const addCounts = (into, from) => { for (const [k, n] of Object.entries(from)) into[k] = (into[k] ?? 0) + n }

/** Every way the two editors, the two Yjs documents and yrs can disagree. */
function disagreements(a, b, rust) {
  const found = {}
  const note = (k, v) => { if (v) found[k] = v }
  note('editorA≠editorB', difference(a.editor.getJSON(), b.editor.getJSON()))
  note('yjsA≠yrs', yrsDifference(a.doc, rust))
  note('yjsB≠yrs', yrsDifference(b.doc, rust))
  note('invalid', valid(a.editor) ?? valid(b.editor))
  return found
}
/** The view may show a repaired table while the stored one is ragged; counted, not a failure. */
function viewDiffersFromStore(a, rust) {
  try { return sameDoc(a.editor, storedAsEditorJSON(rust.content, a.editor.schema)) } catch (e) { return String(e) }
}

/** Opens a stored note in a new editor and reports whether opening alone produced an operation. */
async function openAgain(from, options) {
  const doc = new Y.Doc()
  Y.applyUpdate(doc, Y.encodeStateAsUpdate(from), REMOTE)
  let wrote = 0
  doc.on('update', () => { wrote++ })
  const editor = makeEditor(doc, options)
  await wait(0)
  const text = words(editor)
  closeEditor(editor)
  return { wrote, text }
}

// ---------- T10 two offline replicas ----------
/** `stock`: with Tiptap's UniqueID instead of our BlockId extension. */
export async function T10({ from = 1, seeds = 20, edits = 1000, after = 50, stock = false }) {
  window.quietNodeViews = true
  const out = { seeds, editsPerReplica: edits, failures: [], viewDiffers: 0, viewExample: null, openingWrote: 0, openingChangedText: 0, editErrors: {}, done: {}, updates: 0, maxRounds: 0 }
  for (let seed = from; seed < from + seeds; seed++) {
    const random = rng(seed)
    const a = peer(rng(random.int(2 ** 31)), { stock }), b = peer(rng(random.int(2 ** 31)), { stock })
    a.editor.commands.setContent(START)
    sync(a, b)
    for (const [phase, count] of [['offline', edits], ['after merge', after]]) {
      for (let i = 0; i < count; i++) { randomEdit(a); randomEdit(b) }
      out.maxRounds = Math.max(out.maxRounds, sync(a, b))
      const rust = await yrs('T10', [...a.out, ...b.out], { reset: true })
      const found = disagreements(a, b, rust)
      if (Object.keys(found).length) out.failures.push({ seed, phase, ...found })
      const view = viewDiffersFromStore(a, rust)
      if (view) { out.viewDiffers++; out.viewExample ??= { seed, phase, view } }
    }
    const opened = await openAgain(a.doc, { stock })
    if (opened.wrote) out.openingWrote++
    if (opened.text !== words(a.editor)) out.openingChangedText++
    for (const x of [a, b]) { addCounts(out.editErrors, x.errors); addCounts(out.done, x.done); out.updates += x.out.length; out.stack ??= x.firstStack; x.close() }
    if (seed % 10 === 0) await log({ progress: `T10 seed ${seed}, failures ${out.failures.length}` })
  }
  out.failed = out.failures.length
  out.failures = out.failures.slice(0, 20)
  // A command that throws would otherwise make the edits quietly weaker.
  return { pass: out.failed === 0 && !Object.keys(out.editErrors).length, ...out }
}

// ---------- T12 Yjs against yrs ----------
export async function T12({ from = 1, seeds = 20, edits = 2000, emoji = false }) {
  window.quietNodeViews = true
  const out = { seeds, editsPerReplica: edits, emoji, comparisons: 0, snapshotsBothWays: 0, mismatches: [], editErrors: {} }
  const miss = (seed, at, what, detail) => { if (detail) out.mismatches.push({ seed, at, what, detail }) }
  for (let seed = from; seed < from + seeds; seed++) {
    const random = rng(seed + 10_000)
    const peers = [peer(rng(random.int(2 ** 31))), peer(rng(random.int(2 ** 31)))]
    // Neighbouring emoji share half of their code units, the hard case for text diffing.
    if (emoji) peers.forEach(x => { x.words = ['🙂', '🙃', '👩', '👩🏽‍🚀', '😀', '🇸🇰', '🇨🇿'] })
    peers[0].editor.commands.setContent(START)
    for (let i = 1; i <= edits; i++) {
      peers.forEach(randomEdit)
      if (random() < 0.01) sync(...peers)
      if (i % 100) continue
      for (const [n, x] of peers.entries()) {
        const session = `T12-${n}`
        const rust = await yrs(session, x.all.splice(0), { reset: i === 100 })
        miss(seed, i, 'incremental', yrsDifference(x.doc, rust))
        out.comparisons++
        if (i % 500) continue
        // A snapshot written by yrs opened by Yjs, and the other way round.
        const reopened = new Y.Doc()
        Y.applyUpdate(reopened, new Uint8Array(await invoke('yrs_snapshot', { session })))
        miss(seed, i, 'yrs snapshot → yjs', yrsDifference(reopened, rust))
        miss(seed, i, 'yjs state → yrs', yrsDifference(x.doc, await yrs('T12-s', [Y.encodeStateAsUpdate(x.doc)], { reset: true })))
        out.snapshotsBothWays++
      }
    }
    peers.forEach(x => { addCounts(out.editErrors, x.errors); x.close() })
    if (seed % 5 === 0) await log({ progress: `T12 seed ${seed}, mismatches ${out.mismatches.length}` })
  }
  const total = out.mismatches.length
  out.mismatches = out.mismatches.slice(0, 20)
  return { pass: total === 0, mismatchCount: total, ...out }
}

/** Raw Yjs calls: value types, formats and (optionally) split surrogate pairs that no editor command makes. */
export async function T12raw({ from = 1, seeds = 200, edits = 1000, splitSurrogates = false }) {
  const out = { seeds, edits, splitSurrogates, comparisons: 0, refused: 0, refusals: {}, yjsReplicasDisagree: 0, yjsReopenedDisagrees: 0, mismatches: [] }
  const values = [0, 1, -1, 1.5, 2 ** 31, 2 ** 40, 2 ** 53 - 1, -0.1, 1e300, true, false, 'text', 'ž🙂', '', [1, 'a', null], { b: 1, a: [true] }]
  for (let seed = from; seed < from + seeds; seed++) {
    const r = rng(seed + 20_000)
    const docs = [new Y.Doc(), new Y.Doc()]
    const queues = [[], []], news = [[], []]
    docs.forEach((doc, n) => {
      doc.clientID = 1 + r.int(2 ** 31)
      doc.on('update', (u, origin) => { queues[n].push(u); if (origin !== REMOTE) news[n].push(u) })
    })
    const nodes = root => { const all = [root]; for (let i = 0; i < all.length; i++) if (!(all[i] instanceof Y.XmlText)) all.push(...all[i].toArray()); return all }
    const edit = doc => {
      const all = nodes(doc.getXmlFragment(FIELD))
      const node = r.pick(all)
      if (node instanceof Y.XmlText) {
        const text = node.toString() && node.toDelta().map(d => (typeof d.insert === 'string' ? d.insert : '\uFFFC')).join('')
        const at = () => { let i = r.int(node.length + 1); if (!splitSurrogates && /[\uDC00-\uDFFF]/.test(text[i] ?? '')) i--; return i }
        const [x, y] = [at(), at()].sort((p, q) => p - q)
        return r.pick([
          () => node.insert(x, r.pick(['a', 'bc ', 'ľúbozvučný', '🙂🙃', '\0', 'e\u0301'])), () => node.insert(x, r.pick(['x', '👩🏽‍🚀']), { bold: {} }),
          () => y > x && node.delete(x, y - x), () => y > x && node.format(x, y - x, { [r.pick(['bold', 'italic', 'link'])]: r.pick([null, {}, { href: 'x' }]) }),
        ])()
      }
      const length = node.length
      return r.pick([
        () => all.length < 60 && node.insert(r.int(length + 1), [r() < 0.5 ? new Y.XmlText() : new Y.XmlElement(r.pick(['paragraph', 'callout', 'tableCell']))]),
        () => all.length < 60 && node.insert(r.int(length + 1), [new Y.XmlText('start')]),
        () => length && r() < 0.3 && node.delete(r.int(length), 1),
        () => node instanceof Y.XmlElement && node.setAttribute(r.pick(['blockId', 'level', 'checked', 'colwidth']), r.pick(values)),
        () => node instanceof Y.XmlElement && node.removeAttribute(r.pick(['level', 'checked'])),
      ])()
    }
    for (let i = 1; i <= edits; i++) {
      docs.forEach(doc => (r() < 0.2 ? doc.transact(() => { edit(doc); edit(doc) }) : edit(doc)))
      if (r() < 0.03) for (const n of [0, 1]) news[n].splice(0).forEach(u => Y.applyUpdate(docs[1 - n], u, REMOTE))
      if (i % 100) continue
      for (const n of [0, 1]) {
        let detail
        try { detail = yrsDifference(docs[n], await yrs(`raw-${n}`, queues[n].splice(0), { reset: i === 100 })) } catch (e) {
          // Refused by the allow-list: nothing was compared, so this is neither a match nor a mismatch.
          out.refused++
          addCounts(out.refusals, { [String(e)]: 1 })
          continue
        }
        out.comparisons++
        if (detail) out.mismatches.push({ seed, at: i, detail })
      }
    }
    // Until quiet: Yjs cleans up formatting while applying, and that is a new update.
    while (news[0].length || news[1].length) for (const n of [0, 1]) news[n].splice(0).forEach(u => Y.applyUpdate(docs[1 - n], u, REMOTE))
    if (difference(yContent(docs[0]), yContent(docs[1]))) out.yjsReplicasDisagree++
    const reopened = new Y.Doc()
    Y.applyUpdate(reopened, Y.encodeStateAsUpdate(docs[0]))
    if (difference(yContent(docs[0]), yContent(reopened))) out.yjsReopenedDisagrees++
    docs.forEach(d => d.destroy())
    if (seed % 50 === 0) await log({ progress: `T12raw seed ${seed}, mismatches ${out.mismatches.length}` })
  }
  const total = out.mismatches.length
  out.mismatches = out.mismatches.slice(0, 10)
  return { pass: total === 0 && out.refused === 0 && out.comparisons > 0, mismatchCount: total, ...out }
}

/** Recordings for the permanent Rust conformance test and the address-sanitizer run. */
export async function record({ from = 1, seeds = 3, edits = 300 }) {
  window.quietNodeViews = true
  for (let seed = from; seed < from + seeds; seed++) {
    const random = rng(seed + 10_000)
    const peers = [peer(rng(random.int(2 ** 31))), peer(rng(random.int(2 ** 31)))]
    peers[0].editor.commands.setContent(START)
    sync(...peers)
    for (let i = 0; i < edits; i++) { peers.forEach(randomEdit); if (random() < 0.02) sync(...peers) }
    sync(...peers)
    const { doc, all } = peers[0]
    const expected = new TextEncoder().encode(JSON.stringify({ content: yContent(doc), clock: yClock(doc) }))
    const bytes = frame([expected, ...all])
    let text = ''
    for (let i = 0; i < bytes.length; i += 8192) text += String.fromCharCode(...bytes.subarray(i, i + 8192))
    await log({ recording: `editor-seed-${seed}`, base64: btoa(text) })
    peers.forEach(x => x.close())
  }
  return { pass: true }
}

// ---------- T11 duplicated, shuffled, across restarts ----------
const hex = u => `x'${[...u].map(b => b.toString(16).padStart(2, '0')).join('')}'`
/** Phase 0 writes each seed's operations in causal order, then the delivery plan. */
export async function T11gen({ seeds = 40, edits = 300, phases = 5 }) {
  window.quietNodeViews = true
  await exec('CREATE TABLE wire(seed INT, n INT, device TEXT, seq INT, seen TEXT, payload BLOB, PRIMARY KEY(seed,n)); CREATE TABLE plan(seed INT, at INT, phase INT, n INT)')
  let ops = 0
  for (let seed = 1; seed <= seeds; seed++) {
    const random = rng(seed + 30_000)
    const peers = [peer(rng(random.int(2 ** 31))), peer(rng(random.int(2 ** 31)))]
    const exchange = () => sync(...peers)
    peers[0].editor.commands.setContent(START)
    exchange()
    for (let i = 0; i < edits; i++) { peers.forEach(randomEdit); if (random() < 0.05) exchange() }
    exchange()
    // One operation per local update, with what its writer had seen before it.
    const wire = peers.flatMap((x, i) => x.out.map((payload, n) => ({ device: `D${i}`, seq: n + 1, seen: { [`D${1 - i}`]: x.seen[n] }, payload })))
    const order = random.shuffle([...wire.keys(), ...wire.keys()])
    const rows = wire.map((w, n) => `(${seed},${n},'${w.device}',${w.seq},'${JSON.stringify(w.seen)}',${hex(w.payload)})`)
    const plan = order.map((n, at) => `(${seed},${at},${Math.floor((at * phases) / order.length)},${n})`)
    await exec(`BEGIN; INSERT INTO wire VALUES ${rows.join(',')}; INSERT INTO plan VALUES ${plan.join(',')}; COMMIT`)
    ops += wire.length
    peers.forEach(x => x.close())
  }
  return { pass: true, seeds, ops }
}
/**
 * One delivery phase. Every operation is stored on arrival, ready or not. `closed`: no editor.
 * `open`: a mounted editor gets what became ready, and its own repairs are stored like any edit.
 * In the last phase also a control: an editor that gets every operation at once, ready or not.
 */
export async function T11deliver({ phase, phases = 5, last }) {
  window.quietNodeViews = true
  const out = { phase, failures: [], repairs: 0, delivered: 0, mostWaiting: 0, waitingAfterRestart: 0, controlWithoutHoldingFails: 0 }
  await log({ started: phase })
  const seeds = (await query('SELECT DISTINCT seed FROM wire ORDER BY 1')).map(r => r.seed)
  for (const seed of seeds) {
    const wire = await query(`SELECT * FROM wire WHERE seed=${seed} ORDER BY n`)
    const plan = await query(`SELECT n FROM plan WHERE seed=${seed} AND phase=${phase} ORDER BY at`)
    const expected = last && await yrs('T11', wire.map(w => new Uint8Array(w.payload)), { reset: true })
    for (const mode of ['closed', 'open']) {
      const note = `${mode}-${seed}`
      const session = mode === 'closed' ? null : await NoteSession.open(note, { device: 'RECEIVER' })
      out.waitingAfterRestart += session?.loaded.waiting ?? 0
      session?.doc.on('update', (_, origin) => { if (origin !== REMOTE) out.repairs++ })
      for (const { n } of plan) {
        const w = wire[n]
        const answer = await receiveOp({ op: `${note}-${w.device}-${w.seq}`, note, device: w.device, seq: w.seq, schema: SCHEMA, seen: JSON.parse(w.seen) }, new Uint8Array(w.payload))
        out.delivered++
        if (!answer.ok) { out.failures.push({ seed, mode, refused: answer.reason }); continue }
        out.mostWaiting = Math.max(out.mostWaiting, answer.waiting)
        session?.receive(answer)
      }
      if (session) { await wait(0); await session.close() }
      if (last) {
        const rust = await rustDoc(note)
        const reloaded = new Y.Doc()
        ;(await loadNote(note)).updateBytes.forEach(u => Y.applyUpdate(reloaded, u))
        const detail = (rust.waiting ? `${rust.waiting} still waiting` : null) ?? difference(expected.content, rust.content) ?? yrsDifference(reloaded, rust)
        if (detail) out.failures.push({ seed, mode, detail })
      }
    }
    if (last) {
      const doc = new Y.Doc(), editor = makeEditor(doc)
      for (const { n } of await query(`SELECT n FROM plan WHERE seed=${seed} ORDER BY at`)) Y.applyUpdate(doc, new Uint8Array(wire[n].payload), REMOTE)
      if (difference(joinRuns(yContent(doc)), joinRuns(expected.content))) out.controlWithoutHoldingFails++
      closeEditor(editor)
    }
    await log({ progress: `T11 phase ${phase} seed ${seed}` })
  }
  const failed = out.failures.length
  out.failures = out.failures.slice(0, 6)
  if (last) return { pass: failed === 0, seeds: seeds.length, phases, failed, ...out }
  await log({ failed, ...out })
  await log('phase done')
}

// ---------- T1 persistence ----------
/** The runner types through the browser's input pipeline; `Saved` is checked against committed rows. */
export async function T1type({ note = 'T1' }) {
  const events = [], checks = []
  const produced = []
  const session = await NoteSession.open(note, { onLog: event => {
    if (event.sent) produced.push(event.sent)
    if (event.status) events.push(event.status)
    if (event.status === 'saved') {
      const claimed = [...produced]
      checks.push(query(`SELECT op_id FROM note_ops WHERE note_id='${note}'`).then(rows => {
        const committed = new Set(rows.map(r => r.op_id))
        return claimed.filter(op => !committed.has(op)).length
      }))
    }
  } })
  const { editor } = session
  window.spike = {
    finish: async () => {
      await session.settle()
      const early = (await Promise.all(checks)).reduce((n, x) => n + x, 0)
      await exec(`INSERT INTO kv VALUES('${note}','${JSON.stringify(editor.getJSON()).replaceAll("'", "''")}')`)
      return { characters: editor.getText({ blockSeparator: '' }).length, savedShown: checks.length, savedBeforeCommit: early, notSavedShown: events.filter(e => e === 'not saved').length, operations: produced.length, json: difference(editor.getJSON(), storedAsEditorJSON((await rustDoc(note)).content, editor.schema)) }
    },
  }
  editor.view.focus()
  await log('ready')
}
export async function T1check({ note = 'T1' }) {
  const [{ v }] = await query(`SELECT v FROM kv WHERE k='${note}'`)
  const opsBefore = (await query('SELECT count(*) n FROM note_ops'))[0].n
  const session = await NoteSession.open(note)
  await wait(300)
  const detail = difference(session.editor.getJSON(), JSON.parse(v)) ?? yrsDifference(session.doc, await rustDoc(note))
  const characters = session.editor.getText({ blockSeparator: '' }).length
  await session.close()
  const written = (await query('SELECT count(*) n FROM note_ops'))[0].n - opsBefore
  return { pass: !detail && written === 0, detail, characters, operationsWrittenByOpening: written }
}

// ---------- T2 kill at random points ----------
/** Checks what the previous kill left, then edits until it is killed. */
export async function T2({ note = 'T2', round, last }) {
  const integrity = (await query('PRAGMA integrity_check'))[0].integrity_check
  const ops = (await query(`SELECT op_id FROM note_ops WHERE note_id='${note}'`)).map(r => r.op_id)
  const loaded = await loadNote(note)
  const session = await NoteSession.open(note, { onLog: e => { if (e.sent || e.acked) log(e) } })
  await wait(0)
  const rust = await rustDoc(note)
  const detail = loaded.badOps || loaded.badSnapshots ? 'damaged row' : yrsDifference(session.doc, rust) ?? valid(session.editor)
  await log({ opened: { integrity, ops, detail } })
  if (last) return log('phase done')
  const self = { editor: session.editor, random: rng(round + 40_000), errors: {}, done: {} }
  if (!ops.length) session.editor.commands.setContent(START)
  await log('editing')
  for (let i = 1; ; i++) {
    if (session.editor.state.doc.content.size < 6000) randomEdit(self)
    else session.editor.commands.setContent(START)
    if (i % 40 === 0) invoke('snapshot', { note }).then(() => log({ snapshot: 1 }), () => {})
    await wait(5)
  }
}
/** ADR-0003: row and operation are created together or not at all. */
export async function T2task({ step }) {
  const session = await NoteSession.open('task')
  if (step === 'check') {
    const [{ t, o }] = await query("SELECT (SELECT count(*) FROM tasks) t, (SELECT count(*) FROM note_ops WHERE note_id='task') o")
    await log({ tasks: t, ops: o })
    return log('phase done')
  }
  let bytes
  session.doc.off('update', session.onUpdate)
  session.doc.on('update', u => { bytes = bytes ? Y.mergeUpdates([bytes, u]) : u })
  const taskId = crypto.randomUUID().toUpperCase()
  session.editor.commands.insertContent({ type: 'homeworkBlock', attrs: { taskId } })
  await log('ready')
  await send('create_task', { op: crypto.randomUUID(), note: 'task', device: 'DEVICE-A', schema: SCHEMA, taskId, title: 'x', abortAt: step, seen: {} }, bytes)
  await log('committed')
}

// ---------- T3 corrupt snapshots, new server epoch ----------
export async function T3() {
  const note = 'T3', a = peer(rng(50_001)), b = peer(rng(50_002))
  window.quietNodeViews = true
  a.editor.commands.setContent(START)
  sync(a, b)
  const stored = { a: 0, b: 0 }
  const store = async () => {
    for (const [name, x] of [['a', a], ['b', b]]) {
      for (const bytes of x.out.slice(stored[name])) {
        await send('append_op', { op: crypto.randomUUID(), note, device: name, schema: SCHEMA, seen: { [name === 'a' ? 'b' : 'a']: x.seen[stored[name]] } }, bytes)
        stored[name]++
      }
    }
  }
  const snapshots = []
  for (let part = 0; part < 3; part++) {
    for (let i = 0; i < 150; i++) { randomEdit(a); randomEdit(b) }
    sync(a, b)
    await store()
    if (part < 2) snapshots.push(await invoke('snapshot', { note }))
  }
  const steps = []
  const check = async (name, expectSource, expectBad) => {
    const loaded = await loadNote(note)
    const doc = new Y.Doc()
    loaded.updateBytes.forEach(u => Y.applyUpdate(doc, u))
    const rust = await rustDoc(note)
    const detail = yrsDifference(a.doc, rust) ?? yrsDifference(doc, rust)
    steps.push({ name, source: loaded.source, updatesLoaded: loaded.updates, badSnapshots: loaded.badSnapshots, same: !detail, detail, asExpected: loaded.source.startsWith(expectSource) && loaded.badSnapshots === expectBad })
  }
  await check('intact', 'snapshot#2', 0)
  await exec("UPDATE note_snapshots SET payload = CAST(substr(payload,1,100)||x'FF'||substr(payload,102) AS BLOB) WHERE id=2")
  await check('newest damaged', 'snapshot#1', 1)
  await exec('UPDATE note_snapshots SET payload = substr(payload,1,length(payload)/2) WHERE id=1')
  await check('both damaged', 'ops', 2)
  const epoch = await invoke('epoch_simulation', { note })
  a.close(); b.close()
  return { pass: steps.every(s => s.same && s.asExpected) && epoch.epoch_aware_equal && epoch.epoch_aware_complete && !epoch.control_naive_cursor_equal, steps, snapshots, epoch }
}

// ---------- T4 homework block ----------
export async function T4({ check }) {
  const note = 'T4', taskId = '6F9619FF-8B86-4011-B42D-00C04FC964FF', marker = 'Read chapter seven'
  const homework = [{ type: 'homeworkBlock', attrs: { taskId } }]
  if (!check) {
    await exec(`INSERT INTO tasks(id,title) VALUES('${taskId}','${marker}')`)
    const session = await NoteSession.open(note)
    session.editor.commands.setContent({ type: 'doc', content: [callout(para('before'), toggle('Week 3', para('inside'), ...homework)), toggle('Outer', callout(...homework, para('after')))] })
    const dom = () => [...document.querySelectorAll('[data-homework]')].map(n => n.textContent)
    const shows = text => eventually(() => dom().every(t => t.includes(text)))
    await shows(marker)
    const shown = dom()
    const opsBefore = (await query('SELECT count(*) n FROM note_ops'))[0].n
    await exec(`UPDATE tasks SET title='Edited title', done=1 WHERE id='${taskId}'`)
    dispatchEvent(new Event('rows-changed'))
    await shows('Edited title')
    const edited = dom()
    await exec(`DELETE FROM tasks; `)
    dispatchEvent(new Event('rows-changed'))
    await shows('not available')
    const missing = dom()
    await session.settle()
    const written = (await query('SELECT count(*) n FROM note_ops'))[0].n
    await exec(`INSERT INTO kv VALUES('T4','${JSON.stringify({ json: session.editor.getJSON(), shown, edited, missing, written, opsBefore })}')`)
    await session.close()
    return { pass: true }
  }
  const before = JSON.parse((await query("SELECT v FROM kv WHERE k='T4'"))[0].v)
  const session = await NoteSession.open(note)
  const bytes = new TextDecoder('latin1').decode(Y.encodeStateAsUpdate(session.doc))
  const stored = []
  const walk = nodes => nodes.forEach(n => { if (n.type === 'homeworkBlock') stored.push(n.attrs); if (n.content) walk(n.content) })
  walk((await rustDoc(note)).content)
  const result = {
    roundTrip: difference(session.editor.getJSON(), before.json) ?? yrsDifference(session.doc, await rustDoc(note)),
    shown: before.shown, afterRowEdit: before.edited, afterRowDeleted: before.missing, storedAttributes: stored,
    titleInCrdt: bytes.includes(marker) || bytes.includes('Edited title'), taskIdInCrdt: bytes.includes(taskId),
  }
  const pass = !result.roundTrip && before.shown.length === 2 && before.shown.every(t => t.includes(marker)) && before.edited.every(t => t === '☑ Edited title')
    && before.missing.every(t => t === 'Task not available') && !result.titleInCrdt && result.taskIdInCrdt && stored.length === 2
    && stored.every(a => Object.keys(a).sort().join() === 'blockId,taskId')
  await session.close()
  return { pass, ...result }
}

// ---------- T5 table commands ----------
const tablePos = (editor, n = 0) => { let at = []; editor.state.doc.descendants((node, pos) => { if (node.type.name === 'table') at.push(pos) }); return at[n] }
function selectCells(editor, row1, col1, row2 = row1, col2 = col1) {
  const pos = tablePos(editor), map = TableMap.get(editor.state.doc.nodeAt(pos))
  const at = (r, c) => pos + 1 + map.map[r * map.width + c]
  editor.view.dispatch(editor.state.tr.setSelection(CellSelection.create(editor.state.doc, at(row1, col1), at(row2, col2))))
}
const allText = editor => editor.getText({ blockSeparator: '|' }).split('|').filter(Boolean).sort().join('|')
const fourByFour = () => {
  const t = table(4, 4)
  t.content[0].content.splice(1, 3, { type: 'tableHeader', attrs: { colspan: 3 }, content: [para('Readings')] })
  return { type: 'doc', content: [{ type: 'heading', attrs: { level: 1 }, content: [{ type: 'text', text: 'Tidal Civics' }] }, t, para('End')] }
}
export async function T5({ check, stock = false }) {
  const note = 'T5'
  const session = await NoteSession.open(note, { stock })
  if (check) {
    const [{ v }] = await query("SELECT v FROM kv WHERE k='T5'")
    const detail = difference(session.editor.getJSON(), JSON.parse(v)) ?? valid(session.editor) ?? yrsDifference(session.doc, await rustDoc(note))
    await session.close()
    return { pass: !detail, detail }
  }
  let { editor } = session
  const results = []
  const reopenInPlace = async () => {
    await session.settle()
    const other = new Y.Doc()
    ;(await loadNote(note)).updateBytes.forEach(u => Y.applyUpdate(other, u))
    const second = makeEditor(other, { stock })
    const json = second.getJSON()
    closeEditor(second)
    return json
  }
  /** One command: valid, text kept (unless it deletes), one undo gives the exact JSON, redo too, reload too. */
  const step = async (name, select, command, { deletes = false } = {}) => {
    const before = editor.getJSON(), textBefore = allText(editor)
    select()
    undoManager(editor).stopCapturing()
    const depth = undoManager(editor).undoStack.length
    const ran = command()
    undoManager(editor).stopCapturing()
    const after = editor.getJSON(), problems = []
    const note_ = (what, detail) => { if (detail) problems.push(`${what}: ${detail}`) }
    note_('command refused', !ran || !difference(before, after) ? 'no change' : null)
    note_('check', valid(editor))
    if (!deletes) note_('text lost', allText(editor) === textBefore ? null : `${textBefore} → ${allText(editor)}`)
    note_('undo steps', undoManager(editor).undoStack.length - depth === 1 ? null : `${undoManager(editor).undoStack.length - depth}`)
    note_('reload', difference(await reopenInPlace(), after))
    editor.commands.undo()
    note_('undo', difference(editor.getJSON(), before))
    note_('check after undo', valid(editor))
    editor.commands.redo()
    note_('redo', difference(editor.getJSON(), after))
    note_('reload after redo', difference(await reopenInPlace(), after))
    note_('yrs', yrsDifference(session.doc, await rustDoc(note)))
    results.push({ name, problems })
    await log({ step: name, problems, undoDepth: undoManager(editor).undoStack.length, table: shape(editor) })
  }
  editor.commands.setContent(fourByFour())
  const at = (...cells) => () => selectCells(editor, ...cells)
  await step('insert column inside merged header', at(1, 2), () => editor.commands.addColumnAfter())
  editor.commands.undo()
  await step('delete column under merged header', at(1, 1), () => editor.commands.deleteColumn(), { deletes: true })
  editor.commands.undo()
  await step('split merged header', at(0, 1), () => editor.commands.splitCell())
  await step('merge header again', at(0, 1, 0, 3), () => editor.commands.mergeCells())
  await step('delete header row', at(0, 0), () => editor.commands.deleteRow(), { deletes: true })
  editor.commands.undo()
  await step('merge 2×2 body cells', at(1, 1, 2, 2), () => editor.commands.mergeCells())
  await step('insert row through merged cell', at(1, 0), () => editor.commands.addRowAfter())
  await step('insert column through merged cell', at(1, 1), () => editor.commands.addColumnBefore())
  await step('split 2×2', at(1, 2), () => editor.commands.splitCell())
  await step('insert row before', at(0, 0), () => editor.commands.addRowBefore())
  await step('delete row', at(2, 0), () => editor.commands.deleteRow(), { deletes: true })
  await step('toggle header row', at(0, 0), () => editor.commands.toggleHeaderRow())
  await step('toggle header column', at(1, 0), () => editor.commands.toggleHeaderColumn())
  await step('toggle header cell', at(2, 2), () => editor.commands.toggleHeaderCell())
  await step('delete table', at(1, 1), () => editor.commands.deleteTable(), { deletes: true })
  editor.commands.undo()
  // Undo everything back to the first state, then forward again.
  const end = editor.getJSON()
  let undone = 0
  while (undoManager(editor).undoStack.length > 1) { editor.commands.undo(); undone++ }
  const first = valid(editor)
  while (undoManager(editor).redoStack.length > 1) editor.commands.redo()
  results.push({ name: `undo all (${undone}) and redo all`, problems: [first, difference(editor.getJSON(), end)].filter(Boolean) })
  await session.settle()
  await exec(`INSERT INTO kv VALUES('T5','${JSON.stringify(editor.getJSON())}')`)
  await session.close()
  return { pass: results.every(r => !r.problems.length), steps: results.length, results }
}

// ---------- T6 / T7 concurrent structure ----------
const words = editor => editor.getText({ blockSeparator: ' ' })
function typeIn(editor, blockText, typed, where = 'end') {
  let at
  editor.state.doc.descendants((node, pos) => { if (node.isTextblock && node.textContent === blockText) at ??= pos + 1 + (where === 'end' ? node.content.size : where) })
  if (at === undefined) throw new Error(`no block "${blockText}"`)
  editor.view.dispatch(editor.state.tr.insertText(typed, at))
}
const caret = (editor, blockText, offset) => {
  let at
  editor.state.doc.descendants((node, pos) => { if (node.isTextblock && node.textContent === blockText) at ??= pos + 1 + offset })
  editor.view.dispatch(editor.state.tr.setSelection(TextSelection.create(editor.state.doc, at)))
}
const shape = editor => {
  const pos = tablePos(editor)
  if (pos === undefined) return null
  const map = TableMap.get(editor.state.doc.nodeAt(pos))
  return `${map.height}×${map.width}`
}
function storedShape(content) {
  const t = content.find(n => n.type === 'table')
  return t && t.content.map(row => row.content.reduce((n, c) => n + (c.attrs.colspan ?? 1), 0)).join(',')
}
/** Runs one case in both sync orders and both client-id orders. */
/** Null when both editors show the same thing apart from block ids. */
const withoutIds = json => JSON.parse(JSON.stringify(json, (k, v) => (k === 'blockId' ? undefined : v)))
async function concurrent({ name, base, a: editA, b: editB, typed = [], extra = () => null }) {
  const runs = []
  for (const low of ['A', 'B']) for (const first of ['A', 'B']) {
    const random = rng(60_000)
    const a = peer(random, { gc: false }), b = peer(random, { gc: false })
    a.doc.clientID = low === 'A' ? 1000 : 2000
    b.doc.clientID = low === 'A' ? 2000 : 1000
    a.editor.commands.setContent({ type: 'doc', content: base })
    sync(a, b)
    const baseWords = words(a.editor)
    editA(a.editor); editB(b.editor)
    const before = { a: Y.encodeStateAsUpdate(a.doc), b: Y.encodeStateAsUpdate(b.doc) }
    const typedNow = { a: words(a.editor), b: words(b.editor) }
    first === 'A' ? sync(a, b) : sync(b, a)
    const rust = await yrs('T6', [...a.out, ...b.out], { reset: true })
    const found = disagreements(a, b, rust)
    const text = words(a.editor)
    const recovered = lostText(before.a, before.b, Y.encodeStateAsUpdate(a.doc))
    const lost = typed.filter(t => !text.includes(t))
    // Base text that both sides still had but the merge no longer shows.
    const gone = baseWords.split(/\s+/).filter(w => w && typedNow.a.includes(w) && typedNow.b.includes(w) && !text.includes(w))
    const count = w => text.split(w).length - 1
    const duplicated = [...new Set(baseWords.split(/\s+/).filter(w => w.length > 2 && count(w) > baseWords.split(w).length - 1))]
    const covered = [...lost, ...gone].every(w => recovered.some(r => r.text.includes(w)))
    runs.push({
      lowerClientId: low, firstToSync: first, converged: !Object.keys(found).length, convergedApartFromIds: !difference(withoutIds(a.editor.getJSON()), withoutIds(b.editor.getJSON())), ...(Object.keys(found).length ? { found } : {}),
      typedTextLost: lost, baseTextLost: gone, duplicated, recovered: recovered.map(r => r.text), everyLossHasRecoveryEntry: covered, view: shape(a.editor), stored: storedShape(rust.content),
      result: text.slice(0, 300), ...extra(a.editor),
    })
    a.close(); b.close()
  }
  return { name, runs }
}
const summary = cases => ({
  converged: cases.every(c => c.runs.every(r => r.converged)),
  casesLosingText: cases.filter(c => c.runs.some(r => r.typedTextLost.length || r.baseTextLost.length)).map(c => c.name),
  lossesNotInRecoveryPrototype: cases.filter(c => c.runs.some(r => !r.everyLossHasRecoveryEntry)).map(c => c.name),
})
export async function T6() {
  const base = [table(3, 3, 't'), para('End')]
  const merged = () => { const t = table(2, 3, 't'); t.content[0].content.splice(0, 2, { type: 'tableHeader', attrs: { colspan: 2 }, content: [para('merged')] }); return [t, para('End')] }
  const on = (row1, col1, row2, col2, command) => e => { selectCells(e, row1, col1, row2, col2); command(e.commands) }
  const merge = (...cells) => on(...cells, c => c.mergeCells())
  const cases = []
  const add = async spec => cases.push(await concurrent(spec))
  const strayLimit = (rows, cols) => e => { const [h, w] = shape(e).split('×').map(Number); return { strayRows: h - rows, strayColumns: w - cols } }
  await add({ name: 'merge r2c1+r2c2 / type in r2c2', base, a: merge(1, 0, 1, 1), b: e => typeIn(e, 'tr2c2', 'TYPEDB'), typed: ['TYPEDB'], extra: strayLimit(3, 3) })
  await add({ name: 'merge r2c1+r2c2 / type in r2c1', base, a: merge(1, 0, 1, 1), b: e => typeIn(e, 'tr2c1', 'TYPEDB'), typed: ['TYPEDB'], extra: strayLimit(3, 3) })
  await add({ name: 'merge r2c1+r2c2 / merge r2c1+r3c1', base, a: merge(1, 0, 1, 1), b: merge(1, 0, 2, 0), extra: strayLimit(3, 3) })
  await add({ name: 'split / split the same merged cell', base: merged(), a: on(0, 0, 0, 0, c => c.splitCell()), b: on(0, 0, 0, 0, c => c.splitCell()), extra: strayLimit(2, 3) })
  await add({ name: 'delete row 2 / type in row 2', base, a: on(1, 0, 1, 0, c => c.deleteRow()), b: e => typeIn(e, 'tr2c2', 'TYPEDB'), typed: ['TYPEDB'], extra: strayLimit(2, 3) })
  await add({ name: 'insert column / insert row', base, a: on(1, 1, 1, 1, c => c.addColumnAfter()), b: on(1, 1, 1, 1, c => c.addRowAfter()), extra: strayLimit(4, 4) })
  await add({ name: 'EDITOR §5.4 step 7: insert column in span / type in r3c2 and insert row', base: fourByFour().content.slice(1),
    a: on(1, 2, 1, 2, c => c.addColumnAfter()), b: e => { typeIn(e, 'r3c2', 'TYPEDB'); on(2, 0, 2, 0, c => c.addRowAfter())(e) }, typed: ['TYPEDB'], extra: strayLimit(5, 5) })
  await add({ name: 'EDITOR §5.4 step 8: both split the merged header', base: fourByFour().content.slice(1), a: on(0, 1, 0, 1, c => c.splitCell()), b: on(0, 1, 0, 1, c => c.splitCell()), extra: strayLimit(4, 4) })
  const s = summary(cases)
  const maxStray = Math.max(...cases.flatMap(c => c.runs.flatMap(r => [r.strayRows, r.strayColumns])))
  // The criterion wants a recovery entry in the product; the prototype only shows it is possible.
  return { pass: s.converged && !s.casesLosingText.length && maxStray <= 1, passWithRecoveryPrototype: s.converged && !s.lossesNotInRecoveryPrototype.length && maxStray <= 1, maxStray, ...s, cases }
}
export async function T7() {
  const base = ['alpha', 'bravo', 'charlie', 'delta'].map(para)
  const cases = []
  const add = async spec => cases.push(await concurrent(spec))
  const place = (typed, home) => e => {
    let block = null
    e.state.doc.descendants(n => { if (n.isTextblock && n.textContent.includes(typed)) block = n.textContent })
    return { typedTextIsIn: block, wrongBlock: block !== null && !block.includes(home) }
  }
  await add({ name: 'move block 1 / type in block 1', base, a: e => moveBlock(e, 0, 2), b: e => typeIn(e, 'alpha', 'TYPEDB'), typed: ['TYPEDB'], extra: place('TYPEDB', 'alpha') })
  await add({ name: 'both move block 1', base, a: e => moveBlock(e, 0, 1), b: e => moveBlock(e, 0, 3) })
  await add({ name: 'move block 1 / type in block 3', base, a: e => moveBlock(e, 0, 1), b: e => typeIn(e, 'charlie', 'TYPEDB'), typed: ['TYPEDB'], extra: place('TYPEDB', 'charlie') })
  const move = [...cases]
  await add({ name: 'split block 2 / type in its second half', base, a: e => { caret(e, 'bravo', 2); e.commands.splitBlock() }, b: e => typeIn(e, 'bravo', 'TYPEDB', 4), typed: ['TYPEDB'], extra: place('TYPEDB', 'vo') })
  await add({ name: 'join block 2 into 1 / type in block 2', base, a: e => { caret(e, 'bravo', 0); e.commands.joinBackward() }, b: e => typeIn(e, 'bravo', 'TYPEDB'), typed: ['TYPEDB'], extra: place('TYPEDB', 'bravo') })
  const s = summary(cases), wrong = move.some(c => c.runs.some(r => r.wrongBlock))
  return { pass: s.converged && !s.casesLosingText.length && !wrong, passWithRecoveryPrototype: s.converged && !wrong && !s.lossesNotInRecoveryPrototype.length, typedTextInWrongBlock: wrong, ...s, cases }
}

/** Two people's merges that leave a block the schema does not allow. */
export async function invalidMerge() {
  const cases = []
  const deleteBlock = text => e => {
    let from, to
    e.state.doc.descendants((n, pos) => { if (n.isTextblock && n.textContent === text) { from = pos; to = pos + n.nodeSize } })
    e.view.dispatch(e.state.tr.delete(from, to))
  }
  cases.push(await concurrent({ name: 'callout with two paragraphs: each side deletes a different one', base: [callout(para('left'), para('right')), para('End')], a: deleteBlock('left'), b: deleteBlock('right') }))
  cases.push(await concurrent({ name: 'callout: A deletes one paragraph, B deletes the other and types a third', base: [callout(para('left'), para('right')), para('End')],
    a: deleteBlock('left'), b: e => { typeIn(e, 'right', 'KEEPME'); }, typed: ['KEEPME'] }))
  cases.push(await concurrent({ name: 'both wrap the same paragraph in a toggle, then both type in it', base: [para('body'), para('End')],
    a: e => { caret(e, 'body', 0); e.commands.setDetails(); typeIn(e, 'body', 'FROMA') }, b: e => { caret(e, 'body', 0); e.commands.setDetails(); typeIn(e, 'body', 'FROMB') }, typed: ['FROMA', 'FROMB'] }))
  cases.push(await concurrent({ name: 'A unwraps the toggle, B types in its title', base: [toggle('Title', para('body')), para('End')],
    a: e => { caret(e, 'Title', 1); e.commands.unsetDetails() }, b: e => typeIn(e, 'Title', 'TYPEDB'), typed: ['TYPEDB'] }))
  cases.push(await concurrent({ name: 'A unwraps the toggle, B types in its body', base: [toggle('Title', para('body')), para('End')],
    a: e => { caret(e, 'Title', 1); e.commands.unsetDetails() }, b: e => typeIn(e, 'body', 'TYPEDB'), typed: ['TYPEDB'] }))
  const s = summary(cases)
  return { pass: s.converged && !s.casesLosingText.length, ...s, cases }
}

/** How often ordinary offline editing loses text, and whether the binding's own repairs delete any. */
export async function lossRate({ seeds = 300, edits = 30 }) {
  window.quietNodeViews = true
  const out = { seeds, editsPerReplica: edits, seedsWithLoss: 0, seedsWithTextDeletedByRepair: 0, charactersLost: 0, charactersDeletedByRepair: 0, examples: [] }
  for (let seed = 1; seed <= seeds; seed++) {
    const a = peer(rng(seed + 95_000), { gc: false }), b = peer(rng(seed + 96_000), { gc: false })
    a.editor.commands.setContent(START)
    sync(a, b)
    for (let i = 0; i < edits; i++) { randomEdit(a); randomEdit(b) }
    const before = [Y.encodeStateAsUpdate(a.doc), Y.encodeStateAsUpdate(b.doc)]
    sync(a, b)
    const text = words(a.editor)
    // Text that also survives elsewhere, for example in a moved copy, is not a loss.
    const lost = lostText(...before, Y.encodeStateAsUpdate(a.doc)).filter(r => r.text.trim() && !text.includes(r.text))
    const repaired = lost.filter(r => r.byRepair)
    if (lost.length) out.seedsWithLoss++
    if (repaired.length) { out.seedsWithTextDeletedByRepair++; if (out.examples.length < 10) out.examples.push({ seed, deletedByRepair: repaired.map(r => r.text) }) }
    out.charactersLost += lost.reduce((n, r) => n + r.text.length, 0)
    out.charactersDeletedByRepair += repaired.reduce((n, r) => n + r.text.length, 0)
    a.close(); b.close()
  }
  return out
}

// ---------- T8 missing media ----------
export async function T8() {
  const note = 'T8', id = 'AAAAAAAA-0000-4000-8000-000000000001', later = 'AAAAAAAA-0000-4000-8000-000000000002'
  // A real 1×1 picture made by the WebView itself.
  const canvas = Object.assign(document.createElement('canvas'), { width: 1, height: 1 })
  canvas.getContext('2d').fillRect(0, 0, 1, 1)
  const png = hex(new Uint8Array(await (await new Promise(r => canvas.toBlob(r, 'image/png'))).arrayBuffer()))
  await exec(`INSERT INTO attachments VALUES('${id}',${png})`)
  const session = await NoteSession.open(note)
  session.editor.commands.setContent({ type: 'doc', content: [para('Diagram:'), { type: 'image', attrs: { attachmentId: id, alt: 'tide table' } }, para('End')] })
  const states = () => [...session.editor.view.dom.querySelectorAll('figure')].map(f => f.dataset.state)
  const state = async expected => { dispatchEvent(new Event('rows-changed')); await eventually(() => states().join() === expected); return states() }
  const present = await state('shown')
  await exec(`DELETE FROM attachments WHERE id='${id}'`)
  const deleted = await state('missing')
  // A second replica's reference arrives before its file.
  await session.settle()
  const other = new Y.Doc()
  Y.applyUpdate(other, Y.encodeStateAsUpdate(session.doc))
  const remote = makeEditor(other)
  remote.commands.insertContentAt(0, { type: 'image', attrs: { attachmentId: later, alt: 'late' } })
  const update = Y.encodeStateAsUpdate(other, Y.encodeStateVector(session.doc))
  closeEditor(remote)
  session.receive(await receiveOp({ op: crypto.randomUUID(), note, device: 'OTHER', seq: 1, schema: SCHEMA, seen: { ...session.covers } }, update))
  const beforeFile = await state('missing,missing')
  await exec(`INSERT INTO attachments VALUES('${later}',${png})`)
  const afterFile = await state('shown,missing')
  await session.settle()
  const rust = await rustDoc(note)
  const images = rust.content.filter(n => n.type === 'image').map(n => n.attrs)
  const result = { present, deleted, beforeFile, afterFile, images, detail: yrsDifference(session.doc, rust) }
  const pass = present.join() === 'shown' && deleted.join() === 'missing' && beforeFile.join() === 'missing,missing' && afterFile.join() === 'shown,missing'
    && images.length === 2 && images.every(i => /^[0-9A-F-]{36}$/.test(i.attachmentId) && Object.keys(i).sort().join() === 'alt,attachmentId,blockId') && !result.detail
  await session.close()
  return { pass, ...result }
}

// ---------- T9 undo ownership ----------
export async function T9({ seeds = 200 }) {
  window.quietNodeViews = true
  const a = peer(rng(1)), b = peer(rng(2))
  a.editor.commands.setContent({ type: 'doc', content: [para('one'), para('two'), table(2, 2), para('three')] })
  sync(a, b)
  const start = a.editor.getJSON()
  const steps = []
  const own = () => undoManager(a.editor).stopCapturing()
  own(); typeIn(a.editor, 'one', ' LOCAL1'); sync(a, b)
  typeIn(b.editor, 'two', ' REMOTE'); selectCells(b.editor, 0, 0, 0, 1); b.editor.commands.mergeCells(); sync(a, b)
  const onlyRemote = (() => { const x = peer(rng(3)); x.editor.commands.setContent(start); typeIn(x.editor, 'two', ' REMOTE'); selectCells(x.editor, 0, 0, 0, 1); x.editor.commands.mergeCells(); const t = words(x.editor); x.close(); return t })()
  own(); typeIn(a.editor, 'three', ' LOCAL2'); sync(a, b)
  const all = words(a.editor)
  a.editor.commands.undo(); sync(a, b); steps.push(words(a.editor))
  a.editor.commands.undo(); sync(a, b); steps.push(words(a.editor))
  const scripted = { all, steps, onlyRemote, ok: !steps[0].includes('LOCAL2') && steps[0].includes('LOCAL1') && steps[1] === onlyRemote && !difference(a.editor.getJSON(), b.editor.getJSON()) }
  a.close(); b.close()
  // Random: the remote side only types unique markers; undoing everything locally must keep every one.
  const failures = []
  let markers = 0
  for (let seed = 1; seed <= seeds; seed++) {
    const random = rng(seed + 70_000), x = peer(rng(seed)), y = peer(rng(seed + 1))
    x.editor.commands.setContent({ type: 'doc', content: [para('one'), para('two'), para('three'), para('four')] })
    sync(x, y)
    // Undo starts after the shared content.
    undoManager(x.editor).clear()
    const typed = []
    for (let i = 0; i < 20; i++) {
      own.call(null)
      undoManager(x.editor).stopCapturing()
      const target = random.pick(['one', 'two', 'three', 'four'])
      let at
      x.editor.state.doc.descendants((n, pos) => { if (n.isTextblock && n.textContent.includes(target)) at ??= pos + 1 })
      x.editor.view.dispatch(x.editor.state.tr.insertText(`L${i} `, at))
      sync(x, y)
      const marker = `R${i}! `
      typed.push(marker)
      y.editor.state.doc.descendants((n, pos) => { if (n.isTextblock && n.textContent.includes(target)) at = pos + 1 + random.int(2) * n.content.size })
      y.editor.view.dispatch(y.editor.state.tr.insertText(marker, at))
      sync(x, y)
    }
    while (x.editor.commands.undo()) { /* everything local */ }
    sync(x, y)
    const text = words(x.editor)
    markers += typed.length
    const lost = typed.filter(m => !text.includes(m.trim())), kept = /L\d/.test(text)
    if (lost.length || kept || difference(x.editor.getJSON(), y.editor.getJSON())) failures.push({ seed, lost, localEditStillThere: kept, text })
    x.close(); y.close()
  }
  return { pass: scripted.ok && !failures.length, scripted, seeds, remoteMarkers: markers, failed: failures.length, failures: failures.slice(0, 5) }
}

// ---------- T13 older schema ----------
export async function T13() {
  const note = 'T13'
  const writer = await NoteSession.open(note)
  writer.editor.commands.setContent({ type: 'doc', content: [para('before'), callout(para('new kind of block')), para('after')] })
  await writer.close()
  const count = async n => (await query(`SELECT count(*) n FROM note_ops WHERE note_id='${n}'`))[0].n
  const hash = await invoke('log_hash'), before = await count(note)
  const old = await NoteSession.open(note, { schema: 1, device: 'OLD-APP' })
  await wait(500)
  const gated = { readOnly: old.loaded.readOnly, editorCreated: old.editor !== undefined, updateBytesSent: old.loaded.updateBytes.length, unknownBlockListed: JSON.stringify(old.loaded.content).includes('new kind of block'), operationsWritten: (await count(note)) - before, logUnchanged: hash === await invoke('log_hash') }

  // A newer operation arrives while the old app has the note open.
  const live = 'T13-live'
  const open = await NoteSession.open(live, { schema: 1, device: 'OLD-APP' })
  open.editor.commands.setContent({ type: 'doc', content: [para('typed in the old app')] })
  await open.settle()
  const newer = new Y.Doc()
  Y.applyUpdate(newer, Y.encodeStateAsUpdate(open.doc))
  const editor = makeEditor(newer)
  editor.commands.insertContentAt(0, callout(para('from the newer app')))
  const update = Y.encodeStateAsUpdate(newer, Y.encodeStateVector(open.doc))
  closeEditor(editor)
  const seen = { ...open.covers }
  open.editor.commands.insertContentAt(0, 'unsaved local words ')
  // Order from ADR-0003: flush, unmount, store, reopen; the mounted editor never sees the update.
  await open.close()
  await receiveOp({ op: crypto.randomUUID(), note: live, device: 'NEW-APP', seq: 1, schema: 2, seen }, update)
  const reopened = await NoteSession.open(live, { schema: 1, device: 'OLD-APP' })
  const text = JSON.stringify(reopened.loaded.content)
  const arriving = { readOnly: reopened.loaded.readOnly, editorCreated: reopened.editor !== undefined, keepsNewBlock: text.includes('from the newer app'), keepsLocalWords: text.includes('unsaved local words') }

  // Controls: what happens without the gate.
  const control = (options = {}) => {
    const doc = new Y.Doc(), written = []
    const seed = new Y.Doc(), full = makeEditor(seed)
    full.commands.setContent({ type: 'doc', content: [para('before'), callout(para('new kind of block')), para('after')] })
    Y.applyUpdate(doc, Y.encodeStateAsUpdate(seed), REMOTE)
    doc.on('update', (u, origin) => { if (origin !== REMOTE) written.push(u.length) })
    const errors = []
    const e = makeEditor(doc, { schema: 1, ...options, onContentError: ({ error }) => errors.push(String(error)) })
    const result = { updatesWritten: written.length, blockStillStored: JSON.stringify(yContent(doc)).includes('new kind of block'), editable: e.isEditable, contentErrors: errors.length }
    closeEditor(full); closeEditor(e)
    return result
  }
  const controls = { mountedWithoutGate: control(), mountedWithEnableContentCheck: control({ enableContentCheck: true }) }
  const pass = gated.readOnly && !gated.editorCreated && gated.operationsWritten === 0 && gated.logUnchanged && gated.unknownBlockListed
    && arriving.readOnly && !arriving.editorCreated && arriving.keepsNewBlock && arriving.keepsLocalWords
  return { pass, gated, arriving, controls }
}

// ---------- T14 edit before the binding is ready ----------
export async function T14() {
  const results = []
  const stored = new Y.Doc(), seed = makeEditor(stored)
  seed.commands.setContent({ type: 'doc', content: [para('stored one'), callout(para('stored two')), table(2, 2, 'stored')] })
  const state = Y.encodeStateAsUpdate(stored), expected = words(seed)
  closeEditor(seed)
  const run = async (name, withContent, edit, options = {}) => {
    const doc = new Y.Doc(), written = []
    if (withContent) Y.applyUpdate(doc, state, REMOTE)
    doc.on('update', (u, origin) => { if (origin !== REMOTE) written.push(u) })
    const editor = makeEditor(doc, options)
    const atOnce = edit(editor)
    await wait(50)
    const text = words(editor)
    const late = options.late?.(doc)
    await wait(50)
    const rust = await yrs('T14', [Y.encodeStateAsUpdate(doc)], { reset: true })
    results.push({ name, storedContentKept: !(withContent || late) || expected.split(' ').every(w => words(editor).includes(w)), earlyEditKept: atOnce === false || words(editor).includes('EARLY'), updatesWritten: written.length, yrs: yrsDifference(doc, rust), textAtOnce: text.slice(0, 80) })
    closeEditor(editor)
  }
  const type = editor => editor.view.dispatch(editor.state.tr.insertText('EARLY', 1))
  await run('stored note, edit in the same task as construction', true, type)
  await run('empty note, edit in the same task as construction', false, type)
  await run('stored note, whole content replaced by command at once', true, editor => { editor.commands.insertContentAt(0, 'EARLY'); })
  await run('note opened empty, edited, content arrives afterwards', false, type, { late: doc => { Y.applyUpdate(doc, state, REMOTE); return true } })
  // Opening must write nothing at all.
  await run('stored note, only opened', true, () => false)
  await run('empty note, only opened', false, () => false)
  const opened = results.slice(-2)
  return { pass: results.every(r => r.storedContentKept && r.earlyEditKept && !r.yrs) && opened.every(r => r.updatesWritten === 0), results }
}

// ---------- T16 derived tables ----------
export async function T16() {
  window.quietNodeViews = true
  const notes = 30
  for (let n = 0; n < notes; n++) {
    const session = await NoteSession.open(`N${n}`, { newId: rng(n + 80_000).id })
    session.editor.commands.setContent(START)
    const self = { editor: session.editor, random: rng(n + 80_500), errors: {}, done: {} }
    for (let i = 0; i < 150; i++) randomEdit(self)
    session.editor.commands.insertContentAt(0, `Marker${n} pojem šťastie číslo${n % 5} `)
    await session.close()
    if (n % 3 === 0) await invoke('snapshot', { note: `N${n}` })
  }
  const search = async () => {
    const found = {}
    for (const q of ['stastie', 'marker7', 'cislo3', 'tid*', 'lunar', 'nothinghere']) found[q] = await query(`SELECT note_id, block_id, round(bm25(blocks_fts),6) score FROM blocks_fts WHERE blocks_fts MATCH '${q}' ORDER BY bm25(blocks_fts), note_id, block_id`)
    found.links = await query('SELECT * FROM block_links ORDER BY 1,2,3,4')
    return found
  }
  const first = await invoke('rebuild_index')
  const before = { hash: await invoke('log_hash'), found: await search() }
  const second = await invoke('rebuild_index')
  const after = { hash: await invoke('log_hash'), found: await search() }
  const hits = Object.fromEntries(Object.entries(after.found).map(([k, v]) => [k, v.length]))
  const denied = [...first.write_attempts, ...second.write_attempts]
  const pass = before.hash === after.hash && !difference(before.found, after.found) && denied.every(d => !d.startsWith('NOT DENIED')) && hits.stastie >= notes && hits.marker7 === 1 && hits.nothinghere === 0
  return { pass, notes, logHashBefore: before.hash, logHashAfter: after.hash, sameResults: !difference(before.found, after.found), hits, first, second }
}

// ---------- T15 latency ----------
const FILL = 'The tide rises twice a day because the moon pulls the water and the harbour records every height '.split(' ').filter(Boolean)
function longNote({ words: total = 10_000, tables = 10, blocks }) {
  const random = rng(90_001), content = []
  let used = 0
  const sentence = n => { used += n; return Array.from({ length: n }, () => random.pick(FILL)).join(' ') }
  const count = blocks ?? Infinity
  const everyTable = blocks ? Math.ceil(blocks / 20) : null
  while (content.length < count && (blocks || used < total)) {
    const n = content.length, size = 20 + random.int(40)
    if (blocks ? n % everyTable === everyTable - 1 : tables && used > (total / 11) * (content.filter(c => c.type === 'table').length + 1)) {
      const t = table(5, 4); t.content.forEach(r => r.content.forEach(c => { c.content = [para(sentence(4))] })); content.push(t); continue
    }
    const kind = n % 10
    if (kind === 0) content.push({ type: 'heading', attrs: { level: 2 }, content: [{ type: 'text', text: sentence(5) }] })
    else if (kind === 4) content.push({ type: 'bulletList', content: [1, 2, 3].map(() => ({ type: 'listItem', content: [para(sentence(8))] })) })
    else if (kind === 7) content.push(callout(para(sentence(12))))
    else content.push(para(sentence(blocks ? 12 : size)))
  }
  return { type: 'doc', content }
}
/** Mounted visible; the runner sends real key events and then asks for the numbers. */
export async function T15({ blocks, words: total, tables, contentVisibility = false, persist = true }) {
  document.body.classList.toggle('cv', contentVisibility)
  window.quietNodeViews = true
  const building = new Y.Doc(), builder = makeEditor(building)
  builder.commands.setContent(longNote({ blocks, words: total, tables }))
  const wordCount = builder.getText({ blockSeparator: ' ' }).split(/\s+/).length
  const bytes = Y.encodeStateAsUpdate(building)
  closeEditor(builder)
  await send('append_op', { op: crypto.randomUUID(), note: 'T15', device: 'SEED', schema: SCHEMA, seen: {} }, bytes)
  const opened = performance.now()
  const session = await NoteSession.open('T15')
  if (!persist) session.doc.off('update', session.onUpdate)
  const { editor } = session
  const mounted = performance.now()
  await new Promise(r => requestAnimationFrame(() => { const c = new MessageChannel(); c.port1.onmessage = r; c.port2.postMessage(0) }))
  const openMs = { mounted: Math.round(mounted - opened), painted: Math.round(performance.now() - opened) }
  let samples = [], pending = null
  // First listener to run, before ProseMirror's own.
  window.addEventListener('keydown', e => { pending = { at: e.timeStamp, start: performance.now() } }, true)
  editor.on('update', () => {
    if (!pending) return
    const key = pending
    pending = null
    // This runs inside ProseMirror's update; a task after the next frame follows its paint.
    const channel = new MessageChannel()
    channel.port1.onmessage = () => samples.push({ handled: key.handled - key.at, painted: performance.now() - key.at })
    requestAnimationFrame(() => channel.port2.postMessage(0))
    queueMicrotask(() => { key.handled = performance.now() })
  })
  const stats = values => {
    const s = [...values].sort((a, b) => a - b), q = f => Math.round(s[Math.min(s.length - 1, Math.floor(f * s.length))] * 100) / 100
    return { n: s.length, p50: q(0.5), p95: q(0.95), p99: q(0.99), worst: q(1) }
  }
  const ticks = []
  for (let i = 0; i < 60; i++) ticks.push(await new Promise(requestAnimationFrame))
  const gaps = ticks.slice(1).map((t, i) => t - ticks[i]).sort((a, b) => a - b)
  const refreshHz = Math.round(1000 / gaps[30])
  window.spike = {
    info: { refreshHz, words: wordCount, topLevelBlocks: editor.state.doc.childCount, tables: editor.getJSON().content.filter(n => n.type === 'table').length, stateBytes: bytes.length, openMs, contentVisibility, devicePixelRatio, visibility: document.visibilityState },
    place: where => {
      const doc = editor.state.doc
      let target
      if (where === 'table') { let n = 0; doc.descendants((node, pos) => { if (node.type.name === 'tableCell' && ++n === 6) target = pos + 2 }) } else {
        const index = { start: 1, middle: Math.floor(doc.childCount / 2), end: doc.childCount - 1 }[where]
        for (let i = index; target === undefined; i += where === 'end' ? -1 : 1) if (doc.child(i).type.name === 'paragraph') target = blockStart(doc, i) + 1 + doc.child(i).content.size
      }
      editor.view.dispatch(editor.state.tr.setSelection(TextSelection.create(doc, target)).scrollIntoView())
      editor.view.focus()
      samples = []
      return document.hasFocus()
    },
    results: () => ({ handled: stats(samples.map(s => s.handled)), painted: stats(samples.map(s => s.painted)) }),
    scroll: async () => {
      const frames = []
      let previous = performance.now()
      const height = document.documentElement.scrollHeight
      const steps = 200
      for (let i = 0; i <= steps; i++) {
        scrollTo(0, (height * i) / steps)
        const now = await new Promise(requestAnimationFrame)
        frames.push(now - previous)
        previous = now
      }
      frames.shift()
      return { height, ...stats(frames), over50ms: frames.filter(f => f > 50).length }
    },
    commands: async () => {
      const timed = async run => { const t = performance.now(); run(); await new Promise(r => requestAnimationFrame(() => { const c = new MessageChannel(); c.port1.onmessage = r; c.port2.postMessage(0) })); return Math.round(performance.now() - t) }
      const selectAll = await timed(() => editor.commands.selectAll())
      undoManager(editor).stopCapturing()
      const paste500 = await timed(() => editor.commands.insertContentAt(0, longNote({ blocks: 500 }).content))
      const undo = await timed(() => editor.commands.undo())
      return { selectAll, paste500, undo }
    },
    settle: () => session.settle(),
  }
  await log('ready')
}

// ---------- persistence cost ----------
export async function P6() {
  const times = []
  const bytes = new Uint8Array(60)
  for (let i = 0; i < 1000; i++) {
    crypto.getRandomValues(bytes)
    const t = performance.now()
    await send('append_op', { op: crypto.randomUUID(), note: 'P6', device: 'D', schema: 1, seen: {} }, bytes)
    times.push(performance.now() - t)
  }
  times.sort((a, b) => a - b)
  const retry = { op: 'SAME', note: 'P6-retry', device: 'D', schema: 1, seen: {} }
  const first = await send('append_op', retry, bytes), second = await send('append_op', retry, bytes)
  const other = await send('append_op', retry, new Uint8Array([1])).catch(String)
  return { pass: first === second && /reused/.test(other), appends: times.length, ms: { p50: times[500], p95: times[950], worst: times[999] }, retry: { first, second, otherBytes: other } }
}
