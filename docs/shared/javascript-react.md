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

`@halogenhq/react` exports the controls, patterns and hooks used inside the panel. Custom schema props and wire types come from `@halogenhq/core`.

## Package use

Install the matching Halogen package release when building application components. The browser import map shares the panel's runtime; keep its specifiers external in the generated asset-module build.

```shell
npm install --save-dev @halogenhq/core @halogenhq/react
```

The library entry is for components running inside a Halogen page. Hooks that read Inertia props, form context or the persistent layout require that surrounding context.

## Pages and data

| Export | Purpose |
|---|---|
| `AppLayout` | Persistent panel shell |
| `LayoutProps` | Title, heading, description, breadcrumbs, actions and content width passed to the layout |
| `CustomPage<P>` | Component accepting `CustomPageProps<P>` with an optional `layout` callback |
| `DataTable`, `EmbeddedTable` | Server-driven table and its embedded-table type |
| `FormRenderer` | Draws a schema form |
| `useFormStore` | Reads the renderer's form-store context |
| `Icon` | Draws a schema icon value |
| `UnknownComponent` | Displays missing-component feedback |

A custom page's layout callback returns `LayoutProps`. The renderer appends authorized server header actions to the page's own actions. [Draw a custom page](custom-pages.md) gives a complete example.

## Patterns

| Export | User-visible region |
|---|---|
| `PageHeader` | Breadcrumbs, heading, description and actions |
| `Section` | A headed content region |
| `Toolbar` | Actions with overflow handling |
| `ActionButton` | Schema-colored action trigger |
| `FilterTrigger` | Filter button and active-filter count |
| `SelectionBar` | Selected-record controls |
| `EmptyState` | Empty region with explanation and action |
| `Banner` | Message across a region |
| `DescriptionList` | Label/value pairs |
| `StickyActionBar` | Form actions at the bottom of the viewport |
| `StatusBadge` | Status text, tint and optional icon |
| `ResponsiveDialog`, `ResponsiveDialogContent` | Dialog or narrow-screen bottom sheet |

Pattern types include `ActionAppearance`, `BannerTone`, `DescriptionItem`, `FilterChip`, `SectionVariant` and `ToolbarItem`. Use their installed declarations for component-specific props.

## Primitives

The entry exports these primitive families and their named parts: `Alert`, `AlertDialog`, `Avatar`, `Badge`, `Breadcrumb`, `Button`, `Card`, `Checkbox`, `Collapsible`, `Combobox`, `Dialog`, `DropdownMenu`, `Field`, `Input`, `InputGroup`, `Label`, `Popover`, `RadioGroup`, `Select`, `Separator`, `Sheet`, `Skeleton`, `Switch`, `Table`, `Tabs`, `Textarea`, `ToggleGroup` and `Tooltip`.

Examples of parts are `CardHeader`, `CardContent`, `DialogTitle`, `DialogDescription`, `FieldError` and `ComboboxItem`. `useComboboxAnchor` is also exported. Compose these parts rather than importing the UI SDK runtime directly; the panel shares only its documented import-map entries.

```tsx {title="resources/js/halogen/components/stock-level.tsx"}
import type { CustomColumnProps } from '@halogenhq/core';
import { Badge } from '@halogenhq/react';

export default function StockLevel({ value }: CustomColumnProps) {
    return <Badge variant="outline">{String(value ?? '')}</Badge>;
}
```

The example renders the supplied stock value; the surrounding table supplies its column header.

## Hooks

| Export | Reads or controls |
|---|---|
| `useTranslator` | Page catalog translator |
| `useFormattingLocale`, `useTimeZone` | Number/date locale and request time zone |
| `useAppearance`, `Appearance` | Light, dark or system preference |
| `useIsRequesting` | Shared request state |
| `useBulkSelection`, `BulkSelection` | Table selection |
| `useFilterLabels`, `FilterLabels` | Applied-filter labels |
| `useFocusFirstError` | Focus after validation |
| `useInitials` | Avatar initials |
| `useQueryKey` | Namespaced query keys |
| `useRouteFocus` | Focus after navigation |
| `useUnsavedChanges` | Dirty-form navigation protection |
| `useIsBelow` | Breakpoint-based layout choice |

## Notifications and styles

`toast(notification)` adds a notification to the panel toaster. It accepts the contract's notification shape:

```ts {title="resources/js/halogen/stock-feedback.ts"}
import { toast } from '@halogenhq/react';

export function showStockSaved(): void {
    toast({ status: 'success', title: 'Saved.' });
}
```

Application wording belongs to its catalog in a translated application. Server writes use ordered flash notifications instead of duplicating client success messages.

Import `@halogenhq/react/app.css` from the application theme so utilities use the panel's tokens. The renderer also exports its fonts stylesheet. [Design tokens](design-tokens.md) describes the variables custom content inherits.

## See also

- How-to: [Build custom components](custom-components.md)
- Reference: [Core JavaScript exports](javascript-core.md)
- Testing: [Frontend conformance](frontend-conformance.md)
