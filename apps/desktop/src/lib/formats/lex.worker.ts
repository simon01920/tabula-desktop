import { lex } from "./lex.ts";

onmessage = ({ data }: MessageEvent<string>) => postMessage(lex(data));
