# tabula-helper

Work that may hang, overflow the stack or eat all memory runs in a **second process of the same program**. This crate starts it, gives every answer a budget, and ends it. It knows nothing about the work itself: the spell-check worker uses it (EDITOR §2.2), and the checking helper for outside note operations (KI-23, ADR-0003) is meant to.

| Side | What there is |
|---|---|
| App | `Program` (path and arguments), `Helper::start`, `greet`, `send`, `take` and `reply` with a `Budget`, `Killer` to end it from another thread |
| Helper | `child::begin` (no crash dialogs, the greeting), `child::read`, `child::reply` |

Rules:

- **A limit counts work, not time.** `Limit::work` is processor time of the helper; `Limit::clock` is the outer bound, for one that sleeps. One `Budget` covers a whole answer. On a busy computer a healthy helper waits for its turn; counting by the clock killed such helpers in the trial.
- The limits of the system hold before the first request is sent. On Windows a job object caps the memory, forbids further processes, and ends the helper together with the app, however the app ends.
- The helper ends by itself when its input closes.
- Frames carry their length in front (32 bits) and are bounded on both sides.
- One request at a time: ask, then read the whole answer. After a `Fault` the helper is of no use; drop it.
- What a failure means is the caller's business. Spell-check leaves a word unmarked; a note operation must be refused.

**Only Windows is complete.** Elsewhere there is no memory cap and no processor time: `Limit::clock` alone counts. Never compiled or tried on macOS.
