---
name: halogen-frontend
description: Works on Halogen's frontend — the framework-free @halogenhq/core in packages/core (the generated schema and page-props types, the form rules, the requests and writes in flight that share the session, the toasts' queue and placement, the registry, the custom elements' contract, Precision's CSS), the React renderer @halogenhq/react in packages/react (Inertia v3 pages, forms on every page including the login pages, live fields, the date and time pickers, toasts and notification actions, the element host, shadcn's ui-sdk base on UI SDK and UI SDK's docs, the command palette and keyboard shortcuts, TanStack Table v9 server-driven tables with their cards and row expansions), the @halogenhq/conformance suites, the root npm workspaces and the neutrality gate, the renderer's bundle in crates/halogen-react/dist with its code splitting, budgets and checks, the stylesheet that host themes import, the Content Security Policy, icons, messages and dates, UI SDK upgrades, and the dev loop. Use when editing anything under packages/, the root package.json or crates/halogen-react/dist.
---

# Halogen's frontend

One question splits Halogen's frontend in two: does the code know a UI framework (D57)? Three packages follow from the answer.

- **`@halogenhq/core`** (`packages/core`) knows no framework. It holds the types that Rust generates for the schema and the pages, the rules that every renderer runs (conditions, form values, drafts, uploads, the requests and writes in flight, the toasts' queue and placement, the translator, dates and numbers), the registry of a host's components, the custom elements' contract, and Precision's tokens and CSS.
- **A renderer** draws the schema with one framework. v1 ships React's: `@halogenhq/react` (`packages/react`), whose prebuilt bundle the `halogen-react` crate embeds from `crates/halogen-react/dist`. It holds the pages, layouts, components and hooks, and thin bindings of core's stores.
- **`@halogenhq/conformance`** (`packages/conformance`) is the framework-free yardstick of a renderer: the schema corpus and the custom elements' cases, which every renderer runs through a mount of its own, and which it must pass to count as complete.

Other skills own the neighbouring ground. The vendored `inertia-frontend` skill describes an app's `resources/js`, which Halogen doesn't have, and where the two disagree, this skill wins. The Rust half of a renderer (the `Renderer` trait, the bundle's route, the import map) belongs to `writing-laravel-rust-packages`, a component end to end to `halogen-components`, and the test suites to `testing-halogen`.

## Setting up and the dev loop

The repository's root is an npm workspace. Its `package.json` is `"private": true` and lists `packages/*`, `examples/demo` and `examples/demo/e2e`, with one `package-lock.json` and one `.node-version` (Node 24) at the root. The demo depends on `@halogenhq/react` as a workspace package. The root itself installs `lucide-static`, whose icon nodes `halogen-schema` checks the schema's icons against.

- **Installing.** `npm ci` at the root installs every workspace. Add a dependency with `npm install <pkg> --workspace @halogenhq/react`, or the package's own name, so that the root's lock file records it.
- **Running scripts.** At the root, `npm run check`, `types:check`, `test` and `build` run the script of that name in each workspace (`--workspaces --if-present`). Add `--workspace @halogenhq/core`, or another package's name, to run one workspace's.
- **Formatting.** Every package formats with oxfmt under its own `.oxfmtrc.json`, so run `npx oxfmt` from inside the package. From the root, oxfmt finds no config and rewraps every file at another width.
- **Sources across packages.** The exports of core and of the conformance package carry an `@halogenhq/source` condition that points at their TypeScript sources. The React renderer's Vite and Vitest configs resolve that condition first, so the panel's bundle and the renderer's tests use core as the workspace holds it, never its library build.
- **The dev loop.** The demo depends on the workspace's crates. Set `APP_DEBUG=true` in `examples/demo/.env` and run `npm run watch --workspace @halogenhq/react`. A debug build with `APP_DEBUG` reads the bundle from disk at `halogen_react::React::DIST`, the directory that `embed!` embeds, so reloading the browser shows a change. The demo loads its theme in place of `app.css`, so a class change, whether in Halogen or in a demo component, shows only after `npm --prefix examples/demo run build:theme` as well.

## No framework outside a renderer

`halogen`, `halogen-schema`, `halogen-macros`, `@halogenhq/core` and `@halogenhq/conformance` never name a UI framework, a framework adapter or a framework-specific library: not in code, comments, stubs or tests. `neutrality:check` runs first in the root's `check` and enforces this three ways:

- `git grep -wiE 'react|tsx|jsx|vue|svelte'` finds nothing in `crates/halogen/{src,tests,resources/views,resources/lang,Cargo.toml}`, `crates/halogen-schema`, `crates/halogen-macros`, `packages/core` and `packages/conformance`, leaving out only the packages' `.oxlintrc.json`, which name what they refuse;
- `npm ls react react-dom vue svelte` in the workspaces of core and of the conformance package comes back empty;
- the `.oxlintrc.json` of each of those two packages refuses, through `no-restricted-imports`, `react`, `react-dom`, `vue`, `svelte`, `lucide-react`, `@lucide/*`, `recharts`, `@tiptap/react` and `@tiptap/vue-3`, and allows only the framework-free member of three families: `@inertiajs/core` among `@inertiajs/*`, `@ui-sdk/core` among `@ui-sdk/*`, and `@tanstack/table-core` among `@tanstack/*-table`.

What a piece of code imports therefore decides where it lives:

| Code | Lives in |
|---|---|
| A wire type, a prop's type, a type that a host's component receives | Rust first (`halogen-schema`, which ts-rs exports into core's `schema.gen.ts`); a hand-written type in `packages/core/src` only for framework JSON, such as the paginators |
| A rule over data or the server: a condition, a value's decoding, a request through Inertia's `router` or `http`, a formatter | `packages/core/src`, on `@inertiajs/core` alone, with a Vitest test |
| Anything that renders, a hook, a framework adapter, a framework's lucide or table package | The renderer, `packages/react/src` |
| A store that both need | Its rules in core, and a thin binding in the renderer, such as `lib/form-store.ts`'s `useFormStore` over Inertia's `useForm` |

Code that belongs in core moves there, and the renderer imports it from core. Nothing is wrapped: the old path never stays behind as a re-export or an alias, and neither package re-exports the other's names.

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
src/custom.ts        what a host's components receive, data and callbacks only: `CustomFieldProps`, `CustomColumnProps`,
                     `CustomEntryProps`, `CustomWidgetProps`, `RenderHookProps`, `CustomPageProps`
src/elements.ts      the custom elements' contract: `HalogenFieldElement` and the other kinds, `HALOGEN_CHANGE`,
                     `HALOGEN_LAYOUT`
src/registry.ts      `@halogenhq/core/registry`
src/form-store.ts    a form's rules: JSON values, their decoding, multipart while files are pending (D14)
src/field-text.ts    a field's required mark, its character count by code point, and whether it validates on blur
src/mask.ts          the money and pattern masks
src/expr.ts          conditions, tested against `crates/halogen-schema/fixtures/{expr,field-state}-cases.json`
src/i18n.ts          the translator, `MessageKey`, and CLDR plurals
src/format.ts        `formatDate` and `formatNumber`
src/writes.ts        the requests and writes in flight (see Requests and the session) and `failed`
src/remember.ts, upload.ts, toast.ts   drafts, uploads, and the toasts' queue and placement with the drawer's opener
src/cache-tags.ts, csp.ts, derive.ts, errors.ts, login.ts, member.ts, prose.ts, record.ts, table-layout.ts, url.ts,
user-storage.ts, width.ts
css/tokens.css, preset.css, fonts.css   Precision (see Styling with Precision's tokens)
```

- **Exports.** Core exports `.`, `./registry`, `./tokens.css`, `./preset.css` and `./fonts.css`. Its library build, `npm run build --workspace @halogenhq/core`, is Vite's library mode with `unplugin-dts`, and carries the `en` catalog, from which `MessageKey` takes its type.
- **Dependencies.** Core peers on `@inertiajs/core` alone, and nothing it depends on renders. A library travels with the code that needs it: code that moves into core takes its library along, as the renderer's `marked` and `dompurify` would go with the Markdown code that uses them.
- **Tests.** Core's Vitest runs in Node, and no framework appears anywhere in the workspace's resolution, `tokens.test.ts` included.
- **Generated types.** Don't touch them by hand: change the Rust type and run `cargo test -p halogen-schema`, which rewrites a stale `schema.gen.ts`, fails that once, and passes on the second run. `halogen::testing` deserializes each page's props into their Rust type with unknown fields denied, so a key renamed on one side only breaks a demo feature test or `tsc`.

## The registry and custom elements

A host's asset module puts its components in core's registry. The page's import map resolves the registry to the panel's one copy, and registering imports nothing of a framework, so a module's calls look the same under any renderer.

- **Components and pages.** `registerHalogenComponent(name, () => import('./map-picker'))` gives the registry the loader of a renderer's component for a custom field, column, entry, widget or render hook; `registerHalogenPage(name, load)` does the same for a custom page. The React renderer turns each loader into a `React.lazy` component once per name (`hostComponent` in `lib/registry.ts`).
- **Elements.** `registerHalogenElement(name, tag, load)` registers a custom element, which any renderer can host. `name` is the server's `COMPONENT`, `tag` the element's name, and `load` imports the module that calls `customElements.define(tag, ..)`. A tag with no hyphen, a tag in Halogen's own `halogen-` prefix and a name taken before are all refused.
- **Icons.** `registerHalogenIcon(name, iconNode)` registers the icon behind an `Icon::custom` as a lucide icon node (`[tag, attributes][]`, the shape of `icon-nodes.json` in `lucide-static`), which any lucide package can draw.
- **Refusals and reads.** Every register function throws on a built-in's name, on a name in Halogen's `Halogen/` namespace where one applies, and on a second registration of a name. A renderer reads entries back with `registeredComponent`, `registeredPage`, `registeredElement` and `registeredIcon`, and loads the panel's asset modules with `loadAssetModules`.
- **Loading an element.** An element's module loads the first time it is needed, through `defineHalogenElement(name)`. That function imports the module once and resolves to the tag as soon as `customElements.get(tag)` returns it, or to `undefined` when the module throws or defines no such tag, in which case the renderer shows `UnknownComponent`. It queries the platform after the import instead of awaiting `whenDefined`, which never settles for a module that defines nothing.

All renderers follow the same element contract (`src/elements.ts`):

- **Props in.** The renderer assigns the kind's props as element properties under the same names, once before the element connects and again in place on every render. An element therefore declares a property, whose setter renders again, for every prop it reads. Three props are renamed: a field's `id` becomes `controlId` and a page's `title` becomes `pageTitle`, since every element already owns properties by those names, and a field's `ariaDescribedBy` becomes `describedBy`, which a renderer's DOM checks would otherwise reject as a misspelt ARIA attribute.
- **Events out.** A field reports its value in the `detail` of a bubbling `halogen-change` `CustomEvent`, which the form stores just as it stores a built-in's `onChange`; blur reaches the panel through the native `focusout`. A page element may send `halogen-layout` with its title and breadcrumbs. Its header actions are never the element's: they come from the server's props, and the renderer draws them in its layout.
- **Light DOM and lifecycle.** The element draws into its light DOM, so that the panel's label and descriptions can point at its control by `id` and the theme's utilities reach it. `connectedCallback` mounts it and `disconnectedCallback` unmounts it.

## The React renderer

### Stack

| Concern | Library |
|---|---|
| Pages and visits | React 19 and `@inertiajs/react` 3.x |
| Build | Stock Vite 8 on Rolldown, Tailwind 4 through `@tailwindcss/vite` |
| Primitives | shadcn's `ui-sdk` base in the `ui-sdk-nova` style (shadcn CLI `4.24.1`), on Vercel's UI SDK: `@ui-sdk/react` and `@ui-sdk/core`, both at exactly `0.1.0-beta.24` (D54) |
| Tables | `@tanstack/react-table` at exactly `9.3.1` |
| Icons, editors, charts | `lucide-react`, pinned to the lucide release that the schema's icons name; Tiptap for the rich editor; CodeMirror 6 for the code editor and the code entry (`codemirror`, `@codemirror/view`, `@codemirror/state`, `@codemirror/language`, `@codemirror/lang-json` and `@lezer/highlight`); Recharts under shadcn's `chart.tsx` (D18) |
| Fonts | Inter and JetBrains Mono, self-hosted from Fontsource through core's `fonts.css` |
| Tests and budgets | Vitest in jsdom, Testing Library, axe-core, the conformance suites, size-limit |

Four rules hold the stack together:

- **UI SDK is the one base.** All primitives come from it, including the calendar, the date picker, the time input and the slider, so the stack has no date or slider library. Don't bring in another headless library, a second toast, command or shortcut library, or a wrapper that keeps some other library's API alive. When UI SDK lacks something, write the gap and the decision into the phase's spec and file it on vercel-labs/ui. The renderer's `check` rejects the libraries UI SDK replaced (see [Checks and tests](#checks-and-tests)).
- **UI SDK is a beta, pinned exactly.** The two packages share one version with no caret, because a caret on a prerelease pulls in the next beta. Move them only through [Upgrading UI SDK](#upgrading-ui-sdk).
- **One TanStack Store.** Neither `@tanstack/react-store` nor `@tanstack/store` is ever a direct dependency: a second copy quietly halts the table's updates (TanStack issue #6677).
- **No React Compiler.** The renderer is built without it, since TanStack Table v9 has open issues against it.

### Source layout

```
src/app.tsx            createInertiaApp: page and layout resolution, the host's pages and their header, Inertia's nonce,
                       `<html lang dir>` on each page's locale, the router's flash and error toasts, and <Toasts />,
                       which mounts the Toaster with the first toast. No provider wraps the app, and it imports no CSS.
src/index.ts           the library entry (`@halogenhq/react`)
src/css/app.css        the renderer's stylesheet, exported as `@halogenhq/react/app.css`
src/pages/**           PascalCase, one per `PageComponent`: Dashboard, Error, Auth/*, Resources/*, Pages/Show
src/layouts/           app-layout.tsx (the persistent panel layout) and auth-layout.tsx
src/components/        kebab-case: fields/, layouts/, columns/, filters/, entries/, actions/, widgets/,
                       relation-managers/, the renderers (form-renderer.tsx, infolist-renderer.tsx, and data-table.tsx
                       with data-table-cards.tsx, data-table-row.tsx and data-table-tabs.tsx), host-component.tsx and
                       host-element.tsx, render-hook.tsx, icon.tsx, toaster.tsx, command-palette.tsx,
                       shortcut-sheet.tsx, and ui/ (shadcn's ui-sdk files)
src/hooks/             use-*.ts: use-live-field, use-key-bindings, use-row-navigation, use-list-announcement, …
src/lib/               the bindings of core: form-store (useFormStore), i18n (useTranslator), format (useTimeZone),
                       toast (toasts with React nodes), writes (useIsWriting, useIsRequesting), registry
                       (hostComponent); and pages.ts, the page map; modal-width (modalWidth); clipboard (copyText,
                       which toasts whether it copied); code-highlight, the code's colors that the code editor and the
                       code entry share
src/types/index.ts     LayoutProps: core's layout props, with React nodes for the header's actions
src/corpus.test.tsx    the binding of @halogenhq/conformance: the mount of each scene, and both suites
```

- **The page map.** `lib/pages.ts` gives each `PageComponent` its page's loader under `satisfies Record<PageComponent, …>`, and `pages.test-d.ts` uses `@ts-expect-error` to prove that `tsc` rejects a map with a page missing. A phase that adds a page adds the `PageComponent` variant in Rust and the loader here.
- **The host's pages.** Any page name outside the map is looked up in the registry by `app.tsx`. An element page renders through `HostElement`, which forwards `halogen-layout` to the layout, and a renderer's page loads through its loader. Each gets the panel's header, where `PageHeaderActions` draws the `headerActions` of its props just as it does for a schema page.
- **Hosting a component.** `HostComponent` draws a host's component by its registered name, as the lazy component of its loader or as `HostElement`. `HostElement` suspends on `defineHalogenElement`, renders the tag and lets React 19 assign the element's properties, applies the three renamed props, listens for `halogen-change` through `onhalogen-change` and for blur through React's `onBlur` (`focusout`), and falls back to `UnknownComponent` when the module defines nothing. Both ways, a field is wrapped in the panel's label, helper text and error.
- **Widths.** A schema `Width` turns into classes in two places: core's `MAX_WIDTHS` bounds a page's content, and `modalWidth` in `lib/modal-width.ts` sizes a modal with classes that override the dialog's and the sheet's own from `sm` up.

### UI SDK through shadcn's ui-sdk base

`components.json` declares the style `ui-sdk-nova`, and `npx shadcn@4.24.1 info --json` reports the base `ui-sdk`. Every file in `src/components/ui` is the registry's thin, styled wrapper around one UI SDK entry, such as `@ui-sdk/react/dialog`, with Precision layered on: coarse-pointer sizes and 44 px hit areas, a sheet in place of the dialog below `sm`, the toasts' status colors and placement, each schema `Color`, and catalog messages for everything UI SDK announces.

- **`components/ui` keeps the registry's code,** plus Precision and small fixes, and contains only parts that something imports. To add a primitive, run `npx shadcn@4.24.1 add <name>` in `packages/react`, remove the `"use client"` directives that the CLI writes even under `rsc: false`, and apply Precision to the file by hand.
- **An upstream bug in a vendored file** gets the fix its issue describes, in a commit that links the issue, and the registry's own fix takes its place at the next upgrade. The vendored files carry fixes for shadcn-ui/ui#12966, #12974, #12976, #12977, #12982, #12990 and #13019; the last is `button-group.tsx`, whose focus and last-part rules skip an open menu inside the group.
- **Halogen's components are built on `components/ui`.** Some import a UI SDK entry themselves, where shadcn has no file or where they need the entry's API: `@ui-sdk/react/toolbar` and `@ui-sdk/react/toggle` for the editors' toolbars, `@ui-sdk/react/async-options` for options the server supplies, `SelectClear` from `@ui-sdk/react/select`, `@ui-sdk/react/date-picker` and `@ui-sdk/react/time-input` for the date and time pickers, `SliderValue` from `@ui-sdk/react/slider`, `@ui-sdk/react/shortcuts` and `@ui-sdk/core/shortcuts` for the keyboard, `announce` and `prepareAnnouncements` from `@ui-sdk/core`, and `@ui-sdk/react/button` in `notification-actions.tsx`. Those buttons also render inside toasts, outside Inertia's context, where the panel's `Button` has no access to its messages.

#### UI SDK's docs

UI SDK ships the documentation of the installed version inside the package. Once `npm ci` has run, it is at `node_modules/@ui-sdk/react/docs` in the repository's root:

| File | Contents |
|---|---|
| `llms.txt` | The index: how React renders a primitive, the shared conventions, and a link to every page |
| `components/<name>.md` | One component's parts, props, state attributes and keys |
| `hooks/shortcuts.md`, `hooks/async-options.md` | `useShortcut`, `shortcuts`, `useShortcutHint`; `useAsyncOptions` |
| `parts-and-composition.md`, `state-and-events.md`, `styling-and-animation.md`, `popups.md`, `forms.md`, `lists-and-menus.md`, `rendering.md` | The guides |
| `core.md` | Building a component from UI SDK's behaviors |

Some shadcn files carry a different name from their page: `ToggleGroup` is on `toggle.md`, `RadioGroup` on `radio.md`, and `DropdownMenu` on `menu.md`. The testing guide, which covers the jsdom stubs, strict mode and `checkPattern`, lives at `node_modules/@ui-sdk/core/skills/ui-sdk/references/testing.md`.

Before using a prop or a part that the shadcn file doesn't use already, read its page. Don't take the API from `dist/`, and don't write it from memory: UI SDK is a beta, and only the docs in `node_modules` match the pinned version.

#### Conventions

shadcn's rules for the ui-sdk base (`skills/shadcn/rules/ui-sdk.md` on shadcn-ui/ui), as Halogen follows them:

- **Composition.** Parts are composed with `render={<Link … />}`; there is no `asChild` and no `nativeButton`. The element that renders keeps its own semantics, so an `<a>` is still a link.
- **No providers.** UI SDK wants no tooltip, direction, CSP or toast provider, and the app mounts none of them. Direction comes from `<html dir>`, which `app.tsx` keeps on the page's locale.
- **Values.** `Select` takes its `placeholder` on the root, and `items` when data supplies its options, so `SelectValue` can show a label before the list ever opens. A slider's value keeps its shape, a number for one thumb and an array for a range, and `ui/slider.tsx` renders one thumb per name in `thumbs`. Accordion and ToggleGroup values are strings; a select-all checkbox passes `checked="indeterminate"`; dates are ISO strings, and a date range is `[start, end]` or `null`; a time is `HH:MM` or `HH:MM:SS`; a `ComboboxChip` takes the `value` it represents. `onValueChange` gets `(value, details)`, and `details.reason` tells why the value changed.
- **WAI-ARIA's patterns.** Every composition passes `checkPattern` from `@ui-sdk/core/testing` for its pattern, and its test calls it. The form's select is the select-only combobox, keeping focus on its trigger with `virtualFocus`. A combobox renders `ComboboxContent` and `ComboboxList` even when it has no options, so its `aria-controls` always points at a list. Every tab list is named and every tab controls a `TabsContent`. An alert dialog always includes its `AlertDialogDescription`.
- **Names.** Where no `<label for>` can name a control, it takes `aria-label`: a time input is a group of spinbuttons, a slider's thumbs are range inputs within it, and the code editor's content is CodeMirror's own element. The calendar's trigger and its previous and next buttons are named from the catalog.
- **Tooltips on touch.** A tooltip that explains something, such as a table header's, is UI SDK's `toggleable` tooltip on a button, showing on hover and focus and toggling on press, because touch screens have no hover (`HeaderTooltip` in `data-table.tsx`).
- **The top layer.** Popovers, menus, selects, tooltips and dialogs render where they are declared and open in the browser's top layer, with no portal. A parent's rule for its children (`*:`, `space-y-*`, `divide-y`, `& > *`) therefore also reaches open content, so write it to skip `[popover]`, as `field.tsx` does with `*:not-[:where([popover])]:w-full`. An ancestor's `overflow-hidden` can't clip a popup and `z-*` can't stack one, so never add either for that purpose. A dialog containing a form never renders inside another form: render it outside, or relocate it with `container`.
- **Placement.** `side` takes `top`, `bottom`, `left`, `right`, `start` or `end`. The `data-side` of an open popup is always physical, so its styles use `data-[side=left]:` and `data-[side=right]:`; every other style uses logical sides (`ms-`, `pe-`, `start-`, `text-start`).
- **State attributes.** States are styled through UI SDK's attributes: `data-open`, `data-closed`, `data-starting-style`, `data-ending-style`, `data-checked`, `data-unchecked`, `data-indeterminate`, `data-pressed`, `data-disabled`, `data-highlighted` and `data-selected`, the boolean ones holding an empty string. Tailwind turns `data-pressed:` into the presence test `[data-pressed]`, so both that form and the bracket form `data-[selected]:` match, and neither may test `=true`. Entry and exit animate through `data-starting-style` and `data-ending-style`, because `data-closed` doesn't keep an element mounted while it leaves. `data-slot` belongs to the part, so Halogen marks its own elements with a different attribute, and no theme or scenario targets `data-slot`.
- **Dialogs below `sm`.** Precision's drawer depends on width (D45), so `ui/dialog.tsx` passes `presentation="sheet"` below `sm` (`useIsMobile('sm')`) and `dialog` from `sm` up, rather than UI SDK's touch-driven `auto`.
- **Focus.** An open modal makes the rest of the page inert. Its `initialFocus` follows P35: a danger confirmation's heading, otherwise the submit button or the first field. A dialog opened from a menu item returns `finalFocus` to the menu's trigger, or to the closest element when the trigger has gone.
- **Announcements.** All strings that UI SDK announces come from the catalog. The `components/ui` wrappers pass `pendingAnnouncement={t('controls.pending')}`, and the combobox and the command get their list announcements from `use-list-announcement.ts` (`controls.*`). A change that focus didn't follow, such as the records a search finds or the step a wizard reaches, is announced with `announce()` from `@ui-sdk/core`, after the layout has prepared its live regions with `prepareAnnouncements`. A toast announces itself, a danger toast assertively.

## Pages and visits

- **Titles.** Each page is titled `` `${title} · ${panel.brandName}` ``, matching what the server's head template writes.
- **Dates and numbers.** Format them with `formatDate` and `formatNumber`. A moment is shown in the panel's time zone, `panel.timezone`, and never in the browser's: `useTimeZone()` returns it, and `formatDate` receives it as `timeZone`. A calendar date or a wall time has no zone, so it shows exactly the day and time it names.
- **Cache tags.** A prefetched link into a resource carries `cacheTags={linkCacheTags(panel.path, url)}`, and a write to a resource carries `invalidateCacheTags: resourceCacheTag(slug)` (both from core's `cache-tags.ts`). A visit flushes only the URL it arrives at, so an untagged write would leave the sidebar's prefetched list stale.
- **Requests that aren't visits,** such as a select's options or a live field's state, use Inertia's `http` client, never `fetch`: the client sends the XSRF token and runs the app's request handlers. Server-side options for a select or a filter load through UI SDK's `useAsyncOptions`, built on that client.

### Requests and the session

laravel-rust's session middleware writes the whole session back at the end of each request. Of two requests that overlap, the one that finishes last writes back the session it read, so a save's flashed toast or errors are lost, or both responses carry them and they show twice (upstream ask U19 in `docs/roadmap/README.md`). The panel therefore keeps its requests apart in both directions.

Core's `writes.ts` counts what is in flight. The router's `start` and `finish` events count every visit, synchronously as it is made, and mark a visit with any method but GET as a write; the `http` client's documented `onRequest`, `onResponse` and `onError` handlers count every request on the wire. Its API:

- `isWriting()`: whether a visit that writes is in flight;
- `isRequesting()`: whether any request through Inertia, a visit or an `http` request, is in flight;
- `subscribeToRequests(listener)`: calls `listener` whenever a visit or a request starts or finishes, and returns the function that unsubscribes it;
- `afterWrites()`: resolves at once when no visit that writes is in flight, or else when the last one finishes;
- `failed(page)`: whether a write that landed back on the page failed, which a danger toast among its flashed toasts tells (see [Toasts and notifications](#toasts-and-notifications)).

The renderer binds the two predicates in `lib/writes.ts` as `useIsWriting()` and `useIsRequesting()`, through `useSyncExternalStore` over `subscribeToRequests`, so a component renders again when they change. Both directions of the rule then read:

- **A background request waits for a save.** A lazy prop's load, such as a relation manager's tab or the sidebar's badges, and the database notifications' count check `useIsWriting()` and `isWriting()` before they start. A widget's poll passes `onBefore: () => !isWriting()` to `usePoll`. A field's options, in the select, the checkbox list and the tree select, `await afterWrites()` before they ask.
- **A save waits for every other request.** `useFormStore`'s `send` holds a submission back while `isRequesting()` holds, as it does while a live change waits or waits for its answer and while a field's validation runs, and sends it once `useIsRequesting()` turns false and the form shows the answers. This matters most after a conflict: when someone else's save overtook the user's, the response lands back on the edit page, whose landing reloads the navigation and relation manager badges, and the store sends the merged save only once those reloads have finished.
- **A form action never runs during a save.** The store refuses to run one while a save is in flight, and a live change waits until the save has finished.

## Forms

`useFormStore` and `FormRenderer` carry every form the server lays out. The store binds one Inertia `useForm`, keyed by field name and holding JSON values, and the rules behind it (the values, their decoding, what `submit` sends) live in core's `form-store.ts`. Controlled fields read and write the store, conditions from core's `expr.ts` are evaluated against it, and `submit` omits any field that a condition hides or disables. A save also waits for its turn among the page's requests (see [Requests and the session](#requests-and-the-session)).

- **The login pages** work the same way. Their forms come from the host's `Login` and reset types, and `pages/Auth/*` seed the store, render the form and post it through the store, adding whatever the page holds outside the form, such as a reset's token.
- **Controls by chunk.** `FormRenderer` itself draws a text input, a textarea, a checkbox, a toggle, the light layouts (section, grid, group, flex, fieldset and fused group) and the content components. Every other control, the tabs, the wizard, the entries and a View page's values are `React.lazy` components over the `import()` loaders in its `chunks` map: a page loads only what its schema draws, and the login form loads none of them. On mount, the form starts the loader of every component in its schema, nested ones too, so the fields inside a lazy layout never wait on the layout's chunk. Until its chunk arrives, a field keeps its place with its label and a box of `--control-h` (`FieldPlaceholder`), an editor with its label, a toolbar row and a body (`EditorPlaceholder`), and tabs or a wizard with their row and a block (`LayoutPlaceholder`). A chunk that has loaded once renders straight away in later forms, without a placeholder.
- **Form actions.** `fields/form-actions.tsx` keeps the form's store in context and works out which hint, affix and row actions appear. Their triggers, with each action's menu, tooltip and confirmation, live in `fields/form-action-trigger.tsx`, which loads with the first visible action behind a skeleton the trigger's size.
- **Passwords.** A password `TextInput` marked `revealable` gets a button that shows what was typed. Its `autoComplete` is the schema's `autocomplete`, or `new-password` when the schema has none. The profile's password update renders its own inputs with the same button, unless `panel.withoutRevealablePasswords` is set.
- **Dates and times.** `fields/date-time-picker.tsx` renders UI SDK's `DatePicker` (its input, its trigger, and `CalendarMonths` from `ui/calendar.tsx` in its popup) with a `TimeControl` next to it, which is UI SDK's `TimeInput`, or a select of the stepped times when the field has an hours or minutes step and no seconds step. With `native`, the browser's own input is drawn instead. `usePickerParts` splits the wire value (an ISO instant in UTC, a wall time or a date) into the date and time the picker shows in its zone and joins them back, which lets `TimePickerField` and the range share it. A `DateRangePicker` is a layout in core's `LayoutComponent` whose two children are its ends' pickers: `RangeField` in `FormRenderer` binds each end to the store as its own field with its own error, and `fields/date-range-picker.tsx` draws a single `DatePicker` in `range` mode across both.
- **Code.** `fields/code-editor.tsx` creates one CodeMirror `EditorView`, replaces its text when the value changes from outside, and reconfigures its compartments when the field's name, description or read-only state changes. Both the editor and `entries/code-entry.tsx` color code through `lib/code-highlight.ts`, a CodeMirror `HighlightStyle` on Precision's `-text` tokens that takes the place of CodeMirror's default, light-page style. As a heavy control, the editor loads on its own, so only a page that shows code pays for CodeMirror (see [Code splitting and budgets](#code-splitting-and-budgets)).

### Live fields

When a field has `after_state_updated`, its schema carries `live`. The control is wired through `useLiveField` (`hooks/use-live-field.ts`): it writes the value into the store, then calls the store's `updateState` at the moment `live` names, on every change, on blur, or after the value has been still for the debounce.

The store sends the form's state to `{resource}/form-state` with Inertia's `http` client, and applies what comes back:

- the answer's `patches` merge field by field (`hidden`, `required`, `disabled`, `options`), and a field that a patch hides or disables stays out of the submission;
- values land only in fields the user hasn't touched since the request left;
- an answer that a later change or a save overtook is dropped, and a request that fails raises a toast.

No more than one change waits at once. A save sends a waiting change first and holds until every answer is in, and a change likewise holds while a save runs.

## Tables

Tables run on TanStack Table v9, and the server drives them.

- **State.** Changing a table's state is an Inertia visit with `preserveState`, `preserveScroll`, `replace`, and `only` naming the records' props and `query` (`data-table.tsx`). The resource's schema is a `once` prop, which the browser keeps across visits. A relationship filter's options come in a `filters` prop of their own, which partial reloads of the records skip (`writing-laravel-rust-packages`, Inertia from a package).
- **Features.** Declare them once, at module scope: `tableFeatures({ rowSortingFeature, rowPaginationFeature, columnVisibilityFeature, … })`.
- **Columns.** Define them with `createColumnHelper<typeof features, Row>()` and `helper.columns([...])`; a bare array mixing display and accessor columns fails to type-check.
- **The table.** `useTable({ features, columns, data, manualSorting: true, manualPagination: true, rowCount, state, on*Change })` takes its state from the server's props, and every `on*Change` applies `functionalUpdate` and then visits.
- **Rendering.** Use `<table.FlexRender header|cell />`. Rows, columns and cells rely on prototype methods, so don't destructure them: `const { getValue } = row` breaks.
- **Selection and layout.** `hooks/use-bulk-selection.ts` owns selection across pages and "all matching", and core's `table-layout.ts` the layout of a user's columns.
- **Cards.** `DataTable` draws its rows as cards below `sm` (`useIsMobile('sm')`), unless the table sets `withoutStackedOnMobile`, and at every width when the table has a `columnsLayout`. `DataTableCards` (`data-table-cards.tsx`) lays the same TanStack rows into the fields' `GridLayout` at the table's `contentGrid`, sharing the rows' selection, row actions and `RowsContext`, and arranges a `columnsLayout`'s `split`, `stack` and `panel`, the collapsible panel being `ui/collapsible.tsx`. With no header to click, cards get `CardsSort`, a `Select` of each sortable column in each direction that makes the visit a header's sort would. Every card's title link stays in the tab order, because no row takes focus.
- **Clicks and tints.** Only while `recordClick` is `page` does a row hold its record's link. `forwardToRowLink` hands a click in the row's cells to that link, except on the cells' own controls, on cells marked `data-without-click`, and on a click that ends a text selection. With `select`, `expand` or `preview`, a row instead toggles its selection, its expansion or the lazy `ViewModal`. A record's `$color` and the table's `striped` tint a row, pinned cells included, with a color's `-subtle` surface or `bg-inset` (`ROW_TINTS`).
- **Expansion.** A table with an `expansion` infolist gains a pinned column of `ExpandToggle`s at its start. `RowExpansion` (`data-table-row.tsx`) fetches the record's entries as the list page's optional `expansion` prop with Inertia's `http` client, a partial request for `Halogen/Resources/Index` with `expand=<key>` that leaves the page, its URL and its other props untouched, and draws them with `InfolistRenderer`. Embedded tables, a widget's or a relation manager's, have no expansion.
- **Read-only.** A read-only table's props come without actions, states or selection, so the renderer shows what they hold and decides nothing itself; the server refuses any run.
- **Tabs.** A list with tabs loads `data-table-tabs.tsx` through `React.lazy`, and meanwhile shows its list under a row the tabs' height; a list without tabs never loads their code.
- **Pagination.** The panel renders its own previous, next and page-size controls (`data-table-pagination.tsx`) from the paginator's links and cursors, because Laravel's simple and cursor paginators give UI SDK's Pagination no page count.

## Toasts and notifications

Core's `toast.ts` has no framework in it. It tells the renderer when to mount its toaster (`requestToaster`, `hasToasts`), hands the toaster the page's messages (`toastTranslator`) and the panel's placement (`toastPlacement`, derived from `panel.notificationsPosition` as a side and a logical alignment), both kept in step with the router's visits, and forwards `openDatabaseNotifications()` to the drawer that subscribed through `subscribeToDatabaseNotificationsOpen`.

The renderer draws them:

- **The toaster.** `components/toaster.tsx` owns UI SDK's queue, `toaster = createToaster<ReactNode>()`, and the `Toaster`, which renders shadcn's ui-sdk `ToastRegion` over that queue at the placement's `side` and `align`. `ui/toast.tsx` turns those into `data-side` and `data-align` rules with logical insets, and stacks toasts away from the edge they appear at.
- **A toast's content.** The region's name is the catalog's `notifications.heading`. A toast shows its status's icon in the status's color, or the notification's own icon and color, followed by the title, the body, the notification's actions, any button of the renderer's own (such as Retry), and the close button. A notification's `color` tints the toast with that color's `-subtle` surface and a border, and sets its description in `text-foreground/80`, which holds 4.5:1 on the tint.
- **Raising one.** Call `toast()` from the renderer's `lib/toast`, which `@halogenhq/react` also exports to host code. It takes a schema `Notification` (status, title, body or `bodyHtml`, color, icon, icon color, duration or `persistent`, actions) and an optional `button`, mapping `danger` to UI SDK's `error` type and `persistent` to an endless duration. A `bodyHtml` is HTML that the server rendered from Markdown and sanitized, so it is inserted as is, in `proseClass`, as the database notifications' drawer does too.
- **Flashed toasts.** A response flashes its toasts as `flash.toasts`, every toast its request sent, in order (`Notification::send` in Rust). `app.tsx`'s `flash` event shows each one, and its `httpException` event shows a refused request's: the flashed `toasts` of a `429`, or else the refusal's own toast. Core's `failed()` takes a danger toast among them as a failed write, and the form store then keeps the user's values unsaved.
- **Actions.** `components/notification-actions.tsx` draws a notification's actions: a link for a `url`, and for a `runUrl` a button that posts to the record action's endpoint with `router.post(runUrl, {}, { preserveScroll: true })`, closing the toast first when `shouldClose` asks. The server answers with a toast or a redirect, as for any action.
- **Loading.** The `Toaster` and its queue are not part of the first load. `app.tsx` mounts `<Toasts />` once `hasToasts()` becomes true, and the layout preloads the toaster's code after it paints, so a toast can still show after the network has gone. UI SDK's queue holds a toast until some region shows it, so a toast raised while the `Toaster` loads appears as it mounts.
- **Outside the app.** The region renders next to the Inertia app rather than inside it, so it gets the page's messages from `toastTranslator()`, which tracks the visits, and its buttons are UI SDK's `Button` styled with `buttonVariants`.
- **The bell and the drawer.** The bell (`database-notifications-trigger.tsx`) shows the shared `unreadDatabaseNotificationsCount`, which `use-database-notifications.ts` polls by itself and never during a write; the drawer (`database-notifications.tsx`) loads the list as the optional `databaseNotifications` prop. A `null` count means the server's store failed: the bell hides, and the page doesn't fail.

## Keyboard shortcuts and the command palette

Shortcuts are UI SDK's (`hooks/shortcuts.md`) and use its syntax: the modifiers `mod`, `alt` and `shift`, in that order, then the key, joined with `+`, as in `mod+shift+p`. One action's bindings are separated by spaces, as in `p mod+shift+p`, and `?` is written as itself. The schema's `KeyBinding` serializes to exactly that string (`crates/halogen-schema/src/components/key_binding.rs`), so the renderer registers `action.keyBindings` unchanged.

- **`useKeyBindings`** (`hooks/use-key-bindings.ts`) keeps each binding registered with `shortcuts.register` while its component is mounted. A binding inside a table row gets its own scope, which `shortcuts.setScope` turns on while the row has focus, and `when` holds back an action that is disabled or running. The keys reach UI SDK as a function, `availableKeys`, called on every press, so the single-key preference (WCAG 2.1.4, saved under `halogen:single-key-shortcuts`) applies immediately: it removes an action's single-key bindings and keeps its combinations.
- **In fields,** UI SDK's default `allowInInput: "modifier"` matches the panel's rule: a binding with ⌘, Ctrl or Alt works in a text field, a single key doesn't. On a collision the topmost open layer wins, so the page's shortcuts pause under a modal, and a key that the focused control handles stays with that control.
- **The panel's reserved bindings,** which the builder's boot check forbids any action to take, are `mod+k` for the command palette and `?` for the shortcut sheet (`layouts/app-layout.tsx`, marked `isPanel`), and `mod+s` on the create and edit forms (`components/resource-form.tsx`).
- **The command palette** (`components/command-palette.tsx`) is shadcn's ui-sdk `command` on `@ui-sdk/react/command`: a `CommandDialog` of groups that UI SDK's fuzzy match filters by each item's label and `keywords`, with an item's `shortcut` naming its keys to screen readers too.
- **The shortcut sheet** (`components/shortcut-sheet.tsx`) lists whatever `shortcuts.list()` reports as runnable when the sheet opens, so a row's bindings appear only while a row has focus. Each binding is written with `useShortcutHint`, `⌥⇧P` on Apple devices and `Alt+Shift+P` elsewhere, with its `ariaKeyshortcuts` for screen readers. Key names come only from `useShortcutHint` or `formatShortcut`, never from the catalog.
- **Row navigation** (`hooks/use-row-navigation.ts`) matches its `ROW_KEYS` with `matchesShortcut` from `@ui-sdk/core/shortcuts`, and ignores a key pressed in a field or an open popup, whose keys bubble through the row because popups render in place.
- **Punctuation with Alt or Shift.** UI SDK matches `,`, `.` and `/` only by the character typed, which Alt and Shift alter (vercel-labs/ui#1974). The boot check therefore refuses those keys with Alt, and `,` and `.` with Shift (`crates/halogen/src/action/key_binding.rs`). `use-key-bindings.test.tsx` sends every such combination through `matchesShortcut` on both platforms and two layouts, so it fails as soon as a UI SDK release fixes the issue, and the refusal is removed with it.

## Styling with Precision's tokens

Halogen looks the way the Precision design system (D45) defines, and since its tokens live in core, every renderer draws the same panel. Each color, surface, line, font, radius, shadow, duration and density is a CSS variable in `packages/core/css/tokens.css`, under `:root` for light and `.dark` for dark, next to the `@layer base` rules every renderer shares (the focus ring, hit areas, reduced motion). `preset.css` exposes the variables as Tailwind utilities, along with the variants and animations the components use, and `fonts.css` declares the Fontsource faces.

Style with those utilities alone, and hard-code no color, size or duration. A value that has no token gets one, its value going into `tokens.css` and its utility into `preset.css`; a host's theme compiles both files and so gains the utility as well. Across renderers, the theme contract is Tailwind 4, these tokens and the `data-halogen-*` hooks, and `data-slot` stays a renderer's internal detail. A library that styles its elements from JavaScript, as CodeMirror does through `EditorView.theme` and a `HighlightStyle`, reads the tokens' CSS variables, such as `var(--color-foreground)`, `var(--color-success-text)` and `var(--font-mono)`, so that it tracks the theme and dark mode.

- **Colors.** `primary`, `success`, `warning`, `info`, `danger` and `gray` each have five slots: the solid `bg-{c}`, `text-{c}-foreground` for text on that solid, `bg-{c}-hover`, the tint `bg-{c}-subtle`, and `text-{c}-text` for text and icons on a surface. Colored text always uses `-text`, because the solid is tuned to 3:1 for fills and boundaries, not to the 4.5:1 text requires. A schema `Color` maps to these classes through the renderer's `components/columns/color.tsx`, and to the chart's variables through `components/widgets/chart-color.ts`.
- **Surfaces and lines.** There are five surfaces: `background`, `inset` (`muted`), `card`, `popover` and `input`. `border-border` divides surfaces, `border-input-border` outlines a control, `border-border-strong` marks a boundary that must stand out, and `bg-overlay` sits behind a modal. The sidebar's tones are drawn from the same neutrals.
- **Density.** Controls, hit targets, rows and navigation items size themselves from `--control-h` (with `-sm` and `-lg`), `--hit`, `--row-h` and `--nav-item-h`. Under a coarse pointer, controls, hit targets and navigation items reach 44 px, and `data-density="comfortable"` on a container adds 4 px to its controls and rows. A small control keeps its size and takes the `hit-area` utility, which extends its target to `--hit`: 24 px with a mouse, 44 px under a coarse pointer. Tabs draw the selected tab's line with their own `::after`, so a horizontal tab list grows instead, from 36 px to 48 px under a coarse pointer (`pointer-coarse:`).
- **Motion.** `--duration-fast`, `--duration-base` and `--duration-slow`, with `--ease-out` and `--ease-in`. With `prefers-reduced-motion`, the durations shorten and tw-animate's slides, zooms and spins stop; a component's own transitions add `motion-reduce:` variants, as those of `ui/toast.tsx` do.
- **Fonts.** `font-sans` is Inter, `font-mono` JetBrains Mono, and `font-serif` the system serif. Every font is its own file in the bundle's `assets/` (`assetsInlineLimit: 0`), because the panel's `font-src 'self'` rejects `data:` URLs.
- **Server overrides.** `crates/halogen/src/branding.rs` writes a nonced `<style>` after the page's stylesheet. `Panel::colors` derives every slot of a brand color in both modes from one value, moving each slot's lightness until it reaches its contrast, and `Panel::font`, `mono_font` and `serif_font` set the font families. Components read the variables and assume nothing about their values. The shell's first paint (`crates/halogen/resources/views/app.html`) uses core's tokens only.
- **Contrast test.** `packages/core/src/tokens.test.ts` reads the tokens out of `tokens.css` and measures them with culori's `wcagContrast`: 4.5:1 for every text pair, 3:1 for every boundary, focus ring and chart mark, in both themes. When it fails, change the token, never the test.

## The stylesheet, host themes and CSS hooks

- **`app.css`** is the renderer's stylesheet, `@halogenhq/react/app.css` (`halogen_react::React::STYLESHEET`), and the reason the package ships `src`. It opens with `@layer ui-sdk;`, declaring the cascade layer in which UI SDK places the CSS its components rely on, such as hiding a closed popup. Declared first, that layer ranks below all others, so any class of Halogen's or of a theme beats it. Next the file imports `tailwindcss` with `source(none)` and core's `preset.css` and `tokens.css`, adds `@source '..'` for the renderer's components relative to itself, which Tailwind finds wherever npm puts the package, and finishes with its own components' rules.
- **A host's theme** (`make:halogen-theme`, `Panel::theme`) starts with `@import '@halogenhq/react/app.css'`, so the layer comes first, and adds an `@source` for the host's components. `make:halogen-theme` generates it from the renderer's `theme.css` stub and its `STYLESHEET`, and the panel serves the compiled theme instead of the bundle's `app.css`. Tailwind compiles Halogen's classes and the host's in a single pass, in its own order, so a host's `border` can't end up after Halogen's `data-checked:border-4` and override it. A theme alters no color or size unless its author overrides a token under `:root` or `.dark`.
- **`fonts.css`** is kept out of `app.css`. The panel links the bundle's `fonts.css` ahead of the page's stylesheet, whichever it is, so the font files keep their hashed URLs under `/vendor/halogen-react/assets/`, which a host's Tailwind CLI wouldn't copy.
- **Rebuilding the demo's theme.** Since a theme compiles Halogen's classes into itself, every change to Halogen means a rebuild. Each change to `packages/core` or `packages/react` rebuilds and commits the demo's theme (`examples/demo/resources/css/halogen/theme.css`, compiled into `examples/demo/public/build/halogen/theme.css`), and the `assets` workflow fails if the committed file has drifted.
- **CSS hooks** are a fixed API, because host themes target them and every renderer must render them: `data-halogen-layout` on the layout's root, `data-halogen-navigation` on the sidebar's nav, `data-halogen-page-header` on the heading and its actions, `data-halogen-table` on `DataTable`'s root, and `data-halogen-form` on `FormRenderer`'s grid. They are never renamed or moved, and `examples/demo/e2e/custom-components.spec.ts` checks them in every renderer's project.

## Host code's API

`@halogenhq/core`, `@halogenhq/core/registry`, `@halogenhq/react` and `@halogenhq/react/app.css` are stable API, documented in `crates/halogen/docs/panel.md`, `actions.md`, `plugins.md` and `renderers.md`. A host's asset modules reach the packages through the page's import map, and its theme imports the stylesheet.

- **Core gives** the schema types, the props each kind of component receives, the element types, `formatDate`, `formatNumber`, the translator and `openDatabaseNotifications()`, and the registry through `./registry`.
- **The React renderer gives,** from `index.ts`, the layout (`AppLayout` and `LayoutProps`), `DataTable`, `FormRenderer` with `useFormStore`, `Icon`, `UnknownComponent`, `toast`, the hooks (`useTimeZone`, `useTranslator`, `useAppearance`, `useBulkSelection` and the rest), and the `components/ui` parts that host code composes, under their shadcn names: alert, alert dialog, avatar, badge, breadcrumb, button, card, checkbox, collapsible, combobox (with its chips and `useComboboxAnchor`), dialog, dropdown menu, field, input, input group, label, popover, radio group, select, separator, sheet, skeleton, switch, table, tabs, textarea, toggle group and tooltip. They follow UI SDK's parts, so there is no tooltip provider, portal or select scroll button. The button group, calendar, chart, command, kbd, sidebar, slider, toast primitives and toggle remain internal. An exported primitive keeps its props across releases, so export one only when host code needs it, and update `panel.md`'s list together with `index.ts`.
- **One UI SDK core.** UI SDK's core owns the page's layers, modals, shortcuts and toasts, and its installation guide requires a single copy. `@ui-sdk/react` and `@ui-sdk/core` are therefore absent from the renderer's `SHARED_MODULES` (`crates/halogen-react/src/lib.rs`) and the import map. A host's components compose the primitives listed above, which run on the panel's core, and the extensions' Vite config that the renderer's stub generates keeps `/^@ui-sdk\//` external, so a direct import fails when the module loads rather than bundling a second core. A host that needs a primitive Halogen doesn't export asks for it to be exported (`plugins.md`).

## The Content Security Policy

The panel's policy requires the request's nonce on a `<style>` element (`style-src-elem`). The page publishes that nonce for the whole document in `<meta property="csp-nonce" nonce="…">`, and core's `csp.ts` reads it as `cspNonce`.

- UI SDK finds the tag by itself for the `<style>` elements it adds, and applies its inline styles through the CSSOM.
- `createInertiaApp`'s `nonce` passes `cspNonce` to Inertia's progress bar and error dialog, and the chart and the rich editor take it too. The code editor and the code entry give it to CodeMirror's `EditorView.cspNonce`, which nonces the styles CodeMirror adds.
- Every other `<style>` element gets `nonce={cspNonce}`, and a library that injects CSS either gets `cspNonce` or has its stylesheet imported into `app.css`. `style` props need nothing, because `style-src-attr` keeps `'unsafe-inline'` (P46).
- A custom element's module loads like any asset module, as a script from the page's own origin, and `customElements.define` needs no directive.
- `examples/demo/e2e/csp.spec.ts` visits every kind of page, a custom element's included, and fails on any violation.

## Messages

All text the renderer shows is a message in `crates/halogen/resources/lang/en.json` (D17).

- Core's `translator(props)` looks messages up in the shared props, with keys typed as `MessageKey`. Components call the renderer's `const t = useTranslator()`, a page's `layout` calls `translator(props)`, and both then read `t('table.empty', { label })`.
- Given a `count`, the locale's CLDR rules pick the plural form, so `t('table.pagination.results', { count })` resolves `….one` or `….other`.
- The renderer's `check` runs `scripts/lint-strings.mjs`, which rejects hard-coded text, including the default labels a generated shadcn file brings, and messages nothing looks up. A message looked up only from Rust counts as used when its module is in the script's `panelModules`, as the login pages' `auth.*` messages are. The script reads Rust one line at a time, so a validation message that a custom rule writes in Rust stays on the line of its `Message::new(`.
- Key names are never messages; they come from UI SDK's `useShortcutHint` and `formatShortcut`.
- Labels from a host's own catalogs (`Panel::catalog`) arrive already resolved in the schema and are shown unchanged.
- In the renderer's tests, `vitest.setup.ts` mocks `usePage` with the `en` catalog (see [Checks and tests](#checks-and-tests)).

## Icons

- **Schema icons.** The schema's `Icon` list is validated against the `icon-nodes.json` of the `lucide-static` release that `LUCIDE_VERSION` names, and the renderer pins `lucide-react` to the same release, which `runCorpus` verifies. `components/icon.tsx` draws an `Icon`: a lucide name loads lucide's `DynamicIcon` the first time it's needed, and a `custom:<name>` icon (`Icon::custom`) draws, through lucide-react's `Icon`, the node the host registered with `registerHalogenIcon`, or an empty icon-sized placeholder.
- **The renderer's own icons** come from `lucide-react` by name. Where `Panel::icons` can replace one, render `<AliasedIcon alias="tablesSearchField" fallback={SearchIcon} />`, which reads `panel.icons` from the shared props. A place with no alias first gets its variant in `IconAlias` (`crates/halogen-schema/src/icon.rs`).
- **Icon chunks.** Every lucide icon is its own chunk, named by its content hash (`assets/icons/<name>-<hash>.js`) and served as `immutable`. The icons import lucide's runtime from a separate `icon-runtime` chunk, so a renderer change leaves the icons' hashes, and the browser's cached copies, intact (D13).

## Code splitting and budgets

- **Lazy code.** Whatever a page doesn't draw at first, or only some pages draw, loads through `import()` and `React.lazy`: the action and view modals, the import dialog, the column manager, the bulk bar, a table's tabs, cards, card sort and row expansion, the command palette, the shortcut sheet, the chart widget, the form's controls and layouts past the basic ones (see [Forms](#forms)), the form actions' triggers, the code entry and the `Toaster`. A list loads no form control, and the login form only its text inputs and checkbox. CodeMirror, about 103 kB gzipped, lives in the `code-highlight` chunk shared by the code editor and the code entry, so it loads only on a page that draws one of them. Every page is its own chunk, reached through the page map. Every `import()` names a single module, and Rolldown splits what they share by its own rules, without any plugin of Halogen's.
- **Chunk groups.** The documented `codeSplitting.groups` in `vite.config.ts` names three: `icon-runtime`, lucide's runtime; `app`, the shell every page loads, which is `src/app.tsx` and all it imports; and `field`, which gathers UI SDK's input, field context and text control, `@ui-sdk/core`'s input and form behavior, and the panel's `ui/field` and `ui/input`, together with the kernel they import, into one chunk that the list, the forms and the login share. Apart from that, UI SDK's entries split per component, so each chunk holds only the primitives it imports, and the shell holds none.

Every budget measures gzipped JavaScript. A budget goes up only by an amount that was measured, with the reason beside it, and the cost of a heavy dependency is measured in the build's output before the dependency is added.

- **The login page's first load.** `examples/demo/e2e/posts-table.spec.ts` measures it in the browser, including the demo's asset module, and keeps it under 240 KB, at 225.8 KB: the shell, the auth layout, the login page, and the form renderer with the text inputs and checkbox it loads along with it; every other control comes from a chunk of its own.
- **size-limit.** `npm run size --workspace @halogenhq/react` runs size-limit over the `size-limit` entries in the renderer's `package.json`, and the `assets` workflow fails when any of the three goes over:
  - the shell every page loads (`app.js` with the `app`, Rolldown runtime and icon runtime chunks): under 130 kB, at 128.6 kB;
  - the posts list's page and table chunks: under 30 kB, at 29.2 kB. The table's own chunk holds what the posts list draws, its sticky header and pinned columns, column groups, cell presentation, row clicks and tints, filters and pagination, while its tabs, cards, card sort and row expansion load separately;
  - the posts list's whole first load: under 345 kB, at 343.9 kB, covering the shell, the layout, the page, the table, and every chunk and icon they import, named one by one in globs. Two chunks are called `dialog` and two `select`, so the entry also counts the dialog that the actions load later and the select field's chunk. When the list's imports change, so do the entry's names: read the static imports of `app.tsx`, the `app-layout` chunk and `pages/Resources/Index.tsx` from `crates/halogen-react/dist/manifest.json`.

## The conformance suites

`@halogenhq/conformance`, modelled on Refine's `@refinedev/ui-tests`, knows no framework and peers on `vitest`, `@testing-library/dom` and `axe-core`. A renderer binds it in a single Vitest file by supplying `mount(scene, container)`, which renders each scene (a form, an infolist, a list, the widgets, a render hook, a custom page) with the renderer's own components:

- **`runCorpus({ mount, lucide })`** registers a test for every case in `corpus/v{N}/*.json`, across all versions the package holds, so a renderer goes on rendering schema N-1. Each test mounts the case, clicks with `fireEvent`, and asserts the case's role, label and text queries, and its queries of a `data-halogen-*` hook such as `data-halogen-chart-labels`, a clean console, no unknown component, and no axe violation at WCAG 2.2 A or AA. `lucide` is the renderer's lucide package version, which has to equal `LUCIDE_VERSION`.
- **`runElements({ mount })`** registers the element fixtures from `@halogenhq/conformance/elements`, one plain custom element per kind, and checks under axe that the renderer hosts each: a field's label names the element's control, its value arrives as a property, `halogen-change` writes the form's value and `focusout` marks it touched; a column's and an entry's value appear; a widget's and a render hook's props arrive; a page's `halogen-layout` sets its title, and its header shows its props' actions, whose modal opens and runs.
- **The corpus** is generated. `cargo test -p halogen --test corpus` writes `packages/conformance/corpus/v{VERSION}` from the real builders, and `corpus.rs` in `halogen-schema` checks every frozen version against its `v{N}.sha256`. Cases are never edited by hand. Frozen files never change, so a feature landing while its version is frozen adds its cases in a separate file, plus its checksum line in `v{N}.sha256` (`shasum -a 256 *.json > ../v{N}.sha256` inside the version's directory, which reproduces the frozen lines unchanged).
- **The React binding** is `packages/react/src/corpus.test.tsx`. Its `mount` goes through `FormRenderer`, `DataTable`, `InfolistRenderer`, the relation manager's table, `Widgets`, `RenderHook` and the layout with `PageHeaderActions`, and the file runs both suites. On the Rust side, the contract is `halogen::testing::assert_renderer_conforms::<React>()` in `crates/halogen-react/tests/conforms.rs`.

## Building the bundle

- **The output.** `npm run build --workspace @halogenhq/react`, or the root's `build`, writes `crates/halogen-react/dist` under the base `/vendor/halogen-react/`:
  - the contract's files, `app.js`, `app.css`, `fonts.css` and Vite's `manifest.json` (`build.manifest: 'manifest.json'`), next to `assets/` with the hashed chunks and fonts;
  - the `runtime/` entries, which the page's import map gives a host's asset modules so they share the panel's module instances: Halogen's (`runtime/halogen-core.js`, `runtime/halogen-core-registry.js` and `runtime/inertia-core.js`, `SHARED_MODULES` in `crates/halogen/src/plugin.rs`) and React's (`react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react` and `@halogenhq/react`, `halogen_react::React::SHARED_MODULES`), which `vite.config.ts`'s `runtime` mirrors.
- **Entries.** Every runtime entry is a build input under `preserveEntrySignatures: 'strict'`, so Rolldown never moves a shared module into an entry, and no chunk imports `app.js` or `runtime/*.js`, which would load a second instance from a URL lacking its `?id=`. React's entries are the only generated modules in `vite.config.ts`, because React ships CommonJS, whose export names an ES module must spell out. `app.js` is the facade of the `app` chunk, which core's modules join. The stylesheets are inputs of their own, renamed to the contract's names, so no script loads them. `assert_renderer_conforms` checks that the bundle and its manifest contain every contract file and every shared entry, and `examples/demo/e2e/asset-delivery.spec.ts` checks the outcome in the browser.
- **Committing the output.** Every change to core or the renderer commits `dist` and the demo's theme: run `npm --prefix examples/demo run build:theme` after the build. The `assets` workflow rebuilds both and fails on any difference.
- **The libraries.** Core's and the conformance package's `build` are Vite library builds into their own `dist/`. The React renderer's `npm run build:lib` builds `@halogenhq/react` for host code into `packages/react/dist` (`vite.lib.config.ts`), keeping React, Inertia and its dependencies, core among them, external.
- **Screenshots.** A visual change shows in the baselines of `examples/demo/e2e/visual.spec.ts`, under `__screenshots__/react/`. Regenerate them as `testing-halogen` describes, and look at each one before committing it.

## Checks and tests

- **`npm run check`** at the root begins with `neutrality:check` (see [No framework outside a renderer](#no-framework-outside-a-renderer)), then runs each workspace's `check`:
  - core and the conformance package run oxfmt and oxlint (D4), with the `no-restricted-imports` above;
  - the React renderer runs:
    - oxfmt and oxlint, whose `.oxlintrc.json` rejects any import, static or dynamic, of a library UI SDK replaced, with a message naming UI SDK's replacement;
    - the string lint (see [Messages](#messages));
    - `bundle:check`, a `git grep` of `crates/halogen-react/dist` for `data-agent-`, the marks found only in UI SDK's agent, observe and history code, so the bundle never ships UI SDK's agent bridge, which comes after v1 (D54); `.gitattributes` marks `dist` binary, so the grep reads it as text;
    - `tree:check`, a `git grep` of tracked and untracked files for the names of the libraries UI SDK replaced, across the renderer's `src` and `package.json`, core, the bundle, the demo's E2E, the user docs, the skills, the bundled agent skill, the READMEs and `SECURITY.md`, skipping screenshots and fonts. Every pattern contains a bracket, so the script never matches itself. Those names belong to history, so `CHANGELOG.md` and the roadmap, research and design notes under the root `docs/` are left out;
  - the E2E runs oxlint with `eslint-plugin-playwright`'s `playwright/no-raw-locators` through its JS plugins, allowing only the `data-halogen-*` hooks as raw locators (`testing-halogen`).
- **`npm test`** runs every workspace's Vitest. Core's runs in Node. In the renderer, a test that renders declares `// @vitest-environment jsdom`, and jsdom has no top layer, animations, layout, scrolling or media queries. `packages/react/vitest.setup.ts` fills those gaps for every test:
  - it sets `__UI_SDK_STRICT__`, so a UI SDK warning, such as an unnamed trigger, fails the test that causes it;
  - it mocks `usePage` with the `en` catalog, a `panel.locale` of `en` and no user, and a test may give the page other props with `vi.mocked(usePage).mockReturnValue(..)`;
  - it assigns the stubs from UI SDK's testing guide that popups and focus need (`showPopover`, `hidePopover`, `getAnimations`, `scrollIntoView`, `checkVisibility`, `getClientRects`, `ResizeObserver`, and a `matchMedia` that answers as a desktop's width does, so dialogs stay dialogs), shows `[popover]` content, and gives ranges the `getClientRects` and `getBoundingClientRect` that ProseMirror measures to scroll the rich editor's selection;
  - after each test, it removes UI SDK's live regions (`[data-ui-sdk-announcer]`). They sit on the body, outside what Testing Library's `cleanup` unmounts, and write each message 100 ms after it came, so a test would otherwise find the last test's message in them; removed, they come back empty with the next message, and a message still on its way lands in a region that is gone.
- **Writing a renderer test.** A keyboard test picks the platform with `setPlatform("apple")` or `setPlatform("other")` from `@ui-sdk/core/testing`, and a composition's test calls `checkPattern` on it. A date picker's test types into the input and presses Enter to commit the date, and picks a day through the calendar's `gridcell` named by its full date. A code editor's test gets CodeMirror's view with `EditorView.findFromDOM` and dispatches a change, because jsdom can't type into a `contenteditable`. A test rendering a form with a lazy control, layout, entry or form action waits for it with a `findBy` query, or a render helper that awaits the field's group, before reading the form synchronously, so it passes both alone and after another test has already loaded the chunk.
- **`npm run types:check`** runs `tsc` in every workspace, the page map's type test included.

## Upgrading UI SDK

UI SDK advances one beta at a time, deliberately, and never through a version range:

1. Read the GitHub release notes of `@ui-sdk/react` and `@ui-sdk/core` on vercel-labs/ui since the pinned version. Recheck the upstream issues the vendored files work around, the open vercel-labs/ui issues in P58's spec (`docs/roadmap/phases/p58-ui-sdk-base.md`, Gaps), and vercel-labs/ui#1974.
2. In `packages/react/package.json`, set both packages to the same exact version, then run `npm install` at the root so its `package-lock.json` follows.
3. For every component whose API the release notes touch, read its page in the installed version's `node_modules/@ui-sdk/react/docs`.
4. With the latest shadcn CLI, run `npx shadcn@<version> add <components> --diff` in `packages/react` to see what the registry changed in each vendored file, and port those changes into the Precision files by hand. Where the registry fixes an upstream bug that Halogen fixed in its copy, adopt the registry's fix. Remove any `"use client"` directive the CLI writes, and confirm that `npx shadcn@<version> info --json` still reports the base `ui-sdk`.
5. Run every check in `testing-halogen`: the root's `npm run check`, `test`, `types:check` and `build`, the budgets, then the E2E with axe and the visual baselines. Inspect each screenshot that changed, then rebuild and commit `crates/halogen-react/dist` and the demo's theme.
6. Raise any budget the release moves by the measured amount, with the reason. This skill names the pinned version, so the upgrade rewrites it whole, as `AGENTS.md` (User docs and skills) requires, and `CHANGELOG.md` records the upgrade.
