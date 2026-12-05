---
name: halogen-frontend
description: Works on Halogen's React renderer in packages/react — Inertia v3 pages, forms and live fields, shadcn's ui-sdk base on UI SDK (@ui-sdk/react, @ui-sdk/core) with its toasts, command palette and keyboard shortcuts, TanStack Table v9 server-driven tables, the Precision tokens and the stylesheet that host themes import, icons, messages and dates, the panel bundle built into crates/halogen/dist with its budgets and checks, the @halogenhq/react library for host code, UI SDK upgrades, and the dev loop. Use when editing anything under packages/react or crates/halogen/dist.
---

# Halogen's frontend (packages/react)

`packages/react` is `@halogenhq/react`. It renders the schema that the Rust builders emit, and it has three outputs:

- the panel's bundle in `crates/halogen/dist`, which the `halogen` crate embeds and serves;
- the library that a host's asset modules import: components, hooks, the form store, the UI primitives and the registry;
- the stylesheet that a host's theme imports and compiles together with its own components.

The vendored `inertia-frontend` skill describes an application's own `resources/js`, which Halogen doesn't have. Where the two disagree, follow this skill.

## Stack

React 19, `@inertiajs/react` 3.x, stock Vite 8 with Rolldown, and Tailwind 4. Every UI primitive comes from shadcn's `ui-sdk` base in the `ui-sdk-nova` style (shadcn CLI `4.24.1`), on Vercel's UI SDK: `@ui-sdk/react` and `@ui-sdk/core`, both pinned to exactly `0.1.0-beta.24` (D54). Tables run on `@tanstack/react-table`, pinned to exactly `9.3.1`. Icons come from lucide, the rich editor from Tiptap, and charts from Recharts under shadcn's `chart.tsx` (D18). Inter and JetBrains Mono are self-hosted from Fontsource. The tokens' contrast test uses culori, and the bundle's budgets use size-limit. Node is 24 (`.node-version`).

