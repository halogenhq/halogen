---
name: halogen-frontend
description: Works on Halogen's React renderer in packages/react — Inertia v3 pages, forms and live fields, the primitives of shadcn's ui-sdk base on UI SDK (@ui-sdk/react, @ui-sdk/core) and UI SDK's docs, toasts, command palette and keyboard shortcuts, TanStack Table v9 server-driven tables, the Precision tokens and the stylesheet that host themes import, the Content Security Policy, icons, messages and dates, the panel bundle built into crates/halogen/dist with its budgets and checks, the @halogenhq/react library for host code, UI SDK upgrades, and the dev loop. Use when editing anything under packages/react or crates/halogen/dist.
---

# Halogen's frontend (packages/react)

`packages/react` is the package `@halogenhq/react`. It renders the JSON schema that the Rust builders emit, and it builds three things:

- the panel's bundle in `crates/halogen/dist`, which the `halogen` crate embeds and serves;
- the library that a host's asset modules import: the layout, the table, the form renderer and its store, hooks, the registry and the UI primitives;
- the stylesheet that a host's theme imports and compiles with its own components.

Halogen has no `resources/js` of its own, which is what the vendored `inertia-frontend` skill describes. Where the two disagree, this skill wins.

## Stack

| Concern | Library |
|---|---|
| Pages and visits | React 19 and `@inertiajs/react` 3.x |
| Build | Stock Vite 8 on Rolldown, Tailwind 4 through `@tailwindcss/vite` |
| Primitives | shadcn's `ui-sdk` base in the `ui-sdk-nova` style (shadcn CLI `4.24.1`), on Vercel's UI SDK: `@ui-sdk/react` and `@ui-sdk/core`, both at exactly `0.1.0-beta.24` (D54) |
| Tables | `@tanstack/react-table`, at exactly `9.3.1` |
| Icons, editor, charts | lucide, Tiptap, and Recharts under shadcn's `chart.tsx` (D18) |
| Fonts | Inter and JetBrains Mono, self-hosted from Fontsource |
| Tests and budgets | Vitest in jsdom, axe-core, culori for the tokens' contrast, size-limit |

Node is 24 (`.node-version`). Four rules hold the stack together:

