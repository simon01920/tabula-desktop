import Foundation
import TimetableCore
import TimetableUI

/// Usage: CoreCompare <folder>. Reads `cases.txt`, `edits.txt` and their files, writes `swift.txt`,
/// `swift-edits.txt` and `zones.txt`.
/// The order of the lines is that of `crates/tabula-core/tests/compare.rs`.
@main
struct CoreCompare {
    static func main() throws {
        let folder = URL(fileURLWithPath: CommandLine.arguments[1])
        var output = "", zones: [String: String] = [:]
        let cases = try String(contentsOf: folder.appending(path: "cases.txt"), encoding: .utf8)
        for entry in cases.split(separator: "\n") {
            let scenario = try Scenario(entry.split(separator: " ").map(String.init), folder: folder)
            zones[scenario.zone.identifier] = offsets(of: scenario.zone)
            output += "## \(scenario.name)\n" + (try scenario.lines()).joined(separator: "\n") + "\n"
        }
        try Data(output.utf8).write(to: folder.appending(path: "swift.txt"))
        output = ""
        let edited = try String(contentsOf: folder.appending(path: "edits.txt"), encoding: .utf8)
        for entry in edited.split(separator: "\n") {
            let edits = try EditScenario(entry.split(separator: " ").map(String.init), folder: folder)
            zones[edits.scenario.zone.identifier] = offsets(of: edits.scenario.zone)
            output += "## \(edits.scenario.name)\n" + (try edits.lines()).joined(separator: "\n") + "\n"
        }
        try Data(output.utf8).write(to: folder.appending(path: "swift-edits.txt"))
        let table = zones.sorted { $0.key < $1.key }.map { "\($0.key) \($0.value)\n" }.joined()
        try Data(table.utf8).write(to: folder.appending(path: "zones.txt"))
    }

    /// `offset`, then `instant:offset` for each change, in seconds, 2024 to 2034. The other side uses these, so that
    /// time-zone data of another age is not taken for a mistake in the code.
    static func offsets(of zone: TimeZone) -> String {
        func offset(_ seconds: Int) -> Int { zone.secondsFromGMT(for: Date(timeIntervalSince1970: Double(seconds))) }
        let first = 1_704_067_200, last = 2_019_686_400, day = 86_400
        var parts = [String(offset(first))]
        for start in stride(from: first, to: last, by: day) where offset(start) != offset(start + day) {
            var low = start, high = start + day
            while high - low > 1 {
                let middle = (low + high) / 2
                if offset(middle) == offset(start) { low = middle } else { high = middle }
            }
            parts.append("\(high):\(offset(high))")
        }
        return parts.joined(separator: " ")
    }
}

struct Scenario {
    let name: String, zone: TimeZone, database: TabulaDatabase, context: CalendarContext, now: Date
    var options: ReminderPlanningOptions

    /// Columns: name, zone, first weekday, now, most notifications, most alarms, can ring, days.
    init(_ columns: [String], folder: URL) throws {
        let numbers = columns.dropFirst(2).map { Int($0)! }
        name = columns[0]
        zone = TimeZone(identifier: columns[1])!
        database = try TabulaDatabase.decode(from: Data(contentsOf: folder.appending(path: name + ".json")))
        context = CalendarContext(settings: database.settings, deviceTimeZone: zone,
                                  localeFirstWeekday: Weekday(rawValue: numbers[0])!)
        now = TabulaJSON.date(fromMilliseconds: Int64(numbers[1]))
        options = ReminderPlanningOptions(horizonDays: numbers[5],
                                          budget: NotificationBudget(maxPending: numbers[2], reserved: 0),
                                          alarmSoftLimit: numbers[3], canScheduleAlarms: numbers[4] == 1)
    }

    var local: LocalDateTime { context.local(from: now) }
    var today: LocalDate { local.date }

