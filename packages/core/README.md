# @halogenhq/core

The half of Halogen's frontend that no UI framework is part of. A renderer draws the panel from the schema that Halogen's builders emit; everything that it needs and that doesn't depend on how it draws lives here, so that every renderer and the host's own code share one copy of it.

## What it holds

- **Types.** The wire's types, which `npm run contract:types` generates from Halogen's contract (`contract/v1`) into `src/contract.gen.ts`: the schema, every page's props and the props they share, the paginators, the flash, the broadcast channels and events and the query string. Beside them are the hand-written ones: the components a form holds (`AnyComponent`, `isBuiltin`), the realtime events' names (`src/realtime.ts`), and what a page passes to its layout.
- **The props of the host's components.** `CustomFieldProps`, `CustomColumnProps`, `CustomEntryProps`, `CustomWidgetProps`, `RenderHookProps` and `CustomPageProps`: the data and callbacks that a component of the host's asset module receives, typed by the server's `Props`, whatever renders it.
- **The rules a renderer runs.** The conditions of a form's fields and the evaluator of their expressions, the values a form starts from and submits, the merge of a save that another overtook, drafts in the history, uploads, the writes in flight that background requests wait for, the toasts' queue, the translator of Halogen's messages, the formatters of dates, numbers and money in the panel's locale, cache tags, safe URLs and the Content Security Policy's nonce. They run on Inertia's `@inertiajs/core`, its router and its HTTP client, which every renderer's Inertia adapter shares.
- **The colour map.** `COLOR_CLASSES` and `colorClass(color, role)` give each schema `Color` its token classes in each role it plays (text, a subtle tint, a surface, a solid or outlined control, a switch's track), and `chartColor` gives a chart's marks theirs, so that a colour means the same in every renderer and every component.
- **The registry** of the host's components, pages and icons, at `@halogenhq/core/registry`.
- **The design system's CSS:** the design tokens, the Tailwind preset that names them and holds the patterns' utilities (`css/patterns/`: the page header, the section card, the toolbar, the selection bar, the empty state, the banner, the sticky action bar, the responsive dialog and the rest), and the fonts.
- **The English catalog,** `lang/en.json`: every message that Halogen shows, in the panel or from the server, as a flat object of keys and strings. It types `MessageKey`, a renderer's string lint checks the renderer's sources against it, and each backend embeds a copy of it, which the repository's CI writes and checks.

## Exports

| Specifier                      | Contents                                                                                          |
| ------------------------------ | ------------------------------------------------------------------------------------------------- |
| `@halogenhq/core`              | The types, the rules and the colour map                                                           |
| `@halogenhq/core/registry`     | `registerHalogenComponent`, `registerHalogenPage` and `registerHalogenIcon`                       |
| `@halogenhq/core/tokens.css`   | The design tokens, light and dark, at each density, and the base rules that every renderer shares |
| `@halogenhq/core/preset.css`   | The tokens as Tailwind utilities, the theme's breakpoints and the patterns' utilities             |
| `@halogenhq/core/fonts.css`    | The self-hosted fonts                                                                             |
| `@halogenhq/core/lang/en.json` | The English catalog                                                                               |

Other entries, such as `@halogenhq/core/table`, `@halogenhq/core/filters`, `@halogenhq/core/chart` and `@halogenhq/core/upload`, hold the logic of one feature, so that a renderer loads it only with the chunk that draws that feature.

The panel's import map resolves `@halogenhq/core` and `@halogenhq/core/registry` to the panel's own copies, so that a host's asset module fills the panel's registry and shares its router.

## The registry

An asset module registers its components and pages by loaders, and its icons by lucide's icon nodes, so that its registrations read the same whatever renders the panel:

```js
import { registerHalogenComponent, registerHalogenIcon, registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenComponent('MapPicker', () => import('./halogen/map-picker.js'));
registerHalogenPage('Calendar', () => import('./halogen/calendar.js'));
registerHalogenIcon('masthead', [['path', { d: 'M4 5h16v3H4zM4 11h16v8H4z' }]]);
```

Each name is the `COMPONENT` of the server's custom field, column, entry, widget, render hook or page, or the name that `Icon::custom` gives. A component loads the first time a page shows it.

## Development

Core is a workspace of the repository's npm workspaces: run `npm ci` at the root, then `npm run check`, `types:check`, `test` and `build` there for every workspace, or in `packages/core` for core alone. Its tests run in Vitest with no UI framework installed in its resolution, and `tokens.test.ts` measures the tokens' contrast in light and dark at both densities. A renderer in the workspaces compiles core from its sources through the `@halogenhq/source` export condition; `npm run build` makes the library build in `dist/` for a published package.

`scripts/lint-strings.mjs` is the catalog's string lint. Core's `check` runs it over core's sources and each renderer's `check` over its own: it reads them with TypeScript's parser and fails on text that a person reads, between tags, in a naming attribute such as `aria-label` or in a literal of English words, written outside the catalog. `--skip` names the files and directories whose text is localized elsewhere, such as a component registry's English defaults. TypeScript checks the keys that the sources look up, through `MessageKey`.
