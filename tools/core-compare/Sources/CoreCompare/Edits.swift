import Foundation
import TimetableCore
import TimetableUI

/// One edit of `*.edits.json`. The keys that a form edit has are the fields that the user changes.
struct Edit: Decodable {
    var device: Int, now: Int64, op: String
    var id: UUID?, isNew: Bool?, timetable: UUID?, date: LocalDate?
    /// An empty text means "none", here and for the start and end of an exam.
    var subject: String?, title: String?, notes: String?, kind: String?
    var room: String?, building: String?, teacher: String?
    // Tasks
    var due: Due?, priority: TaskPriority?, repeatRule: RepeatRule?, stopsRepeating: Bool?, reminder: ReminderOverride?
    var addSubtask: UUID?, dropSubtask: Int?, toggleSubtask: Int?, reversesSubtasks: Bool?
    // Exams and grades
    var start: String?, end: String?, topics: [String]?, value: String?, weight: String?
    var sessions: Int?, minutes: Int?, freePeriods: Bool?, afterSchool: Bool?, daysOff: Bool?, latestEnd: LocalTime?
    // Lessons and day changes
    var day: DayKey?, weeks: Set<Int>?, slot: LessonSlot?, validity: LessonValidity?, lessonType: String?, bring: [String]?
    var lesson: UUID?, bell: UUID?, week: Int?
    // Subjects, terms, bells, timetables
    var short: String?, color: ColorValue?, order: [UUID]?
    var add: UUID?, addsBreak: Bool?, range: LocalDateRange?, rename: Int?, drop: Int?
    var weekdays: Set<Weekday>?, times: LessonSlot?, inEntry: Int?
    var rotation: RotationScheme?, free: Int?, density: Density?, like: UUID?, copyOf: UUID?
    var mode: AbsenceMode?, allowance: Int?, untracked: [String]?, enabled: Bool?, period: AbsencePeriod?, allowances: [String: Int]?
    var setsDays: Bool?, changePeriod: Int?, periodKind: PeriodKind?, view: TimetableViewKind?, weekStart: Weekday?, fields: Set<LessonField>?, emoji: String?

    struct Due: Decodable { var kind: String, date: LocalDate?, time: LocalTime? }
}

/// Two devices edit the same database, meet, go on and meet again.
struct EditScenario {
    let scenario: Scenario, edits: [Edit]

    init(_ columns: [String], folder: URL) throws {
        scenario = try Scenario(columns, folder: folder)
        edits = try JSONDecoder().decode([Edit].self, from: Data(contentsOf: folder.appending(path: columns[0] + ".edits.json")))
    }

    func lines() throws -> [String] {
        let start = scenario.database
        var devices = [Device(start, node: 0xB, scenario.context), Device(start, node: 0xC, scenario.context)]
        var lines = [names(start)] + issues(start)
        for (index, edit) in edits.enumerated() {
            if edit.op == "meet" {
                let merged = try [SyncMerge.merge(local: devices[0].database, remote: devices[1].database),
                                  SyncMerge.merge(local: devices[1].database, remote: devices[0].database)]
                for (device, database) in merged.enumerated() {
                    devices[device].database = database
                    lines += try state(database)
                }
                lines += issues(merged[0])
                continue
            }
            let changed = try devices[edit.device].apply(edit, index: index)
            lines.append("E|\(index)|\(edit.op)|" + changed.joined(separator: "|"))
        }
        return lines
    }

    /// The names of subjects in the order of the language, which tabula-core gets from outside. Equal ones share a column.
    func names(_ database: TabulaDatabase) -> String {
        func compare(_ a: String, _ b: String) -> ComparisonResult {
            a.compare(b, options: [.caseInsensitive], range: nil, locale: Device.locale)
        }
        let names = Set(database.subjects.map(\.name) + ["Alfa", "beta", "Čerešňa", "x"]).sorted { compare($0, $1) == .orderedAscending }
        return names.reduce(into: "N") { line, name in
            let last = line.split(whereSeparator: { "|;".contains($0) }).last.map(String.init)
            line += (line != "N" && last.map { compare($0, name) == .orderedSame } == true ? ";" : "|") + name
        }
    }

