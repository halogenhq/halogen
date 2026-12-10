# The renderer against UI SDK's documented way (2026-12-10)

- **Status:** findings for P68. The fixes are proposed as P68 tasks; the UI/UX audit's lane owns that spec and folds them in.
- **Trigger:** the maintainer asked for the official UI SDK agent skill to be installed and applied from now on, and for a lane that checks everything in the renderer that touches UI SDK against it: "check fully everything related to see if it's standard yet".
- **Sources read in full:**
  - The `ui-sdk` skill that `@ui-sdk/core@0.1.0-beta.24` ships, `node_modules/@ui-sdk/core/skills/ui-sdk/` (installed in this change as `.agents/skills/ui-sdk`): `SKILL.md`, `references/build-interface.md`, `create-component.md`, `patterns.md`, `testing.md`, `styles.md`, `report-a-bug.md`, and `agent-ready.md` for what D53 defers.
  - The installed React docs, `node_modules/@ui-sdk/react/docs/`: `llms.txt`, `styling-and-animation.md`, `installation.md`, and the component pages each finding cites (`trigger-menu.md`, `number-input.md`, `password-input.md`, `file-input.md`, `progress.md`, `tabs.md`, `tree.md`, `date-picker.md`, `combobox.md`, `select.md`, `command.md`).
  - shadcn's own skill rules for the ui-sdk base, `skills/shadcn/rules/ui-sdk.md` in shadcn-ui/ui, which the registry files follow.
  - The release notes of `@ui-sdk/core` and `@ui-sdk/react` 0.1.0-beta.25 (2026-12-10), and the state of every upstream issue the renderer or P58 names.
- **Method:** `packages/react/src` and `packages/core/src` on `main` (`3613b751`), searched for every direct `@ui-sdk/*` import, every hand-written `role`, key handler, `aria-activedescendant`, live region, positioning and native control outside `components/ui`, then each hit read against the skill's table of components ("Don't hand-roll what we ship") and its rules. `npx shadcn@4.24.1 add <every ui file> --dry-run` reports all 39 registry files identical. A throwaway Vitest probe in jsdom (deleted after) read the attributes UI SDK writes. No renderer code changes in this lane: wave U is refactoring `packages/react`.
- **Not covered here:** how The Forge looks. The UI/UX audit (`roadmap/research/ui-ux-audit-2026-12-10.md`, draft `roadmap/phases/p68-ui-ux-polish.md`) owns the visual checks and the P68 tasks T68.1–T68.9. "Against the UI/UX audit" below pairs each finding with the audit's issues that share its cause or its file, and names the audit's UI SDK findings that this report doesn't repeat.

## What already follows the documented way

- **Registry output.** `components.json` selects `ui-sdk-nova`, every `components/ui/*.tsx` file is what the pinned shadcn 4.24.1 writes (`ui:check`), and composition happens at the callers (D45).
- **Entries and API.** Every import is from a component entry or `@ui-sdk/react/primitive`, `@ui-sdk/core`, `@ui-sdk/core/number`, `@ui-sdk/core/image`, `@ui-sdk/core/shortcuts` or `@ui-sdk/core/testing`. Nothing imports `@ui-sdk/core/internal/*` or `dist/*.js`.
- **Composition.** No `asChild`, `nativeButton`, provider, portal or `indeterminate` prop outside the registry; `render` changes elements; Select carries `placeholder` and `items`; sliders pass arrays.
- **Behaviours taken from UI SDK:** the command palette (`Command`, `useAsyncOptions`), shortcuts (`@ui-sdk/react/shortcuts`, `matchesShortcut`), toasts (`createToaster` and `ToastRegion`), date, time, colour, tree, OTP and cropping on their entries, reordering on `createReorder`, and every announcement through `announce` and `prepareAnnouncements`.
- **Versions.** `@ui-sdk/core` and `@ui-sdk/react` are pinned to the same exact beta, which the linked skill follows through `skills-lock.json` (see "Version and upgrade path").
- **Tests.** `vitest.setup.ts` sets `__UI_SDK_STRICT__` and the testing guide's jsdom stubs, and compositions run `checkPattern` (combobox, dialog, disclosure, tabs).

