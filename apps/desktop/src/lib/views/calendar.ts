// Importing a calendar file: Rust asks for the file and reads it, CalendarDialog shows what it holds. Nothing is written before.
import type { CalendarImport } from "../bindings/CalendarImport";
import { pickCalendar } from "../commands";
import { getLocale, langOf, t } from "../i18n/index.svelte";
import { planner } from "./planner.svelte";

/** What the student chose, or nothing when it was cancelled or is no calendar; the toast says which. */
export async function chooseCalendar(): Promise<CalendarImport | undefined> {
  const answer = await pickCalendar(t("calendar.defaultName"), t("editor.breaks.kind.noSchool"), getLocale()).catch(planner.fail);
  if (answer?.status === "read") return answer;
  if (answer?.status !== "refused") return;
  const key = `calendar.refused.${answer.reason}`;
  planner.toast = { text: t(key), lang: langOf(key), isProblem: true, isLong: true };
}