    func issues(_ database: TabulaDatabase) -> [String] {
        // tabula-core has no list of time zones and no remarks.
        database.validate().filter { $0.severity != .info && $0.field != "timeZoneMode" }.map {
            row("V", $0.entityType.rawValue, $0.entityID, $0.field, $0.code.rawValue, $0.childID, $0.relatedID, $0.value,
                $0.severity.rawValue)
        }
    }

    func state(_ database: TabulaDatabase) throws -> [String] {
        try records(database).map { "Y|\($0.0)|" + String(hash(try $0.1()), radix: 16) }
    }

    /// FNV-1a.
    func hash(_ text: String) -> UInt64 {
        text.utf8.reduce(0xcbf2_9ce4_8422_2325) { ($0 ^ UInt64($1)) &* 0x100_0000_01b3 }
    }
}

/// Every record by its ID, with its canonical text.
func records(_ database: TabulaDatabase) -> [(String, () throws -> String)] {
    func all<E: SyncEntity>(_ items: [E]) -> [(String, () throws -> String)] {
        items.map { item in (item.id.uuid.uuidString, { try canonical(item) }) }
    }
    var found = all(database.timetables) + all(database.subjects) + all(database.bellSchedules)
    found += all(database.lessons) + all(database.terms) + all(database.breaks) + all(database.overrides)
    found += all(database.tasks) + all(database.exams) + all(database.reminderRules) + all(database.absences)
    found += all(database.grades) + all([database.settings])
    return found.sorted { $0.0 < $1.0 }
}

struct Device {
    var database: TabulaDatabase, clock: HybridLogicalClock
    let context: CalendarContext
    /// The database of the last edit, to find what an edit changes.
    init(_ database: TabulaDatabase, node: UInt64, _ context: CalendarContext) {
        self.database = database
        self.context = context
        clock = HybridLogicalClock(node: node, last: database.latestTimestamp)
    }

    /// As `AppModel.apply` does it. The changed records as canonical text; nothing when the edit is refused.
    mutating func apply(_ edit: Edit, index: Int) throws -> [String] {
        let now = TabulaJSON.date(fromMilliseconds: edit.now)
        var ids = SequentialIDGenerator(namespace: UInt32(index + 1))
        guard let mutation = plan(edit, now: now, ids: &ids) else { return [] }
        var ahead = clock
        guard let result = try? mutation.apply(to: database, clock: &ahead, now: now),
              case .accepted = MutationValidation.verdict(for: mutation, before: database.validate(), after: result.validate())
        else { return [] }
        let before = Dictionary(try records(database).map { ($0.0, try $0.1()) }, uniquingKeysWith: { first, _ in first })
        (database, clock) = (result, ahead)
        return try records(result).map { ($0.0, try $0.1()) }.filter { before[$0.0] != $0.1 }.map(\.1)
    }

    func find<E: DatabaseStoredEntity>(_ id: UUID?) -> E? {
        database[keyPath: E.collection].first { $0.id.uuid == id && !$0.isDeleted }
    }

    static let locale = Locale(identifier: "en_US")

