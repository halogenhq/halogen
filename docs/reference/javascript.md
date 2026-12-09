---
title: "@halogenhq/core and @halogenhq/react"
description: What your frontend code imports from Halogen's npm packages, the framework-free core and the React renderer, as type tables.
type: reference
related:
  - extending/custom-components
  - extending/custom-elements
  - extending/asset-modules
  - reference/schema
---

Halogen's frontend is two npm packages. `@halogenhq/core` is the framework-free half that every renderer and your own code share: the schema's types, the props your components receive, the registry and the custom element contract. `@halogenhq/react` is the React renderer, whose library entry exports the parts a React component of yours composes. A panel needs neither in your app unless you write frontend code: a [custom component](../extending/custom-components.md), a [custom page](../panels/custom-pages.md), a [theme](../extending/themes.md) or a [plugin](../extending/build-a-plugin.md).

Install the release that matches your `halogen` crate, since both carry the same version:

```shell
npm install --save-dev @halogenhq/core @halogenhq/react
```

The peer dependency ranges are:

| Package | Peers |
|---|---|
| `@halogenhq/core` | `@inertiajs/core`: `^3.11.0` |
| `@halogenhq/react` | `@inertiajs/core` and `@inertiajs/react`: `^3.11.0`; `react` and `react-dom`: `^19.3.0` |

The panel's import map shares `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react` and `@tiptap/core` alongside core's neutral specifiers, `@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core`, so your asset module runs on the panel's one copy of each. Build with these imports external, as the generators' `vite.halogen.config.ts` does.

## A component's props

A column of your own, `StockGauge`, receives its schema, the record's value and the record. Its `Props` struct in Rust derives `TS`, so `cargo test` writes its type beside the component:

```tsx {title="resources/js/halogen/components/stock-gauge.tsx"}
import type { CustomColumnProps } from '@halogenhq/core';
import type { StockGaugeProps } from '../stock-gauge.gen';

/** A cell of the `StockGauge` column. */
export default function StockGauge({ value }: CustomColumnProps<StockGaugeProps>) {
    return <span>{String(value ?? '')}</span>;
}
```

These types come from `@halogenhq/core`:

| Type | A component of yours receives |
|---|---|
| `CustomFieldProps<P>` | `component`, the field's schema with its `props: P`; `value`; `onChange(value)`; `onBlur?()`; `id`, which its label names; `ariaDescribedBy?`; `error?`; `disabled` |
| `CustomColumnProps<P>` | `column`, the column's schema with `props: P`; `value`; `record`, a `ResourceRecord` |
| `CustomEntryProps<P>` | `component`, the entry's schema with `props: P`; `value` |
| `CustomWidgetProps<P>` | `widget`, the widget's schema; `data: P`, the `CustomWidget`'s props |
| `RenderHookProps<P>` | `props: P`, the `HookComponent`'s props |
| `CustomPageProps<P>` | `title`; `maxContentWidth?`; `headerActions`, the actions the user may see; `props: P` |
| `FieldProps<C>` | What a built-in field receives, with `component: C`. `CustomFieldProps` is `FieldProps` of a custom field. |
| `LayoutProps<Node>` | What a page passes its persistent layout: `title`, `heading?`, `description?`, `breadcrumbs?`, `actions?`, `maxContentWidth?` |
| `BreadcrumbItem` | `{ title, href? }` |

The panel renders a field's label, helper text and error around your control, and an entry's label around your entry.

## The registry

`@halogenhq/core/registry` is where your asset module registers what it renders. Each registration is a loader, so the code downloads the first time a page shows it.

| Function | Registers |
|---|---|
| `registerHalogenComponent(name, load)` | The component of the custom field, column, entry, widget or render hook whose `COMPONENT` is `name`, as `registerHalogenComponent('StockGauge', () => import('./halogen/components/stock-gauge'))` |
| `registerHalogenPage(name, load)` | A custom page's component. `name` can't be in Halogen's `Halogen/` namespace. |
| `registerHalogenElement(name, tag, load)` | A custom element as the component `name`, which every renderer hosts. `tag` needs a hyphen and can't start with `halogen-`. |
| `registerHalogenIcon(name, icon)` | The icon that `Icon::custom(name)` names, as a lucide icon node |
| `registerHalogenEditorExtensions(name, load)` | The TipTap extensions of a rich editor plugin whose `NAME` is `name` |

Component registrations reject built-in component names. Page registrations reject the `Halogen/` namespace. Components, pages and elements share a name registry; icons and editor extensions each reject duplicate names in their own registry.

| Type | Is |
|---|---|
| `Loader<C>` | `() => Promise<{ default: C }>` |
| `IconNode` | `[tag: string, attributes: Record<string, string \| number>][]`, lucide's icon node |

## The custom element contract

A component written as a [custom element](../extending/element-contract.md) gets its props as properties, set before it connects and again on each render. These types describe the element:

