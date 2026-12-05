---
name: halogen-frontend
description: Works on Halogen's React renderer in packages/react — Inertia v3 pages, forms and live fields, shadcn/ui on Base UI, TanStack Table v9 server-driven tables, the Precision tokens and the stylesheet that host themes import, icons, messages and dates, the panel bundle built into crates/halogen/dist, the @halogenhq/react library for host code, and the dev loop. Use when editing anything under packages/react or crates/halogen/dist.
---

# Halogen's frontend (packages/react)

`packages/react` is `@halogenhq/react`. It renders the schema that the Rust builders emit, and it has three outputs:

- the panel's bundle in `crates/halogen/dist`, which the `halogen` crate embeds and serves;
- the library that a host's asset modules import: components, hooks, the form store, the UI primitives and the registry;
- the stylesheet that a host's theme imports and compiles together with its own components.

The vendored `inertia-frontend` skill describes an application's own `resources/js`, which Halogen doesn't have. Where the two disagree, follow this skill.

## Stack

React 19, `@inertiajs/react` 3.x, stock Vite 8 with Rolldown, Tailwind 4, and shadcn `4.23.1` in the `base-nova` style on Base UI. Tables run on `@tanstack/react-table`, pinned to exactly `9.3.1`. Icons come from lucide, the rich editor from Tiptap, and charts from Recharts under shadcn's `chart.tsx` (D18). Toasts are shadcn's Base UI toast. Inter and JetBrains Mono are self-hosted from Fontsource. The tokens' contrast test uses culori, and the bundle's budgets use size-limit. Node is 24 (`.node-version`).