    /// What the screens of the mobile app do for this edit; `nil` where they do not offer it.
    func plan(_ edit: Edit, now: Date, ids: inout SequentialIDGenerator) -> DatabaseMutation? {
        let today = context.localDate(of: now)
        let isNew = edit.isNew == true
        switch edit.op {
        case "saveTask": return task(edit, isNew: isNew, now: now, today: today)
        case "completeTask":
            guard let task: TaskItem = find(edit.id) else { return nil }
            return .completeTask(task.id, at: now)
        case "reopenTask": return (find(edit.id) as TaskItem?).map { .upsert(TaskEdits.reopened($0)) }
        case "tickSubtask":
            guard let task: TaskItem = find(edit.id) else { return nil }
            let live = TaskEdits.liveSubtasks(of: task)
            guard let index = edit.toggleSubtask, live.indices.contains(index) else { return nil }
            return TaskEdits.togglingSubtask(live[index].id, in: task, now: now).map { .upsert($0) }
        case "deleteTask": return (find(edit.id) as TaskItem?).map { .delete($0.id) }
        case "restoreTask":
            guard var task = database.tasks.first(where: { $0.id.uuid == edit.id }) else { return nil }
            task.meta.isDeleted = false
            return .upsert(task)
        case "saveExam": return exam(edit, isNew: isNew, today: today)
        case "completeExam":
            guard let exam: Exam = find(edit.id) else { return nil }
            return .completeExam(exam.id, at: now)
        case "reopenExam":
            guard var exam: Exam = find(edit.id) else { return nil }
            exam.completedAt = nil
            return .upsert(exam)
        case "deleteExam": return (find(edit.id) as Exam?).map { .deleteExam($0.id) }
        case "studyPlan":
            guard let exam: Exam = find(edit.id) else { return nil }
            var draft = StudyPlanDraft(exam: exam, database: database, resolvers: ScheduleResolver.all(database: database, context: context),
                                       now: context.local(from: now))
            if let value = edit.sessions { draft.options.sessionCount = value }
            if let value = edit.minutes { draft.options.minutes = value }
            if let value = edit.freePeriods { draft.options.usesFreePeriods = value }
            if let value = edit.afterSchool { draft.options.usesAfterSchool = value }
            if let value = edit.daysOff { draft.options.usesDaysOff = value }
            if let value = edit.latestEnd { draft.options.latestEnd = value }
            return .setStudyPlan(exam.id, sessions: draft.plan.sessions)
        case "saveGrade": return grade(edit, isNew: isNew, today: today)
        case "deleteGrade": return (find(edit.id) as Grade?).map { .delete($0.id) }
        case "markAbsence": return .markAbsence(lessonID: Lesson.ID(edit.lesson!), date: edit.date!, context: context)
        case "clearAbsence": return .clearAbsence(lessonID: Lesson.ID(edit.lesson!), date: edit.date!)
        case "absenceSettings":
            return .settings { settings in
                var absences = settings.absenceSettings
                if let mode = edit.mode { absences.mode = mode }
                if let allowance = edit.allowance { absences.defaultAllowance = allowance < 0 ? nil : allowance }
                if let enabled = edit.enabled { absences.isEnabled = enabled }
                if let period = edit.period { absences.period = period }
                if let allowances = edit.allowances { absences.typeAllowances = allowances }
                if let untracked = edit.untracked { absences.untrackedTypes = Set(untracked) }
                settings.setAbsenceSettings(absences)
            }
        case "subjectAllowance":
            guard var subject: Subject = find(edit.id), let allowance = edit.allowance else { return nil }
            subject.setAbsenceAllowance(allowance < 0 ? nil : allowance, for: edit.lessonType.map { LessonType(rawValue: $0) })
            return .upsert(subject)
        case "dayChange": return dayChange(edit)
        case "deleteDayChange": return (find(edit.id) as ScheduleOverride?).map { .delete($0.id) }
        case "saveLesson": return lesson(edit, isNew: isNew, today: today)
        case "deleteLesson":
            return (find(edit.id) as Lesson?).map { TimetableManagement.deleteLessonMutation($0.id, in: database) }
        case "saveSubject": return subject(edit, isNew: isNew)
        case "deleteSubject":
            return (find(edit.id) as Subject?).map { TimetableManagement.deleteSubjectMutation($0.id, in: database) }
        case "orderSubjects":
            return TimetableManagement.reorderSubjectsMutation(edit.order!.map { Subject.ID($0) }, timetableID: Timetable.ID(edit.timetable!),
                                                               in: database, locale: Self.locale)
        case "saveTerms": return terms(edit)
        case "saveBells": return bells(edit, ids: &ids)
        case "saveTimetable": return timetable(edit, today: today, ids: &ids)
        case "addTimetable":
            let structure: NewTimetableStructure = if let source = edit.copyOf {
                .copyBellSchedule(of: Timetable.ID(source), scheduleName: "Regular")
            } else if let minutes = edit.free {
                .freeForm(minutes: minutes)
            } else {
                .template(.secondary, scheduleName: "Regular")
            }
            guard let name = EditorText.trimmedOrNil(edit.title ?? "") else { return nil }
            let plan = TimetableManagement.addMutation(name: name, emoji: nil, structure: structure, like: find(edit.like),
                                                       in: database, ids: &ids)
            return .batch([plan.mutation, TimetableManagement.setActiveMutation(plan.timetableID)])
        case "duplicateTimetable":
            return TimetableManagement.duplicateMutation(Timetable.ID(edit.timetable!), name: "Copy", in: database, ids: &ids)?.mutation
        case "orderTimetables":
            return TimetableManagement.reorderMutation(edit.order!.map { Timetable.ID($0) }, in: database)
        case "activeTimetable":
            return (find(edit.timetable) as Timetable?).map { TimetableManagement.setActiveMutation($0.id) }
        case "resetTimetable":
            return (find(edit.timetable) as Timetable?).map { TimetableManagement.resetMutation($0.id, in: database) }
        case "deleteTimetable": return TimetableManagement.deleteMutation(Timetable.ID(edit.timetable!), in: database)
        default: fatalError(edit.op)
        }
    }

