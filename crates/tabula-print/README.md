# tabula-print

Prints what a web view shows with `print` media: through the system's print dialog, or as a PDF without any dialog.
What is on the paper is decided by the page (`apps/desktop/src/lib/formats/print.ts`).

| | Dialog | PDF without a dialog |
|---|---|---|
| Windows | `ICoreWebView2_16::ShowPrintUI`, the system's dialog | `ICoreWebView2_16::PrintToPdfStream` |
| macOS, **not tried: there is no Mac in the project yet** | `NSPrintOperation` of the `WKWebView` | none: `createPDF` makes one endless page of the screen; the student chooses "Save as PDF" in the dialog |

It also filters the web view's own right-click menu (`filter_menus`, the rule in `menu.rs`), because this is the one crate
that may hold `unsafe` calls into it. Windows: `ICoreWebView2_11::add_ContextMenuRequested`. macOS: nothing is filtered.
