// SPDX-License-Identifier: AGPL-3.0-only
// Seeded random numbers, peers, and random editor commands.
import { TextSelection } from '@tiptap/pm/state'
import { CellSelection } from '@tiptap/pm/tables'
import * as Y from 'yjs'
import { REMOTE, closeEditor, makeEditor, undoManager } from './editor.js'

export { rng } from './rng.js'

/**
 * A replica: Yjs document, real editor, and every update it produced itself (`out`) or saw (`all`).
 * `seen[i]` is how many updates of the other replica were applied when `out[i]` was made.
 */
export function peer(random, { gc = true, ...options } = {}) {
  const doc = new Y.Doc({ gc })
  // Fixed only so a seed can be replayed; the product keeps Yjs's random id.
  doc.clientID = 1 + random.int(2 ** 31)
  const self = { doc, random, out: [], seen: [], all: [], sent: 0, received: 0, errors: {}, done: {} }
  doc.on('update', (update, origin) => { self.all.push(update); if (origin !== REMOTE) { self.out.push(update); self.seen.push(self.received) } })
  self.editor = makeEditor(doc, { newId: random.id, ...options })
  self.close = () => { closeEditor(self.editor); doc.destroy() }
  return self
}
/** Exchange until nobody has anything new. Repairs made while merging are updates too. */
export function sync(a, b) {
  let rounds = 0
  while (a.sent < a.out.length || b.sent < b.out.length) {
    if (++rounds > 20) throw new Error('repairs never settle')
    for (const [from, to] of [[a, b], [b, a]]) {
      const news = from.out.slice(from.sent)
      // Before applying, so a repair made while merging counts the operations that caused it.
      to.received = from.sent = from.out.length
      news.forEach(u => Y.applyUpdate(to.doc, u, REMOTE))
    }
  }
  return rounds
}

const p = text => ({ type: 'paragraph', content: text ? [{ type: 'text', text }] : undefined })
const cell = (text, type = 'tableCell') => ({ type, content: [p(text)] })
export const table = (rows, cols, prefix = '') => ({
  type: 'table',
  content: Array.from({ length: rows }, (_, r) => ({ type: 'tableRow', content: Array.from({ length: cols }, (_, c) => cell(`${prefix}r${r + 1}c${c + 1}`, r ? 'tableCell' : 'tableHeader')) })),
})
export const callout = (...content) => ({ type: 'callout', attrs: { kind: 'note' }, content })
export const toggle = (title, ...content) => ({ type: 'details', content: [{ type: 'detailsSummary', content: [{ type: 'text', text: title }] }, { type: 'detailsContent', content }] })
export const para = p
export const START = { type: 'doc', content: [
  { type: 'heading', attrs: { level: 1 }, content: [{ type: 'text', text: 'Tidal Civics' }] },
  p('First paragraph of the shared note.'), callout(p('Inside the callout')), toggle('Toggle title', p('Inside the toggle')),
  { type: 'bulletList', content: [{ type: 'listItem', content: [p('one')] }, { type: 'listItem', content: [p('two')] }] },
  { type: 'taskList', content: [{ type: 'taskItem', attrs: { checked: false }, content: [p('to do')] }] },
  table(3, 3), p('Last paragraph.')] }

const WORDS = ['tide', 'šťastie', 'ľad', 'x', '東京', '👩🏽‍🚀', 'é', 'Über', '🙂', 'done ', ' ', 'a', 'lunar', '\u0301', 'مد']

function find(doc, test) {
  const found = []
  doc.descendants((node, pos, parent) => { if (test(node, parent)) found.push({ node, pos, parent }) })
  return found
}
/** Never inside a surrogate pair: no real selection can end there. */
function offset(random, node) {
  let at = random.int(node.content.size + 1)
  const { textOffset } = node.resolve(at)
  if (textOffset && /[\uDC00-\uDFFF]/.test(node.textBetween(at, Math.min(at + 1, node.content.size)))) at--
  return at
}

