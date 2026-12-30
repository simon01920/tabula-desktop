# Documents, handwriting, Word and slides: the technology

Status: **research, 2026-12-30. Nothing here is decided or built.** The owner's wish is recorded in [DECISIONS](../DECISIONS.md) (last rows). Independent review: [2026-12-30-documents-ink-research.md](../reviews/2026-12-30-documents-ink-research.md); this version answers it. Voice and lesson recording: [2026-12-30-voice-and-lesson-recording.md](2026-12-30-voice-and-lesson-recording.md).

**How to read the labels.** **[V]** VERIFIED: stated by the linked primary source, read on 2026-12-30. It means the source says so, not that we have seen it work. **[M]** MEASURED: a small headless test on the development PC (Windows 11 build 26300, x64), 2026-12-30. **[U]** UNVERIFIED. **[P]** PROPOSED: our own design or estimate. Licence remarks are an engineering reading, not legal advice.

## 1. For the owner

**Can be built now**

- **PDFs:** open in Tabula's own look, highlight, underline, type, search. The original never changes; your marks save by themselves.
- **Word (`.docx`)** becomes a normal note. Fonts, page layout and comments get lost; Tabula says what was left out and keeps the original.
- **Export** of notes to text, Markdown, web page and Word. Subtitle files (`.vtt`) are for recorded lessons only.
- **Any file** in a subject, opened in its usual program. If you change it there, Tabula offers to keep the new version. Tables, slides, pictures, sound and common video can also be viewed in Tabula, simply.
- **Calendar files** give you lessons, exams, final exams, holidays and terms to confirm (§20). The phone apps read only lessons today.

**Needs the pen test first**

- **Handwriting.** Many users of the best-known competitor ask for a native Windows app instead of a web app, and that request names pen delay. We would build the same way, so we first measure the pen beside a native window on the same computer (§3.4). Every result has a named next step, down to "documents first, no pen on this system".
- **Which drawing engine:** five days with Google's free `ink` library decide it (§4.3).

**Cannot be promised**

- Pen feel like on an iPad; or, on a tablet, the same page as on the computer **and** Apple's own pen feel. That is one or the other.
- How well Slovak handwriting is read. Windows has a Slovak reader; nobody has tried real handwriting.
- Old `.doc` files on Windows without an office program. The way out: "save it as .docx".
- Slides exactly like PowerPoint, tables exactly like Excel, iPhone photos and videos on every Windows computer.
- The total time. Roughly 37–66 working weeks for one developer with every file kind you asked for (31–56 for the stages without the later kinds; §14), not a promise. Nothing in this report was tried on real files, a real pen or a real window.

**Your decisions**

| Question | My recommendation |
|---|---|
| **What did "cloud" mean:** Tabula's, or the student's own (iCloud, Google Drive)? And how much space? | Start with Tabula's: 500 MB for everyone signed in. Only files count; writing always syncs. More for Ultra, or the student's own cloud, as a second step (§7.4) |
| **Should the phones read calendars the same way,** so that one file gives the same result everywhere? | Yes. Write the new rules once in the shared core, use them on the desktop first, then in the phone apps (§20) |
| **In which order should the remaining file kinds come?** All are planned | Sound, video, links, text and code first; then scans with text recognition, ZIP, e-mail, notebooks, e-books, Anki (§19.6) |
| **Which pens do you have?** Exact models of pen, computer and tablet, and whether the tablet has its own display | Lend one Windows pen computer for a day; without it we cannot test |

All questions are in §15. **One thing has a deadline:** before the note format is frozen (M1), two small blocks and one field in the sync contract must go in (appendix A).

## 2. What the best-known competitor teaches

