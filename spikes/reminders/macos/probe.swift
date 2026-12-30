// SPDX-License-Identifier: AGPL-3.0-only
// NEVER COMPILED OR RUN: written without a Mac, from Apple's documentation. Steps: ../REPORT.md, "macOS".
// Usage inside the bundle: probe ask | add <id> <seconds> <title> | fill <count> | pending | delivered | clear | wait
import AppKit
import UserNotifications

final class Delegate: NSObject, UNUserNotificationCenterDelegate {
    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification,
                                withCompletionHandler done: @escaping (UNNotificationPresentationOptions) -> Void) {
        log("arrived while running: \(notification.request.identifier)")
        done([.banner, .list, .sound])
    }
    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse,
                                withCompletionHandler done: @escaping () -> Void) {
        log("pressed \(response.actionIdentifier) on \(response.notification.request.identifier)")
        done()
    }
}

func log(_ text: String) {
    let line = "\(ISO8601DateFormatter().string(from: Date())) \(text)\n"
    print(line, terminator: "")
    let file = FileManager.default.temporaryDirectory.appendingPathComponent("reminder-probe.log")
    if let handle = try? FileHandle(forWritingTo: file) {
        handle.seekToEndOfFile(); handle.write(Data(line.utf8)); try? handle.close()
    } else { try? line.write(to: file, atomically: true, encoding: .utf8) }
}

let app = NSApplication.shared
let center = UNUserNotificationCenter.current()
let delegate = Delegate()
center.delegate = delegate
let done = UNNotificationAction(identifier: "done", title: "Done", options: [])
let later = UNNotificationAction(identifier: "hour", title: "In 1 hour", options: [])
center.setNotificationCategories([UNNotificationCategory(identifier: "task", actions: [done, later], intentIdentifiers: [])])

func add(_ id: String, _ seconds: Double, _ title: String) {
    let content = UNMutableNotificationContent()
    content.title = title
    content.body = "Synthetic reminder"
    content.sound = .default
    content.categoryIdentifier = "task"
    let parts = Calendar.current.dateComponents([.year, .month, .day, .hour, .minute, .second], from: Date() + seconds)
    let trigger = UNCalendarNotificationTrigger(dateMatching: parts, repeats: false)
    center.add(UNNotificationRequest(identifier: id, content: content, trigger: trigger)) { error in
        log("add \(id): \(error.map { "\($0)" } ?? "ok")")
    }
}

var stay = 2.0
let args = Array(CommandLine.arguments.dropFirst())
switch args.first ?? "wait" {
case "ask":
    stay = 60
    center.requestAuthorization(options: [.alert, .sound]) { log("granted \($0) error \(String(describing: $1))") }
case "add": add(args[1], Double(args[2])!, args[3])
case "fill": for n in 1...Int(args[1])! { add("n\(n)", 86_400 + Double(n) * 60, "Filler \(n)") }
case "pending": center.getPendingNotificationRequests { list in
    log("\(list.count) pending: \(list.map(\.identifier))")
}
case "delivered": center.getDeliveredNotifications { log("delivered: \($0.map(\.request.identifier))") }
case "clear": center.removeAllPendingNotificationRequests(); center.removeAllDeliveredNotifications()
default: stay = 120
}
DispatchQueue.main.asyncAfter(deadline: .now() + stay) { exit(0) }
app.run()
