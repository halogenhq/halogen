---
name: halogen-frontend
description: Develops Halogen's npm packages. Covers the framework-free core, the React, Vue and Svelte renderers, the types generated from the contract, the host registry and custom elements, the shell, the assistant and its screens, requests, optimistic writes and realtime, forms, lists, widgets, UI SDK and TanStack Table, tokens and themes, catalogs and icons, server rendering, the bundle, the lints, the tests and the upgrades. Use for any change in packages/ or the root npm workspace.
---

# Developing Halogen's frontend

Start with the package that owns the change (D57).

| Package | Responsibility |
|---|---|
| `packages/core` (`@halogenhq/core`) | The wire types, shared rules, stores, sessions, registry, custom element contract, colours, tokens, pattern styles and the English and Vietnamese catalogs (D82) |
| `packages/react`, `packages/vue`, `packages/svelte` (`@halogenhq/<renderer>`) | The renderers: pages, layouts, components and hooks over core, in one framework each |
| `packages/conformance` (`@halogenhq/conformance`) | The suites every renderer passes |

Use `halogen-components` for a feature from builder to demo and `testing-halogen` to choose its tests. The backend package skills cover assets, import maps and page props.

| Read | For |
|---|---|
| [Core](references/core.md) | Core's modules and entries, what `@internal` means, and what a host registers |
| [Shell](references/shell.md) | How a page resolves, the layout, focus, the side panel, toasts and shortcuts |
| [Requests](references/requests.md) | The order of visits and writes, optimistic writes, an ended session, a deploy under an open tab, realtime |
| [Forms](references/forms.md) | The form session, fields, uploads, editors, multi-factor forms |
| [Lists](references/lists.md) | Tables, queries, rows, filters, saved views, exports, widgets |
| [Assistant](references/assistant.md) | The conversation, shared context, suggestions, screens, and a screen in an AI client |
| [UI SDK](references/ui-sdk.md) | Choosing, composing, building and upgrading UI SDK's parts |
| [Design system](references/design-system.md) | Tokens, colours, density, patterns, themes, CSS hooks, CSP |
| [Words and icons](references/words-and-icons.md) | Messages in both locales, and the drawings that come with an icon's name |
| [Bundle](references/bundle.md) | Rendering on the server, the chunks, when each loads, and their sizes |
| [Preview frame](references/preview-frame.md) | The docs' preview frame and its protocol with the website |
| [Tests](references/tests.md) | The setup of Vitest, and what a component, a primitive and a pattern test |

Two skills come with the packages that they describe, linked into `.agents/skills` by the root `prepare`. Load `ui-sdk` before you change an interactive control, a primitive or a keyboard behaviour, and `table-state` before you change how the list holds, reads or subscribes to its table's state.

## The workspace

One npm workspace with one lock file covers `packages/*`, `examples/forge/frontend`, `examples/forge/plugins/headline-notice` and `conformance/browser`. Node's version is in `.node-version`, a dependency's in its manifest. Check a version at its registry, then `npm install <package> --workspace <name>`.

- Vite and Vitest resolve `@halogenhq/core` through the `@halogenhq/source` condition, so the renderer sees an edit to core without a build.
- Format from inside the package, so that `npx oxfmt` reads its `.oxfmtrc.json`.
- `npm run watch --workspace @halogenhq/react` builds the panel into `packages/react/dist/panel` on each change. To see a change in The Forge, run `npm run copies`, which builds it whole and copies it into every backend, then set `APP_DEBUG=true` in `rust/examples/demo/.env`, which serves the crate's bundle from disk, or build the Go Forge again, which embeds it. `npm run copies:restore` puts the committed copies back.

## The framework boundary

The contract, the conformance data outside the browser suite, `@halogenhq/core`, `@halogenhq/conformance` and each backend's packages outside its renderers' (`rust/halogen-<renderer>`, `go/<renderer>`, `php/<renderer>`) and its examples name no UI framework, adapter or framework library, in code, comments, data, stubs or tests. Review holds the words. Two checks hold the code:

- `no-restricted-imports` in the root `.oxlintrc.json`, which refuses a framework's import outside a renderer.
- `neutrality:check` in the root `package.json`, an `npm ls` that finds no framework under core or the conformance package, and prints the path of one that it does.

Core may depend on the core packages of Inertia and UI SDK, and on what draws nothing: `marked` and `dompurify` for Markdown, `eventsource-parser` for the assistant's stream, `libphonenumber-js` for phone numbers, `yjs` and the framework-free packages of TipTap for the rich editor. A rule that the renderers share belongs in core, with its dependency and its test. A renderer imports it from core, with no alias or re-export in between.

