// SPDX-License-Identifier: AGPL-3.0-only
export function rng(seed) {
  let a = (seed * 0x9e3779b1) >>> 0
  const next = () => {
    a = (a + 0x6d2b79f5) | 0
    let t = Math.imul(a ^ (a >>> 15), 1 | a)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  next.int = n => Math.floor(next() * n)
  next.pick = list => list[next.int(list.length)]
  next.id = () => Array.from({ length: 32 }, () => '0123456789ABCDEF'[next.int(16)]).join('').replace(/^(.{8})(.{4}).(.{3}).(.{3})(.{12})$/, '$1-$2-4$3-A$4-$5')
  next.shuffle = list => { for (let i = list.length - 1; i > 0; i--) { const j = next.int(i + 1);[list[i], list[j]] = [list[j], list[i]] } return list }
  return next
}