| Finding | Status | Source |
|---|---|---|
| Goodnotes runs the same Swift engine on iPad (Metal) and in the browser (WebAssembly, WebGL), so strokes look the same everywhere. Handwriting recognition runs in background workers. The binary is about 50 MB, 12 MB compressed | [V] | [swift.org](https://swift.org/blog/bringing-goodnotes-to-web-with-swift/) |
| Its Windows and Android apps are packaged web apps. They began with a simpler view and moved to one full-screen canvas for speed, with work moved off the main thread | [V] | [web.dev](https://web.dev/case-studies/goodnotes) |
| One of the most-voted requests on its Windows, Android and web forum (fourth, 730 votes) asks to stop building the Windows app as a web app; it names pen delay, resource use and battery life. A similar Android request (227 votes) names latency too | rank and votes [V]; the wording on pen delay as read by the independent review | [forum, sorted by votes](https://feedback.goodnotes.com/forums/950440-customer-suggestions-for-goodnotes-android-windo/filters/top) |

**For Tabula.** One shared engine is proven at scale. So is the risk: a good number of users blame this architecture for a slow pen and an empty battery. That counts **against** route A, but it is not a measurement. The pen test stays the first thing to build for its own reason: nobody has published the pen delay of a WebView2 app, and everything about handwriting depends on it.

## 3. Pen input and delay

### 3.1 What the web views offer

| Capability | WebView2 (Windows) | WKWebView (macOS) | Source |
|---|---|---|---|
| Pressure, tilt, twist, barrel pressure | yes | the properties exist; for tablets see 3.3 | [V] [MDN data](https://github.com/mdn/browser-compat-data/blob/main/api/PointerEvent.json) |
| `getCoalescedEvents`, `getPredictedEvents` | Chromium 58 and 77 | Safari 18.2 | [V] same; [WebKit](https://webkit.org/blog/16301/webkit-features-in-safari-18-2/) |
| Raw updates (`pointerrawupdate`) | yes, from Chromium 77; present [M] | **no** | [V] [MDN data](https://github.com/mdn/browser-compat-data/blob/main/api/Element.json) |
| Ink API (`navigator.ink.requestPresenter`) | Edge 93 on | **no** | [V] [MDN data](https://github.com/mdn/browser-compat-data/blob/main/api/Ink.json) |
| `desynchronized` 2D canvas | ChromeOS and Windows | listed from Safari 15; effect [U] | [V] [MDN data](https://github.com/mdn/browser-compat-data/blob/main/api/HTMLCanvasElement.json) |
| Barrel button and eraser | `buttons` 2 and 32 | as reported by the system | [V] [Pointer Events](https://www.w3.org/TR/pointerevents3/) |

In headless Edge 159.0.4402.78, the same version as the installed WebView2 runtime, `requestPresenter` succeeded and the canvas reported `desynchronized: true` [M]. This proves the interface is there. It does **not** prove that WebView2 inside a Tauri window hands the trail to Windows; a search of Microsoft's WebView2 tracker found no statement either way [U].

**How the Ink API helps.** The page tells the system where its last drawn point is; the system compositor draws the last few millimetres itself. Only colour (with transparency, which a highlighter needs) and diameter can be given, so the live end is a plain line until our own drawing catches up [V] ([explainer](https://github.com/WICG/ink-enhancement)). It is a community-group draft, not a W3C standard [V] ([spec](https://wicg.github.io/ink-enhancement/)).

**Why `desynchronized` alone is not enough.** The same explainer says a Windows hardware overlay cannot blend with content below it, so writing **on top of a document** gains nothing, and wet and dry ink may flicker at the hand-over [V]. That is exactly our case. Use the Ink API on Windows, keep `desynchronized` for a blank page only if it measures better.

### 3.2 Palm rejection

- Surface devices are built to ignore the hand while the pen writes [V] ([Microsoft](https://support.microsoft.com/en-us/windows/how-to-use-your-surface-pen-8a403519-cd1f-15b2-c9df-faa5aa924e98)). The web standard allows the system to do this but does not promise it [V] ([Pointer Events](https://www.w3.org/TR/pointerevents3/)).
- The app must do its part. tldraw's fixes are a good list of traps: reject touch **before** it reaches any input state, end the stroke on `pointercancel`, and do not switch to "pen only" for a desk tablet, or the mouse stops working [V] ([#10346](https://github.com/tldraw/tldraw/pull/10346), [#10464](https://github.com/tldraw/tldraw/pull/10464), [#9316](https://github.com/tldraw/tldraw/pull/9316)).
- Rules [P]: `touch-action: none` on the page surface; pen draws, one finger scrolls, two fingers zoom; while a pen is down and for a short time after, touch is ignored; "Draw with finger or mouse" is a switch. A cancelled stroke is kept, not dropped, because lost strokes are the worse fault.

### 3.3 macOS and Windows on ARM

- **macOS has no pen of its own.** An iPad through Sidecar lets the student use Apple Pencil [V] ([Apple](https://support.apple.com/en-us/102597)); Wacom-type tablets work as pointing devices.
- **Safari on macOS reported a Wacom pen as a mouse**, while Chrome and Firefox did not [V] ([W3C list, 2023](https://lists.w3.org/Archives/Public/public-pointer-events/2023JanMar/0071.html)). WebKit's current source still takes "force" from trackpad pressure events, and a mouse-type pointer gets a fixed default pressure [V] ([`WebEventFactory.mm`](https://github.com/WebKit/WebKit/blob/main/Source/WebKit/Shared/mac/WebEventFactory.mm), [`PointerEvent.cpp`](https://github.com/WebKit/WebKit/blob/main/Source/WebCore/dom/PointerEvent.cpp)). So expect **no pressure on macOS** through the page. Way out [P]: a small native event listener reads tablet pressure from AppKit, which provides it [V] ([NSEvent.pressure](https://developer.apple.com/documentation/appkit/nsevent/pressure)), and passes it to the page.
- **Windows ARM64**: WebView2 and PDFium builds exist, but pen behaviour is [U]. It needs a device.

### 3.4 Delay: the first prototype, and what would change the plan

**No published measurement of WebView2 pen delay in milliseconds was found**, for Surface or Wacom. The only figure found is a vendor's claim: 4 ms on a Samsung Tab S8 with Android's native ink library [V] ([Google](https://android-developers.googleblog.com/2024/10/introducing-ink-api-jetpack-library.html)).

**Two small throw-away programs, side by side on the same computer [P]:**

1. **Web:** one bare Tauri window with a scanned PDF page, 1,600 strokes on it and one brush. Variants: plain canvas; plus predicted points; plus Ink API; plus `desynchronized`.
2. **Native:** one bare window with `InkDesktopHost` over the same picture. It shows what route B could really reach.

The Goodnotes app on the same computer is a third point of comparison, for the blind test only.

**Computers:** a Surface-type pen display, a convertible with another maker's pen, one weak school laptop. **A tablet without a display** needs another method, because pen and ink are in different places: film the hand and the screen in one picture and compare the start of movement. One run each with power saving, with 150 % scaling, and on Windows 10-style prediction if such a computer is used. **macOS:** an iPad through Sidecar, if available; otherwise the statement is "macOS: pen not promised".

| # | Measure | How | Limit [P] |
|---|---|---|---|
| 1 | Pen tip to ink | camera at 240 frames a second (steps of about 4 ms), ruler, a moving guide at 20 cm/s; at least 30 strokes; gap ÷ speed | median ≤ 50 ms at 60 Hz, ≤ 35 ms at 120 Hz, **and** at most 1 frame behind the native window |
| 2 | Worst case | 95th percentile, also while a PDF page renders and a save runs | ≤ 1.5 × median |
| 3 | Overshoot | small letters and sharp corners, with and without prediction; largest distance of the live ink from the final ink | ≤ 1 mm, no visible wobble |
| 4 | Lost points and strokes | 500 short strokes (dots, háčky, dĺžne), counted | 0 strokes |
| 5 | Palm | 5 minutes of writing with the hand down | 0 marks, 0 jumps |
| 6 | Wet to dry | frame by frame | no visible jump or flash |
| 7 | Blind test | the owner writes the same line in all three, order hidden | web not clearly worse than Goodnotes |
| 8 | Battery and heat | 45 minutes of writing on battery, web against native | ≤ 1.3 × the native window's use |

**Decision rule [P]: every result has a next step.**

| Result | Decision |
|---|---|
| All met | route A (§5) |
| 1 or 2 missed, native window meets them | route B on Windows: native wet stroke |
| 3 missed | shorten or switch off prediction and measure 1 again; then this table again |
| 4 or 5 missed, also with the rules of §3.2 | route B with native **input** too |
| 6 missed | keep the wet stroke one frame longer; if the flash stays: route B |
| 7 missed although 1–6 are met | one week to find the cause (smoothing, width, pressure curve), one repeat; still worse: route B |
| 8 missed | lower drawing rate and smaller canvas, measure again; still missed: route B |
| **The native window misses 1, 2 or 5 as well** | this class of computer is the limit. Ship documents **without** a pen there, say so openly |
| Good on pen displays, bad on tablets without display (or the reverse) | decide per class; the app shows "Pen: experimental" on the weak one |
| macOS misses, or is not measured | macOS ships documents without a pen; Windows goes on by itself |
| No pen computer available | build only the file format and stages 2 and 3; no promise about a pen |

### 3.5 What a native ink surface would give, and cost

- Windows has a ready component for desktop programs: `InkDesktopHost` creates an ink presenter inside the program's own DirectComposition tree [V] ([Microsoft](https://learn.microsoft.com/en-us/windows/win32/input_ink/inkdesktophost)). It draws wet ink on a low-latency background thread [V] ([InkPresenter](https://learn.microsoft.com/en-us/uwp/api/windows.ui.input.inking.inkpresenter)). The delegated trail also has a direct interface [V] ([IDCompositionInkTrailDevice](https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nn-dcomp-idcompositioninktraildevice)).
- **The obstacle is Tauri.** Its web view library, wry, puts WebView2 into an ordinary child window (read in the pinned 0.58.2 source). Layering native content and page in one tree needs WebView2's composition hosting. A pull request adds it and is used by a Windows PDF program that draws pages natively under a transparent web view; it is **open since 2026-07**, and its author calls touch and pen forwarding best effort; only the mouse has been used in earnest [V] ([wry #1762](https://github.com/tauri-apps/wry/pull/1762)). Without it, a separate transparent window above the page is possible but must follow every scroll, zoom, popover and screen change.
- Cost [P]: 4–8 weeks for Windows alone, a second code path for macOS, and permanent testing on both. Hence only if the measurement demands it.

## 4. The stroke engine

### 4.1 How good ink is made

| Step | Practice | Tabula [P] |
|---|---|---|
| Smoothing | remove hand tremor without visible lag; Google's modeller favours smooth curves over exact copies of the input and predicts motion [V] ([source](https://github.com/google/ink-stroke-modeler)) | light smoothing; strength is a brush setting |
| Width | from pressure; from speed when there is none, as `perfect-freehand` does [V] ([source](https://github.com/steveruizok/perfect-freehand)) | same, with a pressure curve per device |
| Shape | a filled outline, not a line of fixed width | outline polygon built from the raw points |
| Storage | input or result | raw points are stored; the outline is recomputed (§5 on renderer versions) |
| Long pages | cached tiles | bitmap tiles per zoom step for dry ink, one live canvas for the wet stroke, vectors stay the truth |
| Erasing | whole stroke or part | both. Part erase marks **ranges on the stroke** as erased instead of cutting it into pieces (§6.2) |
| Lasso | point-in-polygon after a box test | yes, with move, recolour, delete, copy |
| Shape snapping | hold at the end of the stroke | later; never without the hold |
| Highlighter | overlaps must not darken | each highlighter colour is one layer drawn at full strength, then laid under the ink with multiply (light) or screen (dark). Saber solves it with canvas compositing too [V] ([README](https://github.com/saber-notes/saber)) |

### 4.2 Existing engines

Activity read from GitHub on 2026-12-30 [V].

| Project | Licence | State | Use |
|---|---|---|---|
| perfect-freehand | MIT | last change 2026-04, small, stable | may be used; good first version of the outline |
| google/ink-stroke-modeler; Rust binding `ink-stroke-modeler-rs` | Apache-2.0; MIT OR Apache-2.0 | active; the binding is from 2025-05 | may be used; C++20 |
| **google/ink** (core of Android's ink library) | Apache-2.0 | very active; no promise of a stable interface; back ends for Metal, WebGPU and OpenGL, a WebAssembly target | **first candidate for our engine**, §4.3 |
| Excalidraw | MIT | active | study |
| tldraw | own licence: **no production use without a paid key** ([text](https://github.com/tldraw/tldraw/blob/main/LICENSE.md)) | active | **do not use**; its public bug reports are worth reading |
| Xournal++ | GPL-2.0 | active | study only |
| Rnote, Saber, Krita | GPL-3.0 | active | study; would fit the AGPL app but **not** the shared engine |

### 4.3 Google's `ink` or our own engine?

The first version of this report called `google/ink` a tablet library. That was wrong. Read in its repository on 2026-12-30:

| Question | `google/ink` | Our own engine |
|---|---|---|
| Licence | Apache-2.0, allowed by ADR-0004 also for the later iPadOS app | ours |
| Maturity | base of Android's ink library, whose 1.0 release was in November 2025; changed daily; tests, fuzz tests | nothing exists |
| Interface | the makers promise **no** stable interface [V] ([README](https://github.com/google/ink)) | stable, because it is ours |
| Drawing back ends | Android, Skia, **Metal, WebGPU, OpenGL** [V] | outline only; each platform draws it |
| WebAssembly | a build target exists, **but today it links only the geometry part**, not strokes and brushes [V] ([`kmp/BUILD.bazel`](https://github.com/google/ink/blob/main/ink/kmp/BUILD.bazel)). The binding for strokes would be ours to write | natural in Rust |
| iPadOS, Android | a static library with strokes, brushes, storage and Metal; Android as a finished library [V] | one Rust library for both |
| Windows | not named; the agent guide asks for builds on Ubuntu and macOS only [V] ([AGENTS.md](https://github.com/google/ink/blob/main/AGENTS.md)). Irrelevant in the web view, relevant for a native engine | builds everywhere |
| Stroke model | input points and brush give the shape again; prediction and smoothing included | to write |
| Erasing | cuts a shape out of a stroke and splits it (`Subtract`, `Split`) [V] ([`stroke.h`](https://github.com/google/ink/blob/main/ink/strokes/stroke.h)) | to write |
| Storage | open format for input and brushes | §6.2, nearly the same idea |
| Cost of use | C++20, Bazel, Abseil; size [U]; every update can change the look | 6–10 weeks for a small version [P], and all its faults are ours |

**Written by us in both cases:** pen input and palm rules, tiles and zoom, highlighter layer, lasso, undo, storage and sync, text boxes, everything around the PDF.

**Decision [P]: try `google/ink` first, for five working days.** It passes if

1. a WebAssembly module with "points in, outline or triangles out" and part erase can be built with our own thin binding;
2. it is at most 2 MB compressed;
3. it draws the page of 1,600 strokes and adds a point to the live stroke within the times of §13, in WebView2 and WKWebView, **without needing WebGPU** (the outline goes to an ordinary canvas or WebGL);
4. **same shape:** a fixed reference set of 200 recorded strokes (letters with háčky and dĺžne, dots, fast lines, loops, sharp corners, thin and thick) gives outlines that differ by at most **half a pixel at 100 %** between Windows and every other system available for the trial. A Mac and a tablet are named before it starts; what is not available is written down as untested;
5. **erasing from stored ranges:** strokes are drawn with the erased ranges of §6.2 left out, from the untouched input, and look the same after saving, loading and undo. The library's own cutting and splitting may help to draw, but its pieces are never stored;
6. **the look:** the owner compares the same handwritten line, drawn by the library, by `perfect-freehand` and by the Windows Ink window, without knowing which is which, and does not clearly prefer another one.

Passed: we use it, at a fixed commit, behind our own small interface. Failed: our own small engine in Rust (smoothing, outline, both erasers, lasso), with this library only as reading matter. **The stored format does not depend on the outcome**, so stages 0 and 2 can start before it.

**The licence line.** The engine will be linked into the iPadOS app, so [ADR-0004](../adr/0004-shared-core-licensing-boundary.md) applies in full: original or permissive code only. No GPL source open while writing it.

## 5. Architectures compared

| | A. All in the web view | B. Native wet ink, page in the web view | C. One engine draws everything natively, also on the desktop |
|---|---|---|---|
| Wet stroke | canvas, Ink API, prediction | Windows ink layer; macOS stays as A | native GPU surface everywhere |
| Dry ink, PDF, tools | web view | web view | engine; web view only for the frame around it |
| Delay | [U], the main risk | [U] until the native window is measured | as B |
| Accessibility, text selection | page techniques work | same | must be built by hand |
| Depends on | nothing new | an open wry change or a second window | the same, on all systems |
| First good ink version [P] | 8–12 weeks | A + 4–8 weeks | 6 months or more |
| Way back | cheap | the layer can be removed, its hosting change too | none |

All three can use either engine of §4.3.

**Recommendation: A, built so that B can be added.** Two boundaries keep that open: "points in, shape out" and "who draws the wet stroke". But **B is not a small switch**: it changes how the whole web view sits in the window, or puts a second window over it. Focus, drag and drop, popovers, scrolling and zoom in the whole app must then be tested again.

**On tablets: identical pages or the platform's own feel, not both.**

| | Our shared engine draws | Apple's PencilKit draws |
|---|---|---|
| Page looks the same as on the computer | same shapes; edges can differ by a pixel, because each system fills them itself | similar only: Apple calls the conversion an approximation (§6.1) |
| Feel of the pen | must be built and tuned by us on iPadOS **and** Android: fast drawing, prediction, late corrections of touch data | Apple's, for free |
| Recommendation [P] | **this one**, because a page must not change between devices; budget the tuning when the tablet apps start | keep for import, export and recognition |

A stroke names the version of its renderer. Keeping every old renderer for ever is not realistic. Rule [P]: at most two versions are kept; a later one may redraw old strokes only if the difference stays under half a pixel at 100 % on a fixed test page, otherwise it is a new brush.

**Risks of A:** pen delay; no pressure on macOS without the listener; memory of large canvases; WebView2 updates itself and can change behaviour.

## 6. The shared ink format

### 6.1 What others store

| Format | Facts | Fit |
|---|---|---|
| Apple `PKDrawing` | The saved bytes are offered only as data to load again; no layout is described [V] ([dataRepresentation](https://developer.apple.com/documentation/pencilkit/pkdrawing-swift.struct/datarepresentation())). Points **can** be read and built in code: location, time, size, opacity, force, azimuth, altitude [V] ([PKStrokePoint](https://developer.apple.com/documentation/pencilkit/pkstrokepoint-swift.struct)). A drawing with newer inks fails to load on older systems [V] ([Apple](https://developer.apple.com/documentation/pencilkit/supporting-backward-compatibility-for-ink-types)). Importing outside curves is an approximation [V] ([Apple](https://developer.apple.com/documentation/pencilkit/importing-external-drawing-data-into-pencilkit)) | exchange only, never storage |
| `androidx.ink` | Storage is an open, commented format: position, time, pressure, tilt, orientation as delta-coded number runs, meant to be compressed; the brush is separate, and the shape is rebuilt from the input [V] ([coded format](https://github.com/google/ink/blob/main/ink/storage/proto/stroke_input_batch.proto)). **1.0.0 is the stable release**; 1.1.0-alpha14 (2026-12-16) also targets iOS 15 and some desktop Java systems, but the page does not name Windows [V] ([release notes](https://developer.android.com/jetpack/androidx/releases/ink)) | same idea as ours; easy conversion |
| InkML | W3C Recommendation of 2011, XML [V] ([spec](https://www.w3.org/TR/InkML/)) | bulky; possible export |
| Windows ISF | Microsoft's serialised ink [U] (format text not read) | no |
| ISO formats | none was found that suits a note app; not searched to the end [U] | no |
| Xournal++ | XML with tool, colour and a width list per stroke [V] ([writer](https://github.com/xournalpp/xournalpp/blob/master/src/core/control/xojfile/SaveHandler.cpp)) | possible import |
| Rnote | compressed JSON, described as unstable [V] ([README](https://github.com/flxzt/rnote)) | no |

### 6.2 Our record [P]

One **surface** is one page to write on: a PDF page, a slide, an image or blank paper. Its content is **one small Yjs document** with these top-level maps:

| Map | Key → value | Rule |
|---|---|---|
| `strokes` | stroke ID → bytes, written once | added or removed, never changed |
| `props` | stroke or object ID → colour, width, brush, transform, order | written only when something differs from the original |
| `erased` | stroke ID + "/" + mark ID → from, to | each erased range is its own entry |
| `objects` | object ID → text highlight (rectangles plus text), image, shape, text box | the text inside a box is a Yjs text, so typing on two devices merges |
| `info` | kind of paper, size | |

The bytes of a stroke: format and renderer version; start time; brush, colour **name** or value, width; kind of device; which channels exist; x and y in 1/100 point; pressure in 8 bits; tilt and direction in steps of 3°; milliseconds since the start. Channels are stored one after the other as differences. The bounding box is computed, not stored.

- Coordinates are PDF points on the unrotated page, so rotation, zoom and another PDF engine never move the ink.
- **Order:** by start time, then ID, unless `props` says otherwise. A wrong clock can only change which stroke lies on top.
- **Part erase** marks ranges and never cuts a stroke into pieces. If two devices erase different parts, both marks stay. Pieces would bring back what the other device erased.
- **Undo** is the Yjs undo manager, local edits only, as in notes.

**Conversion.** To `androidx.ink`: direct, because both store input. To PencilKit: build points and strokes in code; good for Apple's recogniser and for sharing, but the picture differs. **"Without visible change" cannot be promised for PencilKit.**

### 6.3 Size [M]

Synthetic page, 1,600 strokes (a very full A4 page). Real handwriting must confirm this.

| Per page | 133 points/s | 240 points/s |
|---|---|---|
| Points | 55,502 | 99,233 |
| JSON, for comparison | 8.0 MB | 13.9 MB |
| Bare records | 357 KB; compressed 194 KB | 600 KB; compressed 265 KB |
| **One Yjs document** | **427 KB; compressed 204 KB** | **670 KB; compressed 276 KB** |
| Loading it (fast PC) | 13–16 ms | 12 ms |
| All changes while writing, 5 strokes at a time | 430 KB in 320 steps | 673 KB in 320 steps |
| After deleting half the strokes | 250 KB | 368 KB |

## 7. Sync and storage

### 7.1 Ink in Yjs or as records of our own: decided for Yjs, one document per surface

The first version of this report rejected Yjs after putting 200 pages into **one** document (18.5–30.6 MB). Nobody would build that. The fair comparison:

| | One Yjs document per surface | Own records beside Yjs |
|---|---|---|
| Size | +5 % compressed (§6.3) | smallest |
| New sync code | almost none: operations, snapshots, `seen`, quarantine, helper process and undo of notes are reused | a second engine: new item kinds, merge rules, pruning, undo |
| Clocks | none inside, so **the clock guard cannot be bypassed** | clocks in hidden bytes; the server could not check them, and one computer set to 2035 would win every recolour, move and delete for years |
| Two devices erase, write, delete | tested: both erased ranges, the new stroke and the deletion survived on both sides [M] | to design |
| Who wins when two devices recolour the same stroke | not the later one, but always the same one | the later one |

The last line is the only real loss, and nobody will notice it. **Decision [P]: Yjs per surface.**

### 7.2 Where it fits in the existing contract

No new kind of record is needed. **A document is a `page`** whose open field `kind` gets the value `document`. It therefore has a title, subject, parent page, lesson links, trash, purge and `lastEditedAt` already.

| Point | Rule [P] |
|---|---|
| Content streams | `noteOp` and `noteSnapshot` get the field **`part`**, at most 64 characters; empty = the main part. It is part of **protocol 1** and of both unique keys, on the server and in the local database, **before the first release**. It cannot be added later: an app that ignored it would see the same device and number twice and believe its folder had been copied. Numbering, `seen`, snapshots and limits apply per page **and** part |
| Names of parts | `pdf:17` (page 17 of the file), `slide:<ID of the slide inside the file>` (its position if the ID is missing or double), `img`, `paper:<UUID>`, `ink:<UUID>` for an ink block in a note. Two offline devices choose the same name for the same page, because the file never changes |
| Order | the main part of a document holds three small maps: inserted pages, rotation, hidden pages. An inserted page names the **file page** it follows (or "start") and a sort key; ties by ID. File pages need no record and keep their order. An inserted page never follows another inserted one, so there are no circles |
| Older apps | every part names its engine: note text, **`yjs-doc`** for the main part of a document, `yjs-ink` for a surface; each with its own format number, checked before anything opens. Unknown or newer: this **part** is not opened and nothing is written ("Update Tabula to see this page"); the other parts stay usable. If it is the **main part** of a document, the whole document stays closed; otherwise an old editor would show an empty note and write into it. New blocks raise `block_schema`. `kind: document` needs **no** `schemaVersion` bump |
| Clocks | the only clock is that of the page row, checked by the server as today (SYNC_CONTRACT §4.3) |
| Edit against delete | writing on a page updates `lastEditedAt`, as typing does; the later action wins |
| Trash and purge | purge of a page removes **all its parts** and releases the file and pictures; the bytes go 30 days later by the existing rule. So a deleted 50 MB PDF does free its space |
| Ink block deleted from a note | its part stays, so undo and history can bring it back, until the page is purged. Copying the block copies the part under a new ID |
| Deleted strokes | disappear from the Yjs document; their bytes remain in old operations until those are pruned after the history period, exactly as deleted text |
| Packing | none of our own. The snapshot rules of SYNC_CONTRACT §6.2 stay untouched: two snapshots, pruning only when both cover an operation and the history period is over, switched off at first |
| Outside data | checked in the helper process against a list of allowed maps, sizes and number ranges before it is shown |

**One limit to know:** a surface over 8 MiB cannot be sent (about 12 times the full page above). At 6 MiB the app offers "Continue on a new page".

**The exact changes** to SYNC_CONTRACT and DATA_MODEL are written out in appendix A. To be reviewed **before** any code.

### 7.3 When the cloud space is full

Today's promise is that notes are never blocked. With ink inside the note machinery the promise can stay whole:

- **Handwriting and typed text always sync.** Only files count: PDFs, slides, pictures, recordings.
- **What the student sees** when a file does not fit: "Your cloud space is full. Your writing still syncs. *Atlas.pdf* stays on this computer, so on other devices your notes appear without its pages." Actions: Show largest files · Keep it here. On the other device the marks stand on empty pages of the right size with "This file is on your other computer".
- **What it costs us:** ink sits in the database, which costs $0.125 per GB and month against $0.0213 for files ([AI_AND_COSTS](../specs/AI_AND_COSTS.md)). A very full page takes about 0.8 MB there (operations plus two compressed snapshots), so 100 such pages cost about one cent a month per student. The plan's 3 MB of database per user is too low once handwriting exists and must be recalculated.
- **Against abuse:** a high ceiling, for example 1 GB of writing per account, with a warning long before it [P].

The other way, counting ink towards the space, would mean that handwriting stops syncing while typed notes go on. Not recommended; it is question 5 for the owner.

### 7.4 Whose cloud?

The owner wrote "saved into the device or cloud when that is setup on users side (or has ultra)". This can mean:

| Reading | What it is | Consequence |
|---|---|---|
| (a) Tabula's cloud for everyone who signs in | the present proposal: 500 MB each | $0.011 a month per full account |
| (b) Tabula's cloud, larger or only with Ultra | for example 500 MB, and 10 GB for Ultra | 10 GB: about $0.21 a month, **and up to $0.90 for each full download** above the included transfer ($0.09 per GB). Changes the locked plan benefits |
| (c) **the student's own cloud**, such as iCloud, Google Drive or OneDrive, and Tabula's cloud with Ultra | the mobile apps already sync through the owner's iCloud or Google Drive | no storage cost for us. Work: L for each service, with sign-in, limits and failures of each. The database itself must never lie in a synced folder ([SECURITY](../specs/SECURITY.md) §5); only finished files can |

**Recommendation [P]:** ask first. If (c) is meant: start with (a), and add "Keep large files in my own cloud" for one service later, files only. Writing and planner data stay on the existing sync.

The existing design for files fits in every case: named by SHA-256, private storage, resumable upload, 50 MB per file, larger ones stay on the computer, nothing uploaded without an account. A scanned textbook is easily 50–200 MB [U]. The sync state is shown on each document.

### 7.5 Also needed

- Extracted text and recognised handwriting are **derived**, per device, in the existing search index. A result opens the document at the page.
- The blocks `documentBlock` (a page ID) and `inkBlock` (a part ID) enter the schema **before the M1 freeze**, with an ID and a kind and nothing else.
- Workspace export carries the originals and all parts, plus an annotated PDF in `readable/`.

## 8. PDF

### 8.1 Showing PDFs

| | PDF.js 6.5 | PDFium through `pdfium-render` 0.9.8 | The system (Windows.Data.Pdf, PDFKit) |
|---|---|---|---|
| Licence | Apache-2.0 | PDFium: permissive; wrapper: MIT OR Apache-2.0 | part of the system |
| Windows x64, ARM64, macOS ARM64 | everywhere | ready builds, about 4 MB compressed each [V] ([builds](https://github.com/bblanchon/pdfium-binaries/releases)) | two different programs to write |
| Text selection, search, forms, outline | yes | data only; interface is ours | Windows: page pictures only, no annotation or text interface in this namespace [V] ([API](https://learn.microsoft.com/en-us/uwp/api/windows.data.pdf)); PDFKit: rich |
| Threads | parses in a worker | not thread-safe; one lock for all calls [V] ([README](https://github.com/ajrcarey/pdfium-render)) | – |
| Where hostile files are parsed | inside the browser's restricted renderer | in our helper process | in our process |

Others: `hayro` (Rust, MIT OR Apache-2.0) is promising, but its own page says hostile files can still exhaust time and memory [V] ([README](https://github.com/LaurenzV/hayro)). **MuPDF** is AGPL or commercial [V] ([licence](https://github.com/ArtifexSoftware/mupdf)): allowed in the desktop app, **not** in the later App Store apps, so do not build on it.

**Recommendation:** PDF.js, without its ready-made viewer, inside our own look. Its FAQ says the number of pages does not matter, page size does, and only visible pages should be drawn [V] ([FAQ](https://github.com/mozilla/pdf.js/wiki/Frequently-Asked-Questions)). A 500-page scan was **not** measured here. If it misses §13, PDFium draws page pictures and PDF.js keeps the text layer.

Tablets may use another PDF engine: our marks sit in page coordinates, so they stay in place.

### 8.2 Marks and export

- In the app: our overlay records only. Text highlight, underline, pen, highlighter, text box, image, note, signature as a saved ink stamp.
- **Export "looks the same everywhere":** everything drawn into the page content. Default.
- **Export "can still be edited":** standard PDF annotations with an appearance picture. The picture carries our variable width, which a plain list of points cannot [U]; for typed text the standard gives it precedence over the default look [V] ([ISO 32000-2, clause 12](https://pdf-issues.pdfa.org/32000-2-2020/clause12.html)).

| Library that writes | Licence | Note |
|---|---|---|
| `@cantoo/pdf-lib` 2.11 | MIT | maintained fork with encryption, incremental saving, form flattening [V] ([README](https://github.com/cantoo-scribe/pdf-lib)). **Recommended** |
| `pdf-lib` | MIT | no release since 2021 |
| `lopdf` | MIT | low level, Rust; fallback |
| PDFium | permissive | can create highlight, ink, free text and stamp annotations [V] ([header](https://pdfium.googlesource.com/pdfium/+/refs/heads/main/public/fpdf_annot.h)) |

PDF.js can also extract and insert pages (`extractPages`) and save its own annotations [V] ([source](https://github.com/mozilla/pdf.js/blob/master/src/display/api.js)); its ink editor would tie our marks to its model, so we do not use it.

Also in the first version: thumbnails, outline, rotate, blank pages between, search. Form filling and cryptographic signatures: later. A password-protected PDF asks for its password each time; the password is not stored. Exporting marks into it waits.

### 8.3 Security

PDF.js has twice let a hostile file run script in the page, most recently **CVE-2026-16633** (versions from 5.6.83, fixed in 6.2.108; it needs scripting on and no strict content policy) and CVE-2024-4367 [V] ([advisories](https://github.com/mozilla/pdf.js/security/advisories)). In our app such script could reach the app's commands. Rules [P]:

1. `enableScripting: false`, no `eval`, current version, update within days.
2. PDF.js runs in a **separate frame with its own origin and no app commands**, like the AI page frame. It receives bytes and returns pictures, text and positions.
3. The present content policy allows neither workers from `blob:` nor WebAssembly. Loosen it only for that frame.
4. Limits on size, page dimensions and time. Text for search or AI is untrusted text.

The helper process of ADR-0003 stays the place for native parsers (PDFium, if chosen). Microsoft documents memory limits through job objects [V] ([job objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)); macOS still needs the watchdog described there.

## 9. Handwriting recognition

| Option | Slovak, Czech | Notes |
|---|---|---|
| **Windows Ink recogniser** | **yes, both** [M] | see below |
| Apple `PKStrokeRecognizer` | [U]; ask `supportedLanguages` on a device | new in iOS, iPadOS and macOS 27; offline; reads a drawing, searches it, gives text for an index [V] ([Apple](https://developer.apple.com/documentation/pencilkit/pkstrokerecognizer)). We would build a drawing from our points |
| Apple Vision (pictures) | [U]; no list found | older systems |
| Google ML Kit digital ink | **yes, both** [V] ([models](https://developers.google.com/ml-kit/vision/digital-ink-recognition/base-models)) | Android and iOS, offline after a language download [V] ([overview](https://developers.google.com/ml-kit/vision/digital-ink-recognition)); closed source; not for desktop |
| Open models (TrOCR style, PERO) | no ready Slovak model found | training and licences to check; not now |
| Cloud | – | no by default: handwriting of pupils |

**Looks possible, not tested on handwriting.** From an ordinary process without any window, the system listed installed recognisers including *Slovak* and *Czech*. Strokes drawn by a script as the capitals M, Á, T, A were read as `MÁTA` by the Slovak recogniser and `MATA` by the English one [M]. This shows that the interface works offline, from a normal program, with diacritics. It says **nothing about quality on real handwriting**.

Limits: the recogniser comes with a Windows language feature for each language [V] ([Microsoft](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/features-on-demand-language-fod)); a PC without it returns nothing, so the app must say "Add Slovak handwriting in Windows settings". Whether every Windows edition and ARM64 offers it is [U].

**Plan [P].** First search in handwriting: the best few candidates of each word go to the index, never shown as fact. Then "convert to text" as a suggestion the student accepts. On macOS below 27: not available, said openly. Never promise accuracy before a test with real pupils' writing.

## 10. Word and other text documents to a native note

### 10.1 Converters

| Converter | Licence | Reads | Verdict |
|---|---|---|---|
| **Pandoc 3.15, WebAssembly build** | GPL-2.0-or-later. Together with the AGPL app allowed: "or later" permits version 3, which the AGPL lets us combine. **Not** in the later store apps: a closed app may not be combined with it, and App Store terms conflict with the GPL | `docx`, `odt`, `rtf`, `epub`, `html`, Markdown, `pptx` (text only) [V] ([manual](https://pandoc.org/MANUAL.html)). **Not `.doc`** (§10.3) | **recommended**, as a pack, if it wins stage 1 |
| mammoth 1.13 | BSD-2-Clause | `docx` | plan B: tidy HTML, active, but it has no equations; the request is open since 2016 [V] ([#83](https://github.com/mwilliamson/mammoth.js/issues/83)) |
| `office_oxide` 0.1.17 (Rust) | MIT OR Apache-2.0 | `docx`, `doc`, `pptx`, `ppt`, sheets | young; its tracker shows floating pictures dropped from `.doc` and bullets turned into numbers [V] ([#566](https://github.com/yfedoseev/office_oxide/issues/566), [#568](https://github.com/yfedoseev/office_oxide/issues/568)). Watch: its licence suits the tablets |
| `docx-rs`, `docx-rust` | MIT | `docx` structure | mapping would be ours |
| `docx4js` | no licence recognised by GitHub | `docx` | no |
| LibreOffice | not bundled: the Windows installer alone is 376 MB [M: size reported by its download server] ([download](https://www.libreoffice.org/download/download-libreoffice/)) | nearly all | use an installed copy as an optional second try |
| ONLYOFFICE `x2t`, WebAssembly build | AGPL-3.0: desktop only | many Office formats, in its source also the old ones | compare in stage 1 (§10.3) |
| antiword, catdoc | GPL-2.0 | old `.doc`, plain text | no: text only |

**Why Pandoc.** One tool covers `.docx`, `.odt`, `.rtf` and `.epub`, equations arrive as formulas instead of vanishing, and it returns a document tree, which we map to our blocks ourselves. The WebAssembly build has no network and no commands, and Pandoc's manual names it for untrusted input, together with a time limit [V]. The release file is 18.8 MB zipped [V] ([release](https://github.com/jgm/pandoc/releases)); unpacked it is about 64 MB, judged by the copy on Pandoc's own site. So it is a download like the dictionary packs, not part of the installer.

**Where it runs [P]:** in a worker inside the closed frame of §8.3. That needs no new WebAssembly runtime in our helper process, and ending the worker stops it at once. Its manual warns that some files take extreme time [V]; so 30 seconds and a memory ceiling of 1 GB. **Start time and memory are not measured** and belong to stage 1.

**What the licence asks of us:** offering the pack is distribution. Beside the download must stand the licence text, the notices and the exact source code or an offer of it.

**Why a test first.** Nothing was converted for this report. Open faults in the `.docx` reader matter for worksheets: text boxes inside table cells and some table cells are lost, old form checkboxes dropped [V] ([#12141](https://github.com/jgm/pandoc/issues/12141), [#12312](https://github.com/jgm/pandoc/issues/12312), [#11990](https://github.com/jgm/pandoc/issues/11990)). Test Pandoc against mammoth on 20 synthetic school files. If Pandoc loses more text, use mammoth for `.docx`, turn Word equations into LaTeX beforehand, and keep Pandoc for the rest.

### 10.2 What a Word file becomes [P]

| Word | Note | Loss |
|---|---|---|
| Headings, paragraphs, bold, italic, underline, strike, links | same | level 4 and below become 3; fonts, sizes, most colours dropped |
| Lists, nested | same | special numbering (1.a.i) simplified |
| Tables, merged cells | table | widths, shading; a table inside a table is taken apart |
| Images | image attachments | drawings and charts: a picture if the file has one, otherwise a visible placeholder |
| Equations | formula block or inline formula | rare constructs stay as text |
| Footnotes | numbered list at the end of the note | jump back |
| Text boxes | paragraphs after the place they stood | position |
| Tracked changes | final text | the history |
| Comments | not imported; counted | yes |
| Page breaks | divider | page layout |
| Columns, headers, footers, page numbers | text in one column; the rest dropped | yes |
| Macros, embedded programs | never read | yes |

**Telling the student.** A quiet line above the note: "Made from *Worksheet.docx*. 2 comments and 1 drawing were left out. **Show original**". The list comes from comparing counts in the file with counts in the note, so nothing is lost silently. The original always stays as an attachment. Import is one step in history and can be undone.

### 10.3 The answer for `.doc`, today

**No released converter that we would ship reads `.doc` well.** Pandoc's reader for it was written on 2026-12-25 and is only in the development version; the released 3.15 of 2026-12-16 has no such file [V] ([development source](https://github.com/jgm/pandoc/blob/main/src/Text/Pandoc/Readers/Doc.hs)). It calls itself alpha. The small Rust library `office_oxide` does read it, but loses pictures and confuses lists (§10.1).

| Order | Route that works now | Where |
|---|---|---|
| 1 | the system's own `textutil` turns `.doc` into `.docx`, then the normal import [V] ([manual](https://ss64.com/mac/textutil.html)) | macOS |
| 2 | an installed LibreOffice, after a click: "Convert with LibreOffice" | both, if present |
| 3 | "Open it in Word, save it as .docx, and add that file." The `.doc` stays in the subject and opens in the default program | everywhere |

**No cloud conversion.** Whichever route is used, the note says: "This was an old Word file. Please compare it with the original."

**To watch, in this order:** (a) the first Pandoc release that contains the reader; (b) ONLYOFFICE's converter `x2t` (AGPL-3.0, so desktop only), whose source turns `.doc` into `.docx`, `.ppt` into `.pptx` and `.xls` into `.xlsx` [V] ([source](https://github.com/ONLYOFFICE/core/blob/master/X2tConverter/src/ASCConverters.h)). A WebAssembly build is maintained for CryptPad, 16.7 MB zipped [V] ([releases](https://github.com/cryptpad/onlyoffice-x2t-wasm/releases)); whether these conversions work in that build is [U]. It joins the comparison of stage 1. (c) `office_oxide` (§10.1).

`.txt` and `.md` use the app's own import, `.html` too, through the strict paste cleaner.

**Security.** Conversion runs in a worker in the closed frame, native parsers in the helper process, never beside the app's commands. Limits [P]: 50 MB file, 256 MB unpacked, 4,096 entries, 30 seconds. No outside links or entities are followed. Output passes the same allow-list as pasted HTML. mammoth, too, asks for isolation and cleaning of its output [V] ([README](https://github.com/mwilliamson/mammoth.js#security)).

## 11. Exporting notes

| Format | Way | What changes | When |
|---|---|---|---|
| `.md` | GitHub flavour plus the rules already in [EDITOR](../specs/EDITOR.md) §7.2 | see there | M1, committed |
| `.txt` | from the same tree; `[ ]` for to-dos, formulas as LaTeX, tables with tabs | looks | M1 |
| `.html` | one file, images inside, no script, strict policy header, formulas as MathML | app-only blocks become readable text | M1–M2 |
| `.docx` | **`docx` 9.23 (MIT)**, module `docx/html`: turns HTML into a Word document incl. merged cells, checkboxes, footnotes, images and **real Word equations** from MathML or LaTeX [V] ([guide](https://docx.js.org/#/usage/html)) | callout becomes a tinted paragraph, toggle a heading | M2 |
| `.pdf` | system print dialog first; exact pages of ink and documents through the PDF writer of §8.2 | page breaks differ between Windows and macOS | M1–M2 |
| `.odt`, `.epub`, `.rtf` | Pandoc writes them, so nearly free **if** its pack is installed | as `.docx` | with the pack |
| `.vtt`, `.srt` | **only for transcripts of recorded lessons.** WebVTT is a format of timed captions [V] ([W3C](https://www.w3.org/TR/webvtt1/)); a note has no times. A transcript also exports as text and `.docx` | – | with recording |
| Ink pages | PDF (vector), PNG, SVG | – | first ink version |
| A subject or everything | the notebook and workspace export of [RECOVERY_AND_MIGRATION](../specs/RECOVERY_AND_MIGRATION.md) §6 stays the lossless way; add "as Word files" or "as PDF" later | – | later |

This may correct one assumption in EDITOR §7: the library now writes Word equations itself. But the code is **very new** (9.23.0 appeared on the day of this report, the sixth such version in 12 days), so test it before relying on it.

**Round trip `.docx` → note → `.docx`:** text, headings, lists, links, images, tables with merged cells and equations should survive [U until tested]. Fonts, page layout, comments, text box positions, callout kinds and links to tasks do not. The app must say "Export a copy", never "Save".

## 12. Slides

### 12.1 Options

| Route | Findings | Verdict |
|---|---|---|
| **`@silurus/ooxml` 0.92**, MIT, Rust parser plus canvas | masters, layouts, tables, most charts, saved SmartArt, equations as an extra, speaker notes, text selection, thumbnails, hidden slides; unpacking limits; draws to a canvas and puts nothing from the file into the page. Experimental add-ons for `.ppt` and `.odp` [V] ([README](https://github.com/yukiyokotani/office-open-xml-viewer)). **But:** project started 2026-04, code written by AI agents as its author states, one main account, 173 published versions in 8 months, and a README that says no application code was written by a person [V]. Newer and 3-D chart types show placeholders unless extra modules are loaded | **first candidate**, behind our own small interface |
| `@aiden0z/pptx-renderer` 1.4, Apache-2.0 | HTML and SVG, charts, SmartArt, tests against real PowerPoint pictures [V] ([README](https://github.com/aiden0z/pptx-renderer)) | second choice; compare on the same files |
| PPTXjs 2, MIT | rewrite, still alpha [V] ([README](https://github.com/meshesha/PPTXjs)) | no |
| `pptx-preview` 1.0.7 | ISC on npm, licence unclear on GitHub, last release 2025-10 | no |
| `@jvmr/pptx-to-html` 1.1.3 | MIT, small; exists on npm (found by the review) | no: too small |
| ONLYOFFICE `x2t`, WebAssembly | AGPL-3.0, desktop only; build changed 2026-12-18, 16.7 MB zipped [V] ([repository](https://github.com/cryptpad/onlyoffice-x2t-wasm)). Can it make a PDF from slides in that build? [U] | **compare in stage 1.** A PDF from every deck would let us reuse the PDF viewer, its text and its marks |
| `office2pdf` (Rust), Apache-2.0 | pptx to PDF; its table of supported pptx features lists no charts [V] ([README](https://github.com/developer0hye/office2pdf)) | watch: PDF output would fit us best |
| docMentis viewer | open wrapper around a closed engine [V] ([README](https://github.com/docMentis/docmentis-udoc-viewer)) | no |
| Installed LibreOffice | converts without a window (`--headless --convert-to pdf`) [V] ([help](https://help.libreoffice.org/latest/en-US/text/shared/guide/start_parameters.html)) | optional "Make a better copy", if found |
| Installed PowerPoint, controlled by us | Microsoft does not support Office automation from unattended programs [V] ([Microsoft](https://support.microsoft.com/en-us/topic/considerations-for-server-side-automation-of-office-48bcfe93-8a89-47f1-0bce-017433ad79e2)) | no; tell the student how to save as PDF |
| macOS Quick Look | shows Office and iWork files; the view can be embedded in a program [V] ([QuickLookUI](https://developer.apple.com/documentation/quicklookui), [QLPreviewView](https://developer.apple.com/documentation/quicklookui/qlpreviewview)). It is a native view above the page: no marks, no search, no notes | fallback for `.key` on macOS |
| Windows preview handlers | registered by other programs and hosted by a window [V] ([Microsoft](https://learn.microsoft.com/en-us/windows/win32/shell/preview-handlers)); present on the test PC for `.pptx` [M], not to be expected without Office [U] | no |

### 12.2 Recommendation

- `.pptx`: drawn in the closed frame of §8.3; slide strip, large slide, notes below, search in slide text and notes. A line "Shown without animations. Fonts may differ."
- `.ppt`, `.odp`: the add-ons, marked "simple preview". If one fails, the fallback card.
- `.key`: Quick Look on macOS; on Windows the fallback card. Google Slides: "Download as PDF or .pptx".
- **Fallback card:** name, size, "Open in PowerPoint" (the default program), "Save it as PDF and add that". The file stays an attachment.
- **The fallback card also appears** on a crash, after 20 seconds, and for a slide that stays empty although the file has content.
- **Updates of the library** are not taken automatically: one named reviewer, the 30 decks compared picture by picture, at most once a month, security fixes at once. A fixed version alone would mean no security fixes.
- **Writing on slides: yes, with the same ink as PDFs**, because a slide is a surface (part `slide:<ID>`). The drawing of a slide can shift with a new library version or other fonts, and marks would then point at the wrong place. So the device that **adds** the file also makes one fixed picture of every slide (or a PDF, if `x2t` proves able) and stores it with the document, together with the renderer version. Marks always lie on that picture, on every device. Two devices can never make two different pictures, because a file is added only once. If that device cannot make them (an error, or a later phone app), the first device that can does it; until then the slides can be viewed but not written on. The pictures are files and count towards the space: some megabytes for a deck.
- Quality test in stage 1: 30 synthetic decks with diacritics, charts, SmartArt, tables, equations, old fonts; judged beside PowerPoint. A published comparison gives a usable method, but it is **not independent**: it was made to show one renderer, whose source is closed, beating LibreOffice [V] ([bench](https://github.com/avadaniels-labs/pptx-render-bench)).

### 12.3 Other files

Spreadsheets, images, every other type, and "open in the default app": §19. Encrypted Office files are not shown; they get a clear message and stay as attachments.

## 13. Targets and accessibility

| Target [P] | Limit | Measured by |
|---|---|---|
| Pen to ink | §3.4 | camera |
| Time per move event | p95 < 4 ms, 1,600 strokes on the page | trace, recorded pen input played back |
| Turn to a prepared page | < 100 ms; sharp in < 300 ms | marks in the page, on the low-end reference PC |
| Zoom | no frame over 32 ms; sharp 200 ms after the end | trace |
| Open a 500-page scan | first page < 1.5 s | synthetic file |
| Extra memory with it open | < 300 MB, stable after 500 page turns | `scripts/perf.mjs` method |
| Stroke saved | < 100 ms after pen up, survives a kill | kill test |

**Accessibility.**
- WCAG 2.2 wants every path gesture to have a simple alternative unless the path is essential [V] ([WCAG 2.2](https://www.w3.org/TR/WCAG22/)). Writing is essential; lasso, erase and highlight are not. So: select objects with Tab and arrow keys, highlight from a text selection, delete and recolour from a menu.
- A canvas is silent to a screen reader. Each surface gets a real text layer (PDF text, text boxes) and a summary such as "Page 3, 41 strokes, handwriting recognised as …".
- **Ink in dark mode:** ink on our own paper has a **named colour with a light and a dark value**, both at least 3:1 against the paper. On a PDF or slide the page stays white and ink keeps its light value; "Dark page" is a choice of the student. Saber inverts notes and PDFs [V] ([README](https://github.com/saber-notes/saber)), but photos and coloured diagrams become wrong, so never by default.

## 14. Plan

Rough ranges in working weeks of **one** developer [P]. They are for ordering the work, not a promise; the proofs of stage 1 can change every line below them.

| Stage | Content | Weeks |
|---|---|---|
| **0. Before the M1 schema freeze** | `documentBlock`, `inkBlock`; page kind `document`; `part` in protocol 1 and in both unique keys, own gate for the main part, purge (appendix A), reviewed | 1–2 |
| **1. Proof** | pen test, web and native window (§3.4); `google/ink` trial (§4.3); 500-page scan in PDF.js; Pandoc, mammoth and `x2t` on 20 files; three slide routes on 30 decks | 3–5 |
| **2a. Files** | card, safe opening with a working copy, save a copy, all images, audio, video, web links, text and code files; GeoGebra, e-mail, fonts, contacts, 3D models and everything else kept and opened elsewhere (§19) | 2–4 |
| **2b. Documents** | PDF viewer, highlight, underline, text box, search, thumbnails, outline, autosave, flattened export. **No pen needed** | 5–7 |
| **2c. Calendar import** | `.ics` into Timetable and Exams, export (§20) | 3–4 |
| **3. Word, slides, tables** | `.docx` in, `.docx` and `.html` out; slide viewer; spreadsheet view; pack with `.odt`, `.rtf` and `.epub` as notes | 6–9 |
| **4. Handwriting** | pen, highlighter, both erasers, lasso, undo, papers, blank pages, ink block, palm rules, ink on PDFs, slides and images | 8–12, with route B 12–20 |
| **5. Sync** | files and ink across devices, visible state (with accounts, M3) | 3–5 |
| **6. Second wave of file kinds** | board and page photos as scans with text recognition; ZIP contents; Jupyter notebooks; e-book reader; e-mail view; import of Anki decks | 6–10 |
| **7. Later** | search in handwriting, convert to text, hold-to-shape, link to recordings, editable-annotation export, forms, macOS pressure | 8–14 |

Stages 0 to 5: about 31–48 weeks with route A, up to 56 with route B. All file kinds the owner wants are in stages 2a, 3 and 6; only their order is open.

**A first ink version is good only with** a passed §3.4, no lost strokes, working palm rules, both erasers, lasso, a highlighter that does not darken, reliable undo and autosave. Fewer pens is fine; a slow pen is not.

## 15. Questions for the owner

| # | Question | Recommendation | Cost |
|---|---|---|---|
| 1 | Which devices do you have, exactly: pen, computer, screen rate (60 or 120 Hz), Windows version; does the tablet have its own display; which iPad and Pencil? | lend one Windows pen computer for a day of tests | none; without one, a used pen laptop would be needed, price not researched |
| 2 | May a native Windows ink layer be built if the web view is too slow? | yes, only if the measurement says so | 4–8 weeks |
| 3 | **If the pen stays clearly worse than on an iPad, may Tabula ship documents without handwriting on Windows first?** | yes: documents are useful to everyone | none |
| 4 | **Whose cloud did you mean** (§7.4): Tabula's for everyone, more with Ultra, or the student's own cloud? | start with 500 MB for everyone signed in; tell us if the student's own cloud was meant | (b) $0.21 a month plus up to $0.90 per full download; (c) several weeks for each service |
| 5 | May a full cloud ever stop handwriting from syncing? | no: only files count, writing never does | about one cent a month per 100 very full pages |
| 6 | Word converter as a download of about 19 MB, under the GPL? | yes, offered at the first Word file | we must offer its licence, notices and source text beside it |
| 7 | Word import and export move from "later" into the plan? | yes: stage 3 | in stage 3 |
| 8 | Slides through a young, AI-written open library? | only if it wins the comparison of stage 1; fixed version, each update reviewed | upkeep |
| 9 | Keep the original Word file beside the note? | always | space |
| 10 | Dark mode: keep PDF pages white? | yes, with a "Dark page" switch | days |
| 11 | Handwriting to text in the first version? | no: search first, after a test with real writing | stage 7 |
| 12 | A file changed in Excel or PowerPoint: take the change back into Tabula? | yes, ask each time: "Keep the new version" (§19.3) | within 2a |
| 13 | Which files should Tabula ask about before opening? Default: only what the system would **run**: programs and installers (`.exe`, `.msi`, `.app`, `.pkg`, `.jar` …), scripts (`.bat`, `.ps1`, `.vbs`, `.js`, `.command` …) and shortcuts (`.lnk`, `.url`, `.webloc`). Everything else opens at once, also `.docm`, `.xlsm`, `.html`, `.svg` and `.py` | keep this default; the full list is in §19.3 and you can change it | SECURITY §5 is stricter today and must be changed |
| 14 | Do programs sync to the cloud like other files? | yes, within the size limit | none |
| 15 | Largest file | 2 GB on the computer, 50 MB in the cloud; more only with question 4 | with question 4 |
| 16 | Spreadsheet limits of 5,000 rows, 100 columns, 50 sheets? | yes, then "Open in the default app" | none |
| 17 | iPhone photos (HEIC) only where the system can read them? | yes; no decoder of our own because of security and patents | days |
| 18 | In which order should the second wave come (stage 6)? | scans with text recognition first, then ZIP, e-mail, notebooks, e-books, Anki | none |
| 19 | **Should the phone apps get the same calendar import** (exams, final exams, holidays, terms), so that one file gives the same result everywhere? | yes: write the rules in the shared core first, then desktop, then iPhone and Android | desktop in stage 2c; the phones are extra work in the mobile project, not estimated |

## 16. What cannot be promised

- Pen feel equal to an iPad, before the measurement.
- Pressure on macOS, or recognition on macOS older than 27.
- On a tablet: the same page as on the computer **and** the feel of Apple's or Android's own pen tools.
- Strokes that look exactly the same after a trip through PencilKit.
- That a Word file looks the same as a note, or comes back as the same file.
- That old `.doc` files can be converted at all on Windows without an office program.
- Slides identical to PowerPoint; `.key` on Windows at all.
- Spreadsheet values exactly as Excel shows them, above all in `.xls` and `.ods`; charts at all.
- HEIC photos or HEVC video on every Windows PC.
- That a kept file is free of viruses; Tabula does not check.
- Recognition quality for real Slovak and Czech handwriting.

## 17. Only real hardware can answer

1. Everything in §3.4, on 60 Hz and 120 Hz screens.
2. Whether WebView2 in a Tauri window really delegates the ink trail.
3. Palm rejection, barrel button and eraser for Surface Pen, a Wacom-type tablet and other makers' pens; hover; two screens with different scaling.
4. Windows on ARM: pen, WebView2, recogniser, PDFium.
5. macOS: Sidecar with Apple Pencil and a Wacom tablet; what WKWebView reports now.
6. Real point rates and page sizes, to correct §6.3.
7. Recognition on real pupils' handwriting, with consent, never in the public repository.
8. Battery and heat over a 45-minute lesson.

## 18. Method and gaps

Sources were read as plain text on 2026-12-30: official documentation, standards, repositories, release pages, issue trackers. Measured headless: feature detection in Edge 159, record sizes (synthetic strokes from a script), Yjs size and load time, and the Windows recogniser with scripted strokes. For §19 also: image, sound and video support reported by headless Edge, the installed picture decoders, `AssocIsDangerous`, and one drawn sentence through Windows text recognition. Not done: any test with a pen, in a window, on macOS or ARM64; any conversion of a Word file or slide deck; any spreadsheet, HEIC or media file; any PDF speed test; a legal check of licences. Not built: `google/ink`, `x2t`, Pandoc. Two help pages that refuse automatic access were read by another way; nothing from them is used in this report. After the independent review the following were corrected: `.doc` in Pandoc, the description of `google/ink`, the storage of ink, the decision rule of §3.4, and the facts marked in the review as wrong or incomplete. Package licences and dates come from npm, crates.io and GitHub on that day.

## 19. Any file in a subject: spreadsheets, images and the rest

Added on 2026-12-30 after the owner's second addition: view spreadsheets simply, open files in the default program, keep any file type, support all images, and suggest what else belongs in a subject.

### 19.1 Everything at a glance

"Keep" means: stored, listed, exported, backed up, with **Open in default app**, **Save a copy** and **Show in folder**. Every type has it; for programs and scripts Tabula asks once before opening (§19.3).

| Type | First version | With | Pack or built in | Size |
|---|---|---|---|---|
| PDF | view, search, write on it | PDF.js | built in | M–L |
| `.docx` | convert to a note, keep the original | Pandoc (plan B: mammoth) | pack, 19 MB zipped | M |
| `.odt`, `.rtf`, `.epub` | convert to a note, marked "please check" | Pandoc | same pack | S more |
| `.doc` | keep; convert only through macOS or an installed LibreOffice (§10.3) | the system | – | S |
| `.txt`, `.md`, `.html` | convert to a note | own import | built in | S |
| `.pptx` | view, notes, search, write on the stored slide pictures | `@silurus/ooxml` or the winner of stage 1 | built in, about 1 MB gzipped with its parser [V] ([sizes](https://ooxml.silurus.dev/bundle-size/)) | M |
| `.ppt`, `.odp` | simple preview | its add-ons, experimental | built in | S more |
| `.key` | macOS: Quick Look; Windows: keep | the system | – | S |
| `.xlsx`, `.xlsm`, `.xls`, `.xlsb`, `.ods` | view as plain tables, search, copy | `calamine` | built in | M |
| `.csv`, `.tsv` | the same | `csv`, `encoding_rs` | built in | S |
| PNG, JPEG, WebP, GIF, AVIF, BMP, SVG | view, write on it | the web view | built in | S |
| TIFF | the same | `image` | built in | S |
| HEIC | the same, if the computer can read it | the system | – | S–M |
| Audio (MP3, M4A, WAV, FLAC, Ogg) | play, speed | the web view | built in | S |
| Video (MP4 with H.264, WebM) | play | the web view | built in | S |
| `.ics` | **imported into the planner, not kept as a file** (§20) | `tabula-core` | built in | M |
| Web link | title, opens in the browser | – | built in | S |
| Text and code files | view with colours | the highlighter of the notes | built in | S |
| ZIP, Jupyter, e-books as books, e-mail, Anki | keep; own view in the second wave (stage 6) | §19.6 | built in | M each |
| Everything else | keep | – | – | S |

### 19.2 Spreadsheets

**Shown:** sheet tabs, values, merged cells, bold, alignment, rough column widths. Formulas show the result saved in the file and are never calculated. **Not shown:** charts, pivot tables, pictures, conditional formatting, comments, macros. One line says so: "Simple view. Charts and pictures are in the original."

| Reader | Licence | Facts | Verdict |
|---|---|---|---|
| **`calamine` 0.41** (Rust) | MIT | reads `xls`, `xlsx`, `xlsm`, `xlsb`, `ods`; read-only; merged cells; can read `xlsx` cell by cell. Styles and number formats **only for `xlsx`** [V] ([README](https://github.com/tafia/calamine)). One old memory fault, fixed in 0.17 ([GHSA-ppqp-78xx-3r38](https://github.com/advisories/GHSA-ppqp-78xx-3r38)). Its latest release still fixes crashes and huge allocations on damaged files [V] ([changelog](https://github.com/tafia/calamine/blob/master/Changelog.md)) | **recommended**, in the helper process |
| SheetJS community edition | Apache-2.0 | widest format support. The npm package stopped at 0.18.5 (2022) and has two advisories without a fix there; fixed versions (0.19.3, 0.20.2) come only from the maker's own server [V] ([install](https://docs.sheetjs.com/docs/getting-started/installation/nodejs), [CVE-2023-30533](https://cdn.sheetjs.com/advisories/CVE-2023-30533), [CVE-2024-22363](https://cdn.sheetjs.com/advisories/CVE-2024-22363)) | no: a package outside the registry escapes our automatic checks |
| ExcelJS | MIT | last change 2025-01 [V] ([repository](https://github.com/exceljs/exceljs)); does not list `.xls` or `.ods` [U] | no |
| `@silurus/ooxml` | MIT | also draws spreadsheets, with charts [V] | more than was asked, and one more dependence on a young library; a later option |

**Values as displayed.** For `.xlsx` the number format is known; `ssfmt` (MIT OR Apache-2.0) turns value and format into text [V] ([README](https://github.com/ketbra/ssfmt)). It is small and little known, so test it against our own list, with Slovak dates and decimal commas. For `.xls` and `.ods` the reader gives numbers and dates but not the format: `12.50 €` may appear as `12.5`. Marking this "Simple view" is honest; exact display is not promised.

**So that no file can freeze the app [P]:**

| Limit | Value | Then |
|---|---|---|
| File; unpacked size | 50 MB; 256 MB | card without view |
| Helper process | 512 MB memory, 10 s | "This table is too large to show here" |
| Sheets | first 50 | "Showing 50 of {n} sheets" |
| Rows, columns per sheet | first 5,000 and 100 | "Showing the first 5,000 rows. Open in the default app for the rest" |
| Text per cell; whole answer | 2,000 characters; 8 MB | cut with "…" |

- Read one sheet at a time and draw only the rows on screen, in a real HTML table with row and column numbers that a screen reader can follow. `.xls` and `.ods` load all sheets at once [V], so there the process limit is the real protection.
- Macros, outside links and data connections are never read or followed. A cell such as `=cmd|…` is only text on screen. Copying writes the plain text exactly as shown. XML entities are not expanded: check this with a hostile fixture.
- **Search:** cheap. The capped text goes into the existing index; a result opens sheet and cell. **Copy** of a selected block as tab-separated text or as a note table: S. Both in the first version.
- Spreadsheets cannot be written on with the pen: a table has no fixed page. "Save as PDF, then write on it" is the way.

### 19.3 Open in the default app

**The tool.** Tauri's opener plugin (2.7.3) opens a path with the system's default program (`open_path`), and shows a file in its folder (`reveal_item_in_dir`). Its page commands are limited by a list of allowed paths in the capability file [V] ([docs](https://v2.tauri.app/plugin/opener/)). Two facts from its source: the Rust functions check **no** scope, and the page command for "show in folder" has no scope check either [V] ([`commands.rs`](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/opener/src/commands.rs)). A sister plugin once had a critical hole in exactly this kind of check [V] ([GHSA-c9pr-q8gx-3mgp](https://github.com/advisories/GHSA-c9pr-q8gx-3mgp)).

**Therefore [P]:** the page gets **no** file permission from the plugin. It calls our own command `attachment_open(id)`. Rust looks the ID up in the current account, checks type and content, prepares the file and calls the plugin itself. A note can never name a path or program.

**Which file is opened.** Stored files are named by their hash, without an ending, so the original cannot be opened directly, and must not be: a program that saved into it would break the hash.

| Way | Effect | |
|---|---|---|
| Read-only copy | safe, but Excel then asks for a new name, and the student's work lands somewhere else | no |
| **Working copy** with the real name in a private folder; Tabula notices a change | the student edits and saves as usual. Back in Tabula: "*Budget.xlsx* was changed. **Keep the new version** · Discard" | **recommended** |

A kept version is a **new** attachment; the entry points to it and the old file remains for the history period. **If the student has written on the file**, the new version becomes a new entry beside the old one, because the marks belong to the old pages. Tabula compares when its window gets the focus and at start; no constant watching. Two devices that both keep a version give two entries, never a silent winner. A working copy that differs from the stored file is never deleted by itself; unchanged ones are removed at the next start. Signing out with "Remove this account's data" and changing the account clear all of them, after asking about unsaved changes.

**What opens.** The owner wants every file to open in its usual program, so every type does, without a warning: Office files with macros, web pages, SVG, Python and other source files, and types Tabula has never heard of. Office itself holds macros back in files marked as coming from the internet.

**The one exception: files that the system would run.** Tabula asks once for each file: "*setup.exe* is a program. Open it?" **Open** · **Show in folder** · Cancel.

| System | Types that are asked about [P] |
|---|---|
| Windows, programs and installers | `.exe .com .scr .pif .cpl .msi .msp .msix .msixbundle .appx .appxbundle .application .appref-ms .jar` |
| Windows, scripts | `.bat .cmd .ps1 .vbs .vbe .js .jse .wsf .wsh .hta .sct .reg .inf .msc` |
| Windows, shortcuts that start something | `.lnk .url .scf .library-ms .search-ms .settingcontent-ms .diagcab` |
| macOS | `.app .pkg .mpkg .command .tool .terminal .workflow .action .scpt .applescript .jar .webloc .inetloc`, and files without a known type that are marked executable |

- This list is a default the owner can change (question 13). Windows' own check `AssocIsDangerous` [V] ([Microsoft](https://learn.microsoft.com/en-us/windows/win32/api/shlwapi/nf-shlwapi-associsdangerous)) can only **add** to it for types not listed here; on the test PC it flagged `.exe`, `.js`, `.lnk` and `.iso` but not `.jar` or `.msix` [M]. Disk images are not asked about: opening one only shows its content.
- A Python file may run instead of opening in an editor, if the student's computer is set up that way. That is the student's own setting.
- [SECURITY](../specs/SECURITY.md) §5 today blocks macro documents and opens only known types. It must be changed to this rule.

**The "from the internet" mark.** Windows keeps it beside the file [V] ([Zone.Identifier](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fscc/6e3f7352-d11c-4d76-8c39-2516a9df36e8)), and Office then opens the file in Protected View [V] ([Microsoft](https://support.microsoft.com/en-us/office/what-is-protected-view-d6f09ac7-e6b9-4495-8e43-2bbcdbcb6653)). Copying bytes into our store loses it. So the record remembers "came with a mark" or "came by sync", and the working copy and every saved copy get it back. Windows' attachment service can set it and may run the virus scanner, which **can delete or change the file** [V] ([Microsoft](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-iattachmentexecute-save)); hence only on copies, never on the store. macOS has a quarantine property for the same purpose [V] ([Apple](https://developer.apple.com/documentation/foundation/urlresourcevalues/quarantineproperties)). Cost for the student: one click on "Enable Editing" in Office for synced files.

**Save a copy** (the "download" the owner means): the system's save dialog, opened by Rust. **Show in folder** shows the working copy, not the store.

### 19.4 Any file type

- **Storage:** as every attachment: by SHA-256, one stored copy, immutable. Reading is streamed; nothing is loaded whole into memory.
- **Card:** icon by type, name, size, date, sync state, the three actions. Names are shown without control or text-direction characters, and the real ending is always visible, so `photo_gpj.exe` tricks fail.
- **Type** comes from the content and the name; if they disagree, the stricter one counts.
- **Nothing is refused for its type.** Refused or held back: empty files (a hint), folders ("zip it, or add the files"), files over the limit.
- **Virus scanners** may remove a file from the store. Then the known "This file is missing" state appears with "Get it again". Tabula does not scan and does not claim to.
- **Programs** are kept, synced and exported like any other file, within the same size limits.
- **Export and backup:** the workspace export contains all files with their names in its index; `readable/` should get a folder per subject with the real names. Automatic backups must not copy gigabytes each time: list the files by hash and store each once.

| Limit [P] | Free | Pro | Ultra |
|---|---|---|---|
| Per file, this computer | 2 GB | 2 GB | 2 GB |
| Per file, cloud | 50 MB | 50 MB | 50 MB, or 200 MB in reading (b) |
| Cloud space (depends on §7.4) | 500 MB | 500 MB | 500 MB, or 10 GB in reading (b) |
| Storage cost when full, a month | $0.011 | $0.011 | $0.011, or $0.21 plus up to $0.90 for each full download |

This is the same plan question as number 4 in §15.

### 19.5 Images

| Format | WebView2 | macOS web view | Way |
|---|---|---|---|
| PNG, JPEG, WebP, GIF with motion, AVIF, BMP | yes [M], except that motion was not tried | yes [V] ([MDN](https://developer.mozilla.org/en-US/docs/Web/Media/Guides/Formats/Image_types)) | directly |
| SVG | yes | yes | only as an image element, never as part of the page. Browsers draw such images in a mode without script or outside files [V] ([SVG Integration](https://svgwg.org/specs/integration/)) |
| TIFF | **no** [M] | yes [V] | converted by `image` (MIT OR Apache-2.0), which reads it [V] ([README](https://github.com/image-rs/image)) |
| HEIC (iPhone) | **no** [M] | recent versions; the exact start differs between sources [U] | through the system, below |

**HEIC.** Windows reads it only with extensions from the Microsoft Store, and the HEVC part may be missing [V] ([Microsoft](https://learn.microsoft.com/en-us/windows/win32/wic/heif-codec)). The test PC lists a HEIF decoder [M]; no file was decoded. macOS can convert it itself [U until tried]. A decoder of our own is not advised: `libheif` is LGPL, kept alive by one person, with a batch of serious advisories in October 2026 [V] ([project](https://github.com/strukturag/libheif)); the Rust decoder `heic` is AGPL or commercial, so useless for the tablets; and HEVC is covered by patent licensing that needs legal advice [U]. **So:** ask the system; if it can, keep the original and also store and sync a JPEG for viewing. If not: "Windows can't read this iPhone photo yet", with how to add the extension or send it as JPEG.

**Handling [P].**
- Turn photos upright by their EXIF note; the `image` library can apply it. The original file stays as it is, on this computer.
- Location: removed from what is uploaded, as already specified, and from "Save a copy" unless the student keeps it. A cleaned file has another hash, so clean **before** the hash is taken and tell the student once.
- Large photos: the existing offer of a smaller copy. The view uses a preview of 2,560 px and a thumbnail of 400 px. Above 100 megapixels: card only.
- Viewer: fit, zoom, move, rotate, next and previous. Crop is stored as a setting and changes no file. **Writing:** every image is a surface; ink sits in image coordinates.

**"Scan" for whiteboards and paper.** Steps: find the four corners, straighten, raise contrast. macOS has a ready corner finder since 12 [V] ([Vision](https://developer.apple.com/documentation/vision/vndetectdocumentsegmentationrequest)); Windows has none that we found [U], so our own with `imageproc` (MIT), always with four corners the student can drag. First version: drag the corners by hand, S–M, works everywhere. Automatic corners later, M.

**Text in photos.** Windows has offline text recognition per installed language. This PC lists Slovak and Czech [M]. A clean printed Slovak sentence of 44 characters came back with one mistake in Slovak (`Ž` read as `Z`) and several when read as English [M]. Phone photos will be worse. Pictures over 10,000 px must be reduced [M]. macOS: Apple Vision, language list to be asked on a device [U]. Use it for **search only** in the first version; M. It never leaves the computer.

### 19.6 Other kinds, all wanted by the owner

Proposed here from experience with school work, not a survey; **the owner wants all of them** (2026-12-30). The cost decides the stage (§14), not whether. Cheap: up to 3 days; medium: 1–2 weeks; expensive: more.

| Item | Cost | Stage | What it does |
|---|---|---|---|
| Audio and voice memos | cheap | 2a | play, speed, position kept. M4A, MP3, WAV, FLAC and Ogg should play [M: the browser says so]; WMA and AMR open elsewhere |
| Video clips | cheap | 2a | play MP4 (H.264) and WebM. iPhone's HEVC and `.mov` were reported as not playable in headless Edge [M]: open in the default app |
| Web links | cheap | 2a | title typed or taken from the address. A preview picture only on request, because fetching tells the site who asks: stage 6 |
| Text and code files | cheap | 2a | view with colours, up to 1 MB |
| GeoGebra files | cheap | 2a | open in the default app. Not built in: GeoGebra is free only for non-commercial use [V] ([licence](https://www.geogebra.org/license)) |
| E-mail files | cheap; a view is medium | 2a; 6 | first kept and opened elsewhere; later sender, date, text and attachments, without pictures from the net |
| Fonts, contacts, 3D models | cheap | 2a | kept and opened elsewhere; a view of 3D models would be expensive and is not planned |
| E-books (EPUB) | cheap as a note; a reader is medium | 3; 6 | through the converter pack; later as a book |
| Photos of a board or page as scans with text recognition | medium | 6 | §19.5: corners by hand, then automatic; text for search only. A scan from the phone: macOS through Continuity Camera [V] ([Apple](https://developer.apple.com/documentation/appkit/supporting-continuity-camera-in-your-mac-app)); on Windows it waits for the Tabula phone apps |
| ZIP archives | medium | 6 | list, take out single files; never unpack all by itself; check paths, number and size |
| Jupyter notebooks | medium | 6 | view only, never run; saved output is untrusted and needs the closed frame |
| Anki decks | medium | 6 | an **import into flashcards**, decided with [FLASHCARDS](../specs/FLASHCARDS.md) |

Calendar files are the exception: §20.

### 19.7 In short

Build one card, one safe "open" command and one storage path first: they make **every** file useful within about two weeks [P]. Then add views in this order: images, PDF, spreadsheets, slides.

## 20. Calendar import (`.ics`) into the planner

The owner, 2026-12-30: calendar files are not kept in a subject. Timetable and Exams get a button; Tabula reads the file and turns it into the right items. The formal description of the format is [RFC 5545](https://www.rfc-editor.org/rfc/rfc5545).

### 20.1 What the phone apps already do

Read in the owner's mobile repository (`Packages/TimetableCore/Sources/TimetableCore/Import/`: `ICSImport`, `ICSExpansion`, `ICSTimetable`, `ICSLink`; the Android port has the same files).

**Important: the phones import lessons only.** They do not make exams, holidays from all-day events, or terms. `ImportReconciliation` in the same folder belongs to the photo import and has nothing to do with calendars or duplicates.

| Topic | Mobile behaviour |
|---|---|
| Text | UTF-8, with or without BOM; wrong bytes are replaced. Folded lines are joined on **bytes**, because a fold may cut a letter. Escapes are resolved. CRLF and plain line ends |
| Fields read | `UID`, `SUMMARY`, `LOCATION`, `STATUS`, `SEQUENCE`, `DTSTART`, `DTEND`, `DURATION`, `RRULE`, `RDATE`, `EXDATE`, `RECURRENCE-ID`, calendar name. **Not** the description, so no teacher |
| Repetition | `DAILY` and `WEEKLY` with `INTERVAL`, `COUNT`, `UNTIL`, `BYDAY`, `WKST`. Anything else (monthly, yearly, `BYMONTH`, `EXRULE`, "this and following"): **only the first date**, with a notice |
| Changes | a replaced date takes the place of the original, newest `SEQUENCE` wins; cancelled ones are left out |
| Time zones | IANA names, usual Windows names, the file's own hint; UTC; times without zone are taken as they are. Other zones are converted, with a notice. Unknown zone: taken as it is, with a notice |
| All-day events, events past midnight, unreadable ones | left out and **counted** |
| Period | one year back to two years ahead; the rest is cut, with a notice |
| Lesson type | words such as "(Lecture)" or "cvičenie" are taken out of the title |
| Pattern | same subject, type, room, weekday and time = one lesson with a date range. Strictly alternating weeks (at least three dates) = week A/B, by ISO week number or by every second week, whichever needs fewer lessons. Days on which all expected lessons are missing = "No school". Other gaps split the range |
| Promise | the imported timetable shows **exactly** the dates of the file, nothing more or less; tested with random files |
| Review | name, number of lessons, notices; then **Add as new** or **Replace** the active timetable. No choice of single lessons, no search for duplicates. Nothing is saved before |
| Errors | too large · not a calendar · damaged (never half a timetable) · no lessons |
| Limits | 5 MB, 200,000 lines, 20,000 dates, 1,000,000 steps of work, 8 levels of nesting; then the limits of the share format: 2,000 lessons, 200 subjects, 200 breaks |

### 20.2 Two layers [P]

| | Layer 1: lessons | Layer 2: exams, final exams, holidays, terms |
|---|---|---|
| Origin | the mobile rules, unchanged | **new**; no app has it yet |
| Where | `tabula-core`, original code | `tabula-core` too, as a separate module of **shared rules**, not in the desktop app, so that the phones can adopt it |
| Proof | with layer 2 switched off, the result must **equal** the Swift core: timetable, notices, errors, inferred breaks | its own reference files in all 13 languages; later they become the phones' tests too |
| Data | – | no schema change: the exam kinds (`final`, `oral`, …) and break kinds already exist in the shared model |

Only the dialog, the ticks and the undo belong to the desktop app.

**Layer 2 looks at each event first and proposes:**

| In the file | Proposed as | Rule |
|---|---|---|
| Repeating event, or the same lesson on **two** or more dates | lesson | layer 1, as on the phone |
| Single timed event with an exam word (skúška, písomka, zkouška, exam, Klausur …) | exam: title, date, start, end, room; subject by matching the name | kind "final" for štátnica, maturita, final exam and the like |
| All-day event with an exam word | exam without a time | |
| All-day event with a holiday word (prázdniny, sviatok, holiday …) | break: holiday, vacation or no school | several days stay one entry |
| All-day range called "skúškové obdobie", "exam period" | break of the kind exam period | |
| All-day range of four weeks or more called "term" or "semester" | term | |
| Single timed event without such a word | lesson on that one date, as on the phone; opened from **Exams**: offered as an exam, not ticked | |
| Everything else | "Left out", with the reason | the student can still choose a kind |

**Three rules so that the layers do not disturb each other.** Layer 1 invents a "No school" break for days on which every expected lesson is missing. Without these rules, layer 2 would clash with that.

| # | Danger | Rule | Example |
|---|---|---|---|
| 1 | **Two breaks for the same days** | A break named in the file replaces the invented one on every day they share. Only days the named one does not cover keep "No school" | Mathematics every weekday, none from 23 December to 8 January; the file also has "Vianočné prázdniny", 23 December to 6 January. Layer 1 finds "No school" for 23 December to 8 January. Result: "Vianočné prázdniny" to 6 January, and "No school" for 7 and 8 January only |
| 2 | **"No school" on the day of an exam** | Layer 1 is told the dates of all timed events that layer 2 set aside. On such a day something takes place, so it never becomes "No school". The missing lesson splits its date range, as any other gap | Physics every Tuesday 9:00. On Tuesday 19 January there is only "Skúška z fyziky", 10:00. Result: an exam on 19 January, Physics up to 12 January and again from 26 January, **no** break |
| 3 | **A holiday hides real lessons** | A proposed break or exam period that covers a day with lessons **in the same file** is not ticked and says "This would hide 6 lessons". If the student ticks it, that is respected | "Skúškové obdobie", 4 January to 12 February, while Chemistry has lessons on six Mondays in it. Result: Chemistry stays visible; the exam period is offered, not ticked |

- **The promise is checked again after layer 2:** with everything ticked by default, lessons and exams together show exactly the timed dates of the file. This is a property test with random files, as on the phone.
- If the student turns a proposed exam back into a lesson, or the reverse, both layers run again.
- **Words only propose.** "Test engineering" may be a subject, so nothing is saved without the student.
- **Teacher:** the phones do not read it. Tabula reads the description **only** for the line its own export writes ("Teacher: …", in one of the 13 languages). This is part of layer 2.
- **Duplicates:** an exam with the same subject, title and date, a break or term with the same range, or a timetable that shows the same dates is marked "Already in Tabula" and not ticked. If only time or room differ: "Changed: 9:00 → 10:00", with **Update** or **Keep mine**. Titles are compared without case and accents. An exam whose **title** was changed at school arrives as a new one.
- **One edit:** everything confirmed is written in one transaction, after an automatic backup, and becomes **one** entry in the undo list. DATA_MODEL §6 says the list is "emptied by an import"; that means restoring a backup. The text needs that clarification (appendix A).

**For the owner to decide:** should the phones get layer 2 as well? Until they do, the same file gives lessons, exams and holidays on the computer, but only lessons on the phone; synced data is the same everywhere, only the import differs. **Recommendation: yes, shared rules first,** then desktop, then iPhone and Android.

### 20.3 The interface, in words

Drawings follow and go to the owner before building.

- **Timetable:** the "+" tile in the page head opens a menu: *New lesson*, *Import calendar file…*. An empty timetable shows the import as a visible second button.
- **Exams:** **New ▾** gets *Import calendar file…*; the empty list shows it as a button too.
- **Drag and drop** of an `.ics` file onto either view: a frame with "Drop to read this calendar". Dropped onto a **subject**: "Calendar files go into your timetable. Read it now?" It is not stored there.
- The keyboard and the command palette reach the same command.

| State of the dialog | Content |
|---|---|
| Reading | file name, progress after half a second, Cancel |
| Cannot be read | one of the four reasons in plain words, *Choose another file* |
| Review | groups with counts: Lessons (as a small week, A/B marked), Exams, Holidays, Terms, Already in Tabula, Left out. A tick, the kind and the subject can be changed for each entry. At the top: "Add as a new timetable" or "Replace *Autumn 2026*"; exams and holidays go into the chosen one. Notices stand above ("Times were changed from London time") |
| Nothing new | "Everything in this file is already in Tabula." |
| Writing | cannot be cancelled; well under a second |
| Done | "12 lessons, 3 exams and 2 holidays added. 4 left out." **Undo** · *Show what was left out* |
| Undone | "Import taken back." Entries changed since keep the newer change, as with every undo |

**This is a one-time copy.** The dialog says that later changes at the school do not arrive by themselves. A calendar **link** exists on the phones (HTTPS only, no name or password in it, never logged or stored); the desktop should follow with the same rules, after files.

### 20.4 Export

The phones export the **timetable** as `.ics`: one event for each lesson date, with room, teacher, cancelled lessons and stable IDs; at most 366 days. **Exams are not exported there.** The desktop needs the same timetable export (already required, ASSESSMENT P-159), equal byte for byte to the reference files. Exams as calendar events are a small addition [P], best made on all apps together.

### 20.5 Safety and proof

- **An `.ics` file is hostile until proven otherwise.** All mobile limits apply, above all the limit on **work**, because a short file can describe millions of dates. No link, picture or attachment in it is ever fetched. Time zones come from the data built into the app, never from rules in the file.
- **Where:** pure code in `tabula-core`, no clock and no files; reading happens in Rust on a background thread. The format is simple text with hard limits, so no helper process is needed, unlike PDFs or Office files.
- **Tests:** the five reference calendars and the damaged files copied from the mobile project (`tests/fixtures/mobile-golden/ics*`) must give the same timetables; random calendars through `tools/core-compare` (it does not cover calendars yet and must be extended) against the Swift core; the "exactly these dates" property; a fuzz test for the reader; fixtures for daylight saving, week 53 and Slovak letters cut by a fold. `tools/merge-vectors` compares the merging of records and is not needed here.
- Layer 2 has no model to compare with. Its reference files must contain at least the three examples of §20.2, each in Slovak, Czech and English, plus the property test after layer 2.

**Effort [P]:** layer 1 with comparison 1–1.5 weeks, layer 2 one week, dialog and drag and drop one week, export half a week.

## Appendix A. Proposed text for the specifications

Text only; **neither file has been changed.** It must be reviewed, and be in place before the first release that syncs, because an app that does not know `part` would see the same number twice and take the data folder for a copy.

### A.1 SYNC_CONTRACT

| Place | Proposed text |
|---|---|
| §2, `note_ops` | after `page_id`: `part text not null default '' check (length(part) <= 64),  -- '' = main part of the page`. The comment of `device_seq` becomes "1, 2, 3 … per page, **part** and device". The key becomes `unique (user_id, page_id, part, device_id, device_seq)` |
| §2, `note_snapshots` | add `part`, same type and default, after `page_id` |
| §6, opening | replace "One page = one CRDT document" by: "One page has one or more **parts**. Each part is one CRDT document of the CRDT engine (ADR-0001). The part `''` is the main part: the text of a note, or the page order of a document. Everything this section says about the operations and snapshots of a page — numbers, `seen`, readiness, coverage, pruning, limits — applies to **each part by itself**. `seen` never names another part." |
| §6.1 and §6.2, examples | add `"part": ""` after `pageId`. "`part` is a required field of **protocol 1**; a request without it is refused with `invalid_payload`." |
| §6.1, table | "`deviceSeq` already used by another `opId`" becomes "`deviceSeq` already used **in this part** by another `opId`". When a device ID changes, the unsent operations of **all** parts of the page are renumbered, each part by itself |
| §6.1, new line | "Names of parts: `''`, `pdf:<n>`, `slide:<id>`, `img`, `paper:<UUID>`, `ink:<UUID>`. The server checks only length and that the name has no control characters. A client keeps, syncs, backs up and exports parts whose name it does not know, and does not show them." |
| §6.3, first point | replace by: "`engine` names what a part contains: the note text (ADR-0001), `yjs-doc` for the main part of a document, `yjs-ink` for a surface. `engineFormat` and `blockSchema` count for each engine by itself. **A part with an unknown `engine`, or a number newer than the app understands, on any of its operations or snapshots, is not opened for editing and nothing is written to it. The other parts of the page stay usable.** If it is the main part, the whole page is read-only: a note is shown by the read-only view, a document says 'Update Tabula to open this document'. Checked before an editor or surface exists." |
| §5, page purge | "It deletes operations and snapshots **of all parts**, releases the page's attachments …". A device that still holds unsent operations of **any** part saves the full page, all parts included, as "Recovered: …" |
| §11, kinds | new attachment kind `slidePictures`: fixed pictures of the slides of a document, with the renderer version. Made by the device that adds the file; if it cannot, by the first device that can. Until then the slides can be viewed, not written on. If two arrive, the row with the smaller ID counts |
| §13, fixtures | two parts with the same device and number; an unknown part; a newer ink part beside a readable main part; an unknown engine in the main part; purge with unsent ink |

### A.2 DATA_MODEL

| Place | Proposed text |
|---|---|
| §3.1, `kind` | "open: `note`, `daily`, `template`, **`document`**". A document is a page whose main part has the engine `yjs-doc` |
| §3.1, new optional fields | `documentKind` (open: `pdf`, `slides`, `images`, `notebook`), `sourceAttachmentID` (the untouched original). New optional fields and a new value of an open vocabulary: **no** `schemaVersion` bump (§1) |
| §3.1, `lastEditedAt` | "written with the first content edit of a session **in any part**, …" |
| §3.6, note operation | add `part` after `pageID`; "`deviceSeq` (1, 2, 3 … per page, **part** and device)"; `seen` names numbers of the same part. The same field in the note snapshot |
| §3.6, new paragraph | "**Main part of a document** (`yjs-doc`), three maps: `inserted` (ID → `after`: name of a file page or `start`; `sort`: fractional index; `source`), `rotation` (part → 0, 90, 180, 270), `hidden` (part → true). Reading order: file pages by number; after each, the pages inserted there by `sort`, then ID. An inserted page never names another inserted page." |
| §3.6, new paragraph | "**Surface** (`yjs-ink`), maps `strokes`, `props`, `erased`, `objects`, `info`", with the table of this report's §6.2 |
| §3.9 | "Delete the block of an ink surface: nothing is tombstoned; the part stays until the page is purged. Copying the block copies the part under a new ID." |
| §6, `note_ops` and `note_snapshots` (local) | add `part` TEXT NOT NULL DEFAULT `''`; the unique key becomes (`page_id`, **`part`**, `device_id`, `device_seq`) |
| §6, undo | replace "emptied by an import or a restore" by "emptied when a **backup** is restored or merged. A calendar import is an ordinary edit: one entry, and it can be undone" |
| §7, versions | `block_schema` counts the note editor only; `yjs-doc` and `yjs-ink` have their own numbers |