## Findings

Severity: **High** breaks what a person sees or can do; **Medium** reimplements what UI SDK ships, or misses its documented contract, with a cost a person or a later phase pays; **Low** a divergence with little effect today.

### U1. `data-selected:` never matches the attribute UI SDK writes (High)

- **Where:**
  - `packages/react/src/components/filters/filter-select.tsx:33` and `:35`: `in-data-selected:border-primary in-data-selected:bg-primary` and `in-data-selected:block` on `CheckboxMark`, the checkbox of a multiple filter's option;
  - `packages/react/src/components/filters/date-filter.tsx:153`: `data-selected:bg-inset data-selected:font-medium` on a `DatePickerPreset`;
  - `packages/react/src/components/fields/tree-select.tsx:128`: `data-selected:bg-accent` on `TreeItemLabel`;
  - `packages/react/src/components/fields/color-picker.tsx:109`: `data-selected:ring-2` on a swatch.
- **What the sources say:** shadcn's `skills/shadcn/rules/ui-sdk.md`, "Data Attributes": "UI SDK's boolean state attributes are empty strings, like `data-selected=""`. shadcn's `data-selected:` variant only matches `data-selected="true"`, so it misses them. Use the bracket form." UI SDK's `docs/components/tree.md`: "`data-selected`: Present while the item is selected"; `date-picker.md`: "presets expose `data-selected`".
- **What Halogen does:** shadcn's `tailwind.css` defines `@custom-variant data-selected { &:where([data-selected="true"]) }`, and the built `crates/halogen-react/dist/app.css` holds `:where(:where([data-selected=true])) .in-data-selected\:bg-primary`. The probe rendered a selected `TreeItem`, `SelectItem` and `DatePickerPreset`: each carries `data-selected=""`. So a multiple filter's options never show their check, and the chosen preset, tree row and swatch never look chosen, though `aria-selected` and `aria-pressed` are right for screen readers.
- **Fix:** write `data-[selected]:` and `in-data-[selected]:`, as `halogen-frontend` already asks ("Boolean data states test presence, never `=true`"). Add `data-selected:` to the `git grep` that `tree:check` runs over `src` outside `components/ui`, so the variant can't come back. Assert each state in a test that reads the computed class, or in the visual baselines with a selection open.

### U2. Two mention pickers rebuild UI SDK's Trigger Menu (High)

- **Where:**
  - `packages/react/src/components/discussions/discussion-composer.tsx:104-126` (arrow keys, Enter, Tab and Escape by hand) and `:147-180` (a `<ul role="listbox">` placed `absolute bottom-full` with `z-10`);
  - `packages/react/src/components/fields/rich-editor/suggestions.tsx:41-60` (the same keys in TipTap's `onKeyDown`), `:126-134` (`aria-controls` and `aria-activedescendant` set on the editor by hand) and `:136-150` (a position measured with `getBoundingClientRect` and written as an inline style, with right to left worked out from `getComputedStyle`).
- **What the sources say:** `SKILL.md`: "Before you write any `role=` attribute, look for the component in the table in references/build-interface.md. A `div` with `role="listbox"` … next to an installed ui-sdk package is almost always a bug." `build-interface.md` maps "Mention or tag with @, / or # while typing" to Trigger Menu. `docs/components/trigger-menu.md` takes a loader for server results ("Loading Items": "called with the query and an `AbortSignal` once typing pauses"), and its `editor` prop is for "editors without a part of their own, like Tiptap", through a `TextEditorAdapter` (`textBefore`, `selection`, `rectAt`, `replace`, `subscribe`, `composing`, `tokens`).
- **What Halogen does:** both lists draw outside the top layer, so an ancestor's `overflow` clips them, and neither reopens with Control+Space or says counts and loading through a status (Trigger Menu's `TriggerMenuStatus`). The composer also handles no input method's composition, forgets an Escape so typing on reopens the list, and inserts outside the textarea's undo history. The rich editor gets those three from TipTap's suggestion plugin and ProseMirror: the plugin remembers a dismissed range, ProseMirror holds keys during composition, and the mention goes in as an editor transaction that Cmd/Ctrl+Z undoes. The composer's keys have no test (`discussion.test.tsx` covers sending, not picking).
- **Fix:** the composer renders `TriggerMenu` with an `@` trigger whose `items` is `searchMentionUsers` as a loader, `textFieldAdapter` on the registry `Textarea`, `TriggerMenuStatus` with catalog words, and `TriggerMenuEmpty`. The rich editor gets a TipTap `TextEditorAdapter` beside its extensions, with mentions and merge tags as triggers whose `replace` inserts the mention node (`tokens: true`), and `suggestions.tsx` goes (D36). Tests press the keys and assert the inserted text; a real-browser E2E step checks placement in the sheet and the editor. If the adapter can't express a TipTap node, that is a genuine gap: record it in P68 and ask on vercel-labs/ui.

