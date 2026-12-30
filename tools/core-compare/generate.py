#!/usr/bin/env python3
"""Writes random databases in the mobile format and a list of cases.

Usage: generate.py <fixtures folder> <output folder> <number of cases> <seed>

Every case starts from a database of tests/fixtures and gets random rotations, changes, breaks, rules, tasks, exams,
grades and absences, many of them odd: blank texts, unknown kinds, missing references, impossible numbers.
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


out.mkdir(parents=True, exist_ok=True)
lines = []
for index in range(count):
    case, name = Case(BASES[index % len(BASES)]), f"{index:05}"
    (out / f"{name}.json").write_text(json.dumps(case.build(), ensure_ascii=False), encoding="utf-8")
    lines.append(f"{name} {pick(ZONES)} {number(1, 7)} {case.now()} {pick([60, 60, 5, 20])} {pick([10, 10, 1, 0])} "
                 f"{int(chance(80))} {pick([14, 14, 1, 3])}\n")
(out / "cases.txt").write_text("".join(lines), encoding="utf-8")
