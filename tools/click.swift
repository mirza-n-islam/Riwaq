// Finds the counter of a running service and works the mouse for tools/click.sh.
// click where <pid> | click tap <pid> <times> | click front
// click menu <pid> opens the menu in the menu bar and takes its first line
import AppKit
let a = CommandLine.arguments
func panel(_ pid: Int, bar: Bool = false) -> CGRect? {
    let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    return all.first { $0[kCGWindowOwnerPID as String] as? Int == pid && (($0[kCGWindowLayer as String] as? Int ?? 0) > 0) == bar }
        .flatMap { CGRect(dictionaryRepresentation: $0[kCGWindowBounds as String] as! CFDictionary) }
}
switch a[1] {
case "front":
    print(NSWorkspace.shared.frontmostApplication?.bundleIdentifier ?? "none")
case "where":
    guard let r = panel(Int(a[2])!) else { print("none"); break }
    print(Int(r.minX), Int(r.minY), Int(r.width), Int(r.height))
case "menu":
    guard let r = panel(Int(a[2])!, bar: true) else { print("none"); exit(1) }
    let p = CGPoint(x: r.midX, y: r.midY)
    for t in [CGEventType.mouseMoved, .leftMouseDown, .leftMouseUp] {
        CGEvent(mouseEventSource: nil, mouseType: t, mouseCursorPosition: p, mouseButton: .left)?.post(tap: .cghidEventTap)
        usleep(100_000)
    }
    sleep(1)
    let shot = Process(); shot.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture"); shot.arguments = ["-x", a[3]]; try? shot.run(); shot.waitUntilExit()
    for key: CGKeyCode in [125, 36] {
        for down in [true, false] { CGEvent(keyboardEventSource: nil, virtualKey: key, keyDown: down)?.post(tap: .cghidEventTap); usleep(50_000) }
        usleep(300_000)
    }
    sleep(1)
default:
    guard let r = panel(Int(a[2])!) else { print("none"); exit(1) }
    let p = CGPoint(x: r.midX, y: r.minY + 8)
    CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: p, mouseButton: .left)?.post(tap: .cghidEventTap)
    usleep(200_000)
    for _ in 0..<Int(a[3])! {
        for t in [CGEventType.leftMouseDown, .leftMouseUp] {
            CGEvent(mouseEventSource: nil, mouseType: t, mouseCursorPosition: p, mouseButton: .left)?.post(tap: .cghidEventTap)
            usleep(30_000)
        }
        usleep(120_000)
    }
    usleep(500_000)
}
