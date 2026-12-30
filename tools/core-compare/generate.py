#!/usr/bin/env python3
"""Writes random databases in the mobile format and a list of cases.

Usage: generate.py <fixtures folder> <output folder> <number of cases> <seed>

Every case starts from a database of tests/fixtures and gets random rotations, changes, breaks, rules, tasks, exams,
grades and absences, many of them odd: blank texts, unknown kinds, missing references, impossible numbers.

`edits.txt` lists as many cases again, each with a sequence of random edits on two devices that meet twice.
"""
import datetime
import json
import pathlib
import random
import sys

fixtures, out, count, seed = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
rng = random.Random(seed)
pick, number = rng.choice, rng.randint

BASES = ["mobile-golden/secondary", "mobile-golden/university", "mobile-golden/elementary", "mobile-golden/preview",
         "desktop/day-cycle", "desktop/warnings"]
ZONES = ["Europe/Bratislava", "Europe/London", "America/New_York", "America/Havana", "America/Santiago",
         "Australia/Lord_Howe", "Asia/Kolkata", "Asia/Beirut", "Africa/Cairo", "Africa/Casablanca", "Pacific/Auckland",
         "America/St_Johns"]
# Around clock changes, turns of the year, ISO week 53, 1 September and 29 February.
DAYS = ["2026-10-13", "2026-10-24", "2027-03-13", "2027-03-27", "2026-12-29", "2027-04-03", "2026-09-26", "2026-08-30",
        "2027-04-28", "2026-09-04", "2032-12-30", "2028-02-28", "2026-10-31", "2027-02-06"]
WORDS = ["Alfa", "beta", "Čerešňa", "  ", "", "žltý", "B2 ", "\u200b", " x", "Zeta", "alfa"]
HUGE = 9007199254740000


def chance(percent):
    return rng.randrange(100) < percent


def uuid():
    digits = "".join(pick("0123456789ABCDEF") for _ in range(32))
    return f"{digits[:8]}-{digits[8:12]}-4{digits[13:16]}-8{digits[17:20]}-{digits[20:]}"


def clock(low=0, high=1439):
    minute = number(low, high)
    return f"{minute // 60:02}:{minute % 60:02}"


def hours():
    return {"start": clock(), "end": clock()}


def meta(deleted=5):
    def stamp(base, spread):
        return f"{base + number(0, spread):015}-0000000000-000000000000000a"
    return {"createdAt": stamp(1790000000000, 3), "updatedAt": stamp(1791000000000, 4), "isDeleted": chance(deleted),
            "fieldClocks": {}}


def maybe(record, key, percent, value):
    """Sets the key in some cases and removes it in the others."""
    record.pop(key, None)
    if chance(percent):
        record[key] = value()


def some(low, high, make):
    return [make() for _ in range(number(low, high))]


