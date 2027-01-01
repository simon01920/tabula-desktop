// The Markdown parser. Its work can grow with the square of a paragraph, so the app runs it in a worker that it can end.
import { Marked, type Token, type Tokens } from "marked";

/** Tokens of one file: what the window then makes blocks of in well under a second. */
export const MOST_TOKENS = 60_000;
/** Of the tables written as HTML, together: the window reads those itself, which costs far more than the tokens. */
export const MOST_HTML = 100_000;
const MOST_HTML_CELLS = 1_000;
export type Parsed = { tokens: Token[] } | { refused: "large" | "table" | "nested" | "binary" | "slow" };
export type Callout = Tokens.Blockquote & { callout?: { kind: string; tokens: Token[] } };

/** The code fence that is open after this line: "" outside code. Only a fence of the same sign, as long or longer, closes one. */
export function fenceAfter(open: string, line: string): string {
  const found = /^[ \t>]*(`{3,}|~{3,})(.*)$/.exec(line);
  if (!found) return open;
  if (!open) return found[1];
  return found[1][0] === open[0] && found[1].length >= open.length && !found[2].trim() ? "" : open;
}

/** An opening toggle on a line of its own, also inside a list or a quote: its closing tag is counted there too. */
const OPENS = /^(?:[ \t>]|(?:[-*+]|\d{1,9}[.)]) |\[[ xX]\] )*<details>(?=[ \t]*$|<summary>)/;

const marked = new Marked({
  gfm: true,
  extensions: [
    {
      name: "details",
      level: "block",
      tokenizer(source) {
        if (!/^<details>[ \t]*(\n|<summary>)/.test(source)) return;
        // The tags stand on lines of their own; one in a code block is code.
        const line = /^.*$/gm;
        let depth = 0;
        let fence = "";
        for (let found = line.exec(source); found; found = line.exec(source)) {
          const [text] = found;
          fence = fenceAfter(fence, text);
          if (!fence) depth += (OPENS.test(text) ? 1 : 0) - (/(?<!\\)<\/details>[ \t]*$/.test(text) ? 1 : 0);
          if (depth) {
            if (found.index === line.lastIndex) line.lastIndex++;
            continue;
          }
          const close = found.index + text.lastIndexOf("</details>");
          const inside = source.slice("<details>".length, close).trim();
          const [, summary = "", body = inside] = /^<summary>([\s\S]*?)(?<!\\)<\/summary>([\s\S]*)$/.exec(inside) ?? [];
          const raw = source.slice(0, close + "</details>".length);
          return { type: "details", raw, summary: this.lexer.inline(summary.trim()), tokens: this.lexer.blockTokens(body.trim(), []) };
        }
      },
    },
    {
      name: "table_html",
      level: "block",
      tokenizer(source) {
        const found = /^<table[\s>][\s\S]*?<\/table>/.exec(source);
        if (found) return { type: "table_html", raw: found[0] };
      },
    },
    {
      name: "blockMath",
      level: "block",
      tokenizer(source) {
        const found = /^\$\$[ \t]*\n?([\s\S]*?)\n?\$\$[ \t]*(?:\n+|$)/.exec(source);
        if (found) return { type: "blockMath", raw: found[0], latex: found[1] };
      },
    },
    {
      name: "inlineMath",
      level: "inline",
      start: (source) => source.indexOf("$"),
      tokenizer(source) {
        const found = /^\$(?![\s$])((?:\\[\s\S]|[^$\\\n])+?)(?<!\s)\$(?!\d)/.exec(source);
        if (found) return { type: "inlineMath", raw: found[0], latex: found[1] };
      },
    },
    {
      name: "highlight",
      level: "inline",
      start: (source) => source.indexOf("=="),
      tokenizer(source) {
        const found = /^==(?=[^\s=])((?:\\[\s\S]|[^\\=\n]|=(?!=))*?)(?<!\s)==/.exec(source);
        if (found) return { type: "highlight", raw: found[0], tokens: this.lexer.inlineTokens(found[1]) };
      },
    },
  ],
});


export function lex(source: string): Parsed {
  let count = 0;
  let html = 0;
  let cells = 0;
  const walk = (tokens: Token[]) => {
    for (const token of tokens) {
      if (++count > MOST_TOKENS) throw new Error("large");
      if (token.type === "table_html" && ((html += token.raw.length) > MOST_HTML || (cells += token.raw.match(/<t[dh][\s>]/gi)?.length ?? 0) > MOST_HTML_CELLS)) throw new Error("table");
      if (token.type === "blockquote") {
        const [, kind, rest = ""] = /^\[!([\w-]{1,40})\][ \t]*(?:\n([\s\S]*))?$/.exec(token.text) ?? [];
        if (kind) (token as Callout).callout = { kind, tokens: marked.lexer(rest) };
        walk((token as Callout).callout?.tokens ?? (token as Callout).tokens);
        if (kind) (token as Callout).tokens = [];
        continue;
      }
      const { tokens: inner, items, header, rows, summary } = token as Token & { tokens?: Token[]; items?: Token[]; header?: Tokens.TableCell[]; rows?: Tokens.TableCell[][]; summary?: Token[] };
      for (const more of [summary, inner, items, ...(header ?? []).map((cell) => cell.tokens), ...(rows ?? []).flat().map((cell) => cell.tokens)]) if (more) walk(more);
    }
  };
  try {
    const tokens = marked.lexer(source);
    walk(tokens);
    return { tokens };
  } catch (error) {
    const why = (error as Error).message;
    return { refused: error instanceof RangeError ? "nested" : why === "large" || why === "table" ? why : "binary" };
  }
}
/** Of one paragraph that the app wrote, to check what would be read back. */
export const lexInline = (source: string) => marked.Lexer.lexInline(source, marked.defaults);

/** Waits for the worker, and ends it when it takes too long: the window stays free all that time. */
export function within(worker: Pick<Worker, "postMessage" | "terminate" | "onmessage" | "onerror">, source: string, ms: number): Promise<Parsed> {
  return new Promise((done) => {
    const finish = (answer: Parsed) => {
      clearTimeout(timer);
      worker.terminate();
      done(answer);
    };
    const timer = setTimeout(() => finish({ refused: "slow" }), ms);
    worker.onmessage = (event: MessageEvent<Parsed>) => finish(event.data);
    worker.onerror = () => finish({ refused: "binary" });
    worker.postMessage(source);
  });
}