const OPS = {
  type: [40, (e, r, text, words) => e.view.dispatch(e.state.tr.insertText(r.pick(words), text.at))],
  erase: [12, (e, r, text) => {
    const [from, end] = [text.pos + 1 + offset(r, text.node), text.at].sort((x, y) => x - y)
    let to = Math.min(end, from + 12)
    if (to < end && /[\uDC00-\uDFFF]/.test(e.state.doc.textBetween(to, to + 1))) to--
    if (from < to) e.view.dispatch(e.state.tr.delete(from, to))
  }],
  split: [8, e => e.commands.splitBlock()],
  splitItem: [3, e => e.commands.splitListItem('listItem') || e.commands.splitListItem('taskItem')],
  join: [5, (e, r, text) => { e.commands.setTextSelection(text.pos + 1); return e.commands.joinBackward() }],
  mark: [7, (e, r, text) => {
    const to = text.pos + 1 + offset(r, text.node)
    e.commands.setTextSelection({ from: Math.min(text.at, to), to: Math.max(text.at, to) })
    return e.commands.toggleMark(r.pick(['bold', 'italic', 'strike', 'code', 'underline']))
  }],
  heading: [3, (e, r) => e.commands.toggleHeading({ level: 1 + r.int(3) })],
  list: [4, (e, r) => r.pick([() => e.commands.toggleBulletList(), () => e.commands.toggleOrderedList(), () => e.commands.toggleTaskList()])()],
  indent: [3, (e, r) => r() < 0.5 ? e.commands.sinkListItem('listItem') : e.commands.liftListItem('listItem')],
  check: [2, (e, r) => {
    const item = r.pick(find(e.state.doc, n => n.type.name === 'taskItem'))
    return item && e.view.dispatch(e.state.tr.setNodeAttribute(item.pos, 'checked', !item.node.attrs.checked))
  }],
  callout: [2, e => e.commands.wrapIn('callout')],
  toggle: [2, e => e.commands.setDetails()],
  untoggle: [1, e => e.commands.unsetDetails()],
  homework: [1, (e, r, text) => insertAfter(e, r, { type: 'homeworkBlock', attrs: { taskId: r.id() } })],
  image: [1, (e, r) => insertAfter(e, r, { type: 'image', attrs: { attachmentId: r.id(), alt: 'x' } })],
  table: [1, (e, r) => find(e.state.doc, n => n.type.name === 'table').length < 4 && insertAfter(e, r, table(2, 2))],
  cells: [8, (e, r) => {
    const tables = find(e.state.doc, n => n.type.name === 'table')
    if (!tables.length) return false
    const { node, pos } = r.pick(tables)
    const cells = find(node, n => n.type.spec.tableRole === 'cell' || n.type.spec.tableRole === 'header_cell').map(c => pos + 1 + c.pos)
    const selection = CellSelection.create(e.state.doc, r.pick(cells), r.pick(cells))
    e.view.dispatch(e.state.tr.setSelection(selection))
    const small = cells.length < 30
    return r.pick([
      () => e.commands.mergeCells(), () => e.commands.mergeCells(), () => e.commands.splitCell(),
      () => small && e.commands.addRowAfter(), () => small && e.commands.addColumnAfter(), () => small && e.commands.addRowBefore(), () => small && e.commands.addColumnBefore(),
      () => e.commands.deleteRow(), () => e.commands.deleteColumn(), () => e.commands.toggleHeaderRow(), () => e.commands.toggleHeaderCell(),
    ])()
  }],
  move: [4, (e, r) => moveBlock(e, r.int(e.state.doc.childCount), r.int(e.state.doc.childCount))],
  remove: [4, (e, r) => {
    if (e.state.doc.childCount < 5) return false
    const { pos, node } = r.pick(find(e.state.doc, (n, parent) => n.isBlock && parent.childCount > 1 && ['doc', 'callout', 'detailsContent', 'bulletList', 'taskList'].includes(parent.type.name)))
    return e.view.dispatch(e.state.tr.delete(pos, pos + node.nodeSize))
  }],
  undo: [3, e => e.commands.undo()],
  redo: [2, e => e.commands.redo()],
}
function insertAfter(editor, random, json) {
  const index = random.int(editor.state.doc.childCount)
  const pos = blockStart(editor.state.doc, index) + editor.state.doc.child(index).nodeSize
  return editor.view.dispatch(editor.state.tr.insert(pos, editor.schema.nodeFromJSON(json)))
}
export function blockStart(doc, index) {
  let pos = 0
  for (let i = 0; i < index; i++) pos += doc.child(i).nodeSize
  return pos
}
export function moveBlock(editor, from, to) {
  if (from === to) return false
  const { doc, tr } = editor.state
  const node = doc.child(from), pos = blockStart(doc, from)
  tr.delete(pos, pos + node.nodeSize).insert(blockStart(tr.doc, to), node)
  return editor.view.dispatch(tr)
}

const BAG = Object.entries(OPS).flatMap(([name, [weight]]) => Array(weight).fill(name))
export function randomEdit(self) {
  const { editor, random } = self
  // Undo steps would otherwise depend on the wall clock and break replay of a seed.
  undoManager(editor).stopCapturing()
  const name = random.pick(BAG)
  try {
    const blocks = find(editor.state.doc, n => n.isTextblock)
    let text
    if (blocks.length) {
      text = random.pick(blocks)
      text.at = text.pos + 1 + offset(random, text.node)
      editor.view.dispatch(editor.state.tr.setSelection(TextSelection.create(editor.state.doc, text.at)))
    } else if (name !== 'undo') {
      editor.view.dispatch(editor.state.tr.insert(0, editor.schema.nodeFromJSON(p('again'))))
      return
    }
    if (OPS[name][1](editor, random, text, self.words ?? WORDS) !== false) self.done[name] = (self.done[name] ?? 0) + 1
  } catch (error) {
    const key = `${name}: ${String(error).slice(0, 160)}`
    self.errors[key] = (self.errors[key] ?? 0) + 1
    self.firstStack ??= error.stack
  }
}