    func subjectID(_ text: String) -> Subject.ID? { UUID(uuidString: text).map { Subject.ID($0) } }

    func task(_ edit: Edit, isNew: Bool, now: Date, today: LocalDate) -> DatabaseMutation? {
        var draft: TaskDraft
        if isNew {
            draft = TaskDraft(newWithID: TaskItem.ID(edit.id!), today: today, timetableID: nil)
        } else {
            guard let stored: TaskItem = find(edit.id) else { return nil }
            draft = TaskDraft(task: stored, today: today)
        }
        if let title = edit.title { draft.title = title }
        if let kind = edit.kind { draft.kind = TaskKind(rawValue: kind) }
        if let subject = edit.subject {
            draft.setSubject(subjectID(subject))
            draft.timetableID = (find(draft.subjectID?.uuid) as Subject?)?.timetableID
        }
        if let priority = edit.priority { draft.priority = priority }
        if let notes = edit.notes { draft.notes = notes }
        if let reminder = edit.reminder { draft.reminderOverride = reminder }
        if let due = edit.due {
            switch due.kind {
            case "none": draft.setDueMode(.none)
            case "date": draft.setDueMode(.date)
            case "dateTime": draft.setDueMode(.dateTime)
            default:
                draft.setDueMode(.nextLesson)
                draft.nextLesson = (find(draft.subjectID?.uuid) as Subject?).flatMap { subject in
                    ScheduleResolver(database: database, timetableID: subject.timetableID, context: context)
                        .flatMap { NextLessonResolver.find(subjectID: subject.id, resolver: $0, now: now) }
                }
            }
            if let date = due.date { draft.dueDate = date }
            if let time = due.time { draft.dueTime = time }
        }
        if edit.stopsRepeating == true { draft.setRepeatMode(.none) }
        if let rule = edit.repeatRule {
            draft.setRepeatMode(TaskDraft.RepeatMode.allCases.first { $0.frequency == rule.frequency }!)
            draft.repeatInterval = rule.interval
            draft.repeatWeekdays = rule.weekdays
            draft.hasUntil = rule.until != nil
            if let until = rule.until { draft.until = until }
        }
        if let id = edit.addSubtask { draft.subtasks.append(SubtaskDraft(id: Subtask.ID(id), title: "New part ")) }
        if let index = edit.toggleSubtask, draft.subtasks.indices.contains(index) { draft.subtasks[index].isDone.toggle() }
        if edit.reversesSubtasks == true { draft.subtasks.reverse() }
        if let index = edit.dropSubtask, draft.subtasks.indices.contains(index) { draft.subtasks.remove(at: index) }
        let stored = database.tasks.first { $0.id.uuid == edit.id }
        guard case .save(let task)? = draft.taskForSave(now: now, stored: stored) else { return nil }
        return .upsert(task)
    }

    func exam(_ edit: Edit, isNew: Bool, today: LocalDate) -> DatabaseMutation? {
        var draft: ExamDraft
        if isNew {
            draft = ExamDraft(newOn: today, timetableID: nil, id: Exam.ID(edit.id!))
        } else {
            guard let stored: Exam = find(edit.id) else { return nil }
            draft = ExamDraft(exam: stored)
        }
        if let title = edit.title { draft.title = title }
        if let subject = edit.subject {
            draft.subjectID = subjectID(subject)
            draft.timetableID = (find(draft.subjectID?.uuid) as Subject?)?.timetableID
        }
        if let date = edit.date { draft.date = date }
        if let start = edit.start {
            draft.setHasStart(!start.isEmpty)
            if let time = LocalTime(start) { draft.start = time }
        }
        if let end = edit.end {
            draft.hasEnd = !end.isEmpty
            if let time = LocalTime(end) { draft.end = time }
        }
        if let room = edit.room { draft.room = room }
        if let topics = edit.topics { draft.topics = topics.enumerated().map { ExamDraft.Topic(id: $0.offset, text: $0.element) } }
        let stored = database.exams.first { $0.id.uuid == edit.id }
        guard case .save(let exam)? = draft.examForSave(stored: stored) else { return nil }
        return .saveExam(exam)
    }

