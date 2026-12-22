---
title: JavaScript Packages
description: Use Halogen's npm packages in your components, for types, requests, dates and the controls of the panel.
type: reference
related:
  - shared/element-contract
  - shared/renderer-contract
  - customization/custom-components
  - customization/design-tokens
---

## Introduction

Halogen has three npm packages. You need them when you write a component, a page, a plugin or a renderer:

| Package | Holds |
|---|---|
| `@halogenhq/core` | Types and logic that work with any framework. |
| `@halogenhq/react` | The components and hooks that the panel itself uses, for React. |
| `@halogenhq/conformance` | [Tests](index.md#frontend-conformance) for a renderer or for the elements of a plugin. |

Use the same release as your Halogen server. If you build an [asset module](element-contract.md#asset-module-contract), leave the packages out of the build. The panel gives your module its own copy.

## @halogenhq/core [#core]

This package never imports a UI framework. The [main entry](https://github.com/halogenhq/halogen/blob/main/packages/core/src/index.ts) holds what most components need, and the [other entries](#other-entries) hold one feature each.

### Types

There is a type for everything that the server sends, such as `ResourceRecord` and `Notification`. They are generated from the [contract](schema.md). `VERSION` is the version of the schema, and `LUCIDE_VERSION` the release of the icons.

The props of your own components have types too:

| Type | For |
|---|---|
| `CustomFieldProps<P, V>` | A field. `P` is its props, and `V` its value. |
| `CustomColumnProps<P, V>`, `CustomEntryProps<P, V>` | A column and an entry. |
| `CustomFilterProps<P>` | A filter. |
| `CustomLayoutProps<P>` | A layout. |
| `CustomWidgetProps<P>` | A widget. |
| `CustomPageProps<P>` | A page. |
| `RenderHookProps<P>` | A render hook. |

You may [generate `P` and `V`](../customization/custom-components.md#draw) from the JSON Schema beside the component. The value may always be `null`, so check for it. For a custom element, use the matching type, such as `HalogenFieldElement`.

### Typing Inertia's props [#inertias-page-types]

Inertia doesn't know the props that every page of the panel has. Tell it once, and `usePage` has the right types everywhere:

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

### Sending requests

To read JSON from the server, use `requestJson`. It sends the session and the CSRF token, and keeps the icons of the answer:

```ts
import { errorMessage, fieldErrors, requestJson } from '@halogenhq/core'

type Stock = { units: number }

export async function loadStock(product: string): Promise<Stock> {
    return requestJson<Stock>({ method: 'get', url: `/admin/stock/${product}` })
}
```

If the request fails, the promise is rejected. These functions read the error:

| Function | Returns |
|---|---|
| `errorMessage` | The message of the server. |
| `fieldErrors` | The errors of each field, after a refused value. |
| `isUnauthenticated` | Whether the session has ended. |
| `isConfirmationRequired` | Whether the user must confirm who they are. |

For a visit with Inertia's router, pass `visitOptions` if you write. Core then keeps [visits and writes in order](renderer-contract.md#requests). `isWriting` and `isVisiting` say what is on its way, and `subscribeToVisits` tells you when this changes. `afterWrites` and `afterVisits` wait for the end, and `yieldToWrites` lets a reload give way to a save.

### Keeping a draft when the session ends

If your component holds unsaved work, call `holdUnsavedForm`. The panel then stays on the page when the session ends, and asks the user to log in in another tab. Call the function that it returns when the work is saved:

```ts
import { holdUnsavedForm } from '@halogenhq/core'

const release = holdUnsavedForm()
// After the save:
release()
```

A form of the panel does this by itself. If you handle a `401` on your own, call `endSession` for the same behavior.

### Remembering a choice in the browser

Several people may use the same browser, and one person may work in several tenants. `userStorageKey` makes a key that belongs to one user in one tenant. Pass it to `readJson`, `writeJson` and `removeStorage`. These don't fail when the browser has no storage. `storageOwnerKey` returns the owner's part of the key, and `forgetUserStorage` removes everything that a user kept.

The panel also remembers the last search and filters of a list. `rememberQuery` stores them, `rememberedQuery` reads them, and `rememberedUrl` adds them to a link. `subscribeToRememberedQueries` tells you when they change.

### Showing records and links

These functions draw data as the panel does:

| Function | Does |
|---|---|
| `recordTitle` | Returns the title of a record. |
| `cellState` | Returns what the server gave a cell, such as its color. |
| `isColor`, `colorClass`, `chartColor` | Check a color of the panel, and return its class or its value for a chart. |
| `iconNode` | Returns the [drawing](catalog-and-icons.md#icons) of an icon. |
| `translator` | Returns the function that [translates a message](catalog-and-icons.md#showing-a-message). |
| `initials` | Shortens a name, for an avatar without a picture. |
| `limitWords`, `splitList` | Cut a text after some words, and split one into a list. |
| `isSafeUrl`, `isPanelUrl` | Say whether a link is safe to follow, and whether it leads into the panel. |
| `resolveUrl`, `pathOf`, `pageAddress` | Complete a URL, and take one apart. |
| `openDatabaseNotifications` | Opens the list of notifications. |

If your component listens to [broadcasts](broadcasts.md) itself, `RECORDS_CHANGED` and `COLLABORATION_UPDATED` are the names of two events.

### Numbers and dates [#numbers-and-dates]

Write a number with the settings of the panel and not those of the browser, so it looks the same everywhere:

```ts
import { formatNumber } from '@halogenhq/core'

formatNumber('1250.5', { locale: panel.formattingLocale, currency: 'EUR' }) // €1,250.50
```

`formatNumber` accepts these options:

| Option | Does |
|---|---|
| `locale` | The language to write it in. This one is required. |
| `currency` | Shows an amount of money, such as `EUR`. |
| `decimalPlaces` | Always shows this many decimals. |
| `divideBy` | Divides the number first, for example by 100 when you store cents. |
| `compact` | Shortens it, as in 1.2K. |

If the value isn't a number, it returns `null`. Pass a decimal as text to keep every digit.

`formatMoney` and `parseMoney` write and read an amount that a user types. `formatPattern` puts text into a pattern, such as a phone number. `formatKilobytes` writes the size of a file.

For dates, use `formatDate` from its own entry:

```ts
import { formatDate } from '@halogenhq/core/formatted-date'

formatDate(order.placed_at, {
    format: 'since',
    locale: panel.formattingLocale,
    timeZone: panel.timezone,
})?.text // 2 hours ago
```

`format` is `date`, `dateTime`, `time` or `since`. You may set `dateStyle` and `timeStyle` to `short`, `medium`, `long` or `full`. The default date is `medium` and the default time `short`. For `since`, `now` sets the moment to count from.

The answer also has `machine`, for the `dateTime` attribute of a `<time>` element, and `full`, for its title. If the text isn't a date, you receive `null`.

A widget may receive values with their format from the server. `formatValue` and `replaceValues` from `@halogenhq/core/formatted-value` write those.

### Registering components [#registry]

`@halogenhq/core/registry` connects the names on the server to your code:

| Function | Registers |
|---|---|
| `registerHalogenComponent` | A component of the renderer's framework. |
| `registerHalogenElement` | A [custom element](element-contract.md#registering-an-element). |
| `registerHalogenPage` | A page. |
| `registerHalogenIcon` | An icon, which the server names as `custom:` and its name. |
| `registerHalogenEditorExtensions` | Extensions of the [rich editor](../forms/rich-editor.md). |

A renderer reads them with `registeredComponent`, `registeredElement`, `registeredPage`, `registeredIcon` and `registeredEditorExtensions`. Load the [modules](element-contract.md#asset-module-contract) first. Before you create an element, wait for `defineHalogenElement`, which returns its tag once the browser knows it.

### Other entries

Import a feature from its own entry, such as `@halogenhq/core/upload`. A page then only loads what it uses.

| Area | Entries |
|---|---|
| Forms | `form-session`, `number-input`, `codes`, `date-time`, `content-locales`, `upload`, `image`, `markdown`, `rich-content`, `stepper` |
| Lists | `table`, `rows`, `filters`, `date-filter`, `query-builder`, `record-summaries`, `sortable`, `formatted-date`, `formatted-value`, `progress` |
| Actions | `action-link`, `action-run`, `record-modal`, `import` |
| Layout | `grid`, `heading`, `page-cards`, `chart`, `side-panel`, `screens` |
| The panel | `assistant`, `assistant-context`, `collaboration`, `database-notifications`, `discussions`, `realtime`, `multi-factor-authentication`, `tenant-menu` |
| Styles | `tokens.css`, `preset.css`, `fonts.css`, `plugin.css` |
| Messages | `lang/en.json`, `lang/vi.json` |

A plugin that uses Tailwind classes imports `plugin.css`. [Styling the plugin](../plugins/build-a-plugin.md#styling-the-plugin) shows how.

## @halogenhq/react [#react]

This package has the controls that the panel itself is made of. A component that uses them looks like the rest of the panel, and follows its theme, its density and dark mode:

```tsx {title="resources/js/halogen/components/low-stock.tsx"}
import type { CustomWidgetProps } from '@halogenhq/core';
import { ActionButton, Section, StatusBadge } from '@halogenhq/react';

type LowStockProps = { products: { name: string; units: number }[] };

export default function LowStock({ data }: CustomWidgetProps<LowStockProps>) {
    return <Section title="Low stock" actions={<ActionButton view="link">Order more</ActionButton>}>
        <ul>
            {data.products.map(({ name, units }) => <li key={name}>
                {name} <StatusBadge color="warning">{units}</StatusBadge>
            </li>)}
        </ul>
    </Section>;
}
```

Everything comes from [one entry](https://github.com/halogenhq/halogen/blob/main/packages/react/src/index.ts). It needs React 19 and Inertia's React adapter.

### Controls

The package exports the basic controls, such as `Button`, `Input`, `Select`, `Combobox`, `Checkbox`, `Dialog`, `DropdownMenu`, `Popover`, `Table`, `Tabs`, `Card` and `Tooltip`. They follow the parts and names of [shadcn/ui](https://ui.shadcn.com/docs/components).

On top of these, it has the larger pieces of a panel:

| Component | Use it for |
|---|---|
| `PageHeader` | The title of a page, with its buttons. |
| `Section` | A titled part of a page. |
| `DescriptionList` | Names and values, as on a View page. |
| `Toolbar` | A row of tools above a table. |
| `FilterButton`, `FilterChips` | Opening filters, and showing the active ones. |
| `SelectionBar` | What a user may do with the rows they selected. |
| `StickyActionBar` | The buttons of a long form, which stay in view. |
| `Banner`, `EmptyState`, `StatusBadge` | A message, a list without content, and a state. |
| `ResponsiveDialog`, `ResponsiveDialogContent` | A dialog that becomes a sheet on a phone. |
| `DialogContent`, `SheetContent` | The content of a dialog or a sheet that you choose yourself. |
| `ActionButton` | A button that looks like an action. |
| `Icon`, `UnknownComponent` | An icon by its name, and the notice for a missing component. |

### Sections

`Section` accepts these props:

| Prop | Does |
|---|---|
| `title`, `description`, `icon` | Fill in the header. |
| `actions`, `footer` | Add content at the end of the header and below the content. |
| `variant` | `card` by default. `compact` has less space, and `flat` has no frame. |
| `secondary` | Uses a quieter background. |
| `aside` | Puts the title beside the content, when there is room. |
| `headingLevel` | 2 by default. Use 3 for a section inside another. |
| `collapsible` | Lets the user close it. It then needs a `title`. |
| `defaultOpen` | Whether it starts open. The default is `true`. |
| `open`, `onOpenChange` | Control it yourself. |

A closed section keeps its fields, so a form still sends them.

### Action buttons

`ActionButton` accepts these props, and those of `Button`:

| Prop | Does |
|---|---|
| `view` | `button` by default. The others are `link`, `iconButton` and `badge`. |
| `size` | `sm` by default. The others are `xs`, `md` and `lg`. |
| `color` | A color of the panel, such as `danger`. |
| `outlined` | Keeps the background neutral and colors the outline. |
| `joined` | Fits the button into a group. |
| `inline` | Fits it into a line of text. |
| `hint` | Fits it into the hint of a field. |

### Filters

`FilterButton` takes the number of active filters as `count`. `FilterChips` takes a list of `chips`. Each has a `key`, a `label`, and an `onRemove` function if the user may remove it.

### Forms

You may show one of the panel's forms in a page of your own. `useFormStore` keeps its values, and `FormRenderer` draws the fields:

```tsx
const store = useFormStore({ components, operation: 'create', endpoint });

return <FormRenderer store={store} resourceUrl={resourceUrl} />;
```

`resourceUrl` is where the selects of the form find their options.

`components` are the fields from the server, and `operation` is `create`, `edit` or `view`. These are the other options:

| Option | Does |
|---|---|
| `record`, `errors` | The values and the errors to start with. |
| `endpoint` | Where the form saves. |
| `live`, `actions` | Where the form works out its fields, and runs its actions. |
| `locales`, `address` | The languages of a form with translations, and the URL that names the one to open. |
| `draftKey`, `draft` | Keep unsaved values in the browser's history, and start from them. |
| `autosave` | Saves after a pause of `delay` milliseconds. It ignores changes to the fields in `except`. |

The store doesn't draw your component again. Read what you need using `useFormSelector`:

```tsx
const isDirty = useFormSelector(store, (form) => form.isDirty);
```

You may read `values`, `submitted`, `errors`, `isDirty`, `processing`, `uploading` and `validating`. `submitted` holds only the values that would be sent, without hidden and disabled fields.

### Hooks

These hooks help with the rest of a page:

| Hook | Returns or does |
|---|---|
| `useTranslator` | The function that translates a message. |
| `useFormattingLocale`, `useTimeZone` | How the panel writes numbers and dates. |
| `useUnsavedChanges` | Asks before the user leaves a page with unsaved changes. |
| `useIsWriting` | Whether a save is on its way. |
| `useIsBelow` | Whether the window is narrower than a breakpoint. |

`toast` shows a message. `AppLayout` is the frame of the panel. A custom page already has it.