    func lines() throws -> [String] {
        let resolvers = ScheduleResolver.all(database: database, context: context)
        let start = context.startOfWeek(containing: today)
        var lines: [String] = []
        for resolver in resolvers {
            lines.append(row("T", resolver.timetable.id))
            for offset in 0..<21 { lines += day(resolver.resolution(for: start.adding(days: offset))) }
            lines += ConflictDetector.templateConflicts(in: resolver).map { row("Q", $0.dayKey, $0.cycleWeek, $0.lessonIDs) }
            lines += nowNext(resolver, days: 0..<3)
            lines += absences(resolver.timetable.id) + grades(resolver.timetable.id)
            for subject in database.subjects.map(\.id).sorted().prefix(6) {
                let next = NextLessonResolver.find(subjectID: subject, resolver: resolver, now: now)
                lines.append(row("DN", subject, next?.date, next?.startTime, next?.lessonID))
            }
            lines += work(resolver, days: (0..<21).map { start.adding(days: $0) })
        }
        lines.append(row("AT", ActiveTimetable.resolve(database)?.id))
        let window = DateInterval(start: now, end: context.startOfDay(start.adding(days: 21)))
        lines += LessonIntervals.merged(resolvers: resolvers, in: window).map { row("I", $0.start, $0.end) }
        for offset in 0..<3 {
            for minute in stride(from: 0, to: 1_440, by: 15) {
                lines.append(row("C", context.date(today.adding(days: offset), LocalTime(minuteOfDay: minute)!)))
            }
        }
        return try lines + tasks() + exams() + plans()
    }

    func day(_ found: DayResolution) -> [String] {
        let day = found.schedule
        var lines = [row("D", day.date, day.dayKey, day.cycleWeek, day.cycleLabel, day.isSchoolDay, day.activeBreakID,
                         day.cancellingOverrideID, day.bellScheduleID, day.termID, found.naturalDayKey,
                         found.naturalCycleWeek, found.followDayOverrideID, found.bellScheduleOverrideID)]
        lines += day.entries.map {
            row("L", $0.id, $0.startTime, $0.endTime, $0.start, $0.end, $0.subject.name, $0.subject.shortName, $0.periodID,
                $0.periodLabel, $0.periodNumber, $0.periodSpan, $0.room, $0.building, $0.teacher, $0.lessonType?.rawValue,
                $0.notes, $0.bringList, $0.status.rawValue, $0.appliedOverrideIDs)
        }
        lines += day.conflicts.map { row("K", $0.kind.rawValue, $0.date, $0.occurrenceIDs) }
        lines += found.changes.map { row("M", $0.occurrenceID, $0.reasons.map(\.rawValue)) }
        lines += found.warnings.map {
            row("W", $0.kind.rawValue, $0.date, $0.occurrenceID, $0.lessonID, $0.overrideID, $0.supersededByID, $0.periodID,
                $0.bellScheduleID, $0.subjectID)
        }
        return lines
    }

    /// Now, and each start and end of a lesson of some days with the millisecond before it.
    func nowNext(_ resolver: ScheduleResolver, days: Range<Int>) -> [String] {
        let lessons = days.flatMap { resolver.day(today.adding(days: $0)).entries }
        let edges = lessons.flatMap { [$0.start, $0.end] }.flatMap { [$0.addingTimeInterval(-0.001), $0] }
        return ([now] + edges).map { instant in
            let found = resolver.nowAndNext(at: instant)
            return row("N", instant, "\(found.state)", found.current?.id, duration(found.remaining), found.next?.id,
                       duration(found.untilNext))
        }
    }

    /// The work of each lesson and its one badge. The index gets many more days than are printed: mobile finds a linked
    /// lesson only among the days it is given. Tasks linked to another date than their due date come apart, as `LX` with
    /// the lesson: there tabula-core follows another rule on purpose.
    func work(_ resolver: ScheduleResolver, days: [LocalDate]) -> [String] {
        let known = (-40..<70).flatMap { resolver.day(today.adding(days: $0)).entries }
        let absent = AbsencePresentation.markedOccurrences(in: database, timetableID: resolver.timetable.id)
        let isOther = { (task: TaskItem) in task.linkedLesson.map { $0.date != task.due?.date } ?? false }
        let regular = database.tasks.filter { !isOther($0) }
        let index = LessonWorkIndex.make(lessons: known, tasks: regular, exams: database.exams, absent: absent)
        let all = LessonWorkIndex.make(lessons: known, tasks: database.tasks, exams: []).byOccurrence
        let shown = days.flatMap { resolver.day($0).entries }.map(\.id)
        let other = database.tasks.filter(isOther).map { task in
            row("LX", task.id, shown.filter { (all[$0].map { $0.openTaskIDs + $0.completedTaskIDs } ?? []).contains(task.id) })
        }
        return other + days.flatMap { date -> [String] in
            let day = resolver.resolution(for: date)
            return day.schedule.entries.map { lesson in
                let own = index[lesson.id]
                let badge = LessonCellBadge.make(status: lesson.status, reasons: day.reasons(for: lesson.id), badges: own.badges)
                let name: String? = switch badge {
                case .cancelled: "cancelled"
                case .absent: "absent"
                case .exam: "exam"
                case .tasks: "tasks"
                case .change: "change"
                case nil: nil
                }
                return row("LW", lesson.id, own.openTaskIDs, own.completedTaskIDs, own.examIDs, own.isAbsent, name)
            }
        }
    }