- Never add `@tanstack/react-store` or `@tanstack/store` as a direct dependency: a second copy silently stops table updates (TanStack issue #6677).
- Never enable the React Compiler: TanStack Table v9 has open issues against it.

## Layout

```
src/app.tsx            createInertiaApp: page and layout resolution, Base UI's CSPProvider and Tooltip.Provider, and the
                       Toaster, which loads with the first toast. It imports no CSS.
src/index.ts           the library entry: AppLayout, DataTable, FormRenderer, the form store, hooks, translator, formatter,
                       Icon and the UI primitives
src/registry.ts        `@halogenhq/react/registry`: registerHalogenComponent, registerHalogenPage, registerHalogenIcon
src/css/app.css        Halogen's stylesheet, exported as `@halogenhq/react/app.css`: Tailwind, the preset, the tokens'
                       values under `:root` and `.dark`, and the base layer
src/css/preset.css     the tokens mapped to Tailwind utilities, with the variants and animations the components use
src/css/fonts.css      the Fontsource faces, a stylesheet of their own
src/pages/**           PascalCase, matching inertia::render("Halogen/<Path>"): Dashboard, Error, Auth/*, Resources/*, Pages/Show
src/layouts/           app-layout.tsx (the persistent panel layout) and auth-layout.tsx
src/components/        kebab-case: fields/, layouts/, columns/, filters/, entries/, actions/, widgets/, relation-managers/,
                       the renderers (form-renderer.tsx, infolist-renderer.tsx, data-table.tsx), icon.tsx, toaster.tsx,
                       live-region.tsx, and ui/ (shadcn)
src/hooks/             use-*.ts, such as use-live-field.ts and use-bulk-selection.ts
src/lib/               form-store.ts, expr.ts, derive.ts, i18n.ts, format.ts, cache-tags.ts, toast.ts, writes.ts, csp.ts,
                       width.ts, registry.ts, …
src/tests/             tests that span modules, such as tokens.test.ts
src/types/             index.ts, components.ts, global.d.ts, and schema.gen.ts (written by `cargo test -p halogen-schema`)
```

- Keep `components/ui` as shadcn generates it: small fixes only, and only the parts something imports. Add a primitive with `npx shadcn@4.23.1 add <name>`.
- `global.d.ts` augments Inertia's `InertiaConfig`: `sharedPageProps` is `SharedData` (`panel`, `translations`, `auth`, plus the navigation badges and database notifications when the panel has them), `flashDataType` is `Flash` (`toast`, `conflict`), and `layoutProps` is `LayoutProps`, which a page passes its persistent layout: its title, breadcrumbs, actions and `maxContentWidth`.
- Turn a schema `Width`, such as a page's content width or a modal's width, into a class through `MAX_WIDTHS` (`lib/width.ts`).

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

- `app.css` is the package's `./app.css` export, and the package ships `src` for it. It starts with `@import 'tailwindcss' source(none)`, imports `preset.css`, and adds `@source '..'`: Halogen's components, relative to the file, which Tailwind finds wherever npm installs the package.
- A host's theme (`make:halogen-theme`, `Panel::theme`) is `@import '@halogenhq/react/app.css'` plus an `@source` for the host's components. The panel loads the compiled theme *in place of* `dist/app.css`. Tailwind compiles Halogen's classes and the host's in one pass and in its own order, so a host's `border` can never land after Halogen's `data-checked:border-4` and beat it. A theme changes no color or size unless its author overrides a token under `:root` or `.dark`.
- `fonts.css` stays out of `app.css`. The panel links `dist/fonts.css` before the page's stylesheet, whichever it is, so the font files keep their hashed URLs under `/vendor/halogen/assets/`, which a host's Tailwind CLI wouldn't copy.
- A theme contains Halogen's classes, so it must be rebuilt whenever Halogen changes. The demo's theme (`examples/demo/resources/css/halogen/theme.css`, compiled to `examples/demo/public/build/halogen/theme.css`) is rebuilt and committed with every change to `packages/react`; the `assets` workflow fails when it drifts.
- The CSS hooks are frozen API, because host themes target them: `data-halogen-layout` (the layout's root), `data-halogen-navigation` (the sidebar's nav), `data-halogen-page-header` (the heading and its actions), `data-halogen-table` (`DataTable`'s root) and `data-halogen-form` (`FormRenderer`'s grid). Never rename or move one. `examples/demo/e2e/custom-components.spec.ts` checks them.

## Host code's API

`src/index.ts`, `src/registry.ts` and `src/css/app.css` are stable API, documented in `crates/halogen/docs/panel.md` and `plugins.md`. A host's asset modules import the first two through the page's import map; its theme imports the third.

- **UI primitives.** `index.ts` lists each `components/ui` export that host code may compose: alert, alert dialog, avatar, badge, breadcrumb, button, card, checkbox, collapsible, combobox, dialog, dropdown menu, field, input, input group, label, popover, radio group, select, separator, sheet, skeleton, switch, table, tabs, textarea, toggle group and tooltip, with their parts. The chart, the sidebar and the toast stay internal. An exported primitive keeps its props from release to release, so export one only when host code needs it.
- **Registry.** `registerHalogenComponent`, `registerHalogenPage` and `registerHalogenIcon` throw on a name registered twice. The renderer reads them with `registeredComponent`, `registeredPage` and `registeredIcon` (`lib/registry.ts`).
- **Dates and numbers.** `formatDate`, `formatNumber` and `useTimeZone` are exported, so host components show values exactly as the columns and entries do.

## Pages, forms and visits

- Resource forms run on `useFormStore` (`lib/form-store.ts`): one Inertia `useForm` keyed by field name with JSON values, which controlled fields read and write. Conditions (`lib/expr.ts`, tested against `crates/halogen-schema/fixtures`) evaluate over the store, and `submit` leaves out the fields they hide or disable. A small standalone form, such as the login, may use Inertia's `<Form>`.
- A table's state is an Inertia visit with `preserveState`, `preserveScroll`, `replace`, and `only` set to the records' props and `query` (`data-table.tsx`). The resource's schema is a `once` prop that the browser keeps between visits. Relationship filters' options arrive in their own `filters` prop, which the records' partial reloads leave out (`writing-laravel-rust-packages`, Inertia from a package).
- Give every prefetched link into a resource `cacheTags={linkCacheTags(panel.path, url)}`, and every write to a resource `invalidateCacheTags: resourceCacheTag(slug)` (`lib/cache-tags.ts`). A visit flushes only the URL it lands on, so an untagged write leaves the sidebar's prefetched list stale.
- Send every request that isn't a visit, such as a select's options or a live field's state, through Inertia's `http` client, never `fetch`. The client carries the XSRF token and runs the app's request handlers.
- Never run a background reload (a lazy prop, a poll) during a save: check `isWriting()` or `useIsWriting()` (`lib/writes.ts`). laravel-rust saves the whole session at the end of each request, so the two requests race for the save's flashed toast.
- Show a toast with `toast()` from `lib/toast`, never through Base UI's toast manager. The manager and the `Toaster` (`components/toaster.tsx`) load with the first toast, outside the first load, and `toast()` waits for the `Toaster` to mount, because the manager drops a toast that nothing subscribes to yet.
- Announce a change that the focus didn't move to, such as the records a search returns or the step a wizard lands on, with `announce()` from `components/live-region.tsx`. It writes to the polite live region that the layout renders. A toast announces itself.
- Title pages `` `${title} · ${panel.brandName}` ``, matching the server's head template.
- The panel's Content Security Policy refuses a `<style>` element without the request's nonce (`style-src-elem`). Give such an element `nonce={cspNonce}` (`lib/csp.ts`), pass `cspNonce` to a library that injects CSS, or import the library's stylesheet into `app.css`. `style` props need nothing. Base UI's own style elements, its toasts' included, take the nonce from the `CSPProvider` in `app.tsx`. `examples/demo/e2e/csp.spec.ts` fails on any violation.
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
- Load the code of a modal or a heavy field with `import()` and `React.lazy`, as the action modal, the view modal, the chart widget, the rich and Markdown editors and the `Toaster` do, so a list loads none of it.

## Messages

Every text the renderer shows is a message of `crates/halogen/resources/lang/en.json` (D17).

- Look messages up with `const t = useTranslator()` in a component, or `translator(props)` in a page's `layout`, then `t('table.empty', { label })` (`lib/i18n.ts`; keys are typed as `MessageKey`).
- A `count` picks the plural form by the locale's CLDR rules: `t('table.pagination.results', { count })` reads `….one` or `….other`.
- `npm run check` runs `scripts/lint-strings.mjs`, which rejects hard-coded text and messages that nothing looks up, including the default labels a generated shadcn component carries.
- Vitest mocks `usePage` with the `en` catalog (`vitest.setup.ts`).
- Labels from a host's own catalogs (`Panel::catalog`) arrive resolved in the schema; show them as given.

## TanStack Table v9, server-driven

- Register features once at module scope: `tableFeatures({ rowSortingFeature, rowPaginationFeature, columnVisibilityFeature, … })`.
- Build columns with `createColumnHelper<typeof features, Row>()` and `helper.columns([...])`. A plain array that mixes display and accessor columns doesn't type-check.
- Call `useTable({ features, columns, data, manualSorting: true, manualPagination: true, rowCount, state, on*Change })`. State comes from the server's props; each `on*Change` applies `functionalUpdate` and makes a visit.
- Render with `<table.FlexRender header|cell />`. Rows, columns and cells use prototype methods, so never destructure them (`const { getValue } = row` breaks).
- Selection across pages and "all matching" live in `hooks/use-bulk-selection.ts`.

## shadcn on Base UI

- Compose with `render={<Link … />}`, not `asChild`.
- Give `Select` an `items` prop, so that `SelectValue` shows labels.
- `DropdownMenuItem` and `AlertDialogAction` take a `variant`, such as `destructive`.

## Building, budgets and the dev loop

- `npm run check` runs oxfmt, oxlint (D4) and the string lint. `npm test` runs Vitest. `npm run types:check` runs `tsc`.
- `npm run build` writes `crates/halogen/dist`:
  - the stable `app.js`, `app.css` and `fonts.css`, and the hashed chunks and fonts in `assets/`;
  - the `runtime/` entries (React, Inertia, Halogen and its registry), which the page's import map gives a host's asset modules (`SHARED_MODULES` in `crates/halogen/src/plugin.rs`) so they share the panel's module instances.
- Each runtime entry is an input of the build under `preserveEntrySignatures: 'strict'`, so Rolldown never moves a shared module into an entry, and no chunk imports `app.js` or `runtime/*.js`, which would load a second instance at a URL without its `?id=`. Only React's entries are generated modules in `vite.config.ts`, because React ships CommonJS, whose export names an ES module must list. `app.js` is the facade of the `app` chunk, the shell that every page loads. The stylesheets are inputs of their own, as a Laravel app's are, so no script loads them. `examples/demo/e2e/asset-delivery.spec.ts` checks the result in the browser.
- Commit `dist` and the demo's theme with every change: run `npm --prefix examples/demo run build:theme` after `npm run build`. The `assets` workflow rebuilds both and fails on any diff.
- `npm run build:lib` builds the library into `packages/react/dist` (`vite.lib.config.ts`), with React and Inertia as peers.
- Budgets: the first load stays under 150 KB of gzipped JavaScript, which `examples/demo/e2e/posts-table.spec.ts` measures on the login page. `npm run size` checks the shell and the posts list's page and table against the gzip budgets in `package.json`'s `size-limit`; the `assets` workflow fails above them. Check the build's output before adding a heavy dependency.
- A change of look shows in the screenshot baselines of `examples/demo/e2e/visual.spec.ts`. Write them again with `npx playwright test --project=visual --update-snapshots` and inspect each one before committing it (`testing-halogen`).
- Dev loop: the demo depends on the workspace crate. Set `APP_DEBUG=true` in `examples/demo/.env` and run `npm run watch`. In a debug build with `APP_DEBUG`, the panel reads `dist` from disk, as `embed!` does, so reloading the browser shows the change. The demo loads its theme in place of `app.css`, so a class change, in Halogen or in a demo component, shows only after `npm --prefix examples/demo run build:theme` runs too.