| Type or constant | Is |
|---|---|
| `HalogenFieldElement<P>` | A field's control: `component`, `value`, `controlId`, `describedBy`, `error`, `disabled`. It dispatches `halogen-change` with its value. |
| `HalogenColumnElement<P>` | A cell: `column`, `value`, `record` |
| `HalogenEntryElement<P>` | An entry: `component`, `value` |
| `HalogenWidgetElement<P>` | A widget: `widget`, `data` |
| `HalogenHookElement<P>` | A render hook's component: `props` |
| `HalogenPageElement<P>` | A custom page's content: `pageTitle`, `maxContentWidth`, `props` |
| `HalogenLayoutDetail` | `{ title?, breadcrumbs? }`, the detail of a page element's `halogen-layout` event |
| `HALOGEN_CHANGE` | `'halogen-change'`, the event a field element dispatches, bubbling, with its value as `detail` |
| `HALOGEN_LAYOUT` | `'halogen-layout'`, the event a page element may dispatch to change its title and breadcrumbs |

## Other exports of `@halogenhq/core`

| Export | Is |
|---|---|
| `VERSION`, the schema types, the props types | Generated from Rust. See [Schema](schema.md). |
| `translator({ panel, translations })` | A `Translator`, `(key, replacements?) => string`, over the page's messages, for code where a hook can't run |
| `MessageKey`, `Replacements` | A key of Halogen's `en` catalog, plurals by their base key, and the values of its `:name` placeholders |
| `formatNumber(value, format, panelLocale)` | A number, or money, as the panel's columns write it. `null` for a value that isn't a number. |
| `formatDate(format, text, options?)` | A timestamp, a date or a wall time in the viewer's locale and the `timeZone` you pass, as `{ text, machine, full }` |

The package's other entries hold the logic each renderer runs, which a renderer of your own imports: `./upload`, `./image`, `./rich-content`, `./discussions`, `./chart`, `./filters`, `./date-filter`, `./query-builder`, `./import`, `./sortable`, `./table`, `./heading`, `./record-modal`, `./page-cards`, `./tenant-menu` and `./collaboration`. Its stylesheets are `./tokens.css`, the design tokens, `./preset.css`, the Tailwind preset, and `./fonts.css`.

## `@halogenhq/react`

The library entry exports what a React component of yours composes, so it looks and behaves like the panel's own. Each part is stable API.

| Group | Exports |
|---|---|
| Layout | `AppLayout`, the panel's persistent layout; `LayoutProps`; `CustomPage<P>`, a page component whose `layout` property passes the layout its title, breadcrumbs and header actions |
| Data | `DataTable`, the server-driven table, with `EmbeddedTable`; `FormRenderer`, which renders a schema form; `useFormStore`, the hook of its store |
| Patterns | `ActionButton`, `Banner`, `DescriptionList`, `EmptyState`, `FilterTrigger`, `PageHeader`, `ResponsiveDialog`, `ResponsiveDialogContent`, `Section`, `SelectionBar`, `StatusBadge`, `StickyActionBar`, `Toolbar`, `useIsBelow` |
| Primitives | `Alert`, `AlertDialog`, `Avatar`, `Badge`, `Breadcrumb`, `Button`, `Card`, `Checkbox`, `Collapsible`, `Combobox`, `Dialog`, `DropdownMenu`, `Field`, `Input`, `InputGroup`, `Label`, `Popover`, `RadioGroup`, `Select`, `Separator`, `Sheet`, `Skeleton`, `Switch`, `Table`, `Tabs`, `Textarea`, `ToggleGroup`, `Tooltip`, with the parts exported by the library entry, such as `CardHeader` and `CardContent`, and `useComboboxAnchor` |
| Other components | `Icon`, which draws a schema `Icon`; `UnknownComponent`, what the panel shows for a component no module registers |
| Hooks | `useTranslator`, the page's `t()`; `useTimeZone`, the panel's or the user's zone, for `formatDate`; `useIsRequesting`; `useAppearance`; `useBulkSelection`; `useFilterLabels`; `useFocusFirstError`; `useInitials`; `useQueryKey`; `useRouteFocus`; `useUnsavedChanges` |
| Pattern types | `ActionAppearance`, `BannerTone`, `DescriptionItem`, `FilterChip`, `SectionVariant`, `ToolbarItem` |
| Hook types | `Appearance`, `BulkSelection`, `FilterLabels` |
| Toasts | `toast(notification)`, which shows a toast in the panel's toaster, as `toast({ status: 'success', title: 'Restocked' })` |

The primitives are shadcn's components on UI SDK, the same that the panel draws with, so compose them rather than adding UI SDK to your app. `@halogenhq/react/app.css` is the renderer's stylesheet, which a [custom theme](../extending/themes.md) imports so Tailwind compiles your components' utilities against the same tokens.

## See also

- How-to: [Write a custom field, column or entry](../extending/custom-components.md)
- Reference: [The custom element contract](../extending/element-contract.md)
- Reference: [Asset modules](../extending/asset-modules.md)
- Reference: [Schema](schema.md)