| Concern | Owner |
|---|---|
| Schema, page and shared props, records, flash, errors, query string, uploads, broadcasts, the assistant's stream and screens | `contract/v1`, which `npm run contract:types` writes into `contract.gen.ts` |
| A host's or a plugin's component props | The `<name>.schema.json` beside the component, typed by its project's `types:halogen`. `props:types` types those of The Forge and Shop, in `examples/*/schemas` |
| Interface messages | Core's English keys and complete `en` and `vi` translations (D17, D82) |
| Conditions, values, patches, requests, formats, storage, image and file rules, sanitizing | Core |
| A keyboard or pointer behaviour that UI SDK lacks | A core primitive over `@ui-sdk/core`, drawn by the renderer |
| What a component decides of its data: a class that depends on it, the columns that show, where a row leads, a chart's rows | A function of core, beside its test |
| The rich editor's document, extensions and tools | Core, over TipTap's own packages. The renderer binds them to TipTap's adapter for its framework |
| Markup, static classes, focus, contexts, icons, the chart, calendar, code editor and table libraries | The renderer |

Never edit `contract.gen.ts`. A definition's `title` names its type, and `testing-halogen` has the recipe for a change to the wire.

## The renderers

React, Vue and Svelte draw the same panel, from the same schema, with the same words, classes, focus and keys. A change to what one draws goes into all three in the same pull request, and the corpus, which each draws in its tests, holds them together. Start with React, whose files the others follow name by name.

This skill and its references name React's files and hooks. The others have them at the same path, with these differences:

| | React | Vue | Svelte |
|---|---|---|---|
| A component | `text-entry.tsx`, with named exports | `text-entry.vue`. A React file of several components is a folder of its name, with a file each and an `index.ts` | As Vue, in `.svelte` |
| A page | `pages/Resources/Index.tsx` | `pages/Resources/Index.vue` | `pages/Resources/Index.svelte` |
| A hook | `hooks/use-selection.ts` | A composable, `lib/use-selection.ts` | A rune module, `lib/use-selection.svelte.ts` |
| What a hook returns | The value | A ref or a computed | An object with `current` |
| A changing value that a hook takes | The value, on each render | A ref or a function | A function |
| Content that a component takes | A prop or `children` | A slot | A snippet |
| A page's layout | A property of the component | `defineOptions({ layout })` | `layout`, exported from `<script module>` |
| A lazy part | `lazyExport(load, 'Part')` under `suspense.tsx` | `lazyPart(load)` under `suspense.vue` | `lazyPart(load, 'Part')` under `suspense.svelte` |
| A core session | `useSnapshot`, over `useSyncExternalStore` | `useSnapshot`, a computed over a shallow ref | `useSnapshot`, a `$derived` over `$state.raw` |
| The panel's contexts | `PanelProvider` | `providePanel(app)` | `providePanel()` |
| Text that may differ as it hydrates | `suppressHydrationWarning` | `data-allow-mismatch` | Nothing to write |
| Tests | Testing Library for React, `.test.tsx` | Testing Library for Vue, `.test.ts` | Testing Library for Svelte, `.svelte.test.ts` where the test holds runes |

- **Write each in its own idiom,** and never copy React's memoization. Vue and Svelte follow what a component reads, so `memo` and `useCallback` have no counterpart, and `useMemo` is a `computed` or a `$derived`.
- **A rule of data that you would write three times** goes to core first, with its test.
- **A bug in one** is looked for in the other two.

| Path in `packages/react/src` | What it holds |
|---|---|
| `app.tsx` | The Inertia app: the page's resolve, the asset modules, the toasts, the failed visits |
| `index.ts`, `css/app.css` | The host's API and stylesheet |
| `pages/`, `layouts/` | A file per page of the contract, the panel's layout and the guests' |
| `components/shell/` | The sidebar, the bars, the palette, the user's and the tenant's menus |
| `components/form/`, `fields/`, `layouts/`, `entries/` | A form's and an infolist's parts |
| `components/table/`, `columns/`, `filters/`, `widgets/`, `relation-managers/` | Lists, dashboards and related records |
| `components/actions/`, `discussions/` | Actions with their modals, and a record's discussion |
| `components/assistant/`, `screens/` | The assistant, and the screens that it composes |
| `components/patterns/`, `components/ui/` | The shared compositions, the side panel among them, and the registry's primitives with Halogen's classes |
| `hooks/`, `lib/` | Bindings of core, `registry.ts`, `http.ts`, `toast.ts`, `pages.ts`, `page-chunks.ts`, `cn.ts` |
| `../preview/`, `../stubs/` | The docs' frame, and the source of the generators' templates |

