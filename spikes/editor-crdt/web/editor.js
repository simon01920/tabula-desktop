// SPDX-License-Identifier: AGPL-3.0-only
// Schema, editor factory, comparison helpers and the persistence session. Disposable spike code.
import { invoke } from '@tauri-apps/api/core'
import { Editor, Extension, Node, mergeAttributes } from '@tiptap/core'
import StarterKit from '@tiptap/starter-kit'
import { TaskItem, TaskList } from '@tiptap/extension-list'
import { Details, DetailsContent, DetailsSummary } from '@tiptap/extension-details'
import { TableKit } from '@tiptap/extension-table'
import Code from '@tiptap/extension-code'
import UniqueID from '@tiptap/extension-unique-id'
import Collaboration, { isChangeOrigin } from '@tiptap/extension-collaboration'
import { Plugin } from '@tiptap/pm/state'
import { AddMarkStep, RemoveMarkStep, ReplaceStep } from '@tiptap/pm/transform'
import { Mark, Node as PMNode } from '@tiptap/pm/model'
import { yUndoPluginKey } from '@tiptap/y-tiptap'
import * as Y from 'yjs'

export const FIELD = 'default'
export const REMOTE = 'remote'
/** Version 1 has no callout; version 2 is the current schema. */
export const SCHEMA = 2

export const Callout = Node.create({
  name: 'callout', group: 'block', content: 'block+', defining: true,
  addAttributes: () => ({ kind: { default: 'note' } }),
  parseHTML: () => [{ tag: 'aside[data-callout]' }],
  renderHTML: ({ HTMLAttributes }) => ['aside', mergeAttributes(HTMLAttributes, { 'data-callout': '' }), 0],
})

/** Holds only ids; the title is read live from the row. */
export const Homework = Node.create({
  name: 'homeworkBlock', group: 'block', atom: true,
  addAttributes: () => ({ taskId: { default: null } }),
  parseHTML: () => [{ tag: 'div[data-homework]' }],
  renderHTML: ({ HTMLAttributes }) => ['div', mergeAttributes(HTMLAttributes, { 'data-homework': '' })],
  addNodeView: () => ({ node }) => {
    const dom = document.createElement('div')
    dom.dataset.homework = node.attrs.taskId
    const read = async () => {
      const [row] = await invoke('query', { sql: `SELECT title, done FROM tasks WHERE id='${node.attrs.taskId}'` })
      dom.textContent = row ? `${row.done ? '☑' : '☐'} ${row.title}` : 'Task not available'
    }
    window.addEventListener('rows-changed', read)
    if (!window.quietNodeViews) read()
    return { dom, destroy: () => window.removeEventListener('rows-changed', read) }
  },
})

/** Image by attachment id. No path and no URL is ever stored. */
export const ImageRef = Node.create({
  name: 'image', group: 'block', atom: true,
  addAttributes: () => ({ attachmentId: { default: null }, alt: { default: null } }),
  parseHTML: () => [{ tag: 'figure[data-attachment]' }],
  renderHTML: ({ HTMLAttributes }) => ['figure', mergeAttributes(HTMLAttributes, { 'data-attachment': '' })],
  addNodeView: () => ({ node }) => {
    const dom = document.createElement('figure')
    let url
    const read = async () => {
      const [row] = await invoke('query', { sql: `SELECT bytes FROM attachments WHERE id='${node.attrs.attachmentId}'` })
      if (url) URL.revokeObjectURL(url)
      url = undefined
      dom.replaceChildren()
      if (!row?.bytes) {
        dom.dataset.state = 'missing'
        dom.textContent = `Image not available: ${node.attrs.alt ?? ''}`
        return
      }
      const img = document.createElement('img')
      img.src = url = URL.createObjectURL(new Blob([new Uint8Array(row.bytes)], { type: 'image/png' }))
      await img.decode()
      dom.dataset.state = 'shown'
      dom.append(img)
    }
    window.addEventListener('rows-changed', read)
    if (!window.quietNodeViews) read()
    return { dom, destroy: () => { window.removeEventListener('rows-changed', read); if (url) URL.revokeObjectURL(url) } }
  },
})

/**
 * Block ids without the three defects of @tiptap/extension-unique-id found by T5 and T10: it writes
 * when a note is merely opened, it leaves duplicates after splitting a merged cell, and it gives random
 * ids to cells that a table repair adds in the view after a remote change, so replicas differ.
 * Here only a local structural edit assigns ids; the later one of two equal ids gets a new one.
 */
