# How good applications change from one page to the next

Date: 2026-12-31. Purpose: the values of the page transition ([DESIGN_SYSTEM §3.5](../DESIGN_SYSTEM.md#35-motion)). The owner tried a slide of 32 px in 320 ms and found it "better, but still too fast".

**VERIFIED** = read on 2026-12-31 in the source named. **FROM MEMORY** = general knowledge, not checked. Web pages and public source code only; nobody measured another application's screen.

## 1. What others do

| Who | Time | Distance | Curve | The page that leaves | What stays still | Mark |
|---|---|---|---|---|---|---|
| **Apple, SwiftUI's default** | 0.5 s "perceptual duration" | – | a spring without bounce (`spring(duration: 0.5, bounce: 0)`, `.smooth` the same). Apple: when unsure, bounce 0, "the most versatile" | – | – | VERIFIED [1][2] |
| **iOS navigation push**, as three frameworks rebuild it | 500 ms (Flutter), 540 ms (Ionic); React Navigation uses a spring | the new page a whole width, the old one about a third | Ionic `cubic-bezier(.32,.72,0,1)` | moves the **same way**, a third as far; Ionic dims it to 0.8. Back is the exact reverse | the bar | VERIFIED as their values [3][4][5]; Apple publishes none. Flutter calls its own an estimate by eye |
| **macOS and iPadOS sidebars** | – | – | – | the detail is exchanged at once | sidebar, toolbar | FROM MEMORY |
| **Material 3, shared axis X** (Android library) | 450 ms | 30 dp | "emphasized": fast in the middle, long soft landing | same way, same distance; its fade is over at 35 % of the progress, and only then the new one begins to appear | the navigation | VERIFIED [6][7] |
| **Windows (WinUI)** | in 300 ms, out 150 ms | 150 px | strong deceleration, `cubic-bezier(0,0,0,1)` | fades in half the time | the navigation pane | VERIFIED [8][9]. Items of a left pane come **up**, sideways is for pages that lie side by side; Back has its own direction |
| **Telegram Desktop** (open source) | 240 ms | old page 100 px | not read | gives way less than the new one travels | – | VERIFIED: time and shift [10], roles [11] |
| **GNOME `AdwNavigationView`** (open source) | a critically damped spring, stiffness 1000: about 0.2 s response | page width | spring, no bounce | – | – | VERIFIED: the spring [12]; the rest FROM MEMORY |
| **Things** | not published | | | its site quotes a review: "Lovely, unfolding animations keep your place" | | VERIFIED: the quote only [13] |
| **Linear, Craft, Arc, Notion** | nothing found about page changes on the public pages tried | | | Linear and Notion change pages almost at once | | FROM MEMORY |

**Rules worth keeping.** Apple's Human Interface Guidelines, *Motion*: "Make motion optional", "Aim for brevity and precision", generally avoid motion on frequent interactions, and "Let people cancel motion": never make them wait for it (VERIFIED [14]). *Accessibility*: under Reduce Motion, replace movement along an axis with fades (VERIFIED [15]). Emil Kowalski's design notes: nothing from the keyboard moves, a leaving thing leaves sooner and more simply than the new one arrives, both at once and not one after the other, only opacity and transform, and Back mirrors forward (VERIFIED, the design skills used in this project).

## 2. Why the tried version felt too fast

Not only the 320 ms. Its curve was the one of our menus, `--out`, which spends its distance at the start. How much of the way is done:

| After | `--out`, 320 ms (tried) | Apple's spring, 0.5 s |
|---|---|---|
| 40 ms | 48 % | 9 % |
| 80 ms | 78 % | 27 % |
| 120 ms | 91 % | 44 % |
| 200 ms | 99 % | 72 % |
| 320 ms | 100 % | 91 % |

Half of the movement was over after two or three frames, while the page was still almost invisible. A spring starts softly, so the eye can follow it. (Computed from the curves.)

## 3. What we chose

| | Default | Faster | None, or the system asks for less motion |
|---|---|---|---|
| Time | 500 ms | 320 ms | 0 |
| New page | from 56 px to its place; fades in between 16 % and 50 % of the time | from 40 px | is there at once |
| Old page | gives way 24 px in the same direction; faded out after 26 % (130 ms) | 12 px, 83 ms | is gone at once |
| Curve | `--move`, `cubic-bezier(.2,.08,.2,1)` for both | same | – |
| Still | sidebar, title bar, inspector | same | – |

- **500 ms and the curve** are Apple's default spring. `--move` follows it to within 2 % over that time. It is a cubic curve and not `linear()`, which WebKit has only since 17.2.
- **56 px** is more than Material's 30 dp because the first part passes while the page is still faint: when it is half visible, about 21 px are left. A whole width would be a large moving surface on a desktop, many times a day.
- **The old page is faded out early**, as in Material, so that two texts are hardly ever readable over each other. A first try (gone after 32 %, the new one from 10 %) showed two headings through each other in the held frames, so both ends were moved. The new one still starts just before the old one is gone, so that the area is never quite empty.
- **Direction: always from the right; from the left when going back** (Back button, or the link with a back arrow above a page). This is Apple's push and pop, and Windows and Material mirror Back too. The order in the sidebar was the alternative. It was not chosen: that list runs up and down, so left and right would mean nothing there; it folds and changes; and many pages open from inside other pages, where no order exists.
- **Faster** is the same movement in less time, not another one. It started with 32 px and a new page that was whole at 60 % of the time; the review measured that only 10 px were left to slide when the page was half visible, against 16 px in the version the owner liked. With 40 px and 50 % it is about 15 px.
- **None and Reduce Motion are the same state.** Apple would put a fade in place of the slide. We stay with none, as the design system already says: the change of a page is complete without it, and the owner's third choice is "none".

## 4. The browser's View Transitions, and why not

They are made for this and would animate a picture of the old page. Support: Chromium 111, Safari 18 (VERIFIED [16]). macOS 14, our minimum, came with Safari 17 (FROM MEMORY), so a second way would be needed there. The larger reasons hold on Windows too:

- While it runs, the elements that take part do not react to the pointer (the specification: as with `pointer-events: none` [17]). For half a second a click on the new page would do nothing. Tried in WebView2 159: a point on the new page's heading belonged to the page before and after, but not during the transition.
- It is painted above everything else: a message or a dialog that opens with the page would be covered until the end, unless each gets a name of its own.
- The window stands still while the page is exchanged, because the old picture must be taken first.
- The content security policy did not stand in the way. Tried in WebView2 159 with the app's release policy: it ran and nothing was refused. WebKit was not tried.

Instead the app keeps a lifeless copy of the old page (made at the moment of the change, inert, hidden from screen readers, outside the page) that fades out over the real new page. The new page can be used from the first frame. A page of more than 1,500 elements is not copied, because copying it would delay the click; then only the new page moves (today's pages have 80 to 460). This works the same in every web view the app supports, so there is no second way to maintain.

## Sources

1. Apple, `Animation.spring(duration:bounce:blendDuration:)` and `smooth(duration:extraBounce:)`, developer.apple.com/documentation/swiftui/animation
2. Apple, WWDC23 "Animate with springs", developer.apple.com/videos/play/wwdc2023/10158
3. Flutter, `packages/flutter/lib/src/cupertino/route.dart`
4. Ionic, `core/src/utils/transition/ios.transition.ts`
5. React Navigation, `TransitionSpecs.tsx` and `CardStyleInterpolators.tsx`
6. Material Components for Android, `docs/theming/Motion.md`
7. The same, `MaterialSharedAxis.java`, `FadeThroughProvider.java`, `res/values/dimens.xml`
8. Microsoft, "Page transitions", learn.microsoft.com/windows/apps/design/motion/page-transitions
9. Microsoft, "Motion in practice" and "Timing and easing", the same folder
10. Telegram, `desktop-app/lib_ui`, `ui/basic.style`
11. Telegram Desktop, `window/window_slide_animation.cpp`
12. GNOME, `libadwaita/src/adw-navigation-view.c`
13. Cultured Code, culturedcode.com/things
14. Apple, Human Interface Guidelines, Motion
15. Apple, Human Interface Guidelines, Accessibility
16. MDN browser-compat-data, `Document.startViewTransition`
17. W3C, CSS View Transitions Module Level 1