class Case:
    def __init__(self, base):
        self.db = json.loads((fixtures / (base + ".database.json")).read_text(encoding="utf-8"))
        self.day = datetime.date.fromisoformat(pick(DAYS))
        for name in ("terms", "breaks", "overrides", "tasks", "exams", "absences", "grades"):
            self.db.setdefault(name, [])
        self.timetables = [item["id"] for item in self.db["timetables"]]
        self.subjects = [item["id"] for item in self.db["subjects"]]
        self.bells = [item["id"] for item in self.db["bellSchedules"]]
        self.periods = [period["id"] for item in self.db["bellSchedules"] for period in item["periods"]]

    def near(self, low=-10, high=30):
        return (self.day + datetime.timedelta(number(low, high))).isoformat()

    def range(self, low, high, length):
        start = self.day + datetime.timedelta(number(low, high))
        return {"start": start.isoformat(), "end": (start + datetime.timedelta(number(-1, length))).isoformat()}

    @staticmethod
    def next_weekday(text, weekday):
        date = datetime.date.fromisoformat(text)
        return (date + datetime.timedelta((weekday - date.isoweekday()) % 7)).isoformat()

    def subject(self):
        return pick(self.subjects) if chance(96) else uuid()

    def slot(self):
        if self.periods and chance(70):
            period = pick(self.periods) if chance(95) else uuid()
            return {"kind": "period", "periodID": period, "span": pick([1, 1, 1, 2, 3, 0, 20])}
        return {"kind": "time", "start": clock(0, 1200), "end": clock(60)}

    def day_key(self, is_cycle):
        return {"kind": "cycleDay", "index": number(1, 5)} if is_cycle else {"kind": "weekday", "weekday": number(1, 7)}

    def settings(self):
        item = self.db["settings"]
        maybe(item, "globalQuietHours", 50, hours)
        maybe(item, "quietDuringLessons", 50, lambda: chance(70))
        item["timeSensitivePolicy"] = {"isEnabled": chance(80), "maxLeadMinutes": pick([0, 30, 60, 2000, -5])}
        item["alarmPolicy"] = {"isEnabled": chance(70), "allowsPresetRules": chance(50)}
        item["profile"] = pick(["elementary", "secondary", "university", "other", "newer"])
        maybe(item, "weekStartOverride", 50, lambda: number(1, 7))
        maybe(item, "absenceSettingsCustomized", 50, lambda: chance(70))
        maybe(item, "absenceTrackingEnabled", 50, lambda: chance(50))
        maybe(item, "absenceMode", 50, lambda: pick(["perCourse", "overall", "newer"]))
        maybe(item, "absenceDefaultAllowance", 50, lambda: number(0, 3))
        terms = [term["id"] for term in self.db["terms"]]
        maybe(item, "absencePeriod", 50, lambda: pick([
            {"kind": "currentTerm"}, {"kind": "schoolYear"}, {"kind": "range", "range": self.range(-20, 30, 20)},
            {"kind": "term", "termID": pick(terms + [uuid()])}, {"kind": "newer", "x": 1}]))
        maybe(item, "activeTimetableID", 60, lambda: pick(self.timetables + [uuid()]))
        maybe(item, "absenceTypeAllowances", 50, lambda: {"": number(0, 2), "lecture": number(0, 3)})
        maybe(item, "absenceUntrackedTypes", 50, lambda: pick([[""], ["lecture"], ["seminar", ""]]))

    def rotation(self):
        length = number(2, 5)
        kind = pick(["none", "weekCycle", "weekCycle", "dayCycle", "dayCycle"])
        if kind == "weekCycle":
            anchor = pick([
                {"kind": "isoWeekParity", "policy": pick(["strict", "continuous", "newer"]), "offset": pick([0, 1, -3, HUGE])},
                {"kind": "referenceWeek", "date": self.near(-400, 60), "cycleWeek": number(-2, 7)}])
            cycle = {"length": length, "anchor": anchor}
            maybe(cycle, "labels", 50, lambda: ["A", "B", "C"])
        elif kind == "dayCycle":
            cycle = {"length": length, "anchorDate": self.near(-300, 60), "anchorIndex": number(-3, 8),
                     "schoolDays": [1, 2, 3, 4, 5] if chance(80) else [1, 3, 6, 7], "skipsBreaks": chance(60)}
            maybe(cycle, "labels", 50, lambda: ["one", "two"])
        else:
            return {"kind": kind}
        return {"kind": kind, kind: cycle}

    def timetable_data(self):
        for schedule in self.db["bellSchedules"]:
            if chance(20):
                schedule["periods"] = [period for period in schedule["periods"] if chance(85)]
            for period in schedule["periods"]:
                if chance(5):
                    period["kind"] = pick(["break", "lunch", "lesson", "newer"])
        for item in self.db["timetables"]:
            if chance(60):
                item["rotation"] = self.rotation()
            if chance(30):
                item["enabledDays"] = [day for day in range(1, 8) if chance(80)]
            item["rotationWeekStart"] = number(1, 7)
            item["sortIndex"], item["name"] = number(0, 1), pick(["A", "B", "b"])
            if item["timeStructure"]["kind"] == "bellSchedule" and chance(40):
                item["timeStructure"]["perWeekday"] = {str(day): pick(self.bells + [uuid()]) for day in range(1, 6) if chance(40)}
        for item in self.db["subjects"]:
            for key in ("defaultRoom", "defaultTeacher"):
                if chance(20):
                    item[key] = pick(WORDS)
            item["meta"]["isDeleted"] = chance(5)
            maybe(item, "absenceAllowances", 20, lambda: {"": number(0, 2), "lecture": 0})
        self.db["terms"] += some(0, 3, lambda: {"id": uuid(), "meta": meta(20), "timetableID": pick(self.timetables),
                                                "name": "Term", "range": self.range(-60, 30, 90)})

    def lessons(self):
        cycles = {item["id"] for item in self.db["timetables"] if item["rotation"]["kind"] == "dayCycle"}
        terms = [term["id"] for term in self.db["terms"]]
        for item in self.db["lessons"]:
            is_cycle = item["timetableID"] in cycles
            if is_cycle != (item["occurrence"]["day"]["kind"] == "cycleDay") and chance(95):
                item["occurrence"]["day"] = self.day_key(is_cycle)
            if chance(15):
                item["occurrence"]["cycleWeeks"] = [week for week in (1, 2, 3) if chance(50)]
            if chance(15):
                item["slot"] = self.slot()
            if chance(20):
                item["validity"] = pick([{"kind": "always"}, {"kind": "range", "range": self.range(-30, 20, 60)},
                                         {"kind": "terms", "termIDs": [term for term in terms if chance(50)]},
                                         {"kind": "newer"}])
            item["meta"]["isDeleted"] = chance(5)
            if chance(10):
                item["subjectID"] = self.subject()
            if chance(10):
                item["room"] = pick(WORDS)
            if chance(20):
                item["bringList"] = [pick(WORDS), pick(WORDS)]
            if chance(10):
                item["lessonType"] = pick(["lecture", "", "lab", "newer"])

    def patch(self):
        patch = {}
        maybe(patch, "subjectID", 30, self.subject)
        maybe(patch, "slot", 30, self.slot)
        for key in ("room", "building", "teacher", "notes", "lessonType"):
            maybe(patch, key, 25, lambda: pick(WORDS))
        maybe(patch, "bringList", 20, lambda: pick([[], [pick(WORDS)]]))
        return patch

    def change(self):
        kind = pick(["cancelLesson", "cancelLesson", "modifyLesson", "modifyLesson", "addLesson", "cancelDay",
                     "useBellSchedule", "followDay", "newer"])
        change = {"kind": kind}
        if kind in ("cancelLesson", "modifyLesson"):
            change["lessonID"] = pick(self.db["lessons"])["id"]
        if kind == "modifyLesson":
            change["patch"] = self.patch()
        elif kind == "addLesson":
            change["lesson"] = {"subjectID": self.subject(), "slot": self.slot(), "room": pick(WORDS),
                                "bringList": pick([[], [], ["Kit", "Kit", " "]])}
        elif kind == "useBellSchedule":
            change["bellScheduleID"] = pick(self.bells) if self.bells and chance(80) else uuid()
        elif kind == "followDay":
            change["day"] = self.day_key(chance(30))
            maybe(change, "cycleWeek", 40, lambda: number(0, 6))
        return change

    def changes(self):
        self.db["breaks"] += some(0, 3, lambda: {
            "id": uuid(), "meta": meta(), "name": "Break", "range": self.range(-10, 25, 8),
            "kind": pick(["holiday", "examPeriod", "examPeriod", "noSchool"]),
            **({"timetableID": pick(self.timetables + [uuid()])} if chance(60) else {})})
        if chance(30):
            self.db["breaks"] = [item for item in self.db["breaks"] if item["kind"] != "examPeriod"]
        lessons = {item["id"]: item for item in self.db["lessons"]}
        for item in some(0, 40, lambda: {"id": uuid(), "meta": meta(), "timetableID": pick(self.timetables),
                                         "date": self.near(-5, 16), "change": self.change()}):
            lesson = lessons.get(item["change"].get("lessonID"))
            # Most changes of a lesson aim at a date on which it can take place.
            if lesson and lesson["occurrence"]["day"]["kind"] == "weekday" and chance(70):
                item["date"] = self.next_weekday(item["date"], lesson["occurrence"]["day"]["weekday"])
                item["timetableID"] = lesson["timetableID"]
            self.db["overrides"].append(item)
            if lesson and item["change"]["kind"] == "cancelLesson" and chance(40):
                self.absence(lesson, item["date"])
        for _ in range(number(0, 25)):
            self.absence(pick(self.db["lessons"]), self.near(-15, 10))

    def absence(self, lesson, date):
        record = {"id": uuid(), "meta": meta(10), "timetableID": lesson["timetableID"], "date": date,
                  "lessonID": lesson["id"] if chance(90) else uuid(), "subjectID": lesson["subjectID"]}
        maybe(record, "lessonType", 40, lambda: pick(["lecture", ""]))
        self.db["absences"].append(record)

    @staticmethod
    def offset():
        kind = pick(["minutes", "days", "minutes", "days", "newer"])
        if kind == "minutes":
            return {"kind": "minutesBefore", "minutes": pick([0, 5, 15, 30, 60, 61, 100, 1440, -1, HUGE])}
        if kind == "days":
            return {"kind": "daysBefore", "days": pick([0, 1, 1, 2, 3, 7, -1, HUGE]), "at": clock()}
        return {"kind": "newer", "x": [1, "é/"]}

    @staticmethod
    def follow_up():
        return pick([{"kind": "afterMinutes", "minutes": pick([5, 60, 120, 0, -3])},
                     {"kind": "nextMorning", "at": clock(300, 600)}, {"kind": "newer"}])

    @staticmethod
    def tier():
        return pick(["standard", "timeSensitive", "alarm", "alarm", "newer"])

    def choices(self):
        item = {"isEnabled": chance(90),
                "followUp": pick([{"kind": "inherit"}, {"kind": "none"}, {"kind": "custom", "followUp": self.follow_up()}])}
        maybe(item, "offsets", 60, lambda: some(0, 3, self.offset))
        maybe(item, "tier", 40, self.tier)
        return item

    def rules(self):
        self.db["reminderRules"] += some(0, 5, lambda: {
            "id": uuid(), "meta": meta(), "offsets": [], "tier": "standard", "isEnabled": True,
            "target": pick(["homework", "assignment", "exam", "lesson", "packTonight", "todo", "study"]),
            "origin": pick(["preset", "user"])})
        for item in self.db["reminderRules"]:
            if chance(50):
                item["tier"] = self.tier()
            if not item["offsets"] or chance(40):
                item["offsets"] = some(1, 4, self.offset)
            maybe(item, "quietHours", 20, hours)
            maybe(item, "followUp", 40, self.follow_up)
            item["isEnabled"] = chance(80)

    def task(self):
        due = pick([{"kind": "date", "date": self.near(-5, 25)},
                    {"kind": "dateTime", "date": self.near(-3, 16), "time": clock()},
                    {"kind": "dateTime", "date": self.near(-3, 16), "time": clock(500, 900)}, {"kind": "newer"}])
        item = {"id": uuid(), "meta": meta(), "title": pick(["Read", "Write", "read", "Čítať", "Zz"]),
                "kind": pick(["homework", "assignment", "todo", "study", "newer"]),
                "priority": pick(["low", "normal", "high", "urgent"]), "attachments": [],
                "subtasks": some(0, 2, lambda: {"id": uuid(), "meta": meta(20), "title": "Part", "sortIndex": number(0, 3)})}
        maybe(item, "due", 90, lambda: due)
        maybe(item, "subjectID", 50, self.subject)
        maybe(item, "completedAt", 30, lambda: 1790000000000 + number(-9, 9) * 1000)
        maybe(item, "reminderOverride", 40, self.choices)
        maybe(item, "durationMinutes", 40, lambda: pick([25, 45, 4, 601, 300]))
        maybe(item, "repeatRule", 40, lambda: {
            "frequency": pick(["daily", "weekly", "monthly", "newer"]), "interval": pick([1, 1, 2, 3, 12, 0, HUGE]),
            "weekdays": [day for day in range(1, 8) if chance(25)], **({"until": self.near(0, 60)} if chance(30) else {})})
        if "date" in due and chance(40):
            lesson = pick(self.db["lessons"])
            date = due["date"] if chance(60) else self.near()
            day = lesson["occurrence"]["day"]
            if day["kind"] == "weekday" and chance(60):
                date = self.next_weekday(date, day["weekday"])
                if chance(50):
                    due["date"] = date
            item["linkedLesson"] = {"lessonID": lesson["id"], "date": date}
            if chance(60):
                item["subjectID"] = lesson["subjectID"]
        return item

    def exam(self):
        item = {"id": uuid(), "meta": meta(), "title": pick(["Test", "Quiz", "test", "Žalm"]), "kind": "test",
                "date": self.near(-8, 30), "topics": []}
        maybe(item, "timetableID", 50, lambda: pick(self.timetables))
        maybe(item, "start", 60, lambda: clock(400, 900))
        maybe(item, "room", 50, lambda: pick(WORDS))
        maybe(item, "completedAt", 20, lambda: 1790000000000)
        maybe(item, "reminderOverride", 40, self.choices)
        return item

    def grade(self):
        subject = pick(self.db["subjects"])
        return {"id": uuid(), "meta": meta(10), "timetableID": subject["timetableID"], "subjectID": subject["id"],
                "title": "Grade", "valueHundredths": pick([number(0, 100000), number(100, 500), -1, 100001]),
                "weightHundredths": pick([100, 50, number(1, 10000), 0]), "date": self.near(-300, 10)}

    def build(self):
        self.timetable_data()
        self.settings()
        self.lessons()
        self.changes()
        self.rules()
        self.db["tasks"] += some(5, 40, self.task)
        self.db["exams"] += some(0, 8, self.exam)
        self.db["grades"] += some(0, 25, self.grade)
        return self.db

    def now(self):
        midnight = datetime.datetime.combine(self.day, datetime.time(), datetime.timezone.utc)
        return (int(midnight.timestamp()) + number(-1, 2) * 86400) * 1000 + number(0, 86399999)


