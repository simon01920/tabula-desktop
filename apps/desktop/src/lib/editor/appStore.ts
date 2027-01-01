import type { CommandError } from "../bindings/CommandError";
import * as commands from "../commands";
import type { NoteStore } from "./store.ts";

export const appStore: NoteStore = {
  ...commands,
  page: (id) =>
    commands.page(id).then(
      ({ page }) => page,
      (error: CommandError) => (error.code === "notFound" ? undefined : Promise.reject(error)),
    ),
  createNoteTask: (session, first, operation, { taskId, pageId, blockId, form }) => commands.createNoteTask(session, first, operation, taskId, pageId, blockId, form),
  // No command keeps files yet: every image and file is "not here".
  attachment: async () => null,
};
