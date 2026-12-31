import { openLink } from "../commands";
import { langOf, t } from "../i18n/index.svelte";
import { planner } from "../views/planner.svelte";

/** To the system's browser; Rust checks the address again (SECURITY §5). */
export async function openAddress(address: string) {
  if (await openLink(address).catch(() => false)) return;
  planner.toast = { text: t("editor.embed.unopened"), lang: langOf("editor.embed.unopened"), isProblem: true };
}
