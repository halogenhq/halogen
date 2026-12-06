---
name: halogen-frontend
description: Works on Halogen's frontend — the framework-free @halogenhq/core in packages/core (the generated schema and page-props types, the form rules, the toasts' queue and placement, the registry, the custom elements' contract, Precision's CSS), the React renderer @halogenhq/react in packages/react (Inertia v3 pages, forms on every page including the login pages, live fields, the date and time pickers, toasts and notification actions, the element host, shadcn's ui-sdk base on UI SDK and UI SDK's docs, the command palette and keyboard shortcuts, TanStack Table v9 server-driven tables with their cards and row expansions), the @halogenhq/conformance suites, the root npm workspaces and the neutrality gate, the renderer's bundle in crates/halogen-react/dist with its code splitting, budgets and checks, the stylesheet that host themes import, the Content Security Policy, icons, messages and dates, UI SDK upgrades, and the dev loop. Use when editing anything under packages/, the root package.json or crates/halogen-react/dist.
---

# Halogen's frontend

Halogen's frontend is divided by whether code knows a UI framework (D57):

- **`@halogenhq/core`** (`packages/core`) knows none. It holds the schema's and the pages' types that Rust generates, the rules that every renderer runs (conditions, form values, drafts, uploads, the requests and writes in flight, the toasts' queue and placement, the translator, dates and numbers), the registry of the host's components, the custom elements' contract, and Precision's tokens and CSS.
- **A renderer** draws the schema with one framework. v1 ships one, React: `@halogenhq/react` (`packages/react`), whose bundle the `halogen-react` crate embeds from `crates/halogen-react/dist`. It holds the pages, layouts, components and hooks, and thin bindings of core's stores.
- **`@halogenhq/conformance`** (`packages/conformance`) holds the framework-free suites that decide when a renderer is complete: the schema corpus and the custom elements' cases, which each renderer runs through a mount of its own.

Halogen has no `resources/js` of its own, which is what the vendored `inertia-frontend` skill describes; where the two disagree, this skill wins. The Rust half of a renderer (the `Renderer` trait, the bundle's route, the import map) belongs to `writing-laravel-rust-packages`.

## The workspaces

The repository's root is an npm workspace. Its `package.json` (`"private": true`) lists `packages/*`, `examples/demo` and `examples/demo/e2e`, with a single `package-lock.json` and a single `.node-version` (Node 24) at the root. The demo takes `@halogenhq/react` as a workspace package, and the root installs `lucide-static`, against whose icons `halogen-schema` checks the schema's.

- **Installing.** Run `npm ci` at the root. A dependency goes in with `npm install <pkg> --workspace @halogenhq/react`, so that the root's lock file records it.
- **Running.** `npm run check`, `types:check`, `test` and `build` at the root run each workspace's script of that name (`--workspaces --if-present`). `--workspace @halogenhq/core`, or another package's name, runs one workspace's.
- **Formatting.** Each package formats with oxfmt under its own `.oxfmtrc.json`, so run `npx oxfmt` from inside the package. Run from the root, it finds no config and rewraps every file at another width.
- **Sources across packages.** The exports of core and of the conformance package carry an `@halogenhq/source` condition that points at their TypeScript sources. The React renderer's Vite and Vitest configs resolve that condition first, so the panel's bundle and the renderer's tests use the workspace's core as written, never its library build.

## No framework outside a renderer

`halogen`, `halogen-schema`, `halogen-macros`, `@halogenhq/core` and `@halogenhq/conformance` never name a UI framework, a framework adapter or a framework-specific library, whether in code, comments, stubs or tests. `neutrality:check`, the first step of the root `check`, holds them to it three ways:

- `git grep -wiE 'react|tsx|jsx|vue|svelte'` over `crates/halogen/{src,tests,resources/views,resources/lang,Cargo.toml}`, `crates/halogen-schema`, `crates/halogen-macros`, `packages/core` and `packages/conformance` must find nothing;
- `npm ls react react-dom vue svelte` in the workspaces of core and of the conformance package must come back empty;
- the `.oxlintrc.json` of each of those two packages refuses, through `no-restricted-imports`, `react`, `react-dom`, `vue`, `svelte`, every `@inertiajs/*` but `@inertiajs/core`, `lucide-react`, `@lucide/*`, every `@ui-sdk/*` but `@ui-sdk/core`, every `@tanstack/*-table` but `@tanstack/table-core`, `@tiptap/react`, `@tiptap/vue-3` and `recharts`.

Where a piece of code goes therefore follows from what it imports:

| Code | Goes in |
|---|---|
| A wire type, a prop's type, a type a host's component receives | Rust first (`halogen-schema`, exported by ts-rs into core's `schema.gen.ts`); a hand-written type in `packages/core/src` only for framework JSON, such as the paginators |
| A rule over data or the server: a condition, a value's decoding, a request through Inertia's `router` or `http`, a formatter | `packages/core/src`, on `@inertiajs/core` alone, with its Vitest test |
| Anything that renders, a hook, a framework adapter, a framework's lucide or table package | The renderer, `packages/react/src` |
| A store that both need | Its rules in core, and a thin binding in the renderer (`lib/form-store.ts`'s `useFormStore` over Inertia's `useForm`) |

Code that belongs in core moves there, and the renderer imports it from core. Nothing is wrapped: the old path doesn't stay behind as a re-export or an alias, and neither package re-exports the other's names.

## @halogenhq/core

```
src/index.ts         the entry: everything below but the registry
src/schema.gen.ts    written by `cargo test -p halogen-schema`: the schema's types, `PageComponent` and each page's props,
                     `SharedProps`, `VERSION` and `LUCIDE_VERSION`
src/types.ts         the hand-written types beside them, and the `@inertiajs/core` augmentation: `sharedPageProps` is
                     `SharedProps`, `flashDataType` the schema's `Flash`, `layoutProps` `LayoutProps`
src/paginator.ts     Laravel's length-aware, simple and cursor paginators, as framework JSON (D6)
src/components.ts    `AnyComponent`, `isBuiltin` (D1), `LayoutComponent` with `isLayout`, and `isPresented`, the fields
                     that a View page shows as values
src/custom.ts        what a host's components receive: `CustomFieldProps`, `CustomColumnProps`, `CustomEntryProps`,
                     `CustomWidgetProps`, `RenderHookProps`, `CustomPageProps`, data and callbacks only
src/elements.ts      the custom elements' contract: `HalogenFieldElement` and the other kinds, `HALOGEN_CHANGE`,
                     `HALOGEN_LAYOUT`
src/registry.ts      `@halogenhq/core/registry`
src/form-store.ts    a form's rules: JSON values, value decoding, multipart while files are pending (D14)
src/expr.ts          conditions, tested against `crates/halogen-schema/fixtures/{expr,field-state}-cases.json`
src/i18n.ts          the translator, `MessageKey`, and CLDR plurals
src/format.ts        `formatDate` and `formatNumber`
src/writes.ts, remember.ts, upload.ts, toast.ts   the requests and writes in flight, drafts, uploads, and the toasts'
                     queue and placement with the drawer's opener, on `@inertiajs/core`'s `router` and `http`
src/cache-tags.ts, csp.ts, derive.ts, errors.ts, login.ts, member.ts, prose.ts, record.ts, table-layout.ts, url.ts,
user-storage.ts, width.ts
css/tokens.css, preset.css, fonts.css   Precision (see Styling)
```

- **Exports.** `.`, `./registry`, `./tokens.css`, `./preset.css` and `./fonts.css`. The library build (`npm run build --workspace @halogenhq/core`) uses Vite's library mode with `unplugin-dts`, and ships the `en` catalog, which types `MessageKey`.
- **Dependencies.** Core peers on `@inertiajs/core` alone and depends on nothing that renders. When code moves into core, a library it needs, such as `marked` or `dompurify`, moves with it.
- **Tests.** Vitest in Node, with no framework anywhere in the workspace's resolution, `tokens.test.ts` included.
- **Generated types.** Never edit them by hand. Change the Rust type and run `cargo test -p halogen-schema`, which rewrites a stale `schema.gen.ts` and fails once, so that the second run passes. `halogen::testing` deserializes every page's props into their Rust type with unknown fields denied, so a key renamed on one side alone fails a demo feature test or `tsc`.

## The registry and custom elements

A host's asset module registers its components in core's registry, which the page's import map resolves to the panel's single copy. Registering imports nothing of a framework, so a module's calls read the same whatever the renderer.

- **Components and pages.** `registerHalogenComponent(name, () => import('./map-picker'))` registers the loader of a renderer's component for a custom field, column, entry, widget or render hook, and `registerHalogenPage(name, load)` that of a custom page. The React renderer wraps each loader in `React.lazy` once per name (`lib/registry.ts`'s `hostComponent`).
- **Elements.** `registerHalogenElement(name, tag, load)` registers a custom element, which every renderer hosts. `name` is the server's `COMPONENT`, `tag` the element's name, and `load` imports the module that calls `customElements.define(tag, ..)`. A tag without a hyphen, a tag under Halogen's own `halogen-` prefix, and a name already registered are refused.
- **Icons.** `registerHalogenIcon(name, iconNode)` registers an `Icon::custom` icon as lucide's icon node (`[tag, attributes][]`, the format of `lucide-static`'s `icon-nodes.json`), which every lucide package can draw.
- **Refusals and reads.** Each register function throws on a built-in's name, on a name in Halogen's `Halogen/` namespace where that applies, and on a name registered twice. A renderer reads the registry through `registeredComponent`, `registeredPage`, `registeredElement` and `registeredIcon`, and loads the panel's modules with `loadAssetModules`.
- **Loading an element.** Elements load on first use, through `defineHalogenElement(name)`. It imports the module once and resolves to the tag once `customElements.get(tag)` has it, or to `undefined` when the module fails or defines no such tag, which the renderer shows as `UnknownComponent`. It checks the platform after the import instead of waiting on `whenDefined`, which would hang on a module that defines nothing.

Every renderer honours the same element contract (`src/elements.ts`):

- **Props in.** The renderer sets the kind's props as element properties of the same names, before the element connects and again, in place, on each render, so the element defines a property, with a setter that renders again, for each prop it reads. Three props take other names: a field's `id` is `controlId` and a page's `title` is `pageTitle`, because every element already has properties of those names, and a field's `ariaDescribedBy` is `describedBy`, which a renderer's DOM checks would otherwise refuse as a misspelt ARIA attribute.
- **Events out.** A field dispatches a bubbling `halogen-change` `CustomEvent` whose `detail` is the value, which the form writes as it does a built-in's `onChange`, and the panel takes blur from the native `focusout`. A page element may dispatch `halogen-layout` with its title and breadcrumbs. A custom page's header actions come from the server's props and never from the element, and the renderer draws them in its layout.
- **Light DOM and lifecycle.** The element renders into its light DOM, so that the panel's label and descriptions can name its control by `id` and the theme's utilities style it. `connectedCallback` and `disconnectedCallback` are its mount and unmount.

## The React renderer

### Stack

| Concern | Library |
|---|---|
| Pages and visits | React 19 and `@inertiajs/react` 3.x |
| Build | Stock Vite 8 on Rolldown, Tailwind 4 through `@tailwindcss/vite` |
| Primitives | shadcn's `ui-sdk` base in the `ui-sdk-nova` style (shadcn CLI `4.24.1`), on Vercel's UI SDK: `@ui-sdk/react` and `@ui-sdk/core`, both at exactly `0.1.0-beta.24` (D54) |
| Tables | `@tanstack/react-table`, at exactly `9.3.1` |
| Icons, editors, charts | `lucide-react`, pinned to the lucide release that the schema's icons name; Tiptap for the rich editor; CodeMirror 6 for the code editor and the code entry (`codemirror`, `@codemirror/view`, `@codemirror/state`, `@codemirror/language`, `@codemirror/lang-json` and `@lezer/highlight`); and Recharts under shadcn's `chart.tsx` (D18) |
| Fonts | Inter and JetBrains Mono, self-hosted from Fontsource through core's `fonts.css` |
| Tests and budgets | Vitest in jsdom, Testing Library, axe-core, the conformance suites, size-limit |

Four rules keep the stack whole:

- **UI SDK is the only base.** Every primitive comes from it: the calendar, date picker, time input and slider included, so no date or slider library joins it. Never add another headless library, a second toast, command or shortcut library, or a wrapper that keeps another library's API alive. Where UI SDK lacks something, record the gap and the decision in the phase's spec and file it on vercel-labs/ui. The renderer's `check` refuses the libraries that UI SDK replaced (see [Checks](#checks)).
- **UI SDK is a beta, pinned exactly.** Both packages carry the same version without a caret, since a caret on a prerelease takes the next beta. Upgrade them only as [Upgrading UI SDK](#upgrading-ui-sdk) describes.
- **One TanStack Store.** `@tanstack/react-store` and `@tanstack/store` never become direct dependencies: a second copy silently stops the table's updates (TanStack issue #6677).
- **No React Compiler.** The renderer builds without it, because TanStack Table v9 has open issues against it.

### Layout

```
src/app.tsx            createInertiaApp: page and layout resolution, the host's pages and their header, Inertia's nonce,
                       the router's flash and error toasts, and <Toasts />, which mounts the Toaster with the first toast.
                       No provider wraps the app, and it imports no CSS.
src/index.ts           the library entry (`@halogenhq/react`)
src/css/app.css        the renderer's stylesheet, exported as `@halogenhq/react/app.css`
src/pages/**           PascalCase, one per `PageComponent`: Dashboard, Error, Auth/*, Resources/*, Pages/Show
src/layouts/           app-layout.tsx (the persistent panel layout) and auth-layout.tsx
src/components/        kebab-case: fields/, layouts/, columns/, filters/, entries/, actions/, widgets/,
                       relation-managers/, the renderers (form-renderer.tsx, infolist-renderer.tsx, data-table.tsx
                       with data-table-cards.tsx, data-table-row.tsx and data-table-tabs.tsx),
                       host-component.tsx and host-element.tsx, render-hook.tsx, icon.tsx, toaster.tsx,
                       command-palette.tsx, shortcut-sheet.tsx, and ui/ (shadcn's ui-sdk files)
src/hooks/             use-*.ts: use-live-field, use-key-bindings, use-row-navigation, use-list-announcement, …
src/lib/               the bindings of core: form-store (useFormStore), i18n (useTranslator), format (useTimeZone),
                       toast (toasts with React nodes), writes (useIsWriting, useIsRequesting), registry
                       (hostComponent), and pages.ts; clipboard (copyText, which toasts whether it copied); and
                       code-highlight, the code's colors that the code editor and the code entry share
src/types/index.ts     LayoutProps, core's layout props with React nodes for the header's actions
src/corpus.test.tsx    the binding of @halogenhq/conformance: the mount of each scene, and both suites
```

- **The page map.** `lib/pages.ts` maps each `PageComponent` to its page's loader, typed `satisfies Record<PageComponent, …>`, and `pages.test-d.ts` proves with `@ts-expect-error` that a map missing a page fails `tsc`. A phase that adds a page adds its `PageComponent` variant in Rust and its entry here.
- **The host's pages.** `app.tsx` looks any other name up in the registry. An element page renders through `HostElement` and passes `halogen-layout` on to the layout, and a renderer's page loads through its loader. Both get the panel's header with the `headerActions` of their props, which `PageHeaderActions` draws, as it does a schema page's.
- **Hosting.** `HostComponent` renders a host's component by its registered name: either the lazy component of a loader, or `HostElement`. `HostElement` suspends on `defineHalogenElement`, renders the tag with React 19 assigning the element's properties, maps the three renamed props, takes `halogen-change` through `onhalogen-change` and blur through React's `onBlur` (`focusout`), and renders `UnknownComponent` when the module defines nothing. A field gets the panel's label, helper text and error around it either way.
- **Widths.** A schema `Width`, such as a page's content width or a modal's, becomes a class through core's `MAX_WIDTHS`.

### UI SDK and shadcn's ui-sdk base

`components.json` names the style `ui-sdk-nova`, and `npx shadcn@4.24.1 info --json` reports the base `ui-sdk`. Each file in `src/components/ui` is the registry's thin styled wrapper over a UI SDK entry, such as `@ui-sdk/react/dialog`, with Precision on top: coarse-pointer sizes and 44 px hit areas, the dialog's sheet below `sm`, the toasts' status colors and placement, every schema `Color`, and the catalog's messages for what UI SDK announces.

- **`components/ui` stays as the registry writes it,** plus Precision and small fixes, and holds only the parts that something imports. Add a primitive with `npx shadcn@4.24.1 add <name>` in `packages/react`, delete the `"use client"` directives that the CLI writes even with `rsc: false`, and apply Precision to the file by hand.
- **Upstream bugs in a vendored file** are fixed as the issue describes, in a commit that links the issue, and the registry's fix replaces Halogen's at the next upgrade. The vendored files carry fixes for shadcn-ui/ui#12966, #12974, #12976, #12977, #12982 and #12990, and one with no issue filed yet: `button-group.tsx` keeps its focus and last-part rules off an open menu inside the group.
- **Halogen's components build on `components/ui`.** A few import a UI SDK entry directly, where no shadcn file exists or where they need its API: `@ui-sdk/react/toolbar` and `@ui-sdk/react/toggle` for the editors' toolbars, `@ui-sdk/react/async-options` for options from the server, `SelectClear` from `@ui-sdk/react/select`, `@ui-sdk/react/date-picker` and `@ui-sdk/react/time-input` for the date and time pickers, `SliderValue` from `@ui-sdk/react/slider`, `@ui-sdk/react/shortcuts` and `@ui-sdk/core/shortcuts` for the keyboard, `announce` and `prepareAnnouncements` from `@ui-sdk/core`, and `@ui-sdk/react/button` in `notification-actions.tsx`, whose buttons also render inside toasts, outside Inertia's context, where the panel's `Button` can't read its messages.

#### UI SDK's docs

UI SDK ships its documentation inside the package, for the installed version, at `node_modules/@ui-sdk/react/docs` in the repository's root once `npm ci` has run:

| File | Contents |
|---|---|
| `llms.txt` | The index: how React renders a primitive, the shared conventions, and a link to every page |
| `components/<name>.md` | One component's parts, props, state attributes and keys |
| `hooks/shortcuts.md`, `hooks/async-options.md` | `useShortcut`, `shortcuts`, `useShortcutHint`; `useAsyncOptions` |
| `parts-and-composition.md`, `state-and-events.md`, `styling-and-animation.md`, `popups.md`, `forms.md`, `lists-and-menus.md`, `rendering.md` | The guides |
| `core.md` | Building a component from UI SDK's behaviors |

A shadcn file's name can differ from its page's: `ToggleGroup` is documented in `toggle.md`, `RadioGroup` in `radio.md`, and `DropdownMenu` in `menu.md`. The testing guide, with the jsdom stubs, strict mode and `checkPattern`, is `node_modules/@ui-sdk/core/skills/ui-sdk/references/testing.md`.

Read the page before you use a prop or a part that the shadcn file doesn't already use. Never read `dist/` for the API, and never write UI SDK's API from memory: it is a beta, and the docs in `node_modules` are those of the pinned version.

#### Conventions

These are shadcn's rules for the ui-sdk base (`skills/shadcn/rules/ui-sdk.md` on shadcn-ui/ui), as Halogen applies them:

- **Composition.** Parts compose through `render={<Link … />}`; the base has neither `asChild` nor `nativeButton`. The rendered element keeps its own semantics, so an `<a>` remains a link.
- **No providers.** UI SDK needs no tooltip, direction, CSP or toast provider, and the app mounts none. Components read the direction from `<html dir>`, which `app.tsx` keeps in step with the page's locale.
- **Values.** `Select` takes `placeholder` on its root, and `items` when its options come from data, so that `SelectValue` shows a label before the list opens. A slider's value keeps its shape, a number for one thumb and an array for a range, and `ui/slider.tsx` renders a thumb for each of the names in its `thumbs`. Accordion and ToggleGroup values are strings, a select-all checkbox passes `checked="indeterminate"`, dates are ISO strings, a range of dates is `[start, end]` or `null`, a time is `HH:MM` or `HH:MM:SS`, and a `ComboboxChip` takes the `value` it stands for. `onValueChange` receives `(value, details)`, and `details.reason` says why the value changed.
- **WAI-ARIA's patterns.** Each composition passes `checkPattern` from `@ui-sdk/core/testing` for its pattern, and its test runs it. A form's select is the select-only combobox, so it keeps the focus on its trigger with `virtualFocus`. A combobox always renders its `ComboboxContent` and `ComboboxList`, even without options, so that its `aria-controls` names a list. A tab list has a name, and each tab controls a `TabsContent`. An alert dialog always has its `AlertDialogDescription`.
- **Names.** A control that a `<label for>` can't name takes `aria-label`: a time input is a group of spinbuttons, a slider's thumbs are range inputs inside it, and the code editor's content is CodeMirror's own element. The calendar's trigger, and its previous and next buttons, take their names from the catalog.
- **Tooltips on touch.** A tooltip that explains something, such as a table header's, is UI SDK's `toggleable` tooltip on a button: it shows on hover and focus, and a press opens and closes it, since a touch screen has no hover (`data-table.tsx`'s `HeaderTooltip`).
- **The top layer.** Popovers, menus, selects, tooltips and dialogs render in place and open in the browser's top layer, without a portal. A parent's rule for its children (`*:`, `space-y-*`, `divide-y`, `& > *`) also matches open content, so write it to skip `[popover]`, as `field.tsx` does with `*:not-[:where([popover])]:w-full`. An ancestor's `overflow-hidden` doesn't clip a popup and `z-*` doesn't order one, so never add either for that reason. A dialog that holds a form never renders inside another form: render it outside, or move it with `container`.
- **Placement.** `side` is one of `top`, `bottom`, `left`, `right`, `start` and `end`. An open popup's `data-side` is always a physical side, so its styles use `data-[side=left]:` and `data-[side=right]:`, while every other style uses logical sides (`ms-`, `pe-`, `start-`, `text-start`).
- **State attributes.** A state is styled through UI SDK's attributes: `data-open`, `data-closed`, `data-starting-style`, `data-ending-style`, `data-checked`, `data-unchecked`, `data-indeterminate`, `data-pressed`, `data-disabled`, `data-highlighted` and `data-selected`. The boolean ones hold an empty string. Tailwind compiles `data-pressed:` into the presence test `[data-pressed]`, so that form and the bracket form `data-[selected]:` both match, and neither may test for `=true`. Entry and exit animate with `data-starting-style` and `data-ending-style`, because `data-closed` doesn't keep an element mounted while it exits. `data-slot` is the part's own, so an element of Halogen's is marked with another attribute, and no theme or scenario targets `data-slot`.
- **Dialogs below `sm`.** Precision's drawer is a rule of width (D45), so `ui/dialog.tsx` passes `presentation="sheet"` below `sm` (`useIsMobile('sm')`) and `dialog` from `sm` up, instead of UI SDK's touch-based `auto`.
- **Focus.** While a modal is open, the rest of the page is inert. Its `initialFocus` follows P35: a danger confirmation's heading, and otherwise the submit button or the first field. A dialog that a menu item opened hands `finalFocus` back to the menu's trigger, or to the nearest element once the trigger is gone.
- **Announcements.** Every string that UI SDK announces comes from the catalog. The wrappers in `components/ui` pass `pendingAnnouncement={t('controls.pending')}`, and the combobox and the command take their list announcements from `use-list-announcement.ts` (`controls.*`). A change that the focus didn't move to, such as the records a search returns or the step a wizard lands on, is announced with `announce()` from `@ui-sdk/core`, and the layout prepares its live regions with `prepareAnnouncements` before the first message. A toast announces itself, a danger toast assertively.

## Pages, forms and visits

### Visits and requests

- **Cache tags.** Every prefetched link into a resource gets `cacheTags={linkCacheTags(panel.path, url)}`, and every write to a resource `invalidateCacheTags: resourceCacheTag(slug)` (core's `cache-tags.ts`). A visit flushes only the URL it lands on, so a write without tags leaves the sidebar's prefetched list stale.
- **Requests that aren't visits,** such as a select's options or a live field's state, use Inertia's `http` client and never `fetch`, because the client sends the XSRF token and runs the app's request handlers. Server options of a select or a filter load through UI SDK's `useAsyncOptions` on top of that client.
- **Writes and other requests.** laravel-rust saves the whole session at the end of each request, so two requests that overlap race for a save's flashed toasts and errors (U19). The panel keeps them apart both ways. A background request (a lazy prop, a poll, a field's options) never starts during a save: it checks core's `isWriting()` or the renderer's `useIsWriting()`, or waits for `afterWrites()`. A save never starts while another request is in flight, such as the badges that each page reloads as it lands, which a save that another overtook would otherwise race as it sends itself again: the form store holds it back until core's `isRequesting()` turns false, which counts the router's visits from their `start` to their `finish` and the `http` client's requests through its handlers.
- **Titles.** A page's title is `` `${title} · ${panel.brandName}` ``, as the server's head template writes it.
- **Dates and times.** Dates and numbers go through `formatDate` and `formatNumber`. A moment shows in the panel's time zone, `panel.timezone`, never the browser's: `useTimeZone()` reads it, and `formatDate` takes it as `timeZone`. A calendar date or a wall time belongs to no zone, so it shows the day and time it names.

### Forms

Every form that the server lays out runs on the renderer's `useFormStore` and renders through `FormRenderer`. The store is a binding over a single Inertia `useForm`, keyed by field name with JSON values, and its rules (the values, their decoding, what `submit` sends) are core's `form-store.ts`. The controlled fields read and write the store, conditions (core's `expr.ts`) evaluate over it, and `submit` leaves out the fields that conditions hide or disable.

- **The login pages** follow the same path. Their forms are built by the host's `Login` and reset types, and `pages/Auth/*` seed the store, render the form, and post it with the store, adding what the page carries outside the form, such as a reset's token.
- **Controls by chunk.** `FormRenderer` draws a text input, a textarea, a checkbox, a toggle, the light layouts (section, grid, group, flex, fieldset and fused group) and the content components with the form. Every other control, the tabs, the wizard, the entries and a View page's values are `React.lazy` components over the `import()` loaders of its `chunks` map, so a page loads only what its schema draws, and the login form loads none of them. As it mounts, the form starts the loader of every component in its schema, nested ones included, so the fields inside a lazy layout don't wait for the layout's chunk. A field holds its place while its chunk loads with its label and a box of `--control-h` (`FieldPlaceholder`), an editor with its label, toolbar row and body (`EditorPlaceholder`), and tabs or a wizard with their row and a block (`LayoutPlaceholder`). A chunk that has loaded renders at once on the next form, with no placeholder.
- **Form actions.** `fields/form-actions.tsx` holds the form's store in context and decides which hint, affix and row actions show. Their triggers, with the action's menu, tooltip and confirmation, are `fields/form-action-trigger.tsx`, which loads with the first action that shows, behind a skeleton of the trigger's size.
- **Passwords.** A password `TextInput` with `revealable` shows a button that reveals what was typed. Its `autoComplete` comes from the schema's `autocomplete`, or is `new-password` when the schema sets none. The profile's password update draws its own inputs with the same button, unless `panel.withoutRevealablePasswords`.
- **Dates and times.** `fields/date-time-picker.tsx` draws UI SDK's `DatePicker`, with its input, its trigger and `ui/calendar.tsx`'s `CalendarMonths` in its popup, and a `TimeControl` beside it: UI SDK's `TimeInput`, or with an hours or minutes step and no seconds step, a select of the stepped times. `native` draws the browser's input instead. `usePickerParts` turns the wire value, an ISO instant in UTC, a wall time or a date, into the date and the time that the picker shows in its zone, and writes them back, so `TimePickerField` and the range share the logic. A `DateRangePicker` is a layout in core's `LayoutComponent` whose two children are the pickers of its ends: `FormRenderer`'s `RangeField` binds each end to the store as a field of its own, with its own error, and `fields/date-range-picker.tsx` draws one `DatePicker` in `range` mode over both.
- **Code.** `fields/code-editor.tsx` mounts a CodeMirror `EditorView` once, follows a value that it didn't write by replacing its text, and reconfigures its compartments when the field's name, description or read-only state changes. Like every heavy control, it loads from its own chunk, so only a form that holds one loads CodeMirror. The editor and `entries/code-entry.tsx` color the code with `lib/code-highlight.ts`, a CodeMirror `HighlightStyle` on Precision's `-text` tokens, which takes the place of CodeMirror's default style, drawn for a light page.

### Live fields

A field with `after_state_updated` carries `live` in its schema. Its control is wired through `useLiveField` (`hooks/use-live-field.ts`), which writes the value into the store and calls the store's `updateState` when `live` says: on each change, on blur, or once the value has stopped changing for the debounce.

The store posts the form's state to `{resource}/form-state` through Inertia's `http` client, and applies the answer:

- it merges the answer's `patches` field by field (`hidden`, `required`, `disabled`, `options`), and leaves the fields that a patch hides or disables out of the submission;
- it sets values only in the fields that the user hasn't edited since the request went out;
- it drops an answer that a later change or a save has overtaken, and toasts a failed request.

At most one change waits at a time. A save sends the waiting change first and waits for every answer, and a change in turn waits for a save that is running.

### Tables: TanStack Table v9, driven by the server

- **State.** A table's state changes through an Inertia visit with `preserveState`, `preserveScroll`, `replace`, and `only` set to the records' props and `query` (`data-table.tsx`). The resource's schema is a `once` prop that the browser keeps between visits. A relationship filter's options arrive in a `filters` prop of their own, which the records' partial reloads leave out (`writing-laravel-rust-packages`, Inertia from a package).
- **Features.** Register them once, at module scope: `tableFeatures({ rowSortingFeature, rowPaginationFeature, columnVisibilityFeature, … })`.
- **Columns.** Build them with `createColumnHelper<typeof features, Row>()` and `helper.columns([...])`. A plain array that mixes display and accessor columns doesn't type-check.
- **The table.** Call `useTable({ features, columns, data, manualSorting: true, manualPagination: true, rowCount, state, on*Change })`. The state comes from the server's props, and each `on*Change` applies `functionalUpdate` and makes a visit.
- **Rendering.** Render with `<table.FlexRender header|cell />`. Rows, columns and cells use prototype methods, so never destructure them (`const { getValue } = row` breaks).
- **Selection and layout.** Selection across pages and "all matching" live in `hooks/use-bulk-selection.ts`, and the layout of a user's columns in core's `table-layout.ts`.
- **Cards.** Below `sm` (`useIsMobile('sm')`), unless the table sets `withoutStackedOnMobile`, and at every width for a table with a `columnsLayout`, `DataTable` draws its rows as cards: `DataTableCards` (`data-table-cards.tsx`) lists the same TanStack rows in the fields' `GridLayout`, at the table's `contentGrid`, with the same selection, row actions and `RowsContext` as the rows, and lays a `columnsLayout`'s `split`, `stack` and `panel` out, a collapsible panel on `ui/collapsible.tsx`. Cards have no header, so `CardsSort` draws a `Select` of the sortable columns in each direction, which makes the same visit as a header's sort. Each card's title link stays in the tab order, since no row takes the focus.
- **Clicks and tints.** A row holds its record's link only while `recordClick` is `page`; `forwardToRowLink` passes a click in the row's cells on to that link, and leaves alone the cells' own controls, the cells marked `data-without-click` and a click that ends a text selection. Under `select`, `expand` and `preview`, the row toggles its selection, its expansion or the lazy `ViewModal` instead. A record's `$color` and the table's `striped` tint a row, its pinned cells included, with a color's `-subtle` surface or `bg-inset` (`ROW_TINTS`).
- **Expansion.** A table with an `expansion` infolist gets a pinned column of `ExpandToggle`s at its start. `RowExpansion` (`data-table-row.tsx`) loads the record's entries as the list page's optional `expansion` prop, through Inertia's `http` client, as a partial request for `Halogen/Resources/Index` with `expand=<key>`, so the page, its URL and its other props stay as they are, and renders them with `InfolistRenderer`. An embedded table, a widget's or a relation manager's, has none.
- **Read-only.** A read-only table's props arrive without actions, states or selection, so the renderer draws what the props hold and decides nothing of its own; the server refuses the runs.
- **Tabs.** A list with tabs loads `data-table-tabs.tsx` with `React.lazy`, and shows its list below a row as tall as the tabs while they load; a list without tabs loads none of their code.
- **Pagination.** The panel draws its own previous, next and page-size controls (`data-table-pagination.tsx`) from the paginator's links and cursors, since Laravel's simple and cursor paginators have no page count for UI SDK's Pagination.

### Toasts and notifications

Core's `toast.ts` knows no framework. It tells the renderer when to mount its toaster (`requestToaster`, `hasToasts`), gives the toaster the page's messages (`toastTranslator`) and the panel's placement (`toastPlacement`, from `panel.notificationsPosition`, split into a side and a logical alignment), both following the router's visits, and carries `openDatabaseNotifications()` to whichever drawer subscribed with `subscribeToDatabaseNotificationsOpen`.

The renderer draws the toasts:

- **The toaster.** `components/toaster.tsx` holds UI SDK's queue, `toaster = createToaster<ReactNode>()`, and the `Toaster`, which renders shadcn's ui-sdk `ToastRegion` over that queue at the placement's `side` and `align`. `ui/toast.tsx` turns those into `data-side` and `data-align` rules with logical insets, and stacks the toasts away from the edge they show on.
- **A toast's content.** The region is named from the catalog (`notifications.heading`). Each toast shows its status's icon in the status's color, or the notification's own icon and color, then the title, the body, the notification's actions, the renderer's own button (such as Retry), and the close button. A notification's `color` tints the toast with that color's `-subtle` surface and a border, and turns its description to `text-foreground/80`, which keeps 4.5:1 on the tint.
- **Showing one.** Call `toast()` from the renderer's `lib/toast`, which `@halogenhq/react` also exports for host code. It takes a schema `Notification` (status, title, body or `bodyHtml`, color, icon, icon color, duration or `persistent`, actions) and an optional `button`, and maps `danger` to UI SDK's `error` type and `persistent` to an infinite duration. A `bodyHtml` is HTML that the server rendered from Markdown and sanitized, so it renders as given, in `proseClass`; the drawer of database notifications renders it the same way.
- **Flashed toasts.** A response flashes its toasts as `flash.toasts`: every toast that its request sent, in order (`Notification::send` in Rust). `app.tsx`'s `flash` event shows each of them, and its `httpException` event shows a refused request's, the flashed `toasts` of a `429` or else the refusal's own toast. Core's `failed()` (`writes.ts`) reads a danger toast among them as a write's failure.
- **Actions.** `components/notification-actions.tsx` renders a notification's actions: a link for a `url`, and a button for a `runUrl`, which posts to the record action's endpoint with `router.post(runUrl, {}, { preserveScroll: true })`, closing the toast first when `shouldClose` says so. The server's answer, a toast or a redirect, comes back as any action's does.
- **Loading.** The `Toaster` and its queue stay out of the first load. `app.tsx` mounts `<Toasts />` once `hasToasts()` turns true, and the layout preloads the toaster's code after it paints, so a toast still shows once the network is gone. UI SDK's queue keeps a toast until a region shows it, so a toast added while the `Toaster` loads shows as it mounts.
- **Outside the app.** The region renders beside the Inertia app, not inside it, so it reads the page's messages through `toastTranslator()`, which follows the visits, and its buttons are UI SDK's `Button` in `buttonVariants`' styles.
- **The bell and the drawer.** The bell (`database-notifications-trigger.tsx`) shows the shared `unreadDatabaseNotificationsCount`, which `use-database-notifications.ts` polls alone, never during a write, and the drawer (`database-notifications.tsx`) loads the list as the optional `databaseNotifications` prop. A count of `null` means the server's store failed, and hides the bell rather than failing the page.

### Keyboard shortcuts and the command palette

Shortcuts run on UI SDK's shortcuts (`hooks/shortcuts.md`) and use its syntax: the modifiers `mod`, `alt` and `shift`, in that order, then the key, joined by `+`, as in `mod+shift+p`. Several bindings of one action are separated by spaces, as in `p mod+shift+p`, and `?` is written as the character. The schema's `KeyBinding` serializes to exactly this string (`crates/halogen-schema/src/components/key_binding.rs`), so the renderer registers `action.keyBindings` as they arrive, without translating them.

- **`useKeyBindings`** (`hooks/use-key-bindings.ts`) holds each binding in `shortcuts.register` for as long as its component is mounted. A binding in a table's row has a scope of its own, which `shortcuts.setScope` switches on while that row holds the focus, and `when` keeps back an action that is disabled or running. The keys go to UI SDK as a function, `availableKeys`, which it calls on every press, so the single-key preference (WCAG 2.1.4, stored under `halogen:single-key-shortcuts`) takes effect at once: it drops an action's single-key bindings and keeps its combinations.
- **In fields,** UI SDK's default `allowInInput: "modifier"` gives the panel's rule: a binding with ⌘, Ctrl or Alt runs in a text field, and a single key doesn't. When keys collide, the topmost open layer wins, so the page's shortcuts pause under a modal, and a key that the focused control handles stays with it.
- **The panel's own bindings,** which no action may take (the builder's boot check refuses it), are `mod+k` for the command palette and `?` for the shortcut sheet (`layouts/app-layout.tsx`, marked `isPanel`), and `mod+s` on the create and edit forms (`components/resource-form.tsx`).
- **The command palette** (`components/command-palette.tsx`) is shadcn's ui-sdk `command`, on `@ui-sdk/react/command`. It is a `CommandDialog` of groups, filtered by UI SDK's fuzzy match over each item's label and `keywords`, and an item's `shortcut` names its keys to screen readers as well.
- **The shortcut sheet** (`components/shortcut-sheet.tsx`) lists what `shortcuts.list()` says can run as the sheet opens, so a row's bindings appear only while a row holds the focus. It writes each binding with `useShortcutHint`, as `⌥⇧P` on Apple devices and `Alt+Shift+P` elsewhere, with its `ariaKeyshortcuts` for screen readers. Key names always come from `useShortcutHint` or `formatShortcut`, never from the catalog.
- **Row navigation** (`hooks/use-row-navigation.ts`) tests its `ROW_KEYS` with `matchesShortcut` from `@ui-sdk/core/shortcuts`. It ignores a key pressed in a field or in an open popup, whose keys bubble through the row because the popup renders in place.
- **Punctuation with Alt or Shift.** UI SDK matches `,`, `.` and `/` only by the character they type, which Alt and Shift change (vercel-labs/ui#1974). The boot check therefore refuses those keys with Alt, and `,` and `.` with Shift (`crates/halogen/src/action/key_binding.rs`). `use-key-bindings.test.tsx` runs every such combination through `matchesShortcut` on both platforms and two layouts, so it fails once a UI SDK release fixes the issue, and the refusal goes with it.

## Styling: the Precision tokens

Halogen's look is the Precision design system (D45). Its tokens are core's, so every renderer draws the same panel. Every color, surface, line, font, radius, shadow, duration and density is a CSS variable in `packages/core/css/tokens.css`, under `:root` for light and `.dark` for dark, together with the `@layer base` rules that belong to every renderer (the focus ring, hit areas, reduced motion). `preset.css` maps the variables to Tailwind utilities, with the variants and animations that the components use, and `fonts.css` holds the Fontsource faces.

Style only with these utilities, and never hard-code a color, a size or a duration. A value without a token gets one: its value in `tokens.css` and its utility in `preset.css`. A host's theme compiles both files, so it gets the utility too. Between renderers, the theme contract is Tailwind 4, these tokens and the `data-halogen-*` hooks, while `data-slot` is a renderer's internals. A library that styles its own elements in JavaScript, as CodeMirror does with `EditorView.theme` and a `HighlightStyle`, reads the tokens' CSS variables, such as `var(--color-foreground)`, `var(--color-success-text)` and `var(--font-mono)`, so it follows the theme and the dark mode.

- **Colors.** Each of `primary`, `success`, `warning`, `info`, `danger` and `gray` comes in five slots: the solid `bg-{c}`, `text-{c}-foreground` for text on the solid, `bg-{c}-hover`, the tint `bg-{c}-subtle`, and `text-{c}-text` for text and icons on a surface. Colored text always takes `-text`: the solid is tuned to 3:1 for fills and boundaries, not to the 4.5:1 that text needs. The schema's `Color` becomes these classes through the renderer's `components/columns/color.tsx`, and the chart's variables through `components/widgets/chart-color.ts`.
- **Surfaces and lines.** The five surfaces are `background`, `inset` (`muted`), `card`, `popover` and `input`. `border-border` separates surfaces, `border-input-border` outlines a control, `border-border-strong` marks a boundary that must stand out, and `bg-overlay` lies behind a modal. The sidebar's tones come from the same neutrals.
- **Density.** Controls, hit targets, rows and navigation items take their sizes from `--control-h` (with `-sm` and `-lg`), `--hit`, `--row-h` and `--nav-item-h`. On a coarse pointer, controls, hit targets and navigation items grow to 44 px, and `data-density="comfortable"` on a container adds 4 px to its controls and rows. A small control keeps its own size and gets the `hit-area` utility, which stretches its target to `--hit`: 24 px with a mouse and 44 px on a coarse pointer. A tab draws the selected tab's line with its own `::after`, so a horizontal tab list grows instead, from 36 px to 48 px on a coarse pointer (`pointer-coarse:`).
- **Motion.** `--duration-fast`, `--duration-base` and `--duration-slow`, with `--ease-out` and `--ease-in`. Under `prefers-reduced-motion`, the durations shorten and tw-animate's slides, zooms and spins stop. A component's own transitions take `motion-reduce:` variants, as `ui/toast.tsx`'s do.
- **Fonts.** Inter is `font-sans`, JetBrains Mono `font-mono`, and the system serif `font-serif`. Each font ships as a file in the bundle's `assets/` (`assetsInlineLimit: 0`), since the panel's `font-src 'self'` refuses `data:` URLs.
- **Server overrides.** After the page's stylesheet, `crates/halogen/src/branding.rs` writes a nonced `<style>`. From one brand color, `Panel::colors` derives every slot of that color in both modes, shifting each slot's lightness until it meets its contrast, and `Panel::font`, `mono_font` and `serif_font` set the font families. Components read the variables and never assume what they hold. The shell's first paint (`crates/halogen/resources/views/app.html`) reads only core's tokens.
- **Contrast test.** `packages/core/src/tokens.test.ts` reads the tokens from `tokens.css` and measures them with culori's `wcagContrast`: every text pair at 4.5:1, and every boundary, focus ring and chart mark at 3:1, in both themes. When it fails, the token changes, never the test.

## The stylesheet, host themes and CSS hooks

- **`app.css`** is the renderer's stylesheet, `@halogenhq/react/app.css` (`halogen_react::React::STYLESHEET`), which is why the package ships `src`. Its first line, `@layer ui-sdk;`, declares the cascade layer where UI SDK puts the CSS its components need, such as keeping a closed popup hidden. Declared first, that layer sits under every other, so every class of Halogen's and of a theme wins over it. The file then imports `tailwindcss` with `source(none)`, core's `preset.css` and `tokens.css`, adds `@source '..'`, the renderer's components relative to the file, which Tailwind finds wherever npm installs the package, and closes with the rules of its own components.
- **A host's theme** (`make:halogen-theme`, `Panel::theme`) begins with `@import '@halogenhq/react/app.css'`, for the layer's sake, and adds an `@source` for the host's components. `make:halogen-theme` writes it from the renderer's `theme.css` stub and its `STYLESHEET`. The panel loads the compiled theme in place of the bundle's `app.css`. Tailwind compiles Halogen's classes and the host's in one pass and in its own order, so a host's `border` can't land after Halogen's `data-checked:border-4` and beat it. A theme changes no color or size unless its author overrides a token under `:root` or `.dark`.
- **`fonts.css`** stays out of `app.css`. The panel links the bundle's `fonts.css` before the page's stylesheet, whichever that is, so the font files keep their hashed URLs under `/vendor/halogen-react/assets/`, which a host's Tailwind CLI wouldn't copy.
- **Rebuilds.** Halogen's classes are compiled into a theme, so any change to Halogen means rebuilding it. Every change to `packages/core` or `packages/react` rebuilds and commits the demo's theme (`examples/demo/resources/css/halogen/theme.css`, compiled to `examples/demo/public/build/halogen/theme.css`), and the `assets` workflow fails when the committed file drifts.
- **CSS hooks** are API that never changes, since host themes target them and every renderer has to render them: `data-halogen-layout` on the layout's root, `data-halogen-navigation` on the sidebar's nav, `data-halogen-page-header` on the heading and its actions, `data-halogen-table` on `DataTable`'s root, and `data-halogen-form` on `FormRenderer`'s grid. None of them is ever renamed or moved, and `examples/demo/e2e/custom-components.spec.ts` checks them in each renderer's project.

## Host code's API

`@halogenhq/core`, `@halogenhq/core/registry`, `@halogenhq/react` and `@halogenhq/react/app.css` are stable API, documented in `crates/halogen/docs/panel.md`, `actions.md`, `plugins.md` and `renderers.md`. A host's asset modules import the packages through the page's import map, and its theme imports the stylesheet.

- **From core:** the schema types, the props that each kind of component receives, the element types, `formatDate`, `formatNumber`, the translator and `openDatabaseNotifications()`, and the registry from `./registry`.
- **From the React renderer:** `index.ts` exports the layout (`AppLayout` and `LayoutProps`), `DataTable`, `FormRenderer` with `useFormStore`, `Icon`, `UnknownComponent`, `toast`, the hooks (`useTimeZone`, `useTranslator`, `useAppearance`, `useBulkSelection` and the others), and, under their shadcn names, the `components/ui` parts that host code composes: alert, alert dialog, avatar, badge, breadcrumb, button, card, checkbox, collapsible, combobox (with its chips and `useComboboxAnchor`), dialog, dropdown menu, field, input, input group, label, popover, radio group, select, separator, sheet, skeleton, switch, table, tabs, textarea, toggle group and tooltip. They follow UI SDK's parts, so there is no tooltip provider, portal or select scroll button. The button group, calendar, chart, command, kbd, sidebar, slider, toast primitives and toggle stay internal. An exported primitive keeps its props from release to release, so export one only when host code needs it, and change `panel.md`'s list together with `index.ts`.
- **One UI SDK core.** The core holds the page's layers, modals, shortcuts and toasts, and UI SDK's installation guide asks for a single copy. `@ui-sdk/react` and `@ui-sdk/core` stay out of the renderer's `SHARED_MODULES` (`crates/halogen-react/src/lib.rs`) and the import map. A host's components compose the primitives above, which run on the panel's core, and the extensions' Vite config that the renderer's stub writes leaves `/^@ui-sdk\//` external, so a direct import fails as the module loads instead of bundling a second core. A host that needs a primitive that Halogen doesn't export asks for its export (`plugins.md`).

## The Content Security Policy

Under the panel's policy, a `<style>` element needs the request's nonce (`style-src-elem`). The page carries that nonce for the whole document in `<meta property="csp-nonce" nonce="…">`, which core's `csp.ts` reads as `cspNonce`.

- UI SDK reads the tag on its own for the `<style>` elements it inserts, and sets its inline styles through the CSSOM.
- Inertia's progress bar and error dialog take `cspNonce` through `createInertiaApp`'s `nonce`, and so do the chart and the rich editor. The code editor and the code entry pass it to CodeMirror's `EditorView.cspNonce`, which nonces the styles that CodeMirror inserts.
- Any other `<style>` element gets `nonce={cspNonce}`; a library that injects CSS gets `cspNonce`, or its stylesheet is imported into `app.css`. `style` props need nothing, since `style-src-attr` keeps `'unsafe-inline'` (P46).
- A custom element's module loads as any asset module does, as a script of the page's own origin, and `customElements.define` needs no directive of its own.
- Any violation fails `examples/demo/e2e/csp.spec.ts`, which visits every kind of page, a custom element's among them.

## Messages

Every text that the renderer shows is a message of `crates/halogen/resources/lang/en.json` (D17).

- Messages are looked up from the shared props by core's `translator(props)`, with keys typed as `MessageKey`. A component calls the renderer's `const t = useTranslator()` and a page's `layout` calls `translator(props)`, and both then read `t('table.empty', { label })`.
- With a `count`, the locale's CLDR rules choose the plural form, so `t('table.pagination.results', { count })` reads `….one` or `….other`.
- The renderer's `check` runs `scripts/lint-strings.mjs`, which refuses hard-coded text, the default labels that a generated shadcn file carries among it, and messages that nothing looks up. A message that only Rust looks up counts as used when its module is among the script's `panelModules`, as the login pages' `auth.*` messages are. The script reads Rust line by line, so a validation message that a custom rule writes in Rust sits on the same line as its `Message::new(`.
- Names of keys are never messages: they come from UI SDK's `useShortcutHint` and `formatShortcut`.
- In the renderer's Vitest, `usePage` is mocked with the `en` catalog (`vitest.setup.ts`).
- Labels from a host's own catalogs (`Panel::catalog`) arrive resolved in the schema, and are shown as given.

## Icons and code splitting

- **Schema icons.** The schema's `Icon` list is checked against the `icon-nodes.json` of the `lucide-static` release that `LUCIDE_VERSION` names, and the renderer pins `lucide-react` to that release, which `runCorpus` checks. `components/icon.tsx` renders an `Icon`. A lucide name loads lucide's `DynamicIcon` on first use, and a `custom:<name>` icon (`Icon::custom`) draws the icon node that the host registered with `registerHalogenIcon` through lucide-react's `Icon`, or an empty placeholder the size of an icon.
- **The renderer's own icons** are imported from `lucide-react` by name. Where `Panel::icons` may replace one, render `<AliasedIcon alias="tablesSearchField" fallback={SearchIcon} />`, which reads `panel.icons` from the shared props. For a place that has no alias yet, first add its variant to `IconAlias` in `crates/halogen-schema/src/icon.rs`.
- **Icon chunks.** Each lucide icon is a chunk of its own, named by its content hash (`assets/icons/<name>-<hash>.js`), which the panel serves as `immutable`. The icons import lucide's runtime from a separate `icon-runtime` chunk, so a change to the renderer keeps the icons' hashes and the browser's cached copies (D13).
- **Lazy code.** Code that a page doesn't draw at first, or that only some pages draw, loads with `import()` and `React.lazy`: the action and view modals, the import dialog, the column manager, the bulk bar, a table's tabs, its cards, their sort and a row's expansion, the command palette, the shortcut sheet, the chart widget, the form's controls and layouts beyond the basic ones (see [Forms](#forms)), the form actions' triggers, the code entry and the `Toaster`. A list loads no form control, and the login form loads its text inputs and checkbox alone. The code editor's chunk carries CodeMirror, about 105 kB gzipped, which only a form with a code editor loads. Each page is a chunk of its own, loaded through the page map. Each `import()` names one module, and Rolldown splits the modules they share by its own rules, with no plugin of Halogen's.
- **UI SDK's chunks.** UI SDK's entries are split per component, so a chunk carries only the primitives it imports, and the shell holds none. Beyond the shell and the icon runtime, the one chunk group, `field` in `vite.config.ts`'s documented `codeSplitting.groups`, keeps UI SDK's input, field context and text control, `@ui-sdk/core`'s input and form behavior, and the panel's `ui/field` and `ui/input` in one chunk, with the kernel they import, which the list, the forms and the login share.

## The conformance suites

`@halogenhq/conformance` is framework-free, after Refine's `@refinedev/ui-tests`, and peers on `vitest`, `@testing-library/dom` and `axe-core`. A renderer binds it in one Vitest file, with a `mount(scene, container)` that renders each scene (a form, an infolist, a list, the widgets, a render hook, a custom page) with the renderer's own components:

- **`runCorpus({ mount, lucide })`** registers one test per case of `corpus/v{N}/*.json`, for every version that the package holds, so a renderer keeps rendering schema N-1. It mounts the case, clicks with `fireEvent`, and asserts the case's role, label and text queries, no console error, no unknown component, and no axe violation at WCAG 2.2 A or AA. `lucide` is the version of the renderer's lucide package, which must be `LUCIDE_VERSION`.
- **`runElements({ mount })`** registers the element fixtures of `@halogenhq/conformance/elements`, one plain custom element per kind, and checks that the renderer hosts each of them, under axe: a field's label names the element's control, its value arrives as a property, `halogen-change` writes the form's value and `focusout` marks it touched; a column's and an entry's value show; a widget's and a render hook's props arrive; a page's `halogen-layout` sets its title, and its header shows the actions of its props, whose modal opens and runs.
- **The corpus** is generated: `cargo test -p halogen --test corpus` writes `packages/conformance/corpus/v{VERSION}` from the real builders, and `halogen-schema`'s `corpus.rs` checks each frozen version against its `v{N}.sha256`. Never edit a case by hand. A frozen file never changes, so a feature that lands while its version is frozen adds its cases in a file of its own, and its checksum line to `v{N}.sha256` (`shasum -a 256 *.json > ../v{N}.sha256` in the version's directory, which leaves the frozen lines as they are).
- **The React binding** is `packages/react/src/corpus.test.tsx`. Its `mount` renders through `FormRenderer`, `DataTable`, `InfolistRenderer`, the relation manager's table, `Widgets`, `RenderHook` and the layout with `PageHeaderActions`, and it runs both suites. The Rust half of the contract is `halogen::testing::assert_renderer_conforms::<React>()`, in `crates/halogen-react/tests/conforms.rs`.

## Building and the dev loop

- **The bundle.** `npm run build --workspace @halogenhq/react`, or the root `build`, writes `crates/halogen-react/dist` under the base `/vendor/halogen-react/`:
  - the files of the contract, `app.js`, `app.css`, `fonts.css` and Vite's `manifest.json` (`build.manifest: 'manifest.json'`), beside `assets/`, which holds the hashed chunks and fonts;
  - the `runtime/` entries, which the page's import map hands to a host's asset modules so that they share the panel's module instances: Halogen's (`runtime/halogen-core.js`, `runtime/halogen-core-registry.js` and `runtime/inertia-core.js`, `SHARED_MODULES` in `crates/halogen/src/plugin.rs`) and React's (`react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react`, `halogen_react::React::SHARED_MODULES`), mirrored by `vite.config.ts`'s `runtime`.
- **Entries.** Each runtime entry is an input of the build under `preserveEntrySignatures: 'strict'`, so Rolldown never moves a shared module into an entry, and no chunk imports `app.js` or `runtime/*.js`, which would load a second instance at a URL without its `?id=`. Only React's entries are generated modules in `vite.config.ts`, because React ships CommonJS, whose export names an ES module has to list. `app.js` is the facade of the `app` chunk, the shell that every page loads, and core's modules join it. The stylesheets are inputs of their own, renamed to the contract's names, so no script loads them. `assert_renderer_conforms` checks that the bundle and its manifest hold every file of the contract and every shared entry, and `examples/demo/e2e/asset-delivery.spec.ts` checks the result in the browser.
- **Committing the output.** `dist` and the demo's theme are committed with every change to core or the renderer: run `npm --prefix examples/demo run build:theme` after the build. The `assets` workflow rebuilds both and fails on any difference.
- **The libraries.** Core's `build` and the conformance package's `build` are Vite library builds into their own `dist/`. The React renderer's `npm run build:lib` builds `@halogenhq/react` for host code into `packages/react/dist` (`vite.lib.config.ts`), with React, Inertia and its dependencies, core among them, external.
- **Screenshots.** A change of look shows in the baselines of `examples/demo/e2e/visual.spec.ts`, under `__screenshots__/react/`. Write them again as `testing-halogen` says, and inspect each one before committing it.
- **The dev loop.** The demo depends on the workspace's crates. Set `APP_DEBUG=true` in `examples/demo/.env` and run `npm run watch --workspace @halogenhq/react`: in a debug build with `APP_DEBUG`, the panel reads the bundle from `halogen_react::React::DIST` on disk, as `embed!` does, so reloading the browser shows the change. The demo loads its theme in place of `app.css`, so a class change, in Halogen or in a demo component, shows only once `npm --prefix examples/demo run build:theme` has run as well.

## Budgets

Each budget counts gzipped JavaScript. A budget rises only by a measured amount, with the reason written beside it, and a heavy dependency's cost is measured in the build's output before the dependency comes in.

- `examples/demo/e2e/posts-table.spec.ts` measures the login page's first load in the browser, the demo's asset module included, and holds it under 240 KB, at 225.8 KB: the shell, the auth layout, the login page, and the form renderer with its text inputs and checkbox, which a form loads with it, while every other control loads from a chunk of its own.
- `npm run size --workspace @halogenhq/react` runs size-limit over the `size-limit` entries of the renderer's `package.json`, and the `assets` workflow fails above any of its three entries:
  - the shell that every page loads (`app.js` with the `app`, Rolldown runtime and icon runtime chunks), under 130 kB;
  - the chunks of the posts list's page and table, under 30 kB, at 29.2 kB: the table's own chunk carries its sticky header and pinned columns, its column groups, the presentation of its cells, its row clicks and tints, its filters and its pagination, which the posts list draws, while its tabs, its cards, their sort and a row's expansion load apart from it;
  - the posts list's whole first load, under 345 kB, at 343.7 kB: the shell, the layout, the page, the table, and every chunk and icon they import, listed by name in globs. Two chunks are named `dialog` and two `select`, so the entry also counts the dialog that the actions load later and the select field's chunk. When the list's imports change, the entry's names change with them: list the static imports of `app.tsx`, the `app-layout` chunk and `pages/Resources/Index.tsx` in `crates/halogen-react/dist/manifest.json`.

## Checks

- **`npm run check`** at the root starts with `neutrality:check` (see [No framework outside a renderer](#no-framework-outside-a-renderer)) and goes on to each workspace's `check`:
  - in core and the conformance package, oxfmt and oxlint (D4), with the `no-restricted-imports` described above;
  - the React renderer:
    - oxfmt and oxlint, whose `.oxlintrc.json` refuses any import, static or dynamic, of a library that UI SDK replaced, with a message that names UI SDK's replacement;
    - the string lint (see [Messages](#messages));
    - `bundle:check`, a `git grep` of `crates/halogen-react/dist` for `data-agent-`, the marks that only UI SDK's agent, observe and history code carries, so that the bundle never ships UI SDK's agent bridge, which comes after v1 (D54); `.gitattributes` marks `dist` binary, so the grep reads it as text;
    - `tree:check`, a `git grep` of tracked and untracked files for the names of the libraries that UI SDK replaced, in the renderer's `src` and `package.json`, core, the bundle, the demo's E2E, the user docs, the skills, the bundled agent skill, the READMEs and `SECURITY.md`, leaving out screenshots and fonts. Each pattern holds a bracket, so the script doesn't match itself. History keeps those names, so `CHANGELOG.md` and the roadmap, research and design notes under the root `docs/` aren't searched;
  - in the E2E, oxlint runs `eslint-plugin-playwright`'s `playwright/no-raw-locators` through its JS plugins, and accepts only the `data-halogen-*` hooks as raw locators (`testing-halogen`).
- **`npm test`** runs each workspace's Vitest. Core's runs in Node. In the renderer, a test that renders declares `// @vitest-environment jsdom`, and jsdom has no top layer, animations, layout, scrolling or media queries. `vitest.setup.ts` assigns the stubs from UI SDK's testing guide that popups and focus need (`showPopover`, `hidePopover`, `getAnimations`, `scrollIntoView`, `checkVisibility`, `getClientRects`, `ResizeObserver`, and `matchMedia` at a desktop's width), and sets `__UI_SDK_STRICT__`, so that a UI SDK warning, such as an unnamed trigger, fails the test. A test of keys sets the platform with `setPlatform("apple")` or `setPlatform("other")` from `@ui-sdk/core/testing`, and a test of a composition runs `checkPattern` on it. A date picker's test types into its input and presses Enter, which commits the date, and picks a day by the calendar's `gridcell` named with its full date. A code editor's test reaches CodeMirror's view with `EditorView.findFromDOM` and dispatches a change, since jsdom can't type into a `contenteditable`. A test that renders a form with a lazy control, layout, entry or form action waits for it with a `findBy` query, or a render helper that awaits the field's group, before it reads the form synchronously, so it passes alone as well as after another test has loaded the chunk.
- **`npm run types:check`** runs `tsc` in every workspace, which includes the page map's type test.

## Upgrading UI SDK

UI SDK moves one beta at a time, on purpose, and never through a version range:

1. Read the GitHub release notes of `@ui-sdk/react` and `@ui-sdk/core` on vercel-labs/ui since the pinned version. Check again the upstream issues that the vendored files work around, the open vercel-labs/ui issues in P58's spec (`docs/roadmap/phases/p58-ui-sdk-base.md`, Gaps), and vercel-labs/ui#1974.
2. In `packages/react/package.json`, move both packages together to the same exact version, then run `npm install` at the root to update its `package-lock.json`.
3. For each component whose API the release notes change, read its page in the installed version's `node_modules/@ui-sdk/react/docs`.
4. With the latest shadcn CLI, run `npx shadcn@<version> add <components> --diff` in `packages/react` to see what the registry changed in each vendored file, and carry those changes by hand into the Precision files. Where the registry fixes an upstream bug that Halogen fixed in its copy, take the registry's fix. Delete any `"use client"` directive that the CLI writes, and confirm that `npx shadcn@<version> info --json` still reports the base `ui-sdk`.
5. Run all of `testing-halogen`'s checks: the root's `npm run check`, `test`, `types:check` and `build`, the budgets, and then the E2E with axe and the visual baselines. Look at every screenshot that changed, then rebuild and commit `crates/halogen-react/dist` and the demo's theme.
6. Raise any budget that the release moves by its measured amount, with the reason. This skill names the pinned version, so the upgrade rewrites it whole, as `AGENTS.md` (User docs and skills) has it, and `CHANGELOG.md` records the upgrade.
