// SPDX-License-Identifier: AGPL-3.0-only
// Writes recovery.json: two devices edit the same note apart, and the editor's own binding merges and repairs it. For
// each case the updates of both sides, the repair, and what one of them wrote and nobody deleted on purpose:
//   node crates/tabula-notes/tests/fixtures/recovery.mjs
import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const spike = new URL('../../../../spikes/editor-crdt/', import.meta.url)
globalThis.document = { documentElement: { style: {} }, createElement: () => ({}), getElementById: () => ({ append() {} }) }
const { makeEditor, FIELD } = await import(new URL('web/editor.js', spike))
const Y = await import(new URL('node_modules/yjs/dist/yjs.mjs', spike))
const { initProseMirrorDoc, updateYFragment } = await import(new URL('node_modules/@tiptap/y-tiptap/dist/index.js', spike))
const { schema } = makeEditor(new Y.Doc(), { element: null, content: { type: 'doc', content: [{ type: 'paragraph' }] } })

const node = (type, content = [], attrs) => ({ type, ...(attrs && { attrs }), content })
const text = value => (value ? [{ type: 'text', text: value }] : [])
const p = value => node('paragraph', text(value))
const list = (...items) => node('bulletList', items.map(item => node('listItem', item)))
const toggle = (title, ...blocks) => node('details', [node('detailsSummary', text(title)), node('detailsContent', blocks)])
const homework = taskId => ({ type: 'homeworkBlock', attrs: { taskId } })

/** One device: a document whose updates are collected. */
function device(id, updates = []) {
  const doc = new Y.Doc({ gc: false })
  doc.clientID = id
  updates.forEach(update => Y.applyUpdate(doc, update))
  const own = [...updates]
  doc.on('update', update => own.push(update))
  const root = doc.getXmlFragment(FIELD)
  return {
    own,
    /** Reads the note as the editor does when it opens it, which deletes what breaks its rules. */
    read: () => initProseMirrorDoc(root, schema),
    /** Changes the note to this content, as the binding does after a transaction of the editor. */
    write(...blocks) {
      const { meta } = initProseMirrorDoc(root, schema)
      const next = schema.nodeFromJSON(node('doc', blocks))
      next.check()
      doc.transact(() => updateYFragment(doc, root, next, meta))
    },
  }
}

const CASES = {
  // The case of docs/reviews/2026-12-31-schema-batch.md, C1.
  'the first paragraph of a list item deleted here, the second made a code block there': {
    base: [list([p('first'), p('second')])],
    a: [list([p('second')])],
    b: [list([p('first'), node('codeBlock', text('second MARKER'))])],
    lost: ['MARKER'],
  },
  'typed into a paragraph that the other side moved into a list': {
    base: [p('alpha'), p('bravo')],
    a: [list([p('alpha')]), p('bravo')],
    b: [p('alpha MARKER'), p('bravo')],
    lost: ['MARKER'],
  },
  'typed into a paragraph that the other side joined to the one before': {
    base: [p('alpha'), p('bravo')],
    a: [p('alphabravo')],
    b: [p('alpha'), p('bravo MARKER')],
    lost: ['MARKER'],
  },
  'homework added to a toggle that the other side dissolved': {
    base: [toggle('Title', p('inside')), p('end')],
    a: [p('Title'), p('inside'), p('end')],
    b: [toggle('Title', p('inside'), homework('6B0E6A3C-1B7D-4C52-9E0B-3C8D4A6F2E12')), p('end')],
    lost: ['6B0E6A3C-1B7D-4C52-9E0B-3C8D4A6F2E12'],
  },
  'deleted on purpose, and written elsewhere': {
    base: [p('alpha'), p('bravo')],
    a: [p('bravo')],
    b: [p('alpha'), p('bravo and more')],
    lost: [],
  },
}

const hex = bytes => Buffer.from(bytes).toString('hex')
const cases = Object.entries(CASES).map(([name, { base, a, b, lost }]) => {
  const first = device(1)
  first.write(...base)
  const sides = [device(2, first.own), device(3, first.own)]
  sides[0].write(...a)
  sides[1].write(...b)
  const merged = device(4, [...sides[0].own, ...sides[1].own])
  const before = merged.own.length
  const { doc } = merged.read()
  const repair = merged.own.slice(before)
  const after = JSON.stringify(doc.toJSON())
  for (const mark of lost) if (after.includes(mark)) throw new Error(`${name}: ${mark} is not lost, so this tests nothing`)
  console.log(name, '| repairs', repair.length, '|', doc.textContent)
  return { name, a: sides[0].own.map(hex), b: sides[1].own.map(hex), repair: repair.map(hex), lost }
})
writeFileSync(fileURLToPath(new URL('recovery.json', import.meta.url)), JSON.stringify(cases, null, 1) + '\n')