    func absences(_ timetable: Timetable.ID) -> [String] {
        let summary = AbsenceCounter.summary(of: timetable, in: database, today: today, context: context)
        let head = row("A", summary.period.start, summary.period.end, summary.total, summary.untrackedTotal,
                       summary.cancelledRecordIDs)
        return [head] + summary.groups.map { group in
            let state = switch group.state {
            case .noAllowance: "noAllowance"
            case .under(let remaining): "under \(remaining)"
            case .reached: "reached"
            case .exceeded(let excess): "exceeded \(excess)"
            }
            return row("G", group.group.subjectID, group.group.lessonType?.rawValue, group.count, group.allowance, state)
        }
    }

    func grades(_ timetable: Timetable.ID) -> [String] {
        GradePeriod.allCases.flatMap { period -> [String] in
            let grades = GradeAverage.grades(of: timetable, in: database, period: period, today: today)
            let summary = GradeAverage.summary(of: grades)
            return [row("P", period.rawValue, summary.overallHundredths)]
                + summary.subjects.map { row("S", $0.subjectID, $0.averageHundredths, $0.count) }
                + grades.map { row("G", $0.id) }
        }
    }

    func tasks() throws -> [String] {
        let sunday = TaskListModel.lastDayOfWeek(containing: today, context: context)
        var lines = TaskSort.allCases.flatMap { sort in
            TaskListModel.sections(of: database.tasks, now: local, lastDayOfWeek: sunday, sort: sort)
                .map { row("TG", sort.rawValue, $0.section.rawValue, $0.tasks.map(\.id)) }
        }
        lines.append(row("TC", TaskListModel.completedTasks(of: database.tasks, now: local).map(\.id)))
        lines += try database.tasks.compactMap { $0.nextOccurrence(createdAt: .zero) }.map(canonical)
        return lines
    }

    func exams() -> [String] {
        let list = ExamListModel.make(database: database, today: today, context: context)
        func text(_ exam: ExamRow) -> String { "\(exam.id.uuidString),\(exam.daysUntil),\(exam.urgency.rawValue)" }
        return [row("EN", list.next.map(text))]
            + list.periods.map { row("EP", $0.id, $0.range.start, $0.range.end, $0.examCount, $0.rows.map(text)) }
            + list.weeks.map { row("EW", $0.weekStart, $0.rows.map(text)) }
            + [row("EH", list.history.map(text))]
    }

    /// A plan, and the plan at the time of its first moved reminder, with all reminders until then shown.
    func plans() throws -> [String] {
        func plan(at instant: Date, _ options: ReminderPlanningOptions) -> ReminderPlan {
            ReminderPlanner.plan(ReminderInputBuilder.input(database: database, context: context, now: instant,
                                                            options: options))
        }
        let first = plan(at: now, options)
        let later = first.notifications.first(where: \.movedByQuietHours)?.fireDate ?? now
        var options = options
        options.deliveredEarly = Set(first.notifications.filter { $0.fireDate <= later }.map(\.id))
        let second = plan(at: later, options)
        let diff = ReminderPlanDiff.diff(old: first, new: second).notifications
        return [try canonical(first), try canonical(second),
                row("RD", diff.toAdd.map(\.id), diff.toRemove, diff.unchanged)]
    }
}
