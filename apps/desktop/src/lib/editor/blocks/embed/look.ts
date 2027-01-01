// What an embed becomes: the one question that the app asks, and what follows from the answer (EDITOR §2.4).
import type { EmbedAnswer } from "../../../bindings/EmbedAnswer";
import { embedOf } from "../../embed.ts";
import type { View } from "./change.ts";

/** Why a card stands there although a page was wanted. Shown until the note is left, never stored. */
export type Reason = "refused" | "noAnswer" | "local";
export type Seen = { view: View; title: string | null; reason?: Reason };

/** `ask`: the command `embed_check`. Rust gives up after 5 seconds. */
export async function look(href: string, wish: View, ask: (address: string) => Promise<EmbedAnswer>): Promise<Seen> {
  const embed = embedOf({ url: href });
  const nothing: EmbedAnswer = { verdict: "noAnswer", title: null };
  // Its watch page refuses frames, but its player is made for them: only the title is asked for.
  const { verdict, title } = await ask(embed?.player?.about ?? href).catch(() => nothing);
  if (wish === "card" || embed?.player) return { view: wish, title };
  return verdict === "frame" ? { view: "frame", title } : { view: "card", title, reason: verdict };
}
