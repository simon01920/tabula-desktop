// What each kind of thing offers on a right click (ui/offers.ts): the commands it has on its own page, in its "…" menu or
// in its panel, and no others.
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { page as at } from "$app/state";
import type { DayChangeList } from "../bindings/DayChangeList";
import type { ExamView } from "../bindings/ExamView";
import type { GradeInput } from "../bindings/GradeInput";
import type { LessonView } from "../bindings/LessonView";
import type { PageView } from "../bindings/PageView";
import type { SearchHit } from "../bindings/SearchHit";
import type { TaskInput } from "../bindings/TaskInput";
import type { TaskView } from "../bindings/TaskView";
import * as ask from "../commands";
import { focusMode, setFocusMode } from "../formats/focus.svelte";
import { paper } from "../formats/paper.svelte.ts";
import { exportAs, formatName, formats, importMarkdown, printNote } from "../formats/ui.ts";
import { kindName, langOf, t } from "../i18n/index.svelte";
import { shell } from "../shell/shell.svelte";
import type { IconName } from "../ui/icons";
import { named, type Command } from "../ui/offers";
import { gradedExams } from "./asks";
import ExamDialog from "./ExamDialog.svelte";
import { addDays } from "./format";
import GradeDialog from "./GradeDialog.svelte";
import LessonChange from "./LessonChange.svelte";
import { lessonIdOf } from "./logic";
import { rescueFocus } from "./nav";
import { asked, newPage, open, pageHref, toggleStar, trashPage } from "./pageActions.svelte";
import { sortPages } from "./pages.ts";
import { planner } from "./planner.svelte";
import StudyPlanDialog from "./StudyPlanDialog.svelte";
import SubjectDialog from "./SubjectDialog.svelte";
import TaskDialog from "./TaskDialog.svelte";
import { homeworkQuery } from "./texts";

/** A command named by the key of its text. */
export const command = (key: string, icon: IconName | undefined, run: () => unknown, more: Partial<Command> = {}): Command => ({ label: t(key), lang: langOf(key), icon, run, ...more });
const kind = (prefix: string, name: string, run: () => unknown, more: Partial<Command> = {}): Command => ({ label: kindName(prefix, name), run, ...more });
/** A dialog needs an answer first: what stands in the way is said in the toast. */
const after = <T>(answer: Promise<T>, then: (value: T) => unknown) => answer.then(then, planner.fail);
const visit = (path: string) => () => goto(path); // eslint-disable-line svelte/no-navigation-without-resolve -- the callers resolve
/** The subjects of the timetable in use, as the forms offer them. */
async function choices() {
  const { subjects, activeTimetableId } = await ask.library();
  return { subjects: subjects.filter((item) => item.timetableId === activeTimetableId).map((item) => item.subject), timetableId: activeTimetableId };
}

export function newPageCommand(where?: { subjectId?: string }) {
  // Ctrl+N makes the page in the subject that is open: the hint only where that is what the row does.
  const isSame = !where || (at.route.id === "/subject/[id]" && at.params.id === where.subjectId);
  return command("nav.newPage", "newPage", () => newPage(where), { keys: isSame ? (/Mac/.test(navigator.userAgent) ? "⌘ N" : "Ctrl N") : undefined });
}

