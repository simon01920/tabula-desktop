import type { CommandError } from "../bindings/CommandError";
import * as commands from "../commands";
import { planner } from "../views/planner.svelte";
import type { NoteStore } from "./store.ts";

export const appStore: NoteStore = {
  ...commands,
  page: (id) =>
    commands.page(id).then(
      ({ page }) => page,
      (error: CommandError) => (error.code === "notFound" ? undefined : Promise.reject(error)),
    ),
  createNoteTask: (session, first, operation, { taskId, pageId, blockId, form }) => commands.createNoteTask(session, first, operation, taskId, pageId, blockId, form),
  // With its message and Undo: it changes what the whole note looks like.
  setPageLanguages: (id, first, second) => planner.page(() => commands.setPageLanguages(id, first, second)),
  files: commands,
};
