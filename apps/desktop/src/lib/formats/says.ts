// What the writers of Word, plain text and HTML share: the words for what only storage knows, and the named losses.
import type { Node } from "@tiptap/pm/model";
import { embedOf } from "../editor/embed.ts";
import { CALLOUTS, RESERVED } from "../editor/schema.ts";
import type { Facts, Lost } from "./export.ts";

export class Says {
  lost = new Set<Lost>();
  facts: Facts;
  constructor(doc: Node, facts: Facts) {
    this.facts = facts;
    doc.descendants((node) => void (node.attrs.aiMade && this.lost.add("ai")));
  }
  name = (block: string) => this.facts.word(`editor.block.${block}`);
  callout = (kind: string) => ((CALLOUTS as readonly string[]).includes(kind) ? this.facts.word(`editor.callout.${kind}`) : kind);
  chip(node: Node): string {
    this.lost.add(node.type.name === "pageChip" ? "targets" : "school");
    const { lessonId, pageId } = node.attrs;
    return node.type.name === "lessonChip" ? `@${this.facts.lesson?.(lessonId) ?? this.name("lessonChip")}` : (this.facts.page?.(pageId) ?? this.name("pageChip"));
  }
  /** The name of an attached file; only the name goes into the export. */
  file(id: string, block: string): string {
    const own = this.facts.file?.(id);
    this.lost.add(own ? "attached" : "files");
    return own ?? `[${this.name(block)}]`;
  }
  /** A website or video: its title and address. */
  embed(node: Node): { title: string; href?: string } {
    this.lost.add("blocks");
    const embed = embedOf(node.attrs);
    return embed ? { title: embed.title, href: embed.href } : { title: String(node.attrs.url ?? "") };
  }
  homework(node: Node): { done: boolean; title: string } {
    this.lost.add("school");
    const task = this.facts.task?.(node.attrs.taskId);
    return { done: !!task?.done, title: task ? task.title + (task.due ? ` ${this.facts.word("formats.due", task.due)}` : "") : `[${this.name("homeworkBlock")}]` };
  }
  /** A block that is only a line here: an exam, a document, and whatever has no content of its own. */
  stand(node: Node): string {
    const name = node.type.name;
    this.lost.add(name !== "examLink" && (RESERVED as readonly string[]).includes(name) ? "blocks" : "school");
    if (name === "examLink") return [this.name(name), this.facts.exam?.(node.attrs.examId)].filter(Boolean).join(": ");
    if (name === "documentBlock") return [this.name(name), this.facts.page?.(node.attrs.pageId)].filter(Boolean).join(": ");
    return `[${this.name(name)}]`;
  }
}

/** The note's blocks one by one, with a rest for the window after every few hundred: a very long note does not hold it up. */
// shortcut: one enormous list or table is still written in one go; a worker if such notes turn up.
export async function inSlices(doc: Node, write: (node: Node) => string): Promise<string[]> {
  const out: string[] = [];
  for (let at = 0; at < doc.childCount; at++) {
    if (at && at % 500 === 0) await new Promise((done) => setTimeout(done));
    out.push(write(doc.child(at)));
  }
  return out;
}