/** The rows of a page's "…" menu (PageMenu.svelte). The open note has its sheet's commands too. */
export function pageCommands(page: PageView, all: PageView[], onstar: () => unknown = () => toggleStar(page)): Command[] {
  const note = focusMode.note?.page.id === page.id ? focusMode.note : undefined;
  const sheet = !note ? [] : [
    { label: t("formats.exportAs"), lang: langOf("formats.exportAs"), icon: "page" as const, sub: formats.map((format) => ({ label: formatName(format), lang: format.name.startsWith("formats.") ? langOf(format.name) : undefined, run: () => exportAs(note, format) })) },
    command("formats.print", "print", () => printNote(note)),
    command("formats.paper.open", "settings", () => (paper.isAsked = true)),
    command("editor.focus", "sidebar", () => { setFocusMode(!focusMode.isOn); note.editor?.commands.focus(); }),
  ];
  return [
    command("pages.rename", "edit", () => (asked.value = { kind: "rename", page, all })),
    command(page.isStarred ? "editor.unstar" : "editor.star", "star", onstar),
    command("pages.subpage", "plus", () => newPage({ subjectId: page.subjectId ?? undefined, parentPageId: page.id })),
    command("pages.move", "moveOn", () => (asked.value = { kind: "move", page, all })),
    ...sheet,
    command("pages.trash", "trash", () => trashPage(page, all), { danger: true }),
  ];
}
/** A page seen in a list: open it, then its menu. */
export const pageItems = (page: PageView, all: PageView[]) =>
  named(page.title.trim() || t("editor.untitled"), [
    at.url.pathname !== pageHref(page.id) && command("media.open", "page", visit(pageHref(page.id))),
    ...pageCommands(page, all),
  ]);

/** `open`: where the subject's page is not the one in view. */
export function subjectCommands({ id, name }: { id: string; name: string }, isElsewhere = true) {
  return named(name, [
    isElsewhere && command("media.open", "notes", visit(resolve("/subject/[id]", { id }))),
    newPageCommand({ subjectId: id }),
    command("formats.import", "page", () => importMarkdown(id)),
    command("today.addHomework", "tasks", visit(resolve(`/tasks?new=homework&subject=${id}`))),
    command("exams.add", "exams", visit(resolve(`/exams?new=exam&subject=${id}`))),
    command("subject.edit", "edit", () => after(ask.subjectForm(id), (form) => open(SubjectDialog, { id, opened: form }))),
  ]);
}

/** `ondelete` and `onopen`: where the view has its own way. Without `onopen` there is nothing to open: the row does that. */
export function taskCommands(task: TaskView, { at: place = 0, ondelete, onopen }: { at?: number; ondelete?: (task: TaskView) => void; onopen?: boolean } = {}) {
  const change = (patch: Partial<TaskInput>) => after(ask.taskForm(task.id), (form) => planner.act(() => ask.updateTask(task.id, form, { ...form, ...patch })));
  const edit = () => after(Promise.all([ask.taskForm(task.id), choices()]), ([form, found]) => open(TaskDialog, { id: task.id, opened: form, ...found, oncreated: () => {} }));
  const remove = async () => {
    if (ondelete) return ondelete(task);
    if (await planner.act(() => ask.deleteTask(task.id))) rescueFocus(() => null);
  };
  return named(task.title, [
    onopen && command("tasks.open", "tasks", visit(resolve(`/tasks?task=${task.id}`))),
    command(planner.isDone(task) ? "tasks.reopen" : "tasks.markDone", "check", () => planner.toggle(task, place)),
    command("tasks.edit", "edit", edit),
    task.subject && task.kind !== "study" && command("tasks.moveOn", "moveOn", () => change({ due: { kind: "nextLesson" } })),
    { label: t("tasks.setPriority"), lang: langOf("tasks.setPriority"), icon: "priority" as const, sub: ["low", "normal", "high", "urgent"].map((name) => kind("tasks.priority", name, () => change({ priority: name }), { checked: name === task.priority })) },
    task.subject && { label: task.subject.name, icon: "notes" as const, run: visit(resolve("/subject/[id]", { id: task.subject.id })) },
    command("edit.delete", "trash", remove, { danger: true }),
  ]);
}