    func grade(_ edit: Edit, isNew: Bool, today: LocalDate) -> DatabaseMutation? {
        var draft: GradeDraft
        if isNew {
            draft = GradeDraft(newOn: today, id: Grade.ID(edit.id!))
        } else {
            guard let stored: Grade = find(edit.id) else { return nil }
            let formatter = TimetableFormatter(settings: database.settings, context: context, locale: Locale(identifier: "en_US_POSIX"))
            draft = GradeDraft(grade: stored, formatter: formatter)
        }
        if let subject: Subject = edit.subject.flatMap({ find(UUID(uuidString: $0)) }) { draft.setSubject(subject) }
        if let title = edit.title { draft.title = title }
        if let value = edit.value { draft.valueText = value }
        if let weight = edit.weight { draft.weightText = weight }
        if let date = edit.date { draft.date = date }
        let stored = database.grades.first { $0.id.uuid == edit.id }
        guard case .save(let grade)? = draft.gradeForSave(stored: stored) else { return nil }
        return .upsert(grade)
    }

    func dayChange(_ edit: Edit) -> DatabaseMutation? {
        guard let timetable: Timetable = find(edit.timetable) else { return nil }
        var draft = DayChangeDraft(timetable: timetable, date: edit.date!, lessonID: edit.lesson.map { Lesson.ID($0) },
                                   kind: DayChangeDraft.Kind(rawValue: edit.kind!)!, schedule: nil, id: ScheduleOverride.ID(edit.id!))
        let subject = edit.subject.flatMap(subjectID)
        let slot = edit.slot.map { SlotDraft(slot: $0) }
        if draft.kind == .extraLesson {
            draft.extraSubjectID = subject
            if let slot { draft.extraSlot = slot }
            draft.extraRoom = edit.room ?? ""
            draft.extraNotes = edit.notes ?? ""
        } else {
            draft.substituteSubjectID = subject
            draft.moves = slot != nil
            if let slot { draft.movedSlot = slot }
            draft.room = edit.room ?? ""
            draft.teacher = edit.teacher ?? ""
            draft.lessonNote = edit.notes ?? ""
            draft.note = edit.notes ?? ""
        }
        draft.bellScheduleID = edit.bell.map { BellSchedule.ID($0) }
        draft.followDay = edit.day
        draft.followCycleWeek = edit.week
        return draft.makeOverride().map { .upsert($0) }
    }

    func lesson(_ edit: Edit, isNew: Bool, today: LocalDate) -> DatabaseMutation? {
        var draft: LessonDraft
        let timetable: Timetable
        if isNew {
            guard let found: Timetable = find(edit.timetable) else { return nil }
            timetable = found
            let subject: Subject? = edit.subject.flatMap { find(UUID(uuidString: $0)) }
            draft = LessonDraft(newIn: found, context: NewLessonContext(day: edit.day, slot: edit.slot), schedule: nil,
                                subject: subject, firstWeekday: .monday, id: Lesson.ID(edit.id!), today: today)
        } else {
            guard let stored: Lesson = find(edit.id), let found: Timetable = find(stored.timetableID.uuid) else { return nil }
            timetable = found
            draft = LessonDraft(lesson: stored, timetable: found, today: today)
        }
        if let subject = edit.subject { draft.subjectID = subjectID(subject) }
        if let day = edit.day { draft.day = day }
        if let weeks = edit.weeks { draft.cycleWeeks = weeks }
        if let slot = edit.slot { draft.slot = SlotDraft(slot: slot) }
        switch edit.validity {
        case .always?: draft.validityMode = .always
        case .terms(let ids)?: (draft.validityMode, draft.termIDs) = (.terms, ids)
        case .range(let range)?: (draft.validityMode, draft.rangeStart, draft.rangeEnd) = (.range, range.start, range.end)
        default: break
        }
        if let room = edit.room { draft.room = room }
        if let teacher = edit.teacher { draft.teacher = teacher }
        if let notes = edit.notes { draft.notes = notes }
        if let type = edit.lessonType { draft.lessonType = LessonType(rawValue: type) }
        if let bring = edit.bring { draft.bringList = bring }
        return draft.makeLesson(in: timetable).map { .upsert($0) }
    }

