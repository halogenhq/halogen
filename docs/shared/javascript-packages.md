---
title: JavaScript Packages
description: Choose the public import for wire types, session helpers, form controls and panel patterns.
type: reference
related:
  - shared/element-contract
  - shared/write-a-renderer
  - shared/design-tokens
---

Import shared behavior from core and visual components from the renderer. Keep the panel's [mapped modules](renderer-contract.md#the-import-map) external in an asset module.

## @halogenhq/core [#core]

### Contract and component types

The [root entry](https://github.com/halogenhq/halogen/blob/main/packages/core/src/index.ts) exports the generated contract, `VERSION` and `LUCIDE_VERSION`. Generate `P` and `V` from the host's schema, including unreachable definitions for `Value`. Pass them to `CustomFieldProps<P, V>`, `CustomColumnProps` or `CustomEntryProps`. Keep nullable values. Use the corresponding layout, page, filter, widget and hook [property types](https://github.com/halogenhq/halogen/blob/main/packages/core/src/custom.ts).

### Inertia's page types [#inertias-page-types]

```ts {title="resources/js/global.d.ts"}
import type { Flash, LayoutProps, SharedProps } from '@halogenhq/core'
import type { PageProps } from '@inertiajs/core'

declare module '@inertiajs/core' {
    interface InertiaConfig {
        flashDataType: Flash
        sharedPageProps: SharedProps & PageProps
        layoutProps: LayoutProps
    }
}
```

| Task | Exports |
|---|---|
| Follow [visits](renderer-contract.md#requests) | `trackVisits`, `visitOptions`, `isWriting`, `isVisiting`, `afterVisits`, `afterWrites`, `yieldToWrites` |
| Handle session expiry | `followSession`, `holdUnsavedForm`, `endSession` |
| Request JSON | `requestJson`, `isUnauthenticated`, `isConfirmationRequired`, `errorMessage`, `fieldErrors` |
| Scope storage | `userStorageKey`, `storageOwnerKey`, `readJson`, `writeJson`, `removeStorage`, `forgetUserStorage`, `rememberQuery`, `rememberedQuery`, `rememberedUrl`, `subscribeToRememberedQueries` |
| Display records | `recordTitle`, `cellState`, `colorClass`, `chartColor`, `isColor`, `iconNode`, `translator`, `initials`, `limitWords`, `splitList` |
| Check links | `pageAddress`, `resolveUrl`, `isSafeUrl`, `isPanelUrl`, `pathOf` |
| Follow updates | `openDatabaseNotifications`, `RECORDS_CHANGED`, `COLLABORATION_UPDATED`, `subscribeToVisits` |

Keep browser preferences scoped by user, tenant URL and path. Release `holdUnsavedForm` when the draft clears.

### Registry entry

Use `@halogenhq/core/registry` for `registerHalogenComponent`, `registerHalogenElement`, `registerHalogenPage`, `registerHalogenIcon` and `registerHalogenEditorExtensions`. [Load modules](element-contract.md#asset-module-contract) before calling `registeredComponent`, `registeredElement`, `registeredPage`, `registeredIcon` or `registeredEditorExtensions`. Wait for `defineHalogenElement` before creating a tag.

### Numbers and dates [#numbers-and-dates]

`formatNumber` takes `locale` and optional `currency`, `decimalPlaces`, `divideBy` and `compact`. The root also exports `formatKilobytes`, `formatMoney`, `parseMoney` and `formatPattern`.

`formatDate` from `@halogenhq/core/formatted-date` accepts `format` (`date`, `dateTime`, `time`, `since`), `locale`, `timeZone`, `dateStyle`, `timeStyle` and `now`. Use `formatValue` and `replaceValues` from `@halogenhq/core/formatted-value` for stats.

### Feature entries

Append the [export name](https://github.com/halogenhq/halogen/blob/main/packages/core/package.json) to `@halogenhq/core/`.

| Area | Entries |
|---|---|
| Input | `form-session`, `number-input`, `codes`, `date-time`, `content-locales`, `upload`, `image`, `markdown`, `rich-content`, `stepper` |
| Lists | `table`, `rows`, `filters`, `date-filter`, `query-builder`, `record-summaries`, `sortable`, `formatted-value`, `progress` |
| Actions | `action-link`, `action-run`, `record-modal`, `import` |
| Presentation | `grid`, `heading`, `page-cards`, `chart`, `side-panel`, `screens` |
| Panel | `assistant`, `assistant-context`, `collaboration`, `database-notifications`, `discussions`, `realtime`, `multi-factor-authentication`, `tenant-menu` |

## @halogenhq/react [#react]

Use the [public entry](https://github.com/halogenhq/halogen/blob/main/packages/react/src/index.ts) for `AppLayout`, `FormRenderer`, `useFormStore`, `useFormSelector`, `useUnsavedChanges`, `useIsWriting`, `useIsBelow`, `useTranslator`, `useTimeZone`, `useFormattingLocale`, `Icon`, `UnknownComponent`, `toast` and the exported primitives.

Give `useFormStore` the `components` and `operation`. Options include `record`, `errors`, `endpoint`, `live`, `actions`, `locales`, `address`, `draft`, history `draftKey` and `autosave` with millisecond `delay` and excluded fields in `except`. Select `values`, `submitted`, `errors`, `isDirty`, `processing`, `uploading` or `validating` from the snapshot. Pass `store` to `FormRenderer`.

### Patterns

Combine `PageHeader`, `DescriptionList`, `Toolbar`, `SelectionBar`, `StickyActionBar`, `Banner`, `EmptyState` and `StatusBadge`. Use `ResponsiveDialog` with `ResponsiveDialogContent` or choose `DialogContent` and `SheetContent` directly.

### Sections

`Section` accepts `card`, `compact` or `flat` as `variant`. Set `secondary`, `aside`, `headingLevel`, `icon`, `description`, `actions` and `footer` independently. A `collapsible` section needs `title`. Use `defaultOpen` or control `open` with `onOpenChange`.

### Action buttons

`ActionButton` accepts `view` (`button` by default, `link`, `iconButton`, `badge`), `size` (`xs`, `sm` by default, `md`, `lg`), `color`, `outlined`, `joined`, `inline` and `hint`.

### Filters

Give `FilterButton` the applied `count`. Give `FilterChips` a `chips` array with `key`, `label` and optional `onRemove` per chip.
