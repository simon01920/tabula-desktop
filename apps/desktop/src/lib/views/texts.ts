// Phrases that several views build from the data.
import type { RotationView } from "../bindings/RotationView";
import { t } from "../i18n/index.svelte";

/** "Room 214"; a room that has a name of its own ("Lab CHE") stands alone. */
export const roomText = (room: string) => (/^\d/.test(room) ? `${t("timetable.detail.field.room")} ${room}` : room);

export const rotationName = ({ kind, index, label }: RotationView) =>
  kind === "day"
    ? (label ?? t("timetable.cycle.numberedDay", index))
    : label
      ? t("timetable.cycle.namedWeek", label)
      : t("timetable.cycle.numberedWeek", index);
