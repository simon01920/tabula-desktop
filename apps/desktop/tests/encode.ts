// Prints an invented note as one update: node encode.ts <every|literature|long|typing|json|file> [argument]
import { readFileSync } from "node:fs";
import "./dom.ts";

const { encode, everyBlock, literature, longNote } = await import("./fixtures.ts");
const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { toBase64 } = await import("../src/lib/editor/store.ts");
const [name, value] = process.argv.slice(2);
const paragraph = { type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text: value }] }] };
const json = name === "typing" ? paragraph : name === "every" ? everyBlock() : name === "literature" ? literature(value ?? "") : name === "json" ? JSON.parse(value) : name === "file" ? JSON.parse(readFileSync(value, "utf8")) : longNote(Number(value));
process.stdout.write(toBase64(encode(schemaOf(blocks({ words: (key) => key })), json)), () => process.exit(0));