/** The grade an exam has, or a new one for it: a second result would be dropped. */
export function gradeAsk(exam: ExamView | undefined, found: { grade: { id: string }; form: GradeInput } | undefined, today: string, subjectId: string | null = null): { id?: string; form: GradeInput; finishes?: boolean } {
  if (found) return { id: found.grade.id, form: found.form };
  return { finishes: !!exam && !exam.completed, form: { subjectId: exam?.subject?.id ?? subjectId, title: exam?.title ?? "", value: "", weight: "1", date: exam && exam.date < today ? exam.date : today, examId: exam?.id ?? null } };
}
export async function examCommands(exam: ExamView, isElsewhere = true) {
  const found = (await gradedExams()).find((item) => item.form.examId === exam.id);
  const today = shell.day.data?.date ?? addDays(exam.date, -exam.daysUntil);
  const edit = () => after(Promise.all([ask.examForm(exam.id), choices()]), ([form, more]) => open(ExamDialog, { id: exam.id, opened: form, ...more, oncreated: (id: string) => goto(resolve(`/exams?exam=${id}`)) }));
  const grade = () => after(choices(), ({ subjects }) => {
    const { id, form, finishes } = gradeAsk(exam, found, today);
    open(GradeDialog, { id, opened: form, finishes, subjects });
  });
  const plan = () => after(Promise.all([ask.studyPlan(exam.id), ask.studySessions(exam.id)]), ([first, { sessions }]) => open(StudyPlanDialog, { exam, first, hasOpen: sessions.some((task) => task.completedAt === null) }));
  const remove = async () => {
    if (!(await planner.act(() => ask.deleteExam(exam.id)))) return;
    if (at.url.searchParams.get("exam") === exam.id) await goto(resolve("/exams"));
    rescueFocus(() => null);
  };
  return named(exam.title, [
    isElsewhere && command("exams.open", "exams", visit(resolve(`/exams?exam=${exam.id}`))),
    command("exams.edit", "edit", edit),
    exam.completed ? command("tasks.reopen", "repeat", () => planner.act(() => ask.reopenExam(exam.id))) : command("tasks.markDone", "check", () => planner.act(() => ask.completeExam(exam.id))),
    command(found ? "grades.edit" : "exams.addGrade", found ? "edit" : "plus", grade),
    !(exam.completed || exam.daysUntil < 0) && command("exams.plan.make", "plus", plan),
    command("exams.reminder", "bell", () => {}, { reason: t("soon.reminder") }),
    command("exams.delete", "trash", remove, { danger: true }),
  ]);
}
const examsOf = (all: Awaited<ReturnType<typeof ask.exams>>) => [...(all.next ? [all.next] : []), ...[...all.periods, ...all.weeks].flatMap((group) => group.exams), ...all.history];

/** The changes of one day that are about this lesson. Of several the last one counts. */
export const changesOf = (own: DayChangeList | undefined, date: string, lessonId: string | null | undefined) =>
  own?.changes.filter(({ date: on, change }) => on === date && (change?.kind === "modifyLesson" || change?.kind === "cancelLesson") && change.lessonId === lessonId) ?? [];