- **UI SDK is the only base.** Every primitive comes from it. Never add another headless library, a second toast, command or shortcut library, or a wrapper that keeps another library's API alive. Where UI SDK lacks something, write the gap and its decision in the phase spec and file it on vercel-labs/ui, and never fall back to another library. `npm run check` refuses the libraries it replaced (see [Checks](#checks)).
- **UI SDK is a beta, pinned exactly.** Both packages carry the same version with no caret, since a caret on a prerelease takes the next beta. Upgrade them only as [Upgrading UI SDK](#upgrading-ui-sdk) says.
- **One TanStack Store.** Never add `@tanstack/react-store` or `@tanstack/store` as a direct dependency: a second copy silently stops the table's updates (TanStack issue #6677).
- **No React Compiler.** TanStack Table v9 has open issues against it.

## Layout

```
src/app.tsx            createInertiaApp: page and layout resolution, Inertia's nonce, the router's flash and error
                       toasts, and <Toasts />, which mounts the Toaster with the first toast. No provider wraps the app,
                       and it imports no CSS.
src/index.ts           the library entry (`@halogenhq/react`)
src/registry.ts        `@halogenhq/react/registry`: registerHalogenComponent, registerHalogenPage, registerHalogenIcon
src/css/app.css        Halogen's stylesheet, exported as `@halogenhq/react/app.css`
src/css/preset.css     the tokens as Tailwind utilities, with the variants and animations the components use
src/css/fonts.css      the Fontsource faces, a stylesheet of their own
src/pages/**           PascalCase, matching inertia::render("Halogen/<Path>"): Dashboard, Error, Auth/*, Resources/*,
                       Pages/Show
src/layouts/           app-layout.tsx (the persistent panel layout) and auth-layout.tsx
src/components/        kebab-case: fields/, layouts/, columns/, filters/, entries/, actions/, widgets/,
                       relation-managers/, the renderers (form-renderer.tsx, infolist-renderer.tsx, data-table.tsx),
                       icon.tsx, toaster.tsx, command-palette.tsx, shortcut-sheet.tsx, and ui/ (shadcn's ui-sdk files)
src/hooks/             use-*.ts: use-live-field, use-key-bindings, use-row-navigation, use-list-announcement, …
src/lib/               form-store, expr, derive, i18n, format, cache-tags, toast, writes, csp, width, registry, …
src/types/             index.ts, components.ts, global.d.ts, and schema.gen.ts (written by `cargo test -p halogen-schema`)
src/tests/             tests that span modules, such as tokens.test.ts
src/corpus.test.tsx    renders every case of the schema corpus, current and frozen versions, under axe
```

- `types/global.d.ts` types Inertia through its `InertiaConfig`: `sharedPageProps` is `SharedData` (`panel`, `translations`, `auth`, and the navigation badges and database notifications on a panel that has them), `flashDataType` is the schema's `Flash` (`toast`, `conflict`), and `layoutProps` is `LayoutProps`, which a page passes its persistent layout: title, description, breadcrumbs, actions and `maxContentWidth`.
- A schema `Width`, such as a page's content width or a modal's, becomes a class through `MAX_WIDTHS` (`lib/width.ts`).

## UI SDK and shadcn's ui-sdk base

`components.json` names the style `ui-sdk-nova`, and `npx shadcn@4.24.1 info --json` reports the base `ui-sdk`. Each file in `src/components/ui` is the registry's thin styled wrapper over a UI SDK entry, such as `@ui-sdk/react/dialog`, with Precision applied on top: coarse-pointer sizes and 44 px hit areas, the dialog's sheet below `sm`, the toasts' status colors, every schema `Color`, and the catalog's messages for what UI SDK announces.

- **Keep `components/ui` as the registry writes it,** plus Precision and small fixes, and only the parts something imports. Add a primitive with `npx shadcn@4.24.1 add <name>`, delete the `"use client"` directives that the CLI writes even with `rsc: false`, and apply Precision to the file by hand.
- **Upstream bugs in a vendored file** are fixed the way the issue describes, in a commit that links the issue, and the registry's fix replaces Halogen's at the next upgrade. The vendored files carry fixes for shadcn-ui/ui#12966, #12974, #12976, #12977, #12982 and #12990, and one with no issue filed yet: `button-group.tsx` keeps its focus and last-part rules off an open menu inside the group.
- **Halogen's components build on `components/ui`.** A few import a UI SDK entry directly, where no shadcn file exists or where they need its API: `@ui-sdk/react/toolbar` and `@ui-sdk/react/toggle` for the editors' toolbars, `@ui-sdk/react/async-options` for options from the server, `SelectClear` from `@ui-sdk/react/select`, `@ui-sdk/react/shortcuts` and `@ui-sdk/core/shortcuts` for the keyboard, `announce` and `prepareAnnouncements` from `@ui-sdk/core`, and `@ui-sdk/react/button` in `notification-actions.tsx`, whose buttons also render in toasts, outside Inertia's context, where the panel's `Button` can't read its messages.

### UI SDK's docs

UI SDK ships its documentation inside the package, matching the installed version, at `packages/react/node_modules/@ui-sdk/react/docs` once `npm ci` has run:

| File | Contents |
|---|---|
| `llms.txt` | The index: how React renders a primitive, the shared conventions, and a link to every page |
| `components/<name>.md` | One component's parts, props, state attributes and keys |
| `hooks/shortcuts.md`, `hooks/async-options.md` | `useShortcut`, `shortcuts`, `useShortcutHint`; `useAsyncOptions` |
| `parts-and-composition.md`, `state-and-events.md`, `styling-and-animation.md`, `popups.md`, `forms.md`, `lists-and-menus.md`, `rendering.md` | The guides |
| `core.md` | Building a component from UI SDK's behaviors |

A shadcn file's name can differ from its page: `ToggleGroup` is in `toggle.md`, `RadioGroup` in `radio.md`, `DropdownMenu` in `menu.md`. The testing guide, with the jsdom stubs, strict mode and `checkPattern`, is `node_modules/@ui-sdk/core/skills/ui-sdk/references/testing.md`.

Read the page before using a prop or part that the shadcn file doesn't already use. Never read `dist/` for the API, and never write UI SDK's API from memory: it is a beta, and the docs in `node_modules` are the ones for the pinned version.

### Conventions

shadcn's rules for the ui-sdk base (`skills/shadcn/rules/ui-sdk.md` on shadcn-ui/ui), as Halogen applies them:

- **Composition.** Compose with `render={<Link … />}`. There is no `asChild` and no `nativeButton`, and a rendered element keeps its own semantics, so an `<a>` stays a link.
- **No providers.** UI SDK needs no tooltip, direction, CSP or toast provider, and the app mounts none. Components read the direction from `<html dir>`, which `app.tsx` keeps on the page's locale.
- **Values.** `Select` takes `placeholder` on its root, and `items` when its options come from data, so `SelectValue` shows a label before the list opens. Slider values are arrays, Accordion and ToggleGroup values are strings, a select-all checkbox passes `checked="indeterminate"`, dates are ISO strings, and a `ComboboxChip` takes the `value` it stands for. `onValueChange` receives `(value, details)`, and `details.reason` says why.
- **WAI-ARIA's patterns.** Each composition passes `checkPattern` from `@ui-sdk/core/testing` for its pattern, and its test runs it. A form's select is the select-only combobox, so it keeps the focus on its trigger with `virtualFocus`. A combobox always renders its `ComboboxContent` and `ComboboxList`, even with no options, so its `aria-controls` names a list. A tab list has a name, and each tab controls a `TabsContent`. An alert dialog always has its `AlertDialogDescription`.
- **The top layer.** Popovers, menus, selects, tooltips and dialogs render in place and open in the browser's top layer, with no portal. A parent's rule for its children (`*:`, `space-y-*`, `divide-y`, `& > *`) also matches open content, so write it to skip `[popover]`, as `field.tsx` does with `*:not-[:where([popover])]:w-full`. An ancestor's `overflow-hidden` doesn't clip a popup and `z-*` doesn't order one, so never add either for that. A dialog that holds a form never renders inside another form: render it outside, or move it with `container`.
- **Placement.** `side` takes `top`, `bottom`, `left`, `right`, `start` or `end`. `data-side` on an open popup is always physical, so style it with `data-[side=left]:` and `data-[side=right]:`; everything else uses logical sides (`ms-`, `pe-`, `start-`, `text-start`).
- **State attributes.** Style state with UI SDK's attributes: `data-open`, `data-closed`, `data-starting-style`, `data-ending-style`, `data-checked`, `data-unchecked`, `data-indeterminate`, `data-pressed`, `data-disabled`, `data-highlighted`, `data-selected`. The boolean ones are empty strings. Tailwind compiles `data-pressed:` to the presence test `[data-pressed]`, so both that and the bracket form `data-[selected]:` match; never test them for `=true`. Animate entry and exit with `data-starting-style` and `data-ending-style`, since `data-closed` doesn't keep an element mounted for its exit. `data-slot` belongs to the part, so mark an element of Halogen's with another attribute.
- **Dialogs below `sm`.** Precision's drawer is a rule of width (D45), so `ui/dialog.tsx` passes `presentation="sheet"` below `sm` (`useIsMobile('sm')`) and `dialog` from `sm` up, rather than UI SDK's touch-based `auto`.
- **Focus.** A modal makes the rest of the page inert. `initialFocus` follows P35's rules: the heading of a danger confirmation, otherwise the submit or the first field. A dialog opened from a menu item passes `finalFocus` back to the menu's trigger, or to the nearest element when the trigger is gone.
- **Announcements.** Every string UI SDK announces comes from the catalog. The wrappers in `components/ui` pass `pendingAnnouncement={t('controls.pending')}`, and the combobox and the command take their list announcements from `use-list-announcement.ts` (`controls.*`). A change that the focus didn't move to, such as the records a search returns or the step a wizard lands on, is announced with `announce()` from `@ui-sdk/core`; the layout prepares its live regions with `prepareAnnouncements` before the first message. A toast announces itself, and a danger toast does so assertively.

### Toasts

`components/toaster.tsx` holds the panel's queue, `toaster = createToaster<ReactNode>()`, and the `Toaster`, which renders shadcn's ui-sdk `ToastRegion` over it. The region is named from the catalog (`notifications.heading`), and each toast shows its status's icon in the status's color, or the notification's own icon and color, then the title, the body, the notification's actions, the renderer's own button (such as Retry) and the close button.

- Show a toast with `toast()` from `lib/toast`. It takes a schema `Notification` (status, title, body, icon, icon color, duration or `persistent`, actions) and an optional `button`, maps `danger` to UI SDK's `error` type and `persistent` to an infinite duration.
- Flashed toasts (`inertia::flash("toast", ..)`) and the toasts of refused requests reach `toast()` from `app.tsx`'s router events.
- The `Toaster` and its queue stay out of the first load. `app.tsx` mounts `<Toasts />` once `hasToasts()` turns true, and the layout preloads the toaster's code after it paints, so a toast still shows once the network is gone. UI SDK's queue keeps a toast until a region shows it, so a toast added while the `Toaster` loads shows as it mounts.
- The region renders beside the Inertia app, not inside it, so it reads the page's messages through `toastTranslator()`, which follows the visits, and its buttons are UI SDK's `Button` in `buttonVariants`' styles.

### Keyboard shortcuts and the command palette

Shortcuts run on UI SDK's shortcuts (`hooks/shortcuts.md`), in its syntax: the modifiers `mod`, `alt` and `shift` in that order, then the key, joined by `+`, such as `mod+shift+p`; several bindings of one action are separated by spaces, such as `p mod+shift+p`; `?` is written as the character. The schema's `KeyBinding` serializes to exactly this string (`crates/halogen-schema/src/components/key_binding.rs`), so the renderer registers `action.keyBindings` as it arrives, with no translation.

- **`useKeyBindings`** (`hooks/use-key-bindings.ts`) registers each binding with `shortcuts.register` while its component is mounted. A binding inside a table's row gets a scope of its own, which `shortcuts.setScope` turns on while the focus is in that row. `when` holds back an action that is disabled or running. The keys are passed as a function, `availableKeys`, which UI SDK reads on each press, so the single-key preference (WCAG 2.1.4, stored under `halogen:single-key-shortcuts`) drops an action's single-key bindings at once and keeps its combinations.
- **In fields,** UI SDK's default `allowInInput: "modifier"` gives the panel's rule: a binding with ⌘, Ctrl or Alt runs in a text field, a single key doesn't. When keys collide, the topmost open layer wins, so page shortcuts pause under a modal, and a key that the focused control handles stays with it.
- **The panel's own bindings** are `mod+k` for the command palette and `?` for the shortcut sheet (`layouts/app-layout.tsx`, marked `isPanel`), and `mod+s` on the create and edit forms (`components/resource-form.tsx`). The builder's boot check refuses an action that takes one of them.
- **The command palette** (`components/command-palette.tsx`) is shadcn's ui-sdk `command` on `@ui-sdk/react/command`: a `CommandDialog` with groups, UI SDK's fuzzy filter over each item's label and `keywords`, and an item's `shortcut`, which also names its keys to screen readers.
- **The shortcut sheet** (`components/shortcut-sheet.tsx`) lists what `shortcuts.list()` says can run as it opens, so a row's bindings appear only while a row holds the focus. It writes each binding with `useShortcutHint`, as `⌥⇧P` on Apple devices and `Alt+Shift+P` elsewhere, with its `ariaKeyshortcuts` for screen readers. Key names always come from `useShortcutHint` or `formatShortcut`, never from the catalog.
- **Row navigation** (`hooks/use-row-navigation.ts`) matches its `ROW_KEYS` with `matchesShortcut` from `@ui-sdk/core/shortcuts`, and leaves alone a key pressed in a field or an open popup, which bubbles through the row because the popup renders in place.
- **Punctuation with Alt or Shift.** UI SDK matches `,`, `.` and `/` only by the character they type, which Alt and Shift change (vercel-labs/ui#1974). The boot check refuses those keys with Alt, and `,` and `.` with Shift (`crates/halogen/src/action/key_binding.rs`). `use-key-bindings.test.tsx` runs every such combination through `matchesShortcut` on both platforms and two layouts, so it fails once a UI SDK release fixes the issue, and the refusal is removed with it.

### Upgrading UI SDK

An upgrade is deliberate, one beta at a time, and never through a range:

1. Read the GitHub release notes of `@ui-sdk/react` and `@ui-sdk/core` on vercel-labs/ui since the pinned version. Re-check the upstream issues the vendored files work around, the open vercel-labs/ui issues in P58's spec (`docs/roadmap/phases/p58-ui-sdk-base.md`, Gaps), and vercel-labs/ui#1974.
2. Bump both packages together, to the same exact version, in `package.json` and `package-lock.json`, and update the demo's lock file, which follows the `@halogenhq/react` link.
3. Read the installed version's docs in `node_modules/@ui-sdk/react/docs` for each component whose API the release notes change.
4. With the latest shadcn CLI, run `npx shadcn@<version> add <components> --diff` to see what the registry changed in each vendored file, and carry those changes by hand into the Precision files. Where the registry fixes an upstream bug that Halogen fixed in its copy, take the registry's fix. Delete any `"use client"` directive the CLI writes, and confirm that `npx shadcn@<version> info --json` still reports the base `ui-sdk`.
5. Run every check of `testing-halogen`: `npm run check`, Vitest, `types:check`, the build and its budgets, then the E2E with axe and the visual baselines. Review each screenshot that changed. Rebuild and commit `crates/halogen/dist` and the demo's theme.
6. Raise any budget the release moves by its measured amount, with the reason. This skill names the pinned version, so the upgrade rewrites it whole, as `AGENTS.md` (User docs and skills) has it, and `CHANGELOG.md` records the upgrade.

## Styling: the Precision tokens

Halogen's look is the Precision design system (D45). Every color, surface, line, font, radius, shadow, duration and density is a CSS variable in `src/css/app.css`, under `:root` for light and `.dark` for dark, and `src/css/preset.css` maps the variables to Tailwind utilities.

Style only with these utilities, and never hard-code a color, size or duration. A value with no token gets one: its value in `app.css` and its utility in `preset.css`. A host's theme compiles both files, so it gets the utility too.

- **Colors.** `primary`, `success`, `warning`, `info`, `danger` and `gray` each have five slots: the solid `bg-{c}`, `text-{c}-foreground` on the solid, `bg-{c}-hover`, the tinted `bg-{c}-subtle`, and `text-{c}-text` for text and icons on a surface. Colored text always uses `-text`, since the solid is tuned to 3:1 for fills and boundaries, not to 4.5:1 for text. `components/columns/color.tsx` maps the schema's `Color` to these classes, and `components/widgets/chart-color.ts` maps it to the chart's variables.
- **Surfaces and lines.** The surfaces are `background`, `inset` (`muted`), `card`, `popover` and `input`. Use `border-border` between surfaces, `border-input-border` around a control, `border-border-strong` where a boundary must stand out, and `bg-overlay` behind a modal. The sidebar's tones derive from the same neutrals.
- **Density.** `--control-h` (with `-sm` and `-lg`), `--hit`, `--row-h` and `--nav-item-h` size controls, hit targets, rows and navigation items. A coarse pointer raises controls, hit targets and navigation items to 44 px, and `data-density="comfortable"` on a container adds 4 px to controls and rows. A small control keeps its size and takes the `hit-area` utility, which widens its target to `--hit`: 24 px with a mouse, 44 px on a coarse pointer.
- **Motion.** `--duration-fast`, `--duration-base` and `--duration-slow`, with `--ease-out` and `--ease-in`. Under `prefers-reduced-motion` the durations shorten and tw-animate's slides, zooms and spins stop. A component's own transitions take `motion-reduce:` variants, as `ui/toast.tsx` does.
- **Fonts.** `font-sans` is Inter, `font-mono` JetBrains Mono, and `font-serif` the system serif. Every font is a file in `assets/` (`assetsInlineLimit: 0`), because the panel's `font-src 'self'` refuses `data:` URLs.
- **Server overrides.** `crates/halogen/src/branding.rs` writes a nonced `<style>` after the page's stylesheet. `Panel::colors` derives each color's slots in both modes from one brand color, moving each slot's lightness until it reaches its contrast, and `Panel::font`, `mono_font` and `serif_font` set the families. A component reads the variables and never assumes their values.
- **Contrast test.** `src/tests/tokens.test.ts` reads the tokens from `app.css` and measures them with culori's `wcagContrast`: every text pair at 4.5:1, and every boundary, focus ring and chart mark at 3:1, in both themes. When it fails, change the token, never the test.

## The stylesheet, host themes and CSS hooks

- **`app.css`** is the package's `./app.css` export, which is why the package ships `src`. Its first line is `@layer ui-sdk;`, which declares the cascade layer where UI SDK puts the CSS its components need, such as keeping a closed popup hidden. Declared first, that layer sits under every other, so every class of Halogen's and of a theme wins over it. Then it imports `tailwindcss` with `source(none)` and `preset.css`, and adds `@source '..'`, Halogen's components relative to the file, which Tailwind finds wherever npm installs the package.
- **A host's theme** (`make:halogen-theme`, `Panel::theme`) has `@import '@halogenhq/react/app.css'` as its first rule, for the layer's sake, and an `@source` for the host's components. The panel loads the compiled theme in place of `dist/app.css`. Tailwind compiles Halogen's classes and the host's in one pass and in its own order, so a host's `border` can't land after Halogen's `data-checked:border-4` and beat it. A theme changes no color or size unless its author overrides a token under `:root` or `.dark`.
- **`fonts.css`** stays out of `app.css`. The panel links `dist/fonts.css` before the page's stylesheet, whichever it is, so the font files keep their hashed URLs under `/vendor/halogen/assets/`, which a host's Tailwind CLI wouldn't copy.
- **Rebuilds.** A theme contains Halogen's classes, so it is rebuilt whenever Halogen changes. The demo's theme (`examples/demo/resources/css/halogen/theme.css`, compiled to `examples/demo/public/build/halogen/theme.css`) is rebuilt and committed with every change to `packages/react`, and the `assets` workflow fails when it drifts.
- **CSS hooks** are frozen API, because host themes target them: `data-halogen-layout` (the layout's root), `data-halogen-navigation` (the sidebar's nav), `data-halogen-page-header` (the heading and its actions), `data-halogen-table` (`DataTable`'s root) and `data-halogen-form` (`FormRenderer`'s grid). Never rename or move one; `examples/demo/e2e/custom-components.spec.ts` checks them.

## Host code's API

`src/index.ts`, `src/registry.ts` and `src/css/app.css` are stable API, documented in `crates/halogen/docs/panel.md` and `plugins.md`. A host's asset modules import the first two through the page's import map, and its theme imports the third.

- **UI primitives.** `index.ts` re-exports, under their shadcn names, the `components/ui` parts that host code composes: alert, alert dialog, avatar, badge, breadcrumb, button, card, checkbox, collapsible, combobox (with its chips and `useComboboxAnchor`), dialog, dropdown menu, field, input, input group, label, popover, radio group, select, separator, sheet, skeleton, switch, table, tabs, textarea, toggle group and tooltip. They follow UI SDK's parts, so there is no tooltip provider, portal or select scroll button. The button group, chart, command, kbd, sidebar, toast and toggle stay internal. An exported primitive keeps its props from release to release, so export one only when host code needs it, and change `panel.md`'s list together with `index.ts`.
- **One UI SDK core.** The core holds the page's layers, modals, shortcuts and toasts, and UI SDK's installation guide asks for one copy. `@ui-sdk/react` and `@ui-sdk/core` stay out of `SHARED_MODULES` (`crates/halogen/src/plugin.rs`) and the import map. A host's components compose the primitives above, which run on the panel's core, and the Vite configuration that `make:halogen-component` prints leaves `/^@ui-sdk\//` external, so a direct import fails as the module loads instead of bundling a second core. A host that needs a primitive Halogen doesn't export asks for its export (`plugins.md`, "What a component builds with").
- **Registry.** `registerHalogenComponent`, `registerHalogenPage` and `registerHalogenIcon` throw on a name registered twice. The renderer reads them with `registeredComponent`, `registeredPage` and `registeredIcon` (`lib/registry.ts`).
- **Dates and numbers.** `formatDate`, `formatNumber` and `useTimeZone` are exported, so a host component shows values exactly as the columns and entries do.

## Pages, forms and visits

- **Forms.** Resource forms run on `useFormStore` (`lib/form-store.ts`): one Inertia `useForm` keyed by field name with JSON values, which the controlled fields read and write. Conditions (`lib/expr.ts`, tested against `crates/halogen-schema/fixtures`) evaluate over the store, and `submit` leaves out the fields they hide or disable. A small standalone form, such as the login, may use Inertia's `<Form>`.
- **Tables.** A table's state changes through an Inertia visit with `preserveState`, `preserveScroll`, `replace`, and `only` set to the records' props and `query` (`data-table.tsx`). The resource's schema is a `once` prop that the browser keeps between visits. A relationship filter's options arrive in their own `filters` prop, which the records' partial reloads leave out (`writing-laravel-rust-packages`, Inertia from a package).
- **Cache tags.** Give every prefetched link into a resource `cacheTags={linkCacheTags(panel.path, url)}`, and every write to a resource `invalidateCacheTags: resourceCacheTag(slug)` (`lib/cache-tags.ts`). A visit flushes only the URL it lands on, so an untagged write leaves the sidebar's prefetched list stale.
- **Requests that aren't visits,** such as a select's options or a live field's state, go through Inertia's `http` client, never `fetch`: the client carries the XSRF token and runs the app's request handlers. A select's or a filter's server options load through UI SDK's `useAsyncOptions` over that client.
- **Writes and reloads.** Never run a background reload (a lazy prop, a poll) during a save: check `isWriting()` or `useIsWriting()` (`lib/writes.ts`). laravel-rust saves the whole session at the end of each request, so the two requests would race for the save's flashed toast.
- **Titles.** A page's title is `` `${title} · ${panel.brandName}` ``, matching the server's head template.
- **Dates and times.** Format with `formatDate` and `formatNumber` (`lib/format.ts`). Show a moment in the panel's time zone, `panel.timezone`, which `useTimeZone()` reads and `formatDate` takes as `timeZone`, never in the browser's. A calendar date or a wall time has no zone, so show the day and time it names.

## Live fields

A field with `after_state_updated` carries `live` in its schema. Wire its control through `useLiveField` (`hooks/use-live-field.ts`), which writes the value into the store and calls the store's `updateState` as `live` says: on each change, on blur, or once the value has stopped changing for the debounce.

The store posts the form's state to `{resource}/form-state` through Inertia's `http` client and applies the answer:

- it merges the answer's `patches` per field (`hidden`, `required`, `disabled`, `options`), and leaves out of the submission the fields a patch hides or disables;
- it sets values only in the fields the user hasn't edited since the request went out;
- it drops an answer that a later change or a save overtook, and toasts a failed request.

One change waits at a time. A save first sends the waiting change and waits for every answer, and a change waits for a running save.

## The Content Security Policy

The panel's policy refuses a `<style>` element without the request's nonce (`style-src-elem`). The page's `<meta property="csp-nonce" nonce="…">` carries the nonce for the whole document, and `lib/csp.ts` reads it as `cspNonce`.

- UI SDK reads that tag itself for the `<style>` elements it adds, and writes its inline styles through the CSSOM.
- Inertia's progress bar and error dialog take `cspNonce` through `createInertiaApp`'s `nonce`, and the chart and the rich editor take it too.
- Give any other `<style>` element `nonce={cspNonce}`, pass `cspNonce` to a library that injects CSS, or import the library's stylesheet into `app.css`. `style` props need nothing, since `style-src-attr` keeps `'unsafe-inline'` (P46).
- `examples/demo/e2e/csp.spec.ts` fails on any violation.

## Messages

Every text the renderer shows is a message of `crates/halogen/resources/lang/en.json` (D17).

- Look messages up with `const t = useTranslator()` in a component, or `translator(props)` in a page's `layout`, then `t('table.empty', { label })` (`lib/i18n.ts`; keys are typed as `MessageKey`).
- A `count` picks the plural form by the locale's CLDR rules: `t('table.pagination.results', { count })` reads `….one` or `….other`.
- `npm run check` runs `scripts/lint-strings.mjs`, which rejects hard-coded text, including the default labels a generated shadcn file carries, and messages that nothing looks up.
- Key names come from UI SDK's `useShortcutHint` and `formatShortcut`, never from the catalog.
- Vitest mocks `usePage` with the `en` catalog (`vitest.setup.ts`).
- Labels from a host's own catalogs (`Panel::catalog`) arrive resolved in the schema; show them as given.

## Icons and code splitting

- **Schema icons.** Render an `Icon` that the schema names with `components/icon.tsx`. A lucide name loads lucide's `DynamicIcon` on first use. A `custom:<name>` icon (`Icon::custom`) renders the component that the host registered with `registerHalogenIcon`, or an empty placeholder of an icon's size.
- **The renderer's own icons** are imported from `lucide-react` by name. Where `Panel::icons` may replace one, render `<AliasedIcon alias="tablesSearchField" fallback={SearchIcon} />`, which reads `panel.icons` from the shared props. For a place with no alias yet, first add its variant to `IconAlias` in `crates/halogen-schema/src/icon.rs`.
- **Icon chunks.** Every lucide icon is a chunk of its own, named by its content hash (`assets/icons/<name>-<hash>.js`), which the panel serves `immutable`. The icons import lucide's runtime from a separate `icon-runtime` chunk, so a change to the renderer keeps the icons' hashes and the browser's cached copies (D13).
- **Lazy code.** Load a modal's or a heavy component's code with `import()` and `React.lazy`, as the action and view modals, the import dialog, the column manager, the bulk bar, the command palette, the shortcut sheet, the chart widget, the rich and Markdown editors and the `Toaster` do, so a list loads none of it.
- **UI SDK's chunks.** UI SDK's entries are split per component, so a chunk carries only the primitives it imports, and the shell holds none. The one chunk group beyond the shell and the icon runtime, `field` in `vite.config.ts`'s documented `codeSplitting.groups`, keeps UI SDK's input, field context and text control, `@ui-sdk/core`'s input and form behavior, and the panel's `ui/field` and `ui/input` in one chunk, with the kernel they import, which the list, the forms and the login share.

## TanStack Table v9, server-driven

- Register the features once, at module scope: `tableFeatures({ rowSortingFeature, rowPaginationFeature, columnVisibilityFeature, … })`.
- Build columns with `createColumnHelper<typeof features, Row>()` and `helper.columns([...])`. A plain array that mixes display and accessor columns doesn't type-check.
- Call `useTable({ features, columns, data, manualSorting: true, manualPagination: true, rowCount, state, on*Change })`. State comes from the server's props, and each `on*Change` applies `functionalUpdate` and makes a visit.
- Render with `<table.FlexRender header|cell />`. Rows, columns and cells use prototype methods, so never destructure them (`const { getValue } = row` breaks).
- Selection across pages and "all matching" live in `hooks/use-bulk-selection.ts`.
- Pagination is the panel's own previous, next and page-size controls (`data-table-pagination.tsx`), from the paginator's links and cursors, since Laravel's simple and cursor paginators have no page count for UI SDK's Pagination.

## Building and the dev loop

- **`npm run build`** writes `crates/halogen/dist`:
  - the stable `app.js`, `app.css` and `fonts.css`, and the hashed chunks and fonts in `assets/`;
  - the `runtime/` entries, which the page's import map gives a host's asset modules (`SHARED_MODULES` in `crates/halogen/src/plugin.rs`, mirrored by `vite.config.ts`'s `runtime`), so they share the panel's React, Inertia router and registry.
- **Entries.** Each runtime entry is an input of the build under `preserveEntrySignatures: 'strict'`, so Rolldown never moves a shared module into an entry, and no chunk imports `app.js` or `runtime/*.js`, which would load a second instance at a URL without its `?id=`. Only React's entries are generated modules in `vite.config.ts`, because React ships CommonJS, whose export names an ES module must list. `app.js` is the facade of the `app` chunk, the shell every page loads. The stylesheets are inputs of their own, as a Laravel app's are, so no script loads them. `examples/demo/e2e/asset-delivery.spec.ts` checks the result in the browser.
- **Commit the output.** Commit `dist` and the demo's theme with every change: run `npm --prefix examples/demo run build:theme` after `npm run build`. The `assets` workflow rebuilds both and fails on any diff.
- **The library.** `npm run build:lib` builds it into `packages/react/dist` (`vite.lib.config.ts`), with React and Inertia as peers.
- **Screenshots.** A change of look shows in the baselines of `examples/demo/e2e/visual.spec.ts`. Write them again with `npx playwright test --project=visual --update-snapshots` and inspect each before committing it (`testing-halogen`).
- **Dev loop.** The demo depends on the workspace crate. Set `APP_DEBUG=true` in `examples/demo/.env` and run `npm run watch`: in a debug build with `APP_DEBUG`, the panel reads `dist` from disk, as `embed!` does, so reloading the browser shows the change. The demo loads its theme in place of `app.css`, so a class change, in Halogen or in a demo component, shows only once `npm --prefix examples/demo run build:theme` has run too.

## Budgets

Each budget counts gzipped JavaScript. A budget rises only by a measured amount, with the reason written beside it, and a heavy dependency's cost is measured in the build's output before it comes in.

- `examples/demo/e2e/posts-table.spec.ts` measures the login page's first load in the browser and holds it under 163 KB.
- `npm run size` runs size-limit over `package.json`'s `size-limit`, and the `assets` workflow fails above any of its three entries:
  - the shell every page loads (`app.js` with the `app`, Rolldown runtime and icon runtime chunks), under 130 kB;
  - the posts list's page and table chunks, under 25 kB;
  - the posts list's whole first load, under 320 kB: the shell, the layout, the page, the table, and every chunk and icon they import, listed by name in globs. Two chunks are named `dialog`, so the entry also counts the one the actions load later. When the list's imports change, the entry's names change with them.

## Checks

- **`npm run check`** runs, in order:
  - oxfmt and oxlint (D4). `.oxlintrc.json` adds one rule to oxlint's defaults, `no-restricted-imports`, which refuses any import, static or dynamic, of a library that UI SDK replaced, with a message that names UI SDK's replacement;
  - the string lint (`scripts/lint-strings.mjs`, see [Messages](#messages));
  - `bundle:check`, a `git grep` of `crates/halogen/dist` for `data-agent-`, the marks that only UI SDK's agent, observe and history code carries, so the bundle never ships UI SDK's agent bridge, which comes after v1 (D54). `.gitattributes` marks `dist` binary, so the grep reads it as text;
  - `tree:check`, a `git grep` of tracked and untracked files for the names of the libraries that UI SDK replaced, in `src`, `package.json`, `dist`, the demo's E2E, the user docs, the skills, the bundled agent skill, the READMEs and `SECURITY.md`, leaving out screenshots and fonts. Each pattern holds a bracket so the script doesn't match itself. History keeps those names, so `CHANGELOG.md` and the roadmap, research and design notes under the root `docs/` aren't searched.
- **`npm test`** runs Vitest. A test that renders declares `// @vitest-environment jsdom`, and jsdom has no top layer, animations, layout, scrolling or media queries. `vitest.setup.ts` assigns the stubs of UI SDK's testing guide that the popups and focus need (`showPopover`, `hidePopover`, `getAnimations`, `scrollIntoView`, `checkVisibility`, `getClientRects`, `ResizeObserver`, `matchMedia` at a desktop's width), and sets `__UI_SDK_STRICT__`, so a UI SDK warning, such as an unnamed trigger, fails the test. A test of keys sets the platform with `setPlatform("apple")` or `setPlatform("other")` from `@ui-sdk/core/testing`, and a test of a composition runs `checkPattern` on it.
- **`npm run types:check`** runs `tsc`.