const BlockId = Extension.create({
  name: 'blockId', priority: 10_000,
  addOptions: () => ({ newId: null }),
  addGlobalAttributes() {
    const types = this.extensions.filter(e => e.type === 'node' && !['doc', 'text', 'hardBreak'].includes(e.name)).map(e => e.name)
    return [{ types, attributes: { blockId: { default: null, parseHTML: () => null, renderHTML: () => ({}) } } }]
  },
  addProseMirrorPlugins() {
    const typing = step => step instanceof AddMarkStep || step instanceof RemoveMarkStep
      || (step instanceof ReplaceStep && !step.slice.openStart && !step.slice.openEnd && step.slice.content.content.every(n => n.isInline))
    return [new Plugin({
      appendTransaction: (transactions, _, { doc, tr }) => {
        const local = transactions.filter(t => !isChangeOrigin(t) && !isChangeOrigin(t.getMeta('appendedTransaction') ?? t))
        if (local.every(t => t.steps.every(typing))) return null
        const seen = new Set()
        doc.descendants((node, pos) => {
          if (!node.isBlock) return false
          if (node.attrs.blockId === null || seen.has(node.attrs.blockId)) tr.setNodeAttribute(pos, 'blockId', this.options.newId())
          else seen.add(node.attrs.blockId)
        })
        return tr.docChanged ? tr : null
      },
    })]
  },
})

const cryptoId = () => crypto.randomUUID().toUpperCase()

export function makeEditor(doc, { schema = SCHEMA, newId = cryptoId, stock = false, ...options } = {}) {
  const element = document.createElement('div')
  document.getElementById('root').append(element)
  const editor = new Editor({
    element,
    extensions: [
      // trailingNode off: it would write a paragraph into every note that ends with another block.
      StarterKit.configure({ undoRedo: false, trailingNode: false, code: false, heading: { levels: [1, 2, 3] } }),
      // By default inline code excludes every other mark. Code on one device and bold on the other then merge
      // into text the schema calls invalid (6 of 500 T10 seeds).
      ...(stock ? [Code] : [Code.extend({ excludes: '' })]),
      TaskList, TaskItem.configure({ nested: true }),
      Details, DetailsSummary, DetailsContent,
      TableKit.configure({ table: { resizable: false } }),
      ...(schema >= 2 ? [Callout] : []),
      Homework, ImageRef,
      stock
        ? UniqueID.configure({ attributeName: 'blockId', types: 'all', generateID: newId, filterTransaction: tr => !isChangeOrigin(tr) })
        : BlockId.configure({ newId }),
      Collaboration.configure({ document: doc, field: FIELD }),
    ],
    ...options,
  })
  return editor
}
export const undoManager = editor => yUndoPluginKey.getState(editor.state).undoManager
export function closeEditor(editor) {
  const holder = editor.options.element
  editor.destroy()
  holder?.remove?.()
}

// ---------- comparison ----------

export const stable = value => JSON.stringify(value, (_, v) =>
  v && typeof v === 'object' && !Array.isArray(v) ? Object.fromEntries(Object.entries(v).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))) : v)

/** Neighbouring runs with the same marks are one run, however each engine split them. */
export function joinRuns(nodes) {
  const out = []
  for (const node of nodes) {
    const last = out.at(-1)
    if (typeof node.text === 'string' && typeof last?.text === 'string' && stable(node.marks) === stable(last.marks)) {
      out[out.length - 1] = { ...last, text: last.text + node.text }
    } else out.push(node.content ? { ...node, content: joinRuns(node.content) } : node)
  }
  return out
}
function yNode(node) {
  if (node instanceof Y.XmlText) {
    return node.toDelta().map(run => ({ text: typeof run.insert === 'string' ? run.insert : null, marks: run.attributes ?? {} }))
  }
  return { type: node.nodeName, attrs: node.getAttributes(), content: node.toArray().flatMap(yNode) }
}
/** Same shape as `Note::content` in Rust. */
export const yContent = doc => doc.getXmlFragment(FIELD).toArray().flatMap(yNode)

/** Same shape as `Note::clock` in Rust: state vector plus deleted ranges. */
export function yClock(doc) {
  const inserted = [...Y.decodeStateVector(Y.encodeStateVector(doc))].sort((a, b) => a[0] - b[0])
  const deleted = []
  for (const [client, items] of [...Y.createDeleteSetFromStructStore(doc.store).clients].sort((a, b) => a[0] - b[0])) {
    for (const { clock, len } of [...items].sort((a, b) => a.clock - b.clock)) {
      const last = deleted.at(-1)
      if (last?.[0] === client && last[2] === clock) last[2] += len
      else deleted.push([client, clock, clock + len])
    }
  }
  return { inserted, deleted }
}
export const yPending = doc => doc.store.pendingStructs !== null || doc.store.pendingDs !== null

function firstDifference(a, b) {
  let i = 0
  while (i < a.length && a[i] === b[i]) i++
  return `at ${i}: …${a.slice(Math.max(0, i - 60), i + 90)}… ≠ …${b.slice(Math.max(0, i - 60), i + 90)}…`
}
export const difference = (a, b) => { a = stable(a); b = stable(b); return a === b ? null : firstDifference(a, b) }

/** null when a Yjs document and what yrs reported are the same. */
export function yrsDifference(doc, rust) {
  if (yPending(doc)) return 'pending in yjs'
  const content = difference(joinRuns(yContent(doc)), joinRuns(rust.content))
  if (content) return `content ${content}`
  const clock = difference(yClock(doc), rust.clock)
  return clock && `clock ${clock}`
}

