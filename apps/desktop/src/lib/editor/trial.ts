// Stands in for storage until the note commands exist: invented pages that live as long as the window. Nothing in the app links to them.
// The real store takes its place in `openStore`, and this file goes.
import { exams, library, tasks, timetableWeek } from "../commands";
import { lessonIdOf } from "../views/logic";
import { encode, everyBlock, id, literature, longNote } from "./fixtures.ts";
import { blocks, schemaOf } from "./schema.ts";
import { freezeNotes, settleNotes } from "./leaving.ts";
import { MemoryStore, type NoteStore } from "./store.ts";

const picture = `data:image/svg+xml,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 320"><rect width="640" height="320" fill="#cfe3f7"/><path d="M0 210q80-40 160 0t160 0 160 0 160 0v110H0z" fill="#3b6ef0"/></svg>')}`;
let store: Promise<NoteStore> | undefined;

async function make(): Promise<NoteStore> {
  const trial = new MemoryStore();
  const schema = schemaOf(blocks({ words: (key) => key }));
  const [{ subjects }, { groups }, { week }, { next }] = await Promise.all([library(), tasks(), timetableWeek(), exams()]);
  const subject = subjects.find((item) => /slov/i.test(item.subject.name)) ?? subjects[0];
  const open = groups.filter((group) => group.group !== "overdue").flatMap((group) => group.tasks);
  const task = open.find((item) => item.kind === "homework" && item.dueDate) ?? open[0];
  const lesson = week?.days.flatMap((day) => day.lessons).find((item) => item.subject.id === subject?.subject.id);
  const own = { subjectId: subject?.subject.id ?? null, spellLanguage: "sk" };
  trial.add({ id: "trial", title: "Literárne druhy", ...own, lesson: lesson ? { lessonId: lessonIdOf(lesson.id) ?? "", date: lesson.date } : null, examId: next?.id ?? null }, encode(schema, literature(task?.id ?? "")));
  trial.add({ id: "every-block", title: "Every block", ...own, spellLanguage: "en" }, encode(schema, everyBlock()));
  trial.add({ id: "empty", title: "", ...own });
  for (const size of [1_000, 3_000, 10_000]) trial.add({ id: `long-${size}`, title: `${size} blocks`, ...own, spellLanguage: "en" }, encode(schema, longNote(size)));
  trial.add({ id: "newer", title: "From a newer app", ...own }, undefined, {
    reason: "newer",
    content: [
      { type: "paragraph", attrs: {}, content: [{ text: "This text is known.", marks: { bold: {} } }] },
      { type: "hologram", attrs: {}, content: [{ type: "paragraph", attrs: {}, content: [{ text: "This block is not.", marks: {} }] }] },
    ],
  });
  trial.addFile(id(5), { name: "pier.svg", url: picture });
  trial.addFile(id(7), { name: "tides.pdf" });
  // For the checks of the running app: what comes from outside.
  Object.assign(window, { trialNotes: trial, trialLeaving: { settleNotes, freezeNotes } });
  return trial;
}
export const openStore = (): Promise<NoteStore> => (store ??= make());