    func subject(_ edit: Edit, isNew: Bool) -> DatabaseMutation? {
        var draft: SubjectDraft
        if isNew {
            guard let timetable: Timetable = find(edit.timetable) else { return nil }
            draft = SubjectDraft(newIn: timetable, pack: .classic, usedColors: [], id: Subject.ID(edit.id!))
            draft.colorChoice = .custom(ColorValue(hex: "#112233")!)
        } else {
            guard let stored: Subject = find(edit.id) else { return nil }
            draft = SubjectDraft(subject: stored)
        }
        if let title = edit.title { draft.name = title }
        if let short = edit.short { draft.shortName = short }
        if let color = edit.color { draft.colorChoice = .custom(color) }
        if let room = edit.room { draft.defaultRoom = room }
        if let teacher = edit.teacher { draft.defaultTeacher = teacher }
        if let notes = edit.notes { draft.notes = notes }
        return draft.makeSubject().map { TimetableManagement.saveSubjectMutation($0, in: database, locale: Self.locale) }
    }

    func terms(_ edit: Edit) -> DatabaseMutation? {
        guard let timetable: Timetable = find(edit.timetable) else { return nil }
        var draft = TermsDraft(timetableID: timetable.id, database: database)
        let locked = TermsDraft.lockedTerms(lessons: database.lessons, timetableID: timetable.id)
        if let id = edit.add, let range = edit.range {
            if edit.addsBreak == true {
                draft.addBreak(name: edit.title ?? "", kind: .examPeriod, start: range.start, id: CalendarBreak.ID(id))
                draft.breaks[draft.breaks.count - 1].range = range
            } else {
                draft.addTerm(name: edit.title ?? "", start: range.start, id: Term.ID(id))
                draft.terms[draft.terms.count - 1].range = range
            }
        }
        if let index = edit.rename, draft.terms.indices.contains(index) { draft.terms[index].name = "Renamed " }
        if let index = edit.rename, draft.breaks.indices.contains(index) { draft.breaks[index].name = "Renamed " }
        if let index = edit.drop {
            if draft.breaks.indices.contains(index) { draft.breaks.remove(at: index) }
            if draft.terms.indices.contains(index) {
                if locked.contains(draft.terms[index].id) { return nil }
                draft.terms.remove(at: index)
            }
        }
        return draft.canSave ? .batch(draft.mutations()) : nil
    }

    func bells(_ edit: Edit, ids: inout SequentialIDGenerator) -> DatabaseMutation? {
        guard let timetable: Timetable = find(edit.timetable), case .bellSchedule = timetable.timeStructure else { return nil }
        var draft = BellSetDraft(timetable: timetable, schedules: database.bellSchedules, defaultScheduleName: "Regular",
                                 ids: { BellSchedule.ID(UUID()) })
        guard !draft.defaultEntry.isNew else { return nil }
        let used = BellSetDraft.periodUsage(lessons: database.lessons, overrides: database.overrides, timetableID: timetable.id)
        let usedSchedules = BellSetDraft.scheduleUsage(overrides: database.overrides, timetableID: timetable.id)
        let entry = draft.entries[(edit.inEntry ?? 0) % draft.entries.count]
        if let id = edit.add {
            draft.addVariant(copying: entry.id, weekdays: edit.weekdays ?? [], name: edit.title ?? "", id: BellSchedule.ID(id))
        }
        if edit.rename != nil { draft.rename(entry.id, to: edit.title ?? "") }
        if edit.setsDays == true, entry.id != draft.defaultEntry.id { draft.assign(edit.weekdays ?? [], to: entry.id) }
        if let index = edit.changePeriod, entry.periods.indices.contains(index), case .time(let start, let end)? = edit.slot {
            var period = entry.periods[index]
            (period.start, period.end, period.label) = (start, end, edit.title)
            if let kind = edit.periodKind { period.kind = kind }
            draft.setPeriod(period, in: entry.id)
        }
        if case .time(let start, let end)? = edit.times {
            var changed = entry
            changed.periods.append(Period(id: ids.next(), start: start, end: end, kind: .lesson))
            draft.setPeriods(changed)
        }
        if let index = edit.drop, entry.periods.indices.contains(index) {
            if used[entry.periods[index].id] != nil { return nil }
            draft.removePeriod(entry.periods[index].id, from: entry.id, locked: [])
        }
        if edit.op == "saveBells", edit.kind == "regenerate" {
            var values = BellRegeneration(entry: entry)
            values.lessonMinutes = edit.minutes!
            values.lessonCount = max(edit.sessions!, BellRegeneration.minimumCount(of: entry, inUse: Set(used.keys)))
            draft.regenerate(entry.id, with: values, inUse: Set(used.keys), newID: { ids.next() })
        }
        if edit.kind == "remove", entry.id != draft.defaultEntry.id {
            if usedSchedules[entry.id] != nil { return nil }
            draft.removeVariant(entry.id)
        }
        return draft.hasBlockingIssues || draft.defaultHasNoLessons ? nil : .batch(draft.mutations(for: timetable))
    }