### U3. The file field rebuilds File Input's drop, paste and picking (Medium)

- **Where:** `packages/react/src/components/fields/file-upload.tsx:427-447` (`onDrop`, `onPaste`, `onDragOver` on a `div`) and `:470` (a hidden `<input type="file">` opened by a button); the editors' attachments do the same with their own hidden inputs (`fields/markdown-editor.tsx:229`, `fields/rich-editor/index.tsx:373`).
- **What the sources say:** `build-interface.md`: "Choose, drop or paste files → File Input". `docs/components/file-input.md`: "Choose, drop, or paste files, validate them, and submit them with a form … Uploading them to a server is up to your app", with `FileInputDropzone`, accepted types, limits, "Page-Wide Drop", "Announcements" and validation reasons.
- **What Halogen does:** limits, accepted types and the announcement of what was taken or refused are Halogen's own code, and the dropzone is a plain `div` with no state attributes or keyboard entry beyond the browse button.
- **Fix:** draw the field on File Input (`FileInput`, `FileInputDropzone`, its validation for `acceptedFileTypes`, `maxSize` and `maxFiles`), keeping core's upload queue and tokens for the server side, which File Input leaves to the app. The editors' attachments use File Input's "Opening from Anywhere" controller instead of a hidden input. What File Input can't express (the stored files' list with server URLs, for instance) is recorded as a gap with its decision, as D54 asks.

### U4. The number input is a spinbutton by hand beside UI SDK's Number Input (Medium)

- **Where:** `packages/react/src/components/fields/text-input.tsx:93-118`: `role: 'spinbutton'`, `aria-valuenow/min/max`, and Up and Down through `stepFromKey` and `stepBy` from `@ui-sdk/core/number`.
- **What the sources say:** `build-interface.md`: "Enter a number → Number Input (for money, `step={0.01}`: a step of 1 rounds the cents)". `docs/components/number-input.md` formats and parses by `locale` and `format` (currency, percent, unit), steps by keyboard, buttons, wheel and label scrub, and commits on Enter or blur.
- **What Halogen does:** core's `number-input` entry reads locale separators, keeps an unreadable text for the server to refuse, and keeps large integers exact as digit strings. Number Input clamps and snaps on commit and holds a JavaScript number, so two of those rules may not fit.
- **Fix:** decide it in P68, as D54 asks of a gap: take Number Input where its value model fits (a `step`, `min` and `max` field with a locale `format`), and record what it can't do (exact integers past 2^53, the server's validation of an unreadable value) with an ask on vercel-labs/ui; keep `stepBy` only for what Number Input can't carry, with the reason in the spec.

### U5. Password reveal is a button by hand beside Password Input (Low)

