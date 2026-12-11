---
title: "@halogenhq/core and @halogenhq/react"
description: Frontend package exports for custom components, asset modules, custom elements and renderer integrations.
type: reference
related:
  - extending/custom-components
  - extending/custom-elements
  - extending/asset-modules
  - shared/schema
---

`@halogenhq/core` exports the shared frontend contract, and `@halogenhq/react` exports the React renderer's components and hooks.

Install packages when writing a [custom component](../rust/extending/custom-components.md), [custom page](../rust/pages/custom-pages.md), [theme](../rust/extending/themes.md) or [plugin](../rust/plugins/build.md). Their release versions match the Rust crates:

```shell
npm install --save-dev @halogenhq/core @halogenhq/react
```

| Package | Peer dependency ranges |
|---|---|
| `@halogenhq/core` | `@inertiajs/core`: `^3.11.0` |
| `@halogenhq/react` | `@inertiajs/core`, `@inertiajs/react`: `^3.11.0`; `react`, `react-dom`: `^19.3.0` |

The panel import map shares `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`, `@halogenhq/react`, `@tiptap/core`, `@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core`. Mark these imports external in an asset module's build, as the generated `vite.halogen.config.ts` does.

## A component's props

A custom column receives its schema, cell value and record. Its Rust props derive `TS`; `cargo test` generates the corresponding type beside the component:

```tsx {title="resources/js/halogen/components/stock-gauge.tsx"}
import type { CustomColumnProps } from '@halogenhq/core';
import type { StockGaugeProps } from '../stock-gauge.schema';

/** A cell of the `StockGauge` column. */
export default function StockGauge({ value }: CustomColumnProps<StockGaugeProps>) {
    return <span>{String(value ?? '')}</span>;
}
```

Import component-props types from `@halogenhq/core`:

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

The renderer supplies labels, helper text and errors around a custom field, and the label around a custom entry.

## The registry

Register component loaders through `@halogenhq/core/registry`. A loader downloads its component when first needed.

| Function | Registers |
|---|---|
| `registerHalogenComponent(name, load)` | The component of the custom field, column, entry, widget or render hook whose `COMPONENT` is `name`, as `registerHalogenComponent('StockGauge', () => import('./halogen/components/stock-gauge'))` |
| `registerHalogenPage(name, load)` | A custom page's component. `name` can't be in Halogen's `Halogen/` namespace. |
| `registerHalogenElement(name, tag, load)` | A custom element as the component `name`, which every renderer hosts. `tag` needs a hyphen and can't start with `halogen-`. |
| `registerHalogenIcon(name, icon)` | The icon that `Icon::custom(name)` names, as a lucide icon node |
| `registerHalogenEditorExtensions(name, load)` | The TipTap extensions of a rich editor plugin whose `NAME` is `name` |

Components, pages and elements share one name registry and reject duplicate registrations. Element component names also reject the `Halogen/` namespace. Icons and editor extensions each check duplicates in a separate registry.

| Type | Is |
|---|---|
| `Loader<C>` | `() => Promise<{ default: C }>` |
| `IconNode` | `[tag: string, attributes: Record<string, string \| number>][]`, lucide's icon node |

## The custom element contract

The renderer assigns an element's properties before connecting it and updates them on later renders. [The custom element contract](element-contract.md) defines its lifecycle and events.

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

| Export | Result |
|---|---|
| `VERSION`, schema and page-props types | The generated Rust wire contract; see [Schema](schema.md) |
| `translator({ panel, translations })` | A `Translator` with `(key, replacements?) => string` |
| `MessageKey`, `Replacements` | Catalog key types and placeholder values |
| `formatNumber(value, format, panelLocale)` | Formatted number or money, or `null` for an invalid value. Pass `panel.formattingLocale`. |
| `formatDate(format, text, options?)` | `{ text, machine, full }`, or `null` for an invalid date. Pass the page's formatting locale and time zone in `options`. |

Separate entries keep feature code outside the shared entry: `./upload`, `./image`, `./rich-content`, `./discussions`, `./chart`, `./filters`, `./date-filter`, `./query-builder`, `./import`, `./sortable`, `./table`, `./heading`, `./record-modal`, `./page-cards`, `./tenant-menu`, `./number-input` and `./collaboration`.

Stylesheet entries are `./tokens.css` for design tokens, `./preset.css` for the Tailwind preset and `./fonts.css` for fonts.

## `@halogenhq/react`

The library entry exposes the layout, controls and patterns used by the panel. Compose these in your own components:

| Group | Exports |
|---|---|
| Layout | `AppLayout`, the panel's persistent layout; `LayoutProps`; `CustomPage<P>`, a page component whose `layout` property passes the layout its title, breadcrumbs and header actions |
| Data | `DataTable`, the server-driven table, with `EmbeddedTable`; `FormRenderer`, which renders a schema form; `useFormStore`, the hook of its store |
| Patterns | `ActionButton`, `Banner`, `DescriptionList`, `EmptyState`, `FilterTrigger`, `PageHeader`, `ResponsiveDialog`, `ResponsiveDialogContent`, `Section`, `SelectionBar`, `StatusBadge`, `StickyActionBar`, `Toolbar`, `useIsBelow` |
| Primitives | `Alert`, `AlertDialog`, `Avatar`, `Badge`, `Breadcrumb`, `Button`, `Card`, `Checkbox`, `Collapsible`, `Combobox`, `Dialog`, `DropdownMenu`, `Field`, `Input`, `InputGroup`, `Label`, `Popover`, `RadioGroup`, `Select`, `Separator`, `Sheet`, `Skeleton`, `Switch`, `Table`, `Tabs`, `Textarea`, `ToggleGroup`, `Tooltip`, with the parts exported by the library entry, such as `CardHeader` and `CardContent`, and `useComboboxAnchor` |
| Other components | `Icon`, which draws a schema `Icon`; `UnknownComponent`, what the panel shows for a component no module registers |
| Hooks | `useTranslator`, the page's `t()`; `useFormattingLocale`, the page's number and date locale; `useTimeZone`, the panel's or the user's zone, for `formatDate`; `useIsRequesting`; `useAppearance`; `useBulkSelection`; `useFilterLabels`; `useFocusFirstError`; `useInitials`; `useQueryKey`; `useRouteFocus`; `useUnsavedChanges` |
| Pattern types | `ActionAppearance`, `BannerTone`, `DescriptionItem`, `FilterChip`, `SectionVariant`, `ToolbarItem` |
| Hook types | `Appearance`, `BulkSelection`, `FilterLabels` |
| Toasts | `toast(notification)`, which shows a toast in the panel's toaster, as `toast({ status: 'success', title: 'Restocked' })` |

The primitives use shadcn's UI SDK components. A [custom theme](../rust/extending/themes.md) imports `@halogenhq/react/app.css` to compile application utilities against the panel's tokens.

[Asset modules](../rust/extending/asset-modules.md) covers registration and shared imports. [Custom elements](../rust/extending/custom-elements.md) covers components usable by every renderer.