    func timetable(_ edit: Edit, today: LocalDate, ids: inout SequentialIDGenerator) -> DatabaseMutation? {
        guard let stored: Timetable = find(edit.timetable) else { return nil }
        var draft = TimetableDraft(timetable: stored, today: today)
        if let title = edit.title { draft.name = title }
        if let days = edit.weekdays { draft.enabledDays = days }
        if let view = edit.view { draft.defaultView = view }
        if let start = edit.weekStart { draft.rotationWeekStart = start }
        if let fields = edit.fields { draft.visibleFields = fields }
        if let emoji = edit.emoji { draft.emoji = emoji }
        if let density = edit.density { draft.density = density }
        if let free = edit.free {
            draft.timeKind = free < 0 ? .bellSchedule : .freeForm
            if free >= 0 { draft.freeMinutes = free }
        }
        if let rotation = edit.rotation {
            var other = stored
            other.rotation = rotation
            let template = TimetableDraft(timetable: other, today: today)
            let count = database.lessons.filter { !$0.isDeleted && $0.timetableID == stored.id }.count
            if !TimetableDraft.canChangeRotationFamily(lessonCount: count),
               TimetableDraft.isFamilyChange(from: draft.rotationKind, to: template.rotationKind) { return nil }
            draft.rotationKind = template.rotationKind
            (draft.weekLength, draft.anchorKind, draft.parityOffset) = (template.weekLength, template.anchorKind, template.parityOffset)
            (draft.referenceDate, draft.referenceWeek) = (template.referenceDate, template.referenceWeek)
            (draft.weekLabels, draft.dayLength, draft.dayLabels) = (template.weekLabels, template.dayLength, template.dayLabels)
            (draft.dayAnchorDate, draft.dayAnchorIndex) = (template.dayAnchorDate, template.dayAnchorIndex)
            (draft.daySchoolDays, draft.daySkipsBreaks) = (template.daySchoolDays, template.daySkipsBreaks)
            if draft.rotationKind == .weekCycle, draft.weekLength
                < TimetableDraft.minimumWeekCycleLength(lessons: database.lessons, timetableID: stored.id) { return nil }
            if draft.rotationKind == .dayCycle, draft.dayLength
                < TimetableDraft.minimumDayCycleLength(lessons: database.lessons, timetableID: stored.id) { return nil }
        }
        guard draft.canSave else { return nil }
        let times = draft.resolveTimeStructure(existingSchedules: database.bellSchedules, scheduleName: "Regular", ids: &ids, current: stored)
        return draft.makeTimetable(timeStructure: times.structure, onto: stored).map { .batch(times.extra + [.upsert($0)]) }
    }
}

extension BellSetDraft {
    mutating func setPeriods(_ entry: Entry) {
        if defaultEntry.id == entry.id {
            defaultEntry.periods = entry.periods
        } else if let index = variants.firstIndex(where: { $0.id == entry.id }) {
            variants[index].periods = entry.periods
        }
    }
}