/** Stored tree (Rust or Yjs shape) as ProseMirror JSON with schema defaults, without any table repair. */
export function storedAsEditorJSON(content, schema) {
  const convert = node => typeof node.text === 'string'
    ? schema.text(node.text, Mark.setFrom(Object.entries(node.marks).map(([type, attrs]) => schema.marks[type.replace(/--[a-zA-Z0-9+/=]{8}$/, '')].create(attrs))))
    : schema.nodes[node.type].create(node.attrs, node.content.map(convert))
  return content.length ? schema.topNodeType.create(null, content.map(convert)).toJSON() : schema.topNodeType.createAndFill().toJSON()
}
export const sameDoc = (editor, json) => difference(editor.getJSON(), PMNode.fromJSON(editor.schema, json).toJSON())

// ---------- binary IPC ----------

export function frame(updates) {
  const out = new Uint8Array(updates.reduce((n, u) => n + 4 + u.length, 0))
  const view = new DataView(out.buffer)
  let at = 0
  for (const update of updates) {
    view.setUint32(at, update.length, true)
    out.set(update, at + 4)
    at += 4 + update.length
  }
  return out
}
export function unframe(buffer) {
  const view = new DataView(buffer), out = []
  for (let at = 0; at < buffer.byteLength;) {
    const length = view.getUint32(at, true)
    out.push(new Uint8Array(buffer, at + 4, length))
    at += 4 + length
  }
  return out
}
export const send = (command, meta, bytes) => invoke(command, bytes, { headers: { 'x-meta': JSON.stringify(meta) } })
/** Stores a received operation. Returns the answer and what an open editor may apply now. */
export async function receiveOp(meta, bytes) {
  const [head, ...updates] = unframe(await send('receive_op', meta, bytes))
  return { ...JSON.parse(new TextDecoder().decode(head)), updates }
}
export const yrs = (session, updates, meta = {}) => send('yrs_apply', { session, ...meta }, frame(updates))

export async function loadNote(note, appSchema = SCHEMA) {
  const [head, ...updates] = unframe(await invoke('load_note', { note, appSchema }))
  return { ...JSON.parse(new TextDecoder().decode(head)), updateBytes: updates }
}

// ---------- a note open for editing: key press → batch → commit → "Saved" ----------

export class NoteSession {
  static async open(note, { device = 'DEVICE-A', schema = SCHEMA, clientID, onLog = () => {}, ...options } = {}) {
    const self = new NoteSession()
    Object.assign(self, { note, device, schema, batch: [], unacked: new Map(), status: 'saved', onLog })
    self.loaded = await loadNote(note, schema)
    if (self.loaded.readOnly) return self // the editor is never created
    // What the live document contains, per device. Goes with every batch.
    self.covers = self.loaded.covers
    self.doc = new Y.Doc()
    if (clientID !== undefined) self.doc.clientID = clientID
    Y.transact(self.doc, () => self.loaded.updateBytes.forEach(u => Y.applyUpdate(self.doc, u)), REMOTE)
    self.onUpdate = (update, origin) => { if (origin !== REMOTE) self.queue(update) }
    self.doc.on('update', self.onUpdate)
    self.editor = makeEditor(self.doc, { schema, ...options })
    return self
  }
  setStatus(status) {
    if (status !== this.status) { this.status = status; this.onLog({ status }) }
  }
  queue(update) {
    this.batch.push(update)
    this.setStatus('saving')
    this.timer ??= setTimeout(() => this.flush(), 100)
  }
  get seen() { const { [this.device]: _, ...others } = this.covers; return others }
  closeBatch() {
    clearTimeout(this.timer)
    this.timer = undefined
    if (this.batch.length) {
      const op = cryptoId()
      // Updates of one session are contiguous, so merging them leaves no gap.
      this.unacked.set(op, { bytes: this.batch.length === 1 ? this.batch[0] : Y.mergeUpdates(this.batch), seen: this.seen })
      this.batch = []
      this.onLog({ sent: op })
    }
  }
  flush() {
    this.closeBatch()
    return (this.sending ??= this.drain().finally(() => { this.sending = undefined }))
  }
  /** One at a time and in order; a failed batch is retried under the same id. */
  async drain() {
    while (this.unacked.size) {
      const [op, { bytes, seen }] = this.unacked.entries().next().value
      try {
        this.covers[this.device] = await send('append_op', { op, note: this.note, device: this.device, schema: this.schema, seen }, bytes)
        this.unacked.delete(op)
        this.onLog({ acked: op })
      } catch (error) {
        this.setStatus('not saved')
        this.onLog({ failed: op, error: String(error) })
        await new Promise(resolve => setTimeout(resolve, 50))
      }
    }
    if (!this.batch.length) this.setStatus('saved')
  }
  async settle() { while (this.batch.length || this.unacked.size) await this.flush() }
  /** `ready` comes from `receiveOp`. The batch is closed first, so it does not claim to have seen this. */
  receive({ ready, updates }) {
    this.closeBatch()
    ready.forEach(([device, seq], i) => {
      this.covers[device] = seq
      Y.applyUpdate(this.doc, updates[i], REMOTE)
    })
    if (this.unacked.size) this.flush()
  }
  async close() {
    if (!this.editor) return
    await this.settle()
    closeEditor(this.editor)
    this.doc.destroy()
    this.editor = undefined
  }
}
