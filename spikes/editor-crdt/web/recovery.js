// SPDX-License-Identifier: AGPL-3.0-only
// Prototype of lost-text recovery (ADR-0003). Needs what each side had before the merge.
import * as Y from 'yjs'

const load = state => { const doc = new Y.Doc({ gc: false }); Y.applyUpdate(doc, state); return doc }

/** 'alive', 'deleted' or 'unseen' for one character of one replica. */
function status(doc, client, clock) {
  const structs = doc.store.clients.get(client)
  if (!structs || clock >= Y.getState(doc.store, client)) return 'unseen'
  return structs[Y.findIndexSS(structs, clock)].deleted ? 'deleted' : 'alive'
}
/**
 * Text that was alive for its writer, is gone after the merge, and that the other side had never
 * seen, so the other side cannot have deleted it on purpose; plus text alive on both sides that a
 * repair removed. `after` is the state once the editors have repaired the merged document.
 */
export function lostText(stateA, stateB, after) {
  const a = load(stateA), b = load(stateB), merged = load(stateA)
  Y.applyUpdate(merged, stateB)
  Y.applyUpdate(merged, after)
  const lost = []
  for (const [client, structs] of merged.store.clients) {
    let run = null
    for (const item of structs) {
      if (!(item instanceof Y.Item) || !item.deleted || !(item.content instanceof Y.ContentString)) { run = null; continue }
      const { str } = item.content
      for (let i = 0; i < str.length; i++) {
        const seen = [status(a, client, item.id.clock + i), status(b, client, item.id.clock + i)].sort().join()
        if (seen === 'alive,unseen' || seen === 'alive,alive') {
          if (!run) lost.push(run = { client, clock: item.id.clock + i, byRepair: seen === 'alive,alive', text: '' })
          run.text += str[i]
        } else run = null
      }
    }
  }
  return lost
}
