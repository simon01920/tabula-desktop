// SPDX-License-Identifier: AGPL-3.0-only
// Writes editor-schema.yjs: one note holding every node, mark and attribute the editor's schema
// knows, strings at their limit, written by the editor's own Yjs binding. Run it again when a test
// says the schema changed:  node crates/tabula-notes/tests/fixtures/editor-schema.mjs
import { readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const spike = new URL('../../../../spikes/editor-crdt/', import.meta.url)
const sources = ['web/editor.js', 'pnpm-lock.yaml'].map(name => readFileSync(new URL(name, spike), 'utf8').replaceAll('\r', ''))
// makeEditor asks for a place in the page; without `element` nothing is ever drawn there.
globalThis.document = { documentElement: { style: {} }, createElement: () => ({}), getElementById: () => ({ append() {} }) }
const { makeEditor, frame, yContent, yClock, FIELD } = await import(new URL('web/editor.js', spike))
const Y = await import(new URL('node_modules/yjs/dist/yjs.mjs', spike))
const { prosemirrorToYXmlFragment } = await import(new URL('node_modules/@tiptap/y-tiptap/dist/index.js', spike))

const { schema } = makeEditor(new Y.Doc(), { element: null, content: { type: 'doc', content: [{ type: 'paragraph' }] } })
const long = 'x'.repeat(4096)
/** A value of the kind each attribute holds. A new attribute stops the script here on purpose. */
const VALUES = {
  blockId: '6B0E6A3C-1B7D-4C52-9E0B-3C8D4A6F2E11', taskId: '6B0E6A3C-1B7D-4C52-9E0B-3C8D4A6F2E12', attachmentId: '6B0E6A3C-1B7D-4C52-9E0B-3C8D4A6F2E13',
  level: 3, start: 4, type: 'a', checked: true, open: true, language: 'rust', kind: 'warning', alt: long, align: 'center',
  colspan: 2, rowspan: 2, colwidth: [...Array(999).fill(120), 0.5],
  href: long, target: long, rel: long, class: long, title: long,
}
const attrs = type => Object.fromEntries(Object.keys(type.spec.attrs ?? {}).map(name => {
  if (!(name in VALUES)) throw new Error(`no sample value for ${type.name}.${name}`)
  return [name, VALUES[name]]
}))
const nodes = Object.values(schema.nodes).filter(type => !type.isText && type !== schema.topNodeType)
const marks = Object.values(schema.marks)
const text = marks.flatMap(mark => [schema.text(mark.name, [mark.create(attrs(mark))]), schema.text(' plain ')])
const everything = schema.topNodeType.create(null, [
  schema.nodes.paragraph.create(null, [...text, schema.text('all', marks.map(mark => mark.create(attrs(mark))))]),
  ...nodes.map(type => type.create(attrs(type))),
])

const doc = new Y.Doc()
doc.clientID = 1
prosemirrorToYXmlFragment(everything, doc.getXmlFragment(FIELD))
let hash = 0x811c9dc5
for (const byte of new TextEncoder().encode(sources.join(''))) hash = Math.imul(hash ^ byte, 0x01000193) >>> 0
const expected = {
  content: yContent(doc), clock: yClock(doc), sources: hash,
  nodes: Object.fromEntries(nodes.map(type => [type.name, Object.keys(attrs(type))])),
  marks: Object.fromEntries(marks.map(type => [type.name, Object.keys(attrs(type))])),
}
writeFileSync(fileURLToPath(new URL('editor-schema.yjs', import.meta.url)), frame([new TextEncoder().encode(JSON.stringify(expected)), Y.encodeStateAsUpdate(doc)]))
console.log(expected.nodes, expected.marks, expected.content[0].content.map(run => Object.keys(run.marks)))