- UI SDK is a beta. Pin both packages to the same exact version, never with a caret, which on a prerelease takes the next beta, and upgrade them only as [Upgrading UI SDK](#upgrading-ui-sdk) says.
- UI SDK is the one base. Never add another headless library, a second toast, command or shortcut library, or a wrapper that keeps another library's component API alive. Where UI SDK lacks something, record the gap and its decision in the phase spec and file it on vercel-labs/ui; never fall back to another library. `npm run check` enforces this (see [Checks](#checks)).
- Never add `@tanstack/react-store` or `@tanstack/store` as a direct dependency: a second copy silently stops table updates (TanStack issue #6677).
- Never enable the React Compiler: TanStack Table v9 has open issues against it.

## Layout

```
src/app.tsx            createInertiaApp: page and layout resolution, Inertia's nonce, the flash and error toasts, and the
                       Toaster, which loads with the first toast. No provider wraps the app. It imports no CSS.
src/index.ts           the library entry: AppLayout, DataTable, FormRenderer, the form store, hooks, translator, formatter,
                       Icon and the UI primitives
src/registry.ts        `@halogenhq/react/registry`: registerHalogenComponent, registerHalogenPage, registerHalogenIcon
src/css/app.css        Halogen's stylesheet, exported as `@halogenhq/react/app.css`: the `ui-sdk` layer, Tailwind, the
                       preset, the tokens' values under `:root` and `.dark`, and the base layer
src/css/preset.css     the tokens mapped to Tailwind utilities, with the variants and animations the components use
src/css/fonts.css      the Fontsource faces, a stylesheet of their own
src/pages/**           PascalCase, matching inertia::render("Halogen/<Path>"): Dashboard, Error, Auth/*, Resources/*, Pages/Show
src/layouts/           app-layout.tsx (the persistent panel layout) and auth-layout.tsx
src/components/        kebab-case: fields/, layouts/, columns/, filters/, entries/, actions/, widgets/, relation-managers/,
                       the renderers (form-renderer.tsx, infolist-renderer.tsx, data-table.tsx), icon.tsx, toaster.tsx,
                       command-palette.tsx, shortcut-sheet.tsx, and ui/ (shadcn's ui-sdk files)
src/hooks/             use-*.ts, such as use-live-field.ts, use-key-bindings.ts and use-row-navigation.ts
src/lib/               form-store.ts, expr.ts, derive.ts, i18n.ts, format.ts, cache-tags.ts, toast.ts, writes.ts, csp.ts,
                       width.ts, registry.ts, …
src/tests/             tests that span modules, such as tokens.test.ts
src/types/             index.ts, components.ts, global.d.ts, and schema.gen.ts (written by `cargo test -p halogen-schema`)
```

- `global.d.ts` augments Inertia's `InertiaConfig`: `sharedPageProps` is `SharedData` (`panel`, `translations`, `auth`, plus the navigation badges and database notifications when the panel has them), `flashDataType` is `Flash` (`toast`, `conflict`), and `layoutProps` is `LayoutProps`, which a page passes its persistent layout: its title, breadcrumbs, actions and `maxContentWidth`.
- Turn a schema `Width`, such as a page's content width or a modal's width, into a class through `MAX_WIDTHS` (`lib/width.ts`).

## shadcn's ui-sdk base

`components.json` names the style `ui-sdk-nova`, and `npx shadcn@4.24.1 info --json` reports the base `ui-sdk`. The files in `src/components/ui` are the registry's, each a thin styled wrapper over a UI SDK entry such as `@ui-sdk/react/dialog`, with Precision's changes on top: coarse-pointer sizes and 44 px hit areas, the dialog's sheet below `sm`, the toasts' status colors, every `Color`, and the catalog's messages for what UI SDK announces.

- Keep `components/ui` as the registry generates it, with Precision's changes and small fixes only, and only the parts something imports. Add a primitive with `npx shadcn@4.24.1 add <name>`, then delete the `"use client"` directives that the CLI writes into a project with `rsc: false`, and apply Precision to the new file by hand.
- A fix for an open upstream bug in a vendored file follows the way the issue describes, and its commit links the issue; the registry's own fix replaces it at the next upgrade. The fixed ones are shadcn-ui/ui#12966, #12974, #12976, #12977, #12982 and #12990.
- Halogen's own components use the parts of `components/ui`. A few use a UI SDK entry directly where no shadcn file exists or where they need its API: `@ui-sdk/react/toolbar` for the editors' toolbars, `@ui-sdk/react/toggle`, `@ui-sdk/react/async-options` for options loaded from the server, `@ui-sdk/react/shortcuts` and `@ui-sdk/core/shortcuts` for the keyboard, and `announce` and `prepareAnnouncements` from `@ui-sdk/core`.

### UI SDK's docs

UI SDK ships its docs with the package, for the installed version: `node_modules/@ui-sdk/react/docs`. `llms.txt` is the index, `components/<name>.md` is one component, `hooks/shortcuts.md` and `hooks/async-options.md` are the hooks, and `popups.md`, `styling-and-animation.md`, `state-and-events.md` and `parts-and-composition.md` are the guides. A shadcn file's name can differ from its page: `ToggleGroup` is in `toggle.md`, `RadioGroup` in `radio.md`, `DropdownMenu` in `menu.md`. Read the page before using a prop or part that the shadcn file doesn't already use, never `dist/`, and never write UI SDK's API from memory. Its testing guide, with the jsdom stubs and `checkPattern`, is `skills/ui-sdk/references/testing.md` in `@ui-sdk/core`.

### Conventions

These are shadcn's rules for the ui-sdk base (`skills/shadcn/rules/ui-sdk.md` on shadcn-ui/ui) as Halogen applies them:

- **Composition.** Compose with `render={<Link … />}`; there is no `asChild` and no `nativeButton`. A rendered element keeps its own semantics, so an `<a>` stays a link.
- **No providers.** UI SDK needs no `TooltipProvider`, `DirectionProvider`, CSP provider or toast provider, and the app has none. Components read the direction from `<html dir>`.
- **Values.** `Select` takes `placeholder` on its root, and `items` when the options come from data, so `SelectValue` shows a label before the list opens. Slider values are arrays, Accordion and ToggleGroup values are strings, a select-all checkbox passes `checked="indeterminate"`, dates are ISO strings, and a `ComboboxChip` takes the `value` it stands for. `onValueChange` receives `(value, details)`, with `details.reason`.
- **WAI-ARIA's patterns.** Write each composition to pass `checkPattern` from `@ui-sdk/core/testing` for its pattern, and test it so. A form's select is the select-only combobox, so it keeps the focus on its trigger with `virtualFocus`. A combobox always renders its `ComboboxContent` and `ComboboxList`, even with no options, so that its `aria-controls` names a list. A tab list has a name, and its tabs control a `TabsContent`: the list's tabs control the list under them. An alert dialog always has its `AlertDialogDescription`.
- **The top layer.** Popovers, menus, selects, tooltips and dialogs render in place and open in the browser's top layer, with no portal. A parent's rule for its children (`*:`, `space-y-*`, `divide-y`, `& > *`) matches open content too, so write it to skip `[popover]`, as `field.tsx` does with `*:not-[:where([popover])]:w-full`. An ancestor's `overflow-hidden` doesn't clip a popup and `z-*` doesn't order it, so never add either for that. A dialog that holds a form never renders inside another form: render it outside, or move it with `container`.
- **Placement.** `side` takes `top`, `bottom`, `left`, `right`, `start` or `end`. `data-side` on the open popup is always physical, so style it with `data-[side=left]:` and `data-[side=right]:`; everything else uses logical sides (`ms-`, `pe-`, `start-`, `text-start`).
- **State attributes.** Style state with UI SDK's attributes: `data-open`, `data-closed`, `data-starting-style`, `data-ending-style`, `data-checked`, `data-unchecked`, `data-indeterminate`, `data-pressed`, `data-disabled`, `data-highlighted`, `data-selected`. Boolean ones are empty strings. Tailwind compiles `data-pressed:` to the presence test `[data-pressed]`, so both `data-pressed:` and the bracket form `data-[selected]:` match them; never test them for `=true`. Animate entry and exit with `data-starting-style` and `data-ending-style`, since `data-closed` doesn't keep an element mounted for its exit. `data-slot` belongs to the part; mark an element of Halogen's with another attribute.
- **Dialogs below `sm`.** Precision's drawer is a rule of width (D45), so `ui/dialog.tsx` passes `presentation="sheet"` below `sm` (`useIsMobile('sm')`) and `dialog` above it, rather than UI SDK's touch-based `auto`.
- **Focus.** A modal makes the rest of the page inert, with no focus guards. `initialFocus` follows P35's rules (the heading of a danger confirmation, otherwise the submit or the first field), and a dialog opened from a menu item passes `finalFocus` back to the menu's trigger, or to the nearest element when the trigger is gone.
- **Announcements.** Every string UI SDK announces comes from the catalog: the wrappers in `components/ui` pass `pendingAnnouncement={t('controls.pending')}`, and the combobox the list announcements of `use-list-announcement.ts` (`controls.*`). Announce a change that the focus didn't move to, such as the records a search returns or the step a wizard lands on, with `announce()` from `@ui-sdk/core`, whose live regions the layout prepares with `prepareAnnouncements` before the first message. A toast announces itself, a danger toast assertively.

### Toasts

`components/toaster.tsx` holds the panel's queue, `toaster = createToaster<ReactNode>()`, and the `Toaster`, which renders shadcn's ui-sdk `ToastRegion` over it, named Notifications from the catalog, with each status's icon in its color, the title, the body, the notification's actions, the renderer's own button (Retry) and the close button.

- Show a toast with `toast()` from `lib/toast`, which takes a `Notification` (status, title, body, icon, icon color, duration or `persistent`, actions) and an optional `button`. It maps `danger` to UI SDK's `error` type and `persistent` to an infinite duration.
- The queue and the `Toaster` load with the first toast, outside the first load: `app.tsx` mounts `<Toasts />` once `hasToasts()` turns true, and the layout preloads the code after it paints, so a toast still shows once the network is gone. The queue keeps a toast until a region shows it, so a toast added before the `Toaster` mounts shows once it does.
- Flashed toasts (`inertia::flash("toast", ..)`) and the toasts of refused requests go through the same `toast()` from `app.tsx`'s router events.

### Keyboard shortcuts

Shortcuts run on UI SDK's shortcuts (`hooks/shortcuts.md`). Keys are written in its syntax: modifiers `mod`, `alt` and `shift` in that order, then the key, joined by `+`, such as `mod+shift+p`, with several bindings for one action apart by spaces, such as `p mod+shift+p`. `?` is written as the character itself. The schema's `KeyBinding` serializes to exactly this string (`crates/halogen-schema/src/components/key_binding.rs`), so the renderer passes `action.keyBindings` through untranslated.

- `useKeyBindings` (`hooks/use-key-bindings.ts`) registers each binding with `shortcuts.register` while its component is mounted. A binding inside a table's row runs in a scope of its own, which `shortcuts.setScope` turns on while the focus is in that row. `when` holds back an action that is disabled or running. The keys are a function, `availableKeys`, so the single-key preference (WCAG 2.1.4, kept under `halogen:single-key-shortcuts`) drops the single-key bindings at the next press while it keeps a combination of the same action.
- UI SDK's default `allowInInput: "modifier"` gives the panel's rule: a binding with ⌘, Ctrl or Alt runs in a field, a single key doesn't. Page shortcuts pause while a modal is open, and a key that the focused control handles stays with it.
- The panel's own bindings are the command palette's `mod+k` and the sheet's `?` (`layouts/app-layout.tsx`, `isPanel`), and the create and edit forms' `mod+s` (`components/resource-form.tsx`).
- The command palette (`components/command-palette.tsx`) is shadcn's ui-sdk `command` on `@ui-sdk/react/command`: a `CommandDialog` with its groups, the fuzzy filter over each item's `label` and `keywords`, and `shortcut` on an item, which also names its keys to screen readers.
- The shortcut sheet (`components/shortcut-sheet.tsx`) lists what `shortcuts.list()` says can run as it opens, so a row's bindings show only when a row holds the focus. It writes each binding with `useShortcutHint`: `⌥⇧P` on Apple devices and `Alt+Shift+P` elsewhere, with its `ariaKeyshortcuts` for screen readers.
- Row navigation (`hooks/use-row-navigation.ts`) matches its keys, `ROW_KEYS`, with `matchesShortcut` from `@ui-sdk/core/shortcuts`.
- UI SDK matches `,`, `.` and `/` only by the character they type, which Alt and Shift change, so the boot refuses those keys with Alt, and `,` and `.` with Shift (vercel-labs/ui#1974). `use-key-bindings.test.tsx` runs every such combination through `matchesShortcut` on both platforms and two layouts, so it fails once a UI SDK release fixes the issue, and the refusal goes with it.

### Upgrading UI SDK

Upgrades are deliberate, one beta at a time, never by a range:

1. Read the GitHub release notes of `@ui-sdk/react` and `@ui-sdk/core` (vercel-labs/ui) since the pinned version, and re-check the open issues that the vendored files work around.
2. Bump both packages together, to the same exact version, in `package.json` and the lock file.
3. Run `npx shadcn@<version> add <components> --diff` with the latest CLI to see what the registry changed in each vendored file, and take those changes by hand into the Precision files. Replace a workaround with the registry's fix when it lands.
4. Run the checks of `testing-halogen`: Vitest, types, the build and its budgets, then the E2E with axe and the visual baselines, and review every screenshot that changed.

## Styling: the Precision tokens

Halogen's look is the Precision design system (D45). Every color, surface, line, font, radius, shadow, duration and density is a CSS variable in `src/css/app.css`, under `:root` for light and `.dark` for dark. `src/css/preset.css` maps the variables to Tailwind utilities.

Style only with these utilities. Never hard-code a color, size or duration. When a value has no token, add one: its value in `app.css` and its utility in `preset.css`. A host's theme compiles both files, so it gets the utility too.

- **Colors.** `primary`, `success`, `warning`, `info`, `danger` and `gray` each have five slots: the solid `bg-{c}`, `text-{c}-foreground` on the solid, `bg-{c}-hover`, the tinted `bg-{c}-subtle`, and `text-{c}-text` for text and icons on a surface. Colored text always uses `-text`: the solid is tuned to 3:1 for fills and boundaries, not 4.5:1 for text. `components/columns/color.tsx` maps the schema's `Color` to these classes; `components/widgets/chart-color.ts` maps it to the chart's `--chart-*` and semantic variables.
- **Surfaces and lines.** Surfaces are `background`, `inset` (`muted`), `card`, `popover` and `input`. Use `border-border` between surfaces, `border-input-border` around a control, `border-border-strong` where a boundary must stand out, and `bg-overlay` behind a modal. The sidebar's tones derive from the same neutrals.
- **Density.** `--control-h` (with `-sm` and `-lg`), `--hit`, `--row-h` and `--nav-item-h` size controls, hit targets, rows and navigation items. A coarse pointer raises controls, hit targets and navigation items to 44 px. `data-density="comfortable"` on a container adds 4 px to controls and rows. A small control keeps its size and takes the `hit-area` utility, which widens its target to `--hit` (24 px with a mouse, 44 px on a coarse pointer).
- **Motion.** `--duration-fast`, `--duration-base` and `--duration-slow`, with `--ease-out` and `--ease-in`. Under `prefers-reduced-motion` the durations shorten and tw-animate's slides, zooms and spins stop. A component's own transitions take `motion-reduce:` variants, as `ui/toast.tsx` does.
- **Fonts.** `font-sans` is Inter with optical sizing, `font-mono` is JetBrains Mono, `font-serif` is the system serif. Every font is a file in `assets/` (`assetsInlineLimit: 0`), because the panel's `font-src 'self'` refuses `data:` URLs.
- **Server overrides.** `crates/halogen/src/branding.rs` writes a nonced `<style>` after the page's stylesheet. `Panel::colors` derives each color's slots in both modes from one brand color, any opaque CSS color, moving each slot's lightness until it reaches its contrast. `Panel::font`, `mono_font` and `serif_font` set the families. A component reads the variables and never assumes their values.
- **Contrast test.** `src/tests/tokens.test.ts` reads the tokens from `app.css` and measures with culori's `wcagContrast`: every text pair at 4.5:1, and every boundary, focus ring and chart mark at 3:1, in both themes. When it fails, change the token, never the test.

## The stylesheet, host themes and CSS hooks

- `app.css` is the package's `./app.css` export, and the package ships `src` for it. Its first line is `@layer ui-sdk;`, which declares the cascade layer where UI SDK adds the CSS its components need, such as keeping a closed popup hidden, before every other layer, so that every class of Halogen's and of a theme wins over it. Then it imports `tailwindcss` with `source(none)`, imports `preset.css`, and adds `@source '..'`: Halogen's components, relative to the file, which Tailwind finds wherever npm installs the package.
- A host's theme (`make:halogen-theme`, `Panel::theme`) is `@import '@halogenhq/react/app.css'` as its first rule, for the layer's sake, plus an `@source` for the host's components. The panel loads the compiled theme *in place of* `dist/app.css`. Tailwind compiles Halogen's classes and the host's in one pass and in its own order, so a host's `border` can never land after Halogen's `data-checked:border-4` and beat it. A theme changes no color or size unless its author overrides a token under `:root` or `.dark`.
- `fonts.css` stays out of `app.css`. The panel links `dist/fonts.css` before the page's stylesheet, whichever it is, so the font files keep their hashed URLs under `/vendor/halogen/assets/`, which a host's Tailwind CLI wouldn't copy.
- A theme contains Halogen's classes, so it must be rebuilt whenever Halogen changes. The demo's theme (`examples/demo/resources/css/halogen/theme.css`, compiled to `examples/demo/public/build/halogen/theme.css`) is rebuilt and committed with every change to `packages/react`; the `assets` workflow fails when it drifts.
- The CSS hooks are frozen API, because host themes target them: `data-halogen-layout` (the layout's root), `data-halogen-navigation` (the sidebar's nav), `data-halogen-page-header` (the heading and its actions), `data-halogen-table` (`DataTable`'s root) and `data-halogen-form` (`FormRenderer`'s grid). Never rename or move one. `examples/demo/e2e/custom-components.spec.ts` checks them.

## Host code's API

`src/index.ts`, `src/registry.ts` and `src/css/app.css` are stable API, documented in `crates/halogen/docs/panel.md` and `plugins.md`. A host's asset modules import the first two through the page's import map; its theme imports the third.

- **UI primitives.** `index.ts` re-exports, under their shadcn names, each `components/ui` part that host code may compose: alert, alert dialog, avatar, badge, breadcrumb, button, card, checkbox, collapsible, combobox (with its chips and `useComboboxAnchor`), dialog, dropdown menu, field, input, input group, label, popover, radio group, select, separator, sheet, skeleton, switch, table, tabs, textarea, toggle group and tooltip. They follow UI SDK's parts, so there is no tooltip provider, portal or select scroll button. The chart, the command, the sidebar, the kbd, the button group and the toast stay internal. An exported primitive keeps its props from release to release, so export one only when host code needs it, and change `panel.md`'s list with `index.ts`.
- **One UI SDK core.** `@ui-sdk/react` and `@ui-sdk/core` stay out of `SHARED_MODULES` and the import map. A host's components compose the primitives above, which run on the panel's own core, and the Vite build that `make:halogen-component` prints leaves `/^@ui-sdk\//` external, so a direct import fails as the module loads rather than bundling a second core, which UI SDK's installation guide rules out. A host that needs a primitive Halogen doesn't export asks for its export (`plugins.md`, "What a component builds with").
- **Registry.** `registerHalogenComponent`, `registerHalogenPage` and `registerHalogenIcon` throw on a name registered twice. The renderer reads them with `registeredComponent`, `registeredPage` and `registeredIcon` (`lib/registry.ts`).
- **Dates and numbers.** `formatDate`, `formatNumber` and `useTimeZone` are exported, so host components show values exactly as the columns and entries do.

## Pages, forms and visits

- Resource forms run on `useFormStore` (`lib/form-store.ts`): one Inertia `useForm` keyed by field name with JSON values, which controlled fields read and write. Conditions (`lib/expr.ts`, tested against `crates/halogen-schema/fixtures`) evaluate over the store, and `submit` leaves out the fields they hide or disable. A small standalone form, such as the login, may use Inertia's `<Form>`.
- A table's state is an Inertia visit with `preserveState`, `preserveScroll`, `replace`, and `only` set to the records' props and `query` (`data-table.tsx`). The resource's schema is a `once` prop that the browser keeps between visits. Relationship filters' options arrive in their own `filters` prop, which the records' partial reloads leave out (`writing-laravel-rust-packages`, Inertia from a package).
- Give every prefetched link into a resource `cacheTags={linkCacheTags(panel.path, url)}`, and every write to a resource `invalidateCacheTags: resourceCacheTag(slug)` (`lib/cache-tags.ts`). A visit flushes only the URL it lands on, so an untagged write leaves the sidebar's prefetched list stale.
- Send every request that isn't a visit, such as a select's options or a live field's state, through Inertia's `http` client, never `fetch`. The client carries the XSRF token and runs the app's request handlers. A select's or a filter's server options load through UI SDK's `useAsyncOptions` over that client.
- Never run a background reload (a lazy prop, a poll) during a save: check `isWriting()` or `useIsWriting()` (`lib/writes.ts`). laravel-rust saves the whole session at the end of each request, so the two requests race for the save's flashed toast.
- Title pages `` `${title} · ${panel.brandName}` ``, matching the server's head template.
- The panel's Content Security Policy refuses a `<style>` element without the request's nonce (`style-src-elem`). The page's `<meta property="csp-nonce" nonce="…">` carries it for the whole document. UI SDK reads that tag itself for the `<style>` elements it adds; Inertia's progress bar and error dialog, the chart and the rich editor take it from `cspNonce` (`lib/csp.ts`). Give any other `<style>` element `nonce={cspNonce}`, pass `cspNonce` to a library that injects CSS, or import the library's stylesheet into `app.css`. `style` props need nothing: `style-src-attr` keeps `'unsafe-inline'` (P46). `examples/demo/e2e/csp.spec.ts` fails on any violation.
- Format dates and numbers with `formatDate` and `formatNumber` (`lib/format.ts`). Show a moment in the panel's time zone, `panel.timezone`, which `useTimeZone()` reads and `formatDate` takes as `timeZone`, never in the browser's. A calendar date or a wall time has no zone, so show the day and time it names.

## Live fields

A field with `after_state_updated` carries `live` in its schema. Wire its control through `useLiveField` (`hooks/use-live-field.ts`), which writes the value into the store and calls the store's `updateState` as `live` says: on each change, on blur, or after the debounce.

The store posts the form's state to `{resource}/form-state` through Inertia's `http` client. It applies the answer as follows:

- it merges the answer's `patches` per field (`hidden`, `required`, `disabled`, `options`), and leaves out of the submission the fields a patch hides or disables;
- it sets values only in fields that the user hasn't edited since the request was sent;
- it drops an answer that a later change or a save overtook, and toasts a failed request.

Only one change waits at a time. A save first sends the waiting change and waits for every answer; a change waits for a running save.

## Icons and code splitting

- Render an icon that the schema names (`Icon`) with `components/icon.tsx`. A lucide name loads lucide's `DynamicIcon` on first use. A `custom:<name>` icon (`Icon::custom`) renders the component that the host registered with `registerHalogenIcon`, or an empty placeholder of an icon's size.
- Import an icon that the renderer shows on its own from `lucide-react` by name. Where `Panel::icons` may replace it, render `<AliasedIcon alias="tablesSearchField" fallback={SearchIcon} />`, which reads `panel.icons` from the shared props. For a place that has no alias yet, first add its variant to `IconAlias` in `crates/halogen-schema/src/icon.rs`.
- Every lucide icon is its own chunk named by its content hash (`assets/icons/<name>-<hash>.js`), which the panel serves `immutable`. The icons import lucide's runtime from a separate `icon-runtime` chunk, so a change to the renderer keeps the icons' hashes and the browser's cached copies (D13).
- Load the code of a modal or a heavy field with `import()` and `React.lazy`, as the action modal, the view modal, the command palette, the shortcut sheet, the chart widget, the rich and Markdown editors and the `Toaster` do, so a list loads none of it. UI SDK's entries are split per component, so a chunk carries only the primitives it imports. The `field` group in `vite.config.ts`'s documented chunking options keeps the input and field modules of both UI SDK packages, with `ui/field` and `ui/input`, in one chunk that the list, the forms and the login share.

## Messages

Every text the renderer shows is a message of `crates/halogen/resources/lang/en.json` (D17).

- Look messages up with `const t = useTranslator()` in a component, or `translator(props)` in a page's `layout`, then `t('table.empty', { label })` (`lib/i18n.ts`; keys are typed as `MessageKey`).
- A `count` picks the plural form by the locale's CLDR rules: `t('table.pagination.results', { count })` reads `….one` or `….other`.
- `npm run check` runs `scripts/lint-strings.mjs`, which rejects hard-coded text and messages that nothing looks up, including the default labels a generated shadcn component carries.
- Key names come from UI SDK's `useShortcutHint` and `formatShortcut`, never from the catalog.
- Vitest mocks `usePage` with the `en` catalog (`vitest.setup.ts`).
- Labels from a host's own catalogs (`Panel::catalog`) arrive resolved in the schema; show them as given.

## TanStack Table v9, server-driven

- Register features once at module scope: `tableFeatures({ rowSortingFeature, rowPaginationFeature, columnVisibilityFeature, … })`.
- Build columns with `createColumnHelper<typeof features, Row>()` and `helper.columns([...])`. A plain array that mixes display and accessor columns doesn't type-check.
- Call `useTable({ features, columns, data, manualSorting: true, manualPagination: true, rowCount, state, on*Change })`. State comes from the server's props; each `on*Change` applies `functionalUpdate` and makes a visit.
- Render with `<table.FlexRender header|cell />`. Rows, columns and cells use prototype methods, so never destructure them (`const { getValue } = row` breaks).
- Selection across pages and "all matching" live in `hooks/use-bulk-selection.ts`.

## Building and the dev loop

- `npm run build` writes `crates/halogen/dist`:
  - the stable `app.js`, `app.css` and `fonts.css`, and the hashed chunks and fonts in `assets/`;
  - the `runtime/` entries, which the page's import map gives a host's asset modules (`SHARED_MODULES` in `crates/halogen/src/plugin.rs`, mirrored by `vite.config.ts`) so they share the panel's module instances.
- Each runtime entry is an input of the build under `preserveEntrySignatures: 'strict'`, so Rolldown never moves a shared module into an entry, and no chunk imports `app.js` or `runtime/*.js`, which would load a second instance at a URL without its `?id=`. Only React's entries are generated modules in `vite.config.ts`, because React ships CommonJS, whose export names an ES module must list. `app.js` is the facade of the `app` chunk, the shell that every page loads. The stylesheets are inputs of their own, as a Laravel app's are, so no script loads them. `examples/demo/e2e/asset-delivery.spec.ts` checks the result in the browser.
- Commit `dist` and the demo's theme with every change: run `npm --prefix examples/demo run build:theme` after `npm run build`. The `assets` workflow rebuilds both and fails on any diff.
- `npm run build:lib` builds the library into `packages/react/dist` (`vite.lib.config.ts`), with React and Inertia as peers.
- A change of look shows in the screenshot baselines of `examples/demo/e2e/visual.spec.ts`. Write them again with `npx playwright test --project=visual --update-snapshots` and inspect each one before committing it (`testing-halogen`).
- Dev loop: the demo depends on the workspace crate. Set `APP_DEBUG=true` in `examples/demo/.env` and run `npm run watch`. In a debug build with `APP_DEBUG`, the panel reads `dist` from disk, as `embed!` does, so reloading the browser shows the change. The demo loads its theme in place of `app.css`, so a class change, in Halogen or in a demo component, shows only after `npm --prefix examples/demo run build:theme` runs too.

## Budgets

Each budget is gzipped JavaScript. A budget rises only by a measured amount, with the reason written beside it, and the build's output is checked before a heavy dependency comes in.

- `examples/demo/e2e/posts-table.spec.ts` measures the login page's first load in the browser and holds it under 163 KB.
- `npm run size` runs size-limit over `package.json`'s `size-limit`, and the `assets` workflow fails above any of its three entries:
  - the shell that every page loads (`app.js` with the `app`, Rolldown runtime and icon runtime chunks), under 130 kB;
  - the posts list's page and table chunks, under 25 kB;
  - the posts list's whole first load, under 320 kB: the shell, the layout, the page, the table, and every chunk and icon they import, listed by name in globs. Two chunks are named `dialog`, so the entry also counts the one that loads later. When the list's imports change, the entry's names change with them.

## Checks

- `npm run check` runs, in order:
  - oxfmt and oxlint (D4). `.oxlintrc.json` adds one rule to oxlint's defaults, `no-restricted-imports`, which refuses any import, static or dynamic, of a library that UI SDK replaced, with a message that names UI SDK's replacement.
  - the string lint (`scripts/lint-strings.mjs`, see [Messages](#messages)).
  - `bundle:check`, a `git grep` of `crates/halogen/dist` for UI SDK's `data-agent-` marks, which only its agent, observe and history code carries, so the panel's bundle never ships UI SDK's agent bridge, which comes after v1 (D54). `.gitattributes` marks `dist` binary, so the grep reads it as text.
  - `tree:check`, a `git grep` of tracked and untracked files for the names of the libraries that UI SDK replaced: in `src`, `package.json`, `dist`, the demo's E2E, the user docs, the skills, the bundled agent skill, the READMEs and `SECURITY.md`, leaving out screenshots and fonts. Each pattern is written with a bracket so the script doesn't match itself. History keeps those names, so `CHANGELOG.md` and the roadmap, research and design notes under the root `docs/` aren't searched.
- `npm test` runs Vitest, in jsdom, which has no top layer, animations, scrolling or media queries. `vitest.setup.ts` assigns the stubs of UI SDK's testing guide at a desktop's width, adds `checkVisibility`, `getClientRects` and `ResizeObserver`, and turns on UI SDK's strict mode, so a warning such as an unnamed trigger fails the run. It leaves out the guide's `elementFromPoint` stubs, which make axe read the corpus's CSS-hidden placeholders as focusable. A test of keys sets the platform with `setPlatform("apple")` or `setPlatform("other")` from `@ui-sdk/core/testing`, and a test of a composition runs `checkPattern` on it.
- `npm run types:check` runs `tsc`.