class Edits(Case):
    """Random edits. Which of them are possible is for the two programs to find out."""

    def build(self):
        """Every other case keeps the sound data of its fixture: a copy of broken data is refused."""
        if chance(50):
            return super().build()
        self.db["tasks"] += some(5, 20, self.task)
        self.db["exams"] += some(0, 6, self.exam)
        return self.db

    def tidy(self):
        """Puts values into the form in which the editors of the mobile app write them. The mobile app does so with every
        field when it saves, tabula-core only with the fields that the user changed."""
        def strip(item, *keys):
            for key in keys:
                if key in item and not item[key].strip(" \u200b"):
                    del item[key]
                elif key in item:
                    item[key] = item[key].strip()
        for item in self.db["timetables"]:
            rotation = item["rotation"]
            cycle = rotation.get(rotation["kind"])
            if cycle:
                if "labels" in cycle:
                    cycle["labels"] = (cycle["labels"] + [""] * 9)[:cycle["length"]]
                if "anchorIndex" in cycle:
                    cycle["anchorIndex"] = max(1, min(cycle["length"], cycle["anchorIndex"]))
                elif cycle["anchor"]["kind"] == "referenceWeek":
                    cycle["anchor"]["cycleWeek"] = max(1, min(cycle["length"], cycle["anchor"]["cycleWeek"]))
                elif cycle["anchor"]["policy"] == "newer":
                    cycle["anchor"]["policy"] = "strict"
            days = item["timeStructure"].get("perWeekday", {})
            own = {bell["id"] for bell in self.db["bellSchedules"] if bell["timetableID"] == item["id"]}
            own.discard(item["timeStructure"].get("defaultID"))
            for day in [day for day, bell in days.items() if bell not in own]:
                del days[day]
        for item in self.db["bellSchedules"]:
            item["periods"].sort(key=lambda period: (period["start"], period["end"], period["id"]))
        for item in self.db["subjects"]:
            strip(item, "defaultRoom", "defaultTeacher")
        lengths = {item["id"]: item["rotation"].get("weekCycle", {}).get("length", 0) for item in self.db["timetables"]}
        for item in self.db["lessons"]:
            strip(item, "room")
            item["bringList"] = [text.strip() for text in item.get("bringList", []) if text.strip(" \u200b")]
            if item["slot"]["kind"] == "period":
                item["slot"]["span"] = max(1, item["slot"]["span"])
            weeks = item["occurrence"].get("cycleWeeks")
            length = lengths.get(item["timetableID"], 0)
            if length and weeks is not None:
                weeks = [week for week in weeks if week <= length]
                item["occurrence"]["cycleWeeks"] = weeks
                if len(weeks) in (0, length):
                    del item["occurrence"]["cycleWeeks"]
        lessons = {item["id"]: item for item in self.db["lessons"]}
        for item in self.db["tasks"]:
            due, link = item.get("due", {}), item.get("linkedLesson")
            if link:
                if due.get("kind") != "date" or link["lessonID"] not in lessons:
                    del item["linkedLesson"]
                else:
                    link["date"] = due["date"]
                    item["subjectID"] = lessons[link["lessonID"]]["subjectID"]
            live = sorted((part for part in item["subtasks"] if not part["meta"]["isDeleted"]),
                          key=lambda part: (part["sortIndex"], part["id"]))
            for index, part in enumerate(live):
                part["sortIndex"] = index
            rule = item.get("repeatRule")
            if rule:
                rule["interval"] = max(1, min(99, rule["interval"]))
                if rule["frequency"] not in ("weekly", "newer"):
                    rule["weekdays"] = []
        for item in self.db["exams"]:
            strip(item, "room")

    def some_id(self, name):
        """A record that was there from the start or was made on the way, on this device or the other one."""
        known = [item["id"] for item in self.db[name]] + self.made.get(name, [])
        return pick(known) if known and chance(97) else uuid()

    def make(self, name):
        self.made.setdefault(name, []).append(uuid())
        return self.made[name][-1]

    def word(self):
        return pick(["Alfa", " beta ", "", "Čerešňa", "x"])

    def due(self):
        kind = pick(["none", "date", "date", "dateTime", "nextLesson", "nextLesson"])
        due = {"kind": kind}
        if kind in ("date", "dateTime"):
            due["date"] = self.near()
        if kind == "dateTime":
            due["time"] = clock()
        return due

    def repeat(self):
        rule = {"frequency": pick(["daily", "weekly", "weekly", "monthly"]), "interval": pick([1, 1, 2, 0, 120]),
                "weekdays": [day for day in range(1, 8) if chance(25)]}
        maybe(rule, "until", 30, lambda: self.near(0, 60))
        return rule

    def save(self, op, name, percent, fields):
        """The form of a new or an existing record, with some of its fields changed."""
        is_new = chance(percent)
        edit = {"op": op, "isNew": is_new, "id": self.make(name) if is_new else self.some_id(name)}
        for key, (often, value) in fields.items():
            maybe(edit, key, 95 if is_new and often < 0 else abs(often), value)
        return edit

    def edit(self):
        lesson = pick(self.db["lessons"])
        timetable = self.some_id("timetables")
        date = self.next_weekday(self.near(-14, 7), lesson["occurrence"]["day"].get("weekday", 1))
        subject = lambda: pick([self.some_id("subjects"), self.some_id("subjects"), ""])
        # Every third edit changes the structure of a timetable or a setting.
        choice = pick([number(0, 102), number(0, 102), pick([60, 61, 94, 95, 96, 97, 98, 98])])
        if choice < 14:
            edit = self.save("saveTask", "tasks", 30, {
                "title": (-30, self.word), "kind": (20, lambda: pick(["homework", "todo", "assignment"])),
                "notes": (20, self.word), "priority": (20, lambda: pick(["low", "normal", "high"])),
                "due": (-40, self.due), "repeatRule": (20, self.repeat), "stopsRepeating": (5, lambda: True),
                "reminder": (15, self.choices), "addSubtask": (25, uuid), "dropSubtask": (15, lambda: number(0, 2)),
                "toggleSubtask": (20, lambda: number(0, 2)), "reversesSubtasks": (15, lambda: True)})
            if chance(40):
                edit["subject"] = subject()
                edit.setdefault("due", self.due())
            return edit
        if choice < 26:
            return {"op": pick(["completeTask", "completeTask", "completeTask", "reopenTask", "tickSubtask", "deleteTask",
                                "restoreTask"]), "id": self.some_id("tasks"), "toggleSubtask": number(0, 2)}
        if choice < 32:
            return self.save("saveExam", "exams", 30, {
                "title": (-30, self.word), "subject": (30, subject), "date": (-50, self.near), "start": (20, lambda: pick(["", clock()])),
                "end": (20, lambda: pick(["", clock()])), "room": (20, self.word),
                "topics": (-30, lambda: some(0, 4, self.word))})
        if choice < 44:
            edit = {"op": pick(["studyPlan"] * 5 + ["completeExam", "completeExam", "reopenExam", "deleteExam"]),
                    "id": self.some_id("exams")}
            maybe(edit, "sessions", 50, lambda: pick([1, 3, 7, 20]))
            maybe(edit, "minutes", 40, lambda: pick([25, 45, 60, 90]))
            maybe(edit, "freePeriods", 20, lambda: chance(50))
            maybe(edit, "afterSchool", 20, lambda: chance(50))
            maybe(edit, "daysOff", 40, lambda: chance(70))
            maybe(edit, "latestEnd", 20, lambda: clock(900, 1300))
            return edit
        if choice < 50:
            return self.save("saveGrade", "grades", 40, {
                "subject": (-20, lambda: self.some_id("subjects")), "title": (40, self.word),
                "value": (-40, lambda: pick(["1", "2,5", " 92.25 ", "1001", "x", "1.234", "0"])),
                "weight": (20, lambda: pick(["1", "0,5", "0", "100"])), "date": (30, self.near)})
        if choice < 52:
            return {"op": "deleteGrade", "id": self.some_id("grades")}
        if choice < 60:
            return {"op": pick(["markAbsence", "markAbsence", "clearAbsence"]), "lesson": lesson["id"], "date": date}
        if choice < 63:
            edit = {"op": pick(["absenceSettings", "subjectAllowance"]), "id": self.some_id("subjects"), "allowance": number(-1, 4)}
            maybe(edit, "mode", 50, lambda: pick(["perCourse", "overall"]))
            maybe(edit, "enabled", 40, lambda: chance(50))
            maybe(edit, "period", 40, lambda: pick([
                {"kind": "currentTerm"}, {"kind": "schoolYear"}, {"kind": "range", "range": self.range(-20, 30, 20)},
                {"kind": "term", "termID": self.some_id("terms")}]))
            maybe(edit, "allowances", 40, lambda: pick([{}, {"": 1, "lecture": 2}, {"lab": 1000}]))
            maybe(edit, "untracked", 40, lambda: pick([[], ["lecture", ""]]))
            maybe(edit, "lessonType", 40, lambda: pick(["lecture", "lab"]))
            return edit
        if choice < 73:
            kind = pick(["cancelLesson", "changeLesson", "changeLesson", "cancelDay", "shortDay", "followDay", "extraLesson"])
            edit = {"op": "dayChange", "id": self.make("overrides"), "timetable": lesson["timetableID"], "date": date, "kind": kind}
            if kind in ("cancelLesson", "changeLesson"):
                edit["lesson"] = lesson["id"]
            maybe(edit, "subject", 100 if kind == "extraLesson" else 30, lambda: self.some_id("subjects"))
            maybe(edit, "slot", 100 if kind == "extraLesson" else 30, self.slot)
            for key in ("room", "teacher", "notes"):
                maybe(edit, key, 25, self.word)
            maybe(edit, "bell", 100 if kind == "shortDay" else 0, lambda: self.some_id("bellSchedules"))
            maybe(edit, "day", 100 if kind == "followDay" else 0, lambda: self.day_key(chance(30)))
            maybe(edit, "week", 30, lambda: number(1, 3))
            return edit
        if choice < 76:
            return {"op": "deleteDayChange", "id": self.some_id("overrides")}
        if choice < 83:
            terms = [term["id"] for term in self.db["terms"]] + self.made.get("terms", [])
            edit = self.save("saveLesson", "lessons", 30, {
                "subject": (-30, subject), "weeks": (20, lambda: [week for week in (1, 2, 3) if chance(50)]),
                "validity": (20, lambda: pick([{"kind": "always"}, {"kind": "range", "range": self.range(-30, 20, 60)},
                                               {"kind": "terms", "termIDs": [term for term in terms if chance(30)]}])),
                "room": (20, self.word), "teacher": (20, self.word), "notes": (20, self.word),
                "lessonType": (10, lambda: "lab"), "bring": (15, lambda: some(0, 3, self.word))})
            if edit["isNew"] or chance(30):
                edit["day"], edit["slot"] = self.day_key(chance(30)), self.slot()
            return {**edit, "timetable": timetable}
        if choice < 85:
            return {"op": "deleteLesson", "id": self.some_id("lessons")}
        if choice < 90:
            edit = self.save("saveSubject", "subjects", 40, {
                "title": (-30, self.word), "short": (20, self.word), "color": (20, lambda: pick(["#FF0000", "#00FF0080"])),
                "room": (20, self.word), "teacher": (20, self.word), "notes": (20, self.word)})
            return {**edit, "timetable": timetable}
        if choice < 91:
            return {"op": "deleteSubject", "id": self.some_id("subjects")}
        if choice < 92:
            return {"op": "orderSubjects", "timetable": timetable, "order": [self.some_id("subjects") for _ in range(6)]}
        if choice < 94:
            edit = {"op": "saveTerms", "timetable": timetable, "title": pick(["Winter", " x ", "", "Exams"])}
            is_break = chance(50)
            maybe(edit, "add", 60, lambda: self.make("breaks" if is_break else "terms"))
            edit |= {"addsBreak": is_break, "range": self.range(-30, 30, 60)}
            maybe(edit, "rename", 30, lambda: number(0, 2))
            maybe(edit, "drop", 40, lambda: number(0, 2))
            return edit
        if choice < 96:
            edit = {"op": "saveBells", "timetable": timetable, "inEntry": number(0, 3), "title": pick(["Short", "Short ", ""])}
            maybe(edit, "add", 40, lambda: self.make("bellSchedules"))
            maybe(edit, "weekdays", 60, lambda: [day for day in range(1, 6) if chance(30)])
            maybe(edit, "rename", 20, lambda: 1)
            maybe(edit, "times", 30, lambda: {"kind": "time", "start": clock(900, 1100), "end": clock(1000, 1200)})
            maybe(edit, "kind", 40, lambda: pick(["regenerate", "remove"]))
            maybe(edit, "drop", 0 if "kind" in edit else 30, lambda: number(0, 9))
            if "add" not in edit and "times" not in edit and "kind" not in edit:
                maybe(edit, "setsDays", 50, lambda: True)
                if "drop" not in edit and chance(50):
                    edit |= {"changePeriod": number(0, 9), "slot": {"kind": "time", "start": clock(480, 700), "end": clock(500, 900)}}
                    maybe(edit, "periodKind", 40, lambda: pick(["break", "lunch", "lesson"]))
            return edit | {"minutes": pick([30, 45, 100]), "sessions": number(1, 12)}
        if choice < 98:
            edit = {"op": "saveTimetable", "timetable": timetable}
            maybe(edit, "title", 30, self.word)
            maybe(edit, "weekdays", 20, lambda: [day for day in range(1, 8) if chance(80)])
            maybe(edit, "rotation", 60, self.rotation)
            if edit.get("rotation", {}).get("weekCycle", {}).get("anchor", {}).get("policy") == "newer":
                del edit["rotation"]   # no form offers it
            maybe(edit, "free", 25, lambda: pick([-1, 45, 0, 5000]))
            maybe(edit, "density", 30, lambda: "compact")
            maybe(edit, "view", 20, lambda: pick(["grid", "tiles", "timeBlocks"]))
            maybe(edit, "weekStart", 20, lambda: number(1, 7))
            maybe(edit, "fields", 20, lambda: pick([[], ["room", "notes"]]))
            maybe(edit, "emoji", 20, lambda: pick(["", "🎓"]))
            return edit
        op = pick(["addTimetable", "duplicateTimetable", "orderTimetables", "activeTimetable", "resetTimetable", "deleteTimetable"])
        edit = {"op": op, "timetable": timetable, "title": "New ", "order": list({self.some_id("timetables"): 0 for _ in range(3)})}
        maybe(edit, "copyOf", 40, lambda: self.some_id("timetables"))
        maybe(edit, "free", 30, lambda: 60)
        maybe(edit, "like", 60, lambda: self.some_id("timetables"))
        return edit

    def sequence(self, now):
        self.made, edits = {}, []
        for index in range(60):
            now += pick([0, 1, 1000, 60000, 3600000, -5000])   # the clock of a computer may go back
            edits.append({"device": number(0, 1), "now": now, **self.edit()})
            if index in (29, 59):
                edits.append({"device": 0, "now": now, "op": "meet"})
        return edits


out.mkdir(parents=True, exist_ok=True)


def write(kind, prefix, extra=lambda case, name, now: None):
    lines = []
    for index in range(count):
        case, name = kind(BASES[index % len(BASES)]), f"{prefix}{index:05}"
        case.build()
        now = case.now()
        extra(case, name, now)
        (out / f"{name}.json").write_text(json.dumps(case.db, ensure_ascii=False), encoding="utf-8")
        lines.append(f"{name} {pick(ZONES)} {number(1, 7)} {now} {pick([60, 60, 5, 20])} {pick([10, 10, 1, 0])} "
                     f"{int(chance(80))} {pick([14, 14, 1, 3])}\n")
    return "".join(lines)


def edits(case, name, now):
    case.tidy()
    (out / f"{name}.edits.json").write_text(json.dumps(case.sequence(now), ensure_ascii=False), encoding="utf-8")


(out / "cases.txt").write_text(write(Case, ""), encoding="utf-8")
(out / "edits.txt").write_text(write(Edits, "E", edits), encoding="utf-8")