- **Names.** Pages are PascalCase, after their page component. Everything else is kebab-case. In React it has named exports, and pages and layouts are default exports.
- **Pages.** `lib/pages.ts` has a loader for each `PageComponent`, and `tsc` fails without one. A page imports its layout and sets it as Inertia's `layout`, with the layout's props from its own.
- **Lazy parts.** `lazyExport(() => import('./part'), 'Part')` of `lib/lazy.ts`, under `@/components/suspense`, never React's own `Suspense`: that boundary's fallback counts as loading, which the preview frame and the tests wait for. Mount `Loading` beside an import that no boundary covers. `Suspense` also keeps a part whose code didn't load in its place with **Try again** (`error-boundary.tsx`), and the layouts keep a page that throws. A part that the response names also starts before it draws ([The bundle](references/bundle.md#the-bundle)), and its fallback has its size.
- **JSON.** `getJson` and `useJson` of `lib/http.ts`, over core's `requestJson`, which sends the XSRF token. It goes out at once, beside any visit.
- **Sessions.** Core's sessions (`createListSession`, `createActionRun`, `createConversation` and their like) hold a part's state with `subscribe`, `getSnapshot`, which answers the same object until something changes, and `setOptions`, which the renderer calls after each render. `useSnapshot(session, select)` of `hooks/use-snapshot.ts` reads one.
- **Classes.** One `cn`, from `@/lib/cn`, merges every class, the registry's components included, whose `cn` package the Vite configs alias to it. It is core's (`@halogenhq/core/cn`), whose tables come from the preset: `npm run cn:tables` in `packages/core` writes `cn-tables.gen.ts`, after any change to a name in `preset.css`. `cn.config.mjs` holds only what the preset's `@theme` can't say.
- **Sizes.** Content follows its container (`@container`), never the window. `useIsBelow(screen)` is for what must switch with the window, as a popover that becomes a sheet on a phone.
- **Files** split by concern near 600 lines. A module that one side loads lazily has no static import on the eager side.
- **React Compiler** stays off.

`src/index.ts` is the host's API, with the same names in every renderer: the layout, `FormRenderer`, `useFormStore` with `useFormSelector`, `useFormContext`, `usePanel` and `useAuth`, the patterns, the primitives that a host composes, `toast` and the hooks for locale, time zone, translation and writes in flight. Export what a host needs, not what exists. A component of the list stays internal.

**`useFormContext`** gives a host's component core's `HostForm` of the store around it, never the store. The form renderer, each item of a list field, a related record and the render hooks of a form provide it, and `HostElement` passes it on as `form`.

## The copies

Each backend embeds a copy of the bundle, the catalogs, the stubs, the icons' drawings and the docs. Edit the source, and leave CI's copies out of a pull request. The root `AGENTS.md` has the commands, and `scripts/copies.json` lists each copy.

Core's `lang/en.json` and `lang/vi.json` hold Halogen's messages. The Forge's own column names and reworded messages are in `examples/forge/lang/overrides`, which the Rust and PHP Forges read in place and CI copies for Go's. Keep application labels out of core's keys.

## Checks

The root's `npm run check` runs Knip, the generated props of the demo, its plugin and Shop, each workspace's `check`, then the neutrality check. It needs no build. CI also runs `bundle:check`, which reads the bundle that `npm run copies` builds. Before a push, run the formatter and the linter on the files you changed, or one test (D72).

| Check | What it holds |
|---|---|
| `npx oxfmt --check`, `npx oxlint --deny-warnings` | Format and lints, from the package's directory |
| `eslint-plugin-better-tailwindcss` | `data-[selected]:` rather than `data-selected:`, which never matches UI SDK's empty state attributes |
| `eslint-plugin-jsx-a11y`, the hooks' rules | The renderer's markup and effects, and no ref that a render reads |
| `no-restricted-imports` in a renderer's `.oxlintrc.json` | `cn` from `@/lib/cn`, and in React's a button, a select's trigger and an alert dialog's answers from `components/patterns`, and no `usePage` in a list's table and columns |
| Knip (`knip.jsonc`) | Unused files, exports and dependencies of every workspace |
| Core's `cn:tables` | The merge tables are what `cn` writes from the preset |
| `bundle:check` | The bundle has its Brotli copies, and no `data-agent-` |
| Core's `contract:types`, conformance's `case:types` | The generated types are current |

`bundle:check` belongs to the agent bridge's rule, which is in `halogen-components`.

## Upgrade a dependency

1. Read the release notes since the version in the manifest, and the workarounds that name the dependency.
2. Bump it everywhere it is pinned. `@ui-sdk/core`, `@ui-sdk/react`, `@ui-sdk/vue` and `@ui-sdk/svelte` move together, in core and in the renderers (D54). So do Inertia's adapters and TanStack Table's, and Lucide's packages move with the contract.
3. Run `npm install`, and commit both `package-lock.json` and `skills-lock.json`.
4. Reread the skill that the package ships, and remove the workarounds that the release makes unnecessary.
5. Let CI's browser suite show what moved.
6. Write this skill again where it changed, and add the changelog entry with `npx changie new`.

[references/ui-sdk.md](references/ui-sdk.md) has the steps for UI SDK and shadcn's registry.