export const modifiedOf = (changes: DayChangeList["changes"]) => changes.map(({ id, change }) => (change?.kind === "modifyLesson" ? { id, patch: change.patch } : undefined)).findLast(Boolean);
/** "Only this lesson" of the lesson's panel (LessonDetails.svelte), for the panel and for the menu. */
export function thisLesson({ lesson, lessonId, changes, isAbsent, isTracked, begun, onchange }: {
  lesson: LessonView; lessonId: string | null | undefined; changes: DayChangeList["changes"]; isAbsent?: boolean; isTracked?: boolean; begun: boolean; onchange: () => void;
}): Command[] {
  /** Several changes of one lesson are several edits; the toast takes them back together. */
  const takeAway = async (ids: string[], did: string) => {
    for (const [index, id] of ids.entries()) if (!(await planner.act(() => ask.deleteDayChange(id), { edits: index + 1, did }))) return;
  };
  if (!lessonId) return [command("lesson.remove", "trash", () => takeAway([lesson.id.replace("override:", "")], "edit.done.lesson.extraRemoved"), { danger: true })];
  const cancels = changes.filter(({ change }) => change?.kind === "cancelLesson");
  const ids = (list: typeof changes) => list.map(({ id }) => id);
  const list: (Command | false)[] = [
    lesson.status !== "cancelled" && command(changes.length ? "lesson.change.edit" : "lesson.change", "change", onchange),
    lesson.status !== "cancelled" && command("lesson.cancel", "close", () => planner.act(() => ask.createDayChange(lesson.timetableId, lesson.date, { kind: "cancelLesson", lessonId }), { did: "edit.done.lesson.cancelled" })),
    lesson.status !== "cancelled" && !!changes.length && command("lesson.usual", "repeat", () => takeAway(ids(changes), "edit.done.dayChange.delete")),
    lesson.status === "cancelled" && !!cancels.length && command("lesson.restore", "repeat", () => takeAway(ids(cancels), "edit.done.lesson.restored")),
    !!isAbsent && command("lesson.present", "absences", () => planner.act(() => ask.setAbsence(lessonId, lesson.date, false))),
    !isAbsent && lesson.status !== "cancelled" && command("lesson.absent", "absences", () => planner.act(() => ask.setAbsence(lessonId, lesson.date, true)), {
      reason: isTracked === false ? t("onboarding.absences.off") : begun ? undefined : t("edit.problem.notStarted"),
    }),
  ];
  return list.filter((item) => item !== false);
}
export async function lessonCommands(lesson: LessonView, first: Command[] = []) {
  const [detail, own, tracked, notes] = await Promise.all([ask.lessonDetail(lesson.id, lesson.date, lesson.timetableId), ask.dayChanges(lesson.timetableId), ask.absences(), ask.pages({ kind: "library" })]);
  const shown = detail.lesson;
  const lessonId = lessonIdOf(lesson.id);
  const changes = changesOf(own, lesson.date, lessonId);
  const last = sortPages(notes.pages.filter((item) => item.subjectId === lesson.subject.id), "updated")[0];
  const change = () => after(Promise.all([ask.timetableWeek(lesson.date, lesson.timetableId), ask.lessonForm(lessonId!), ask.library()]), ([week, form, { subjects }]) => {
    const subject = subjects.find((item) => item.subject.id === form.subjectId);
    const periods = week.week?.days.find((day) => day.date === lesson.date)?.periods ?? [];
    open(LessonChange, { lesson: shown, lessonId: lessonId!, periods, usual: { room: form.room ?? subject?.room ?? null, teacher: form.teacher ?? subject?.teacher ?? null }, before: modifiedOf(changes) });
  });
  const now = shell.day.data?.now ?? 0;
  return named(lesson.subject.name, [
    ...first,
    command("today.openNotes", "notes", visit(last ? pageHref(last.id) : resolve("/subject/[id]", { id: lesson.subject.id }))),
    command("today.addHomework", "tasks", visit(`${resolve("/tasks")}${homeworkQuery(shown, now)}`)),
    ...thisLesson({ lesson: shown, lessonId, changes, isAbsent: detail.isAbsent, isTracked: tracked.summary?.trackingEnabled ?? false, begun: shown.start <= now, onchange: change }),
  ]);
}

/** A hit of the search is an id: the thing itself is asked for. */
export async function hitCommands({ kind: what, id }: SearchHit) {
  if (what === "subject") {
    const subject = (await ask.library()).subjects.find((item) => item.subject.id === id)?.subject;
    return subject ? subjectCommands(subject) : [];
  }
  if (what === "page") {
    const { pages } = await ask.pages({ kind: "library" });
    const page = pages.find((item) => item.id === id);
    return page ? pageItems(page, pages) : [];
  }
  if (what === "task") {
    const { groups, completed } = await ask.tasks();
    const task = [...groups.flatMap((group) => group.tasks), ...completed].find((item) => item.id === id);
    return task ? taskCommands(task, { onopen: true }) : [];
  }
  const exam = examsOf(await ask.exams("all")).find((item) => item.id === id);
  return exam ? examCommands(exam) : [];
}
