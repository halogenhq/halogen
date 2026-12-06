# @halogenhq/core

The half of Halogen's frontend that no UI framework is part of. A renderer draws the panel from the schema that Halogen's Rust builders emit; everything that it needs and that doesn't depend on how it draws lives here, so that every renderer and the host's own code share one copy of it.

## What it holds

- **Types.** The schema types that `halogen-schema` generates into `src/schema.gen.ts`, and the hand-written ones beside them: the components a form holds (`AnyComponent`, `isBuiltin`), the shared props of a page, the paginators of Laravel for Rust's JSON, and what a page passes to its layout.
- **The props of the host's components.** `CustomFieldProps`, `CustomColumnProps`, `CustomEntryProps`, `CustomWidgetProps`, `RenderHookProps` and `CustomPageProps`: the data and callbacks that a component of the host's asset module receives, typed by the server's `Props`, whatever renders it.
- **The rules a renderer runs.** The conditions of a form's fields and the evaluator of their expressions, the values a form starts from and submits, the merge of a save that another overtook, drafts in the history, uploads, the writes in flight, the toasts' queue, the translator of Halogen's messages, the formatters of dates, numbers and money, cache tags, safe URLs and the Content Security Policy's nonce. They run on Inertia's `@inertiajs/core`, its router and its HTTP client, which every renderer's Inertia adapter shares.
- **The registry** of the host's components, pages and icons, at `@halogenhq/core/registry`.
- **Precision's stylesheets:** the tokens, the Tailwind preset and the fonts.

## Exports

| Specifier                    | Contents                                                                          |
| ---------------------------- | --------------------------------------------------------------------------------- |
| `@halogenhq/core`            | The types and the rules                                                           |
| `@halogenhq/core/registry`   | `registerHalogenComponent`, `registerHalogenPage` and `registerHalogenIcon`       |
| `@halogenhq/core/tokens.css` | Precision's tokens, light and dark, and the base rules that every renderer shares |
| `@halogenhq/core/preset.css` | The tokens as Tailwind utilities                                                  |
| `@halogenhq/core/fonts.css`  | The self-hosted fonts                                                             |

The panel's import map resolves `@halogenhq/core` and `@halogenhq/core/registry` to the panel's own copies, so that a host's asset module fills the panel's registry and shares its router.

## The registry

An asset module registers its components and pages by loaders, and its icons by lucide's icon nodes, so that its registrations read the same whatever renders the panel:

```js
import { registerHalogenComponent, registerHalogenIcon, registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenComponent('MapPicker', () => import('./halogen/map-picker.js'));
registerHalogenPage('Calendar', () => import('./halogen/calendar.js'));
registerHalogenIcon('forge-anvil', [['path', { d: 'M4.5 7.5h15v3h-4.5v10.5h-6V10.5h-4.5z' }]]);
```

Each name is the `COMPONENT` of the server's custom field, column, entry, widget, render hook or page, or the name that `Icon::custom` gives. A component loads the first time a page shows it.

## Development

Core is a workspace of the repository's npm workspaces: run `npm ci` at the root, then `npm run check`, `types:check`, `test` and `build` there for every workspace, or in `packages/core` for core alone. Its tests run in Vitest with no UI framework installed in its resolution. A renderer in the workspaces compiles core from its sources through the `@halogenhq/source` export condition; `npm run build` makes the library build in `dist/` for a published package, with the `en` catalog that types `MessageKey`.
