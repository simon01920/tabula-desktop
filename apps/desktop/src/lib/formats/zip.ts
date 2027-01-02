// A ZIP archive, as a Word file is one: deflated by the platform, no ZIP64 (a note is far below 4 GB).
const TABLE = Uint32Array.from({ length: 256 }, (_, n) => {
  for (let bit = 0; bit < 8; bit++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1;
  return n >>> 0;
});
const crc32 = (bytes: Uint8Array) => {
  let crc = ~0;
  for (let at = 0; at < bytes.length; at++) crc = TABLE[(crc ^ bytes[at]) & 255] ^ (crc >>> 8);
  return ~crc >>> 0;
};
const deflate = async (bytes: Uint8Array<ArrayBuffer>) => new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(new CompressionStream("deflate-raw"))).arrayBuffer());
/** 1980-01-01, the first date that the format has: the same note gives the same bytes. */
const DATE = 0x21;

function record(size: number, fields: [at: number, bytes: 2 | 4, value: number][]) {
  const view = new DataView(new ArrayBuffer(size));
  for (const [at, bytes, value] of fields) if (bytes === 2) view.setUint16(at, value, true);
  else view.setUint32(at, value, true);
  return new Uint8Array(view.buffer);
}
export async function zip(files: [name: string, content: string | Uint8Array<ArrayBuffer>][]): Promise<Uint8Array<ArrayBuffer>> {
  const parts: Uint8Array<ArrayBuffer>[] = [];
  const directory: Uint8Array<ArrayBuffer>[] = [];
  let at = 0;
  for (const [path, content] of files) {
    const name = new TextEncoder().encode(path);
    const raw = typeof content === "string" ? new TextEncoder().encode(content) : content;
    // Pictures are compressed already.
    const method = typeof content === "string" ? 8 : 0;
    const data = method ? await deflate(raw) : raw;
    const crc = crc32(raw);
    const local = record(30, [[0, 4, 0x04034b50], [4, 2, 20], [6, 2, 0x800], [8, 2, method], [12, 2, DATE], [14, 4, crc], [18, 4, data.length], [22, 4, raw.length], [26, 2, name.length]]);
    directory.push(record(46, [[0, 4, 0x02014b50], [4, 2, 20], [6, 2, 20], [8, 2, 0x800], [10, 2, method], [14, 2, DATE], [16, 4, crc], [20, 4, data.length], [24, 4, raw.length], [28, 2, name.length], [42, 4, at]]), name);
    parts.push(local, name, data);
    at += local.length + name.length + data.length;
  }
  const size = directory.reduce((sum, part) => sum + part.length, 0);
  const end = record(22, [[0, 4, 0x06054b50], [8, 2, files.length], [10, 2, files.length], [12, 4, size], [16, 4, at]]);
  return new Uint8Array(await new Blob([...parts, ...directory, end]).arrayBuffer());
}