- **Where:** `packages/react/src/components/fields/text-input.tsx:62-63`, `:79` (switching `type` on `revealed`) and its toggle button in the input group.
- **What the sources say:** `build-interface.md`: "Enter a password → Password Input". `docs/components/password-input.md`: "`PasswordInputToggle` renders the button that shows and hides it … and is a `type="button"`, so pressing Enter in the input still submits the form"; `agent-ready.md`: "Password, card and one-time-code fields are already secret."
- **Fix:** draw a revealable password on `PasswordInput`, `PasswordInputControl` and `PasswordInputToggle`, with the catalog's label on the toggle. It also marks the field secret for the agent bridge after v1 at no cost.

### U6. Table rows hand-roll a roving tab index (Medium)

- **Where:** `packages/react/src/hooks/use-row-navigation.ts:56-100`: `tabIndex` by index, `setActive`, `next.focus()`, Home and End, and `Math.min(active, count - 1)` as the only recovery when rows go.
- **What the sources say:** `create-component.md`, "Use the blocks, don't rewrite them": "`createRovingFocus` for one tab stop and arrow keys … `createFocusRecovery`". "Parts that leave. When the focused part is removed or moves out, where does focus go? Use `createFocusRecovery`." beta.25 adds `reveal` to `createRovingFocus` for rows that render later, such as an infinite list's.
- **What Halogen does:** a deleted, moved or reloaded row loses the focus to the page, rows are keyed by position (`data-row-index`), and the behaviour has no `@ui-sdk/core/testing` coverage.
- **Fix:** a `rows` primitive in a core entry on `createRovingFocus` (keyed by the record's key, not its index) and `createFocusRecovery`, rendered by `data-table-body`; `matchesShortcut` stays for `x`. Tests with `mount`, `checkDirection` and the break-it check of `testing.md`.

### U7. The wizard's steps are tab stops with `disabled` (Medium)

- **Where:** `packages/react/src/components/layouts/wizard.tsx:112-125`: a plain `<button>` per step, each a tab stop, `disabled={position > reached}`.
- **What the sources say:** `patterns.md`, "Stepper": "A stepper is a list of buttons with one tab stop, and the current step has `aria-current="step"`. … A step a person can't go to yet is `aria-disabled`." `create-component.md`: "A button that can't act right now should be `aria-disabled`, not `disabled`, if it may hold focus at the time. `disabled` drops focus to the page."
- **Fix:** the steps as one roving group (`createRovingFocus`), `aria-disabled` on unreached steps, `aria-current="step"` kept, tested with `mount` for both arrow directions and exactly one tabbable step.

### U8. Core's `sortable` primitive misses parts of the primitive contract (Medium)

- **Where:** `packages/core/src/sortable.ts:43-89` and its test, `sortable.test.ts`.
- **What the sources say (`create-component.md`):**
  - "Each part's role goes on its slot (`role: "option"`), never in `attrs`. TypeScript then requires what the role needs … or `{ none: "why" }`."
  - "Expose state as ARIA and `data-*` attributes, never inline styles."
  - "End the definition with `agent: { actions: [...] }`."
  - "Write it from `createParts` … Write your own part with `usePart` only when it renders something of its own."
  - `testing.md`: "A primitive: `mount` with `keys` … then `checkPattern`, `checkServer` and `checkDirection`", and "Break it on purpose … The mutation check there is not optional for a new component."
- **What Halogen does:** the `handle` slot declares no role (`:75`), writes `style: 'touch-action:none'` in `attrs` (`:80`), which lands as a style attribute under P46's `style-src-attr`; there is no `agent` key; `fields/sortable.tsx` renders every part through `usePart`; and the core test covers only `sortableMessage` and `inOrder`. The keys are tested only through the repeater, builder and tags tests.
- **Fix:** `role: "button"` with `press` on the handle, `touch-action` as the renderer's `touch-none` class, `agent: { actions: [] }` for now (D53 defers the bridge, the key costs nothing), parts from `createParts`, and `sortable.test.ts` with `mount`, `checkServer`, `checkDirection` and a recorded mutation count. beta.25's `step` option on `createReorder` is the documented way to animate a drop, if P68 wants one.

### U9. A menu in a button group regressed with the registry's file (Medium, to verify in a browser)

- **Where:** `packages/react/src/components/ui/button-group.tsx:13` (`*:focus-visible:relative *:focus-visible:z-10`) and `:18` (`[&>[data-slot]:not(:has(~[data-slot]))]:rounded-e-lg!`), used by `components/actions/action-group-menu.tsx:80-91`, which puts a section's menu inside the group.
- **What the sources say:** P58's Gaps decided to fix shadcn-ui/ui#13019 ("an open menu inside the group loses its anchoring on keyboard focus and takes the last part's radius") in the vendored file until the registry fixed it. #13019 is still open. Commit `776918d73` regenerated every primitive as the registry ships it, which dropped that fix, and D45 now forbids editing the file.
- **What Halogen does:** the trailing menu's content renders in place as the group's last `[data-slot]` child, so both rules reach it again.
- **Fix:** confirm in a browser with a `buttonGroup` action group whose last item is a section. If it reproduces, compose around it at the caller (the menu's content in a `container` outside the group, which UI SDK documents for popups), since D45 rules out the vendored fix; record the choice in P68 beside #13019.

### U10. Progress bars by hand, with state in an inline width (Low)

- **Where:** `packages/react/src/components/action-progress.tsx:58-72` (`role="progressbar"`, a width written as `style`, and its own `aria-live` span) and `packages/react/src/components/fields/file-upload.tsx:309-320`.
- **What the sources say:** `build-interface.md`: "Progress of a task → Progress". `SKILL.md`: "Style from state … Never inline styles for state." `docs/components/progress.md`: `ProgressLabel`, `ProgressValue`, `ProgressTrack`, `ProgressIndicator`.
- **Fix:** both on `@ui-sdk/react/progress` with the catalog's value text, and the queued action's changes announced through `announce` rather than a live span.

### U11. The discussion sheet is a bare UI SDK dialog with `z-50` (Low)

- **Where:** `packages/react/src/components/discussions/discussion-sheet.tsx:14` and `:186` (`DialogContent` from `@ui-sdk/react/dialog`, positioned as a side sheet with `fixed inset-0 z-50`); `components/fields/date-time-picker.tsx:275` (`z-50` on popup content).
- **What the sources say:** shadcn's `rules/ui-sdk.md`: "An ancestor's `overflow-hidden` doesn't clip a popup, and `z-index` doesn't order it. Don't add `z-50` to fix stacking." `halogen-frontend`: direct UI SDK imports are "for absent wrapper parts"; the registry has `ui/sheet.tsx`.
- **Fix:** the registry's `Sheet` with `side="end"`, or `ResponsiveDialog` if it should be a bottom sheet on a phone; drop both `z-50`.

### U12. List tabs wire their panel by hand (Low)

- **Where:** `packages/react/src/components/data-table-tabs.tsx:36-41` (an `id` and `aria-controls` written over `TabsTrigger`'s own) and `packages/react/src/components/data-table.tsx:1704` (a `<div role="tabpanel">` outside `Tabs`).
- **What the sources say:** `docs/components/tabs.md`, "Query String": "Use the URL as the source of the selected value … pass it as the controlled value. Write changes through your router." Its Composition puts each `TabsPanel` inside `Tabs`, which wires the ids.
- **Fix:** one `TabsPanel value={tab}` around the list inside a `Tabs` root that both the lazy tab list and the list share, so UI SDK writes the references; no generated ids by hand.

### U13. The Markdown editor's text box and shortcuts are native (Low)

- **Where:** `packages/react/src/components/fields/markdown-editor.tsx:196` (a bare `<textarea>`) and `:152-158` (Cmd or Ctrl with a letter matched by `event.key`).
- **What the sources say:** `agent-ready.md`: "a bare `<input>`, `<textarea>` or `<select>` … use `Input`, `Textarea`"; the shortcuts entry matches `mod` per platform.
- **Fix:** the registry `Textarea`, and `matchesShortcut(event, 'mod+b')` for the tools, so Ctrl on a Mac doesn't bold.

### U14. Lists that change are keyed by index (Low)

- **Where:** `packages/react/src/components/filters/query-builder.tsx:132`, `:140`, `:196`; `components/fields/key-value.tsx:50`; `components/actions/action-group-menu.tsx:84`; `components/fields/rich-editor/toolbar.tsx:165`.
- **What the sources say:** `SKILL.md`: "Key lists by value or id, never by index." `create-component.md`: "Key collection parts by a string `value` or `id` prop, never an index."
- **Fix:** a stable key per rule, row and group (core's rule ids, the key-value row's own id, the group's label or position-independent name). Static schema lists that never reorder can stay.

### U15. The stylesheet declares the layer rather than importing `layer.css` (Low)

- **Where:** `packages/react/src/css/app.css:1` (`@layer ui-sdk;`).
- **What the sources say:** `docs/styling-and-animation.md`: "Import `@ui-sdk/core/layer.css` at the top of your global stylesheet … Where a build can't import CSS from a package, `@layer ui-sdk;` as the first line sets the same order." shadcn's rule writes the bare line. `layer.css` also holds the right-to-left mirror for `[data-mirror]` icons and the slider thumb's sign.
- **Fix:** `@import "@ui-sdk/core/layer.css";` as the first line, which Halogen's Vite and the host theme's Tailwind CLI both resolve, so those rules hold from the first paint; or keep the line and say why in `halogen-frontend`. No CSP change: it is a static stylesheet.

### U16. The test setup lacks two stubs and real key sequences (Low)

- **Where:** `packages/react/vitest.setup.ts`, and the renderer's tests, which fire events with Testing Library's `fireEvent`.
- **What the sources say:** `testing.md`, "jsdom": the stubs include `document.elementFromPoint = () => null` and `document.elementsFromPoint = () => []`; its setup installs `@testing-library/user-event`.
- **Fix:** add the two stubs; use `user-event` where a test presses a sequence of keys, as for U2, U6 and U7.

## Decided deviations

These differ from the skill on purpose, and the skill pages say so:

- **Agent-ready.** The skill ends every path with `agent-ready.md` and asks for the agent test on every interface. D53 and D54 put the agent bridge after v1, and `bundle:check` refuses `data-agent-` in the bundle. Until then the parts of that checklist that cost nothing stay in force: every control named, UI SDK parts rather than bare native controls (U5, U13), and state through change callbacks.
- **Pagination.** UI SDK's Pagination numbers pages from a `pageCount` that simple and cursor paginators lack; P58 decided the panel's own controls.
- **The searchable tenant menu** is a popover of links and buttons, not a Menu, since a menu's pointer focus takes the text field's input (`halogen-frontend`).
- **Comments.** The skill's comment rule and `AGENTS.md`'s code style agree: a comment says a non-obvious why.

## Version and upgrade path

- **Pinned:** `@ui-sdk/core` and `@ui-sdk/react` `0.1.0-beta.24`, exact, in `packages/react/package.json`; shadcn's CLI `4.24.1`, the latest, in `ui:check`.
- **Behind by one:** `0.1.0-beta.25` shipped on 2026-12-10. What it changes for Halogen:
  - 267ec0f: "A punctuation shortcut held with Option or Shift, like `"alt+,"` on a Mac or `"shift+."`, now matches by physical key". This is vercel-labs/ui#1974, so the boot refusal in `crates/halogen/src/action/key_binding.rs` (`:96`, `:124`, `:237`), the demo's `boot_check.rs`, the comment in `hooks/use-key-bindings.test.tsx:142` and `halogen-components`' line on it go once the keyboard tests pass on beta.25.
  - vercel-labs/ui#1916 (Select's closed content) and #1893 (nested popovers in a `container`) are closed in it; P58's Gaps still lists them as open.
  - 48900d3: triggers rendered as something other than a button press on Enter and Space themselves, "If you handled Enter or Space yourself on a non-button part with a `press`, remove it … otherwise it presses twice." Check the renderer's own handlers (`use-row-navigation.ts` for one) on upgrade.
  - 92e72b4: `announce`'s regions empty seven seconds after a message, which the setup's per-test removal of `[data-ui-sdk-announcer]` already tolerates.
  - c5672f8 (`initialFocus` and `finalFocus` on Select's content), 551f0d4 (`reveal` for roving focus, U6), e8f7407 and d35771f (Trigger Menu's `onHighlight`, `index` and `maxVisible`, U2), 57c49f9 (a control's own `aria-label` names it inside a Field).
- **The skill follows the package.** `.agents/skills/ui-sdk` is linked from `node_modules/@ui-sdk/core/skills/ui-sdk` by `skills sync`, and `skills-lock.json` records the package version. Bumping `@ui-sdk/core` and running `npm install` relinks it and rewrites the lock; in CI, `npm ci`'s `prepare` runs the sync with a frozen lock and fails when the lock wasn't committed with the bump.
- **The registry check isn't hermetic.** `ui:check` compares the files with what shadcn's registry serves today, not with what 4.24.1 shipped, so a registry change upstream fails `npm run check` with no change in the repository. That is how D45 wants it (the registry is the source); the upgrade procedure should say that such a failure means "regenerate and review", not "revert".

## Upstream

**Bugs Halogen works around, and where they stand on 2026-12-10:**

| Issue | State | Halogen's side |
|---|---|---|
| vercel-labs/ui#1974, punctuation shortcuts with Alt or Shift | Closed, fixed in beta.25 | Boot refusal; goes with the upgrade |
| vercel-labs/ui#1981, `maxSelected` on Select | Open | `fields/select.tsx` disables the other options at `maxItems`; stays |
| vercel-labs/ui#1916, #1893 | Closed, in beta.25 | Nothing left in code; P58's Gaps text is stale |
| shadcn-ui/ui#13019, ButtonGroup and an open menu | Open | The vendored fix went with `776918d73` (U9) |

**Open shadcn-ui/ui bugs in registry files Halogen ships unedited,** each to check against The Forge in P68 and to cross-reference with the UI/UX audit: #13062 (ButtonGroup: a Select placed last loses its rounded corners), #13012 (Sidebar: menu button tooltips stay visible while expanded), #13072 (Combobox: the chevron stays beside the clear button), #13066 (Toast: a toast shown into an empty stack drops before it slides in), #13015 (popup content lags its trigger while scrolling), #13061 (Tooltip: a quick click flashes it at full opacity).

**Not yet reported,** for the maintainer to file after the search the skill's `report-a-bug.md` asks for (none found on 2026-12-10):

- **shadcn-ui/ui, ui-sdk Command: `CommandItem` carries classes for attributes UI SDK never sets.** `ui/command.tsx` (registry output) styles `data-selected:bg-muted`, `data-selected:*:[svg]:text-foreground` and `group-data-[checked=true]/command-item:opacity-100`, and `CommandShortcut` `group-data-selected/command-item:text-foreground`; UI SDK's `docs/components/command.md` documents `data-highlighted` for the active command and no `data-selected` or `data-checked`, and shadcn's own `data-selected` variant matches only `"true"`. Minimal reproduction: `npx shadcn@latest add command` in a `--base ui-sdk` project, render `<Command><CommandList><CommandItem>One</CommandItem></CommandList></Command>`, arrow to the item and read its attributes: `data-highlighted=""`, no `data-selected`, so those classes never apply. Effect today: none visible, since `data-highlighted` carries the same look; the dead classes and the check icon that never shows are the issue.
- **Possibly vercel-labs/ui, Trigger Menu with Tiptap:** only if U2's adapter hits a limit, with the adapter and a one-file test as its reproduction.

## Against the UI/UX audit

The audit found symptoms in a browser; this report reads the code against UI SDK's docs. Where both touch one file, the P68 task that owns the file should take both, so one change fixes the cause and the symptom:

| Finding | The audit's issues | Their P68 task | How they meet |
|---|---|---|---|
| U3, File Input | UX-020 (a single-file upload that holds a file has no input and its label targets nothing), UX-030, UX-071 | T68.4 | In a Field, File Input's trigger "becomes the field's control, and pressing the label opens the picker" (`docs/components/file-input.md:361`); with the trigger kept for a field that holds a file, moving onto it fixes UX-020's dead label and gives a way to replace the file |
| U7, the wizard's steps | UX-010 (a failed Next leaves focus on Next) | T68.4 | Both change `layouts/wizard.tsx`: one roving group of steps with `aria-disabled`, and focus to the step's first invalid field |
| U6, row navigation | UX-008 (the focused row's ring hides behind pinned cells) | T68.5 | Both change how a row takes focus and shows it, in `hooks/use-row-navigation.ts` and `data-table-row.tsx`; doing them in one change spares a second pass over the row's focus styles |
| U9, a menu in a button group | UX-036 (a row action group's last button keeps a square corner, because its tooltip renders in place and matches `:last-child`) | T68.5 | The same registry rule, `ui/button-group.tsx`'s child selectors, catches popup content rendered in place; the caller-side composition for #13019 and UX-036's fix are one change |
| U1, selected states | none recorded | T68.1 and T68.5, by file | The audit didn't record it; `filters/filter-select.tsx`'s checkbox never shows checked, and `date-filter.tsx`'s preset is T68.1's file, so the fix lands with whichever task touches each file first |
| U2, U4, U5, U8, U10–U16 | none | – | Code-level only, so they go to P68 as their own tasks below |

The audit also records UI SDK departures of its own, which this report doesn't repeat: UX-001 (a dialog's form inside the page's form, `docs/components/dialog.md`), UX-012 (parent rules that reach open popups, `docs/popups.md:7`), UX-017 (stepped times as a Select rather than Time Input's locale clock), UX-018 (the range's ends without names or placeholders), UX-034 (the link popover's form pattern), UX-057 (the sheet's English "Close") and UX-060 (`initialFocus` on the shortcut sheet).

## Proposed P68 tasks

| Task | What | Findings |
|---|---|---|
| A | Upgrade `@ui-sdk/core` and `@ui-sdk/react` to beta.25 through `halogen-frontend`'s procedure (the skill and `skills-lock.json` follow), lift #1974's boot refusal with its keyboard tests, and update P58's Gaps for #1916, #1893 and #1974 | Version |
| B | Selected states: `data-[selected]:` everywhere, a `tree:check` pattern against `data-selected:` outside `components/ui`, and a test per state | U1 |
| C | Mentions on Trigger Menu: the discussion composer through `textFieldAdapter`, the rich editor through a TipTap adapter; `suggestions.tsx` goes | U2 |
| D | Form controls on their UI SDK components: File Input for the file field and the editors' attachments, Password Input, Progress, and a decision on Number Input with its gap recorded | U3, U4, U5, U10 |
| E | Keyboard primitives on core blocks: table rows on `createRovingFocus` and `createFocusRecovery`, the wizard's steps as one roving group with `aria-disabled`, and `sortable` completed (roles, no inline style, `agent` key, `createParts`, `mount`, `checkServer`, `checkDirection`, mutation count) | U6, U7, U8 |
| F | Composition clean-up: the discussion sheet on the registry `Sheet`, no `z-50`, list tabs through `TabsPanel`, the Markdown editor's `Textarea` and `matchesShortcut`, stable keys in changing lists, `layer.css` | U11–U15 |
| G | Upstream: verify U9 in a browser and compose around #13019 at the caller; check the six open shadcn ui-sdk bugs against The Forge; offer the Command report above | U9, Upstream |
| H | Tests: the two missing jsdom stubs and `user-event` for the new keyboard tests | U16 |
