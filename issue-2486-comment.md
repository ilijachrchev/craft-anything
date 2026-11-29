I looked for the code to build the first piece of this on, and `main` (3e008ca8) doesn't have an app explorer yet. What it has is scripted:

- `runtime_ui_read` reads a running app's UI tree (Windows UI Automation, macOS accessibility).
- `runtime_ui_walkthrough_record` runs the steps the caller lists (`{action, element}`) and records the tree before and after.
- `web_walkthrough_record` and `runtime_walkthrough_record` (console runs in `rebuild/kinds/runs.rs`) also take fixed steps.

Nothing picks the next control to press, keeps a queue of screens, or decides whether a screen was seen before. So "don't explore the same dialog twice" and "don't press the button that froze it again" have nothing to plug into. Building the explorer first is a design decision, so I'm proposing one here and not opening a PR.

**Proposal**

1. **An explorer tool**, `runtime_ui_explore` in `engine/src/tools/apple_runtime.rs` (Windows and macOS, Deep mode only, `EXECUTES_FOREIGN_CODE`). It loops: read the tree, pick an unpressed control, press it with one walkthrough step, read again, and close or go back when a new window opened. It stops at a press budget and a time budget.
2. **A stable screen identity**, decided on structure rather than text. Use a hash of the window's role and class plus the ordered `(depth, role, identifier)` of its controls. Leave out titles, values, positions and sizes, so a date picker opened from two screens hashes the same, and a list with different rows still counts as the same dialog. Each control gets a key `(screen_id, role, identifier or index path)`.
3. **A typed, versioned explore state** (`explore.json`, `version: 1`) that one run reads at the start and saves after every press, through `platform::fs::write_atomic`:
   - `screens: {screen_id: {first_reached_from, explored: bool}}`
   - `controls: {control_key: {outcome: opened(screen_id) | no_change | froze | closed_app | not_supported, build}}`
   - `build`: the target's identity (file hash for a program, version for a package)

   On the same build, an explored screen reached again is recorded as "same dialog as on <screen>" and not explored again. A control whose outcome is `froze` isn't pressed again, unless the build changed or the person asks to retry known ones.
4. **Write as it goes.** Saving after every press also covers the "one stuck spot loses the whole run" case. Today a walkthrough step that hangs ends the whole tool call in a timeout `ToolError`, which loses the trees and the step results it had. In the explorer, each press would be its own short helper call with its own deadline. A timeout then becomes that control's `froze` outcome, and the run goes on or ends with what it already has.

**Later, as separate roadmap lines**

- Modules: one explore per main screen, run in sequence, each with its own short report. Uncertain spots go first, so a stuck module costs only that module.
- A shared question pool across modules: the same `explore.json`, read and written by each module in turn.
- Retest only what changed: compare against `build`, and keep the old outcomes beside the new ones when the build differs.

If this shape works for maintainers (where the tool lives, and the identity rule in point 2), I'll take points 1 to 3 as the first PR, with stand-in screens in the tests (no real program).
