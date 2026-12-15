---
title: "@halogenhq/react"
description: React renderer components, layout types, hooks, primitives and notification exports for application components.
type: reference
related:
  - shared/javascript-core
  - shared/custom-components
  - shared/custom-pages
  - shared/themes
---

Use `@halogenhq/react` to build components that run inside a Halogen page.

| Import from | What you need |
|---|---|
| `@halogenhq/react` | [Pages and forms](#pages-and-data), [patterns](#patterns), [primitives](#primitives), [hooks](#hooks) and [toasts](#notifications-and-styles) |
| [`@halogenhq/core`](javascript-core.md#contract-and-component-types) | Wire types and the props your custom components receive |
| [`@halogenhq/react/app.css`](themes.md#import-the-renderer-stylesheet) | Panel styles for your theme |

## Package use

Install both packages at the release your panel uses.

```shell
npm install --save-dev @halogenhq/core @halogenhq/react
```

Keep the [browser import map’s entries](renderer-contract.md#the-import-map) external in the generated [asset module](asset-module-contract.md#shared-imports) build. This lets your components share the panel’s runtime. Call hooks that depend on Inertia page props or the persistent layout inside that context.

## Pages and data

| Export | Purpose |
|---|---|
| `AppLayout` | Provides the persistent panel layout |
| `LayoutProps` | Types the title, heading, description, breadcrumbs, actions, header filters and maximum content width |
| `CustomPage<P>` | Types a [custom page](custom-pages.md) that receives `CustomPageProps<P>` and can supply a `layout` callback |
| `DataTable`, `EmbeddedTable` | Renders a server-driven table. `EmbeddedTable` types its `embedded` prop, including the query namespace and the page prop to reload. |
| `useFormStore`, `UseFormStoreOptions` | Creates the store that holds the state a form’s fields read and write. `UseFormStoreOptions` types the options object. |
| `FormRenderer` | Draws the form’s schema using the store you pass as `store` |
| `Icon` | Draws a Lucide or registered custom [icon](icons.md) by its schema name |
| `UnknownComponent` | Names a missing component or one that failed to load |

A custom page’s [layout callback](custom-pages.md#configure-the-layout) returns `LayoutProps`. The renderer places the server’s authorized header actions after your page’s actions.

Call `useFormStore({ components, operation, record, endpoint, live, actions, draft })`. Only `components` and `operation` are required. Pass the result to `<FormRenderer store={store} resourceUrl={resourceUrl} />`. The hook binds [core’s](javascript-core.md) `createFormSession` to React and keeps edits across renders.

## Patterns

Each pattern combines controls for one part of a page. The package exports the types alongside the components. Check the installed declarations for each component’s props.

| Export | What the user sees |
|---|---|
| `PageHeader` | Breadcrumbs, heading, description, actions and filters |
| `Section`, `SectionVariant` | Content under a heading, with optional description and actions |
| `Toolbar`, `ToolbarItem` | Actions that move into an overflow menu when space runs out |
| `ActionButton`, `ActionAppearance` | A button in the action’s schema colour |
| `FilterTrigger`, `FilterChip` | A filter button with the active count and optional removable chips |
| `SelectionBar` | Controls for selected records |
| `EmptyState` | A title, explanation and actions when a region has no content |
| `Banner`, `BannerTone` | A message across a region |
| `DescriptionList`, `DescriptionItem` | Labels paired with their values |
| `StickyActionBar` | Form actions that stay at the bottom of the viewport |
| `StatusBadge` | Status text with a tint and an optional icon |
| `ResponsiveDialog`, `ResponsiveDialogContent` | A centred dialog or a bottom sheet below the `sm` breakpoint |

## Primitives

Compose controls from these exports. The panel’s import map has no entries for direct `@ui-sdk/*` imports.

| Use | Primitive families |
|---|---|
| Messages and identity | `Alert`, `Avatar`, `Badge`, `Skeleton` |
| Navigation and layout | `Breadcrumb`, `Card`, `Collapsible`, `Separator`, `Table`, `Tabs` |
| Fields and actions | `Button`, `Checkbox`, `Combobox`, `Field`, `Input`, `InputGroup`, `Label`, `RadioGroup`, `Select`, `Switch`, `Textarea`, `ToggleGroup` |
| Dialogs and menus | `AlertDialog`, `Dialog`, `DropdownMenu`, `Popover`, `Sheet`, `Tooltip` |

Import named parts such as `CardHeader`, `CardContent`, `DialogTitle`, `DialogDescription`, `FieldError` and `ComboboxItem` from the same entry. `useComboboxAnchor` returns a ref for the combobox anchor.

In a [custom column](custom-components.md#draw-a-column-or-entry), the table supplies the header. The cell draws the stock value in a badge.

```tsx {title="resources/js/halogen/components/stock-level.tsx"}
import type { CustomColumnProps } from '@halogenhq/core';
import { Badge } from '@halogenhq/react';

export default function StockLevel({ value }: CustomColumnProps) {
    return <Badge variant="outline">{String(value ?? '')}</Badge>;
}
```

## Hooks

| Export | What it does |
|---|---|
| `useTranslator` | Returns the translator for the page’s [catalog](catalog.md#browser-translation) |
| `useFormattingLocale`, `useTimeZone` | Read the panel’s locale for numbers and dates and its time zone for this request |
| `useAppearance`, `Appearance` | Read and change the light, dark or system preference |
| `useIsRequesting` | Reports whether an Inertia request is in flight |
| `useBulkSelection`, `BulkSelection` | Tracks selected rows across table pages |
| `useFilterLabels`, `FilterLabels` | Looks up labels by filter name and value |
| `useFocusFirstError` | Focuses the first invalid control after validation fails |
| `useInitials` | Returns a function that takes avatar initials from the first two words of a name |
| `useQueryKey` | Reads and writes the open tab or wizard step in a URL query parameter |
| `useRouteFocus` | Focuses the heading and announces the title after navigation to another page |
| `useUnsavedChanges` | Prompts before leaving a dirty form when the panel enables alerts |
| `useIsBelow` | Checks whether the viewport is narrower than a breakpoint |

## Notifications and styles

Pass a `Notification` to `toast` to show it in the panel’s toaster. The function returns a `Promise<void>`.

```ts {title="resources/js/halogen/stock-feedback.ts"}
import { toast } from '@halogenhq/react';

export function showStockSaved(): Promise<void> {
    return toast({ status: 'success', title: 'Saved.' });
}
```

In a translated application, put the message in your catalog. For a server write, let the panel display the [flashed notifications](flash-and-errors.md#flash-keys) in order. A second call to `toast` would repeat the message.

Import `@halogenhq/react/app.css` in your theme so its utilities use the panel’s [design tokens](design-tokens.md). The panel loads [`@halogenhq/core/fonts.css`](javascript-core.md#css-and-catalog-entries) alongside the theme.

## See also

- How-to · [Draw custom components](custom-components.md)
- Reference · [CSS hooks](css-hooks.md)
- Testing · [Test frontend contracts and accessibility](frontend-conformance.md)
