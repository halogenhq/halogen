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

Use the same release as your Halogen server. If you build an [asset module](element-contract.md#asset-module-contract), leave the imports of the [import map](renderer-contract.md#the-import-map) out of the build. The panel gives your module its own copy of them. Build everything else into your module. For example, `@halogenhq/core` is in the map, but `@halogenhq/core/formatted-date` isn't.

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

You may [generate `P` and `V`](../customization/custom-components.md#draw) from the JSON Schema beside the component. Install `json-schema-to-typescript`, and run its command:

```sh
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions
```

Without `--unreachableDefinitions`, the type of the value is missing. The value may always be `null`, so check for it. For a custom element, use the matching type, such as `HalogenFieldElement`.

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

To read JSON from the server, use `requestJson`. It sends the session and the CSRF token, and keeps the icons of the answer. If the request fails, the promise is rejected, and these functions read the error:

```ts
import {
    endSession,
    errorMessage,
    fieldErrors,
    isConfirmationRequired,
    isUnauthenticated,
    requestJson,
} from '@halogenhq/core'

try {
    await requestJson({ method: 'post', url: '/admin/stock/42', data: { units: 12 } })
} catch (failure) {
    if (isUnauthenticated(failure)) {
        endSession()
    } else if (isConfirmationRequired(failure)) {
        router.visit(`${panel.path}/confirm-password`)
    } else {
        showErrors(fieldErrors(failure) ?? {}, errorMessage(failure))
    }
}
```

- `isUnauthenticated` is true after a `401`, when the session has ended. `endSession` then asks the user to log in.
- `isConfirmationRequired` is true after a `423`, when the user must confirm who they are. A `423` with `Retry-After` only means that another request is running.
- `fieldErrors` returns the first message of each field after a `422`, such as `{ units: 'The units must be at least 0.' }`. After any other error, it returns `undefined`.
- `errorMessage` returns the message of the server, or `undefined` if there is none for the user.

If you send visits with Inertia's router, the [renderer contract](renderer-contract.md#requests) shows how to keep them in order. `isWriting()` and `isVisiting()` say what is on its way, and `subscribeToVisits` tells you when this changes.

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

Several people may use the same browser, and one person may work in several tenants. `userStorageKey` makes a key that belongs to one user in one tenant. Pass it to `readJson`, `writeJson` and `removeStorage`. These don't fail when the browser has no storage. `storageOwnerKey` returns the owner's part of the key.

`forgetUserStorage` clears what the panel keeps in this browser, for every user and every tenant. Only the setting for shortcuts of a single key stays.

The panel also remembers the last search and filters of a list. `rememberQuery` stores them, `rememberedQuery` reads them, and `rememberedUrl` adds them to a link. `subscribeToRememberedQueries` tells you when they change.

### Showing records and links

These functions read a record as the panel does:

```ts
import { cellState, recordKey, recordTitle } from '@halogenhq/core'

recordTitle(resource, record) // Order 10320
recordKey(resource, record) // '10320'
cellState(record, 'status') // { tooltip: 'Paid by card' }
```

`recordTitle` takes `$title`, or else the attribute that the resource uses as its title, or else the key. `cellState` returns `undefined` when the server gave the cell nothing.

These functions work with text and links:

```ts
import { initials, isPanelUrl, isSafeUrl, limitWords, pathOf, resolveUrl, splitList } from '@halogenhq/core'

initials('Olivia Martin') // OM
limitWords('Leave it at the back door', 3) // { text: 'Leave it at…', cut: true }
splitList('red, blue,', ',') // ['red', 'blue']

isSafeUrl('javascript:alert(1)') // false
isPanelUrl('/admin/orders', '/admin') // true
resolveUrl('/admin/orders').origin // https://shop.example.com
pathOf('https://shop.example.com/admin/orders?tab=paid') // /admin/orders?tab=paid
```

`pageAddress()` returns the address of the page. These functions cover the rest:

- `isColor(value)` says whether a text is a color of the panel. `colorClass(color)` returns its class, and `chartColor(color)` its value for a chart.
- `iconNode(name)` returns the [drawing](catalog-and-icons.md#icons) of an icon.
- `translator(props)` returns the function that [translates a message](catalog-and-icons.md#showing-a-message).
- `openDatabaseNotifications()` opens the list of notifications.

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

If the value isn't a number, it returns `null`. Pass a large or exact decimal as text, because a JavaScript number may already have lost digits. The result is still rounded to the decimals that it shows. `divideBy` is exact for 10, 100 and other powers of ten.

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

`@halogenhq/core/registry` connects the names on the server to your code. Call its functions in your [asset module](element-contract.md#asset-module-contract):

```ts {title="resources/js/halogen/extensions.ts"}
import {
    registerHalogenComponent,
    registerHalogenEditorExtensions,
    registerHalogenElement,
    registerHalogenIcon,
    registerHalogenPage,
} from '@halogenhq/core/registry'

registerHalogenComponent('MapPicker', () => import('./map-picker'))
registerHalogenPage('StockReport', () => import('./stock-report'))
registerHalogenElement('StarRating', 'shop-star-rating', () => import('./star-rating'))
registerHalogenIcon('parcel', [['path', { d: 'M3 7h18v13H3z' }], ['path', { d: 'M3 7l3-4h12l3 4' }]])
registerHalogenEditorExtensions('callout', () => import('./callout'))
```

The first argument is always the name on the server. The rest depends on what you register:

- **A component or a page.** A function that loads the module. Its default export is a component of the renderer's framework.
- **An element.** The tag of the [custom element](element-contract.md#registering-an-element), and a function that loads the module that defines it.
- **An icon.** The drawing itself, as a list of SVG elements in a box of 24 by 24. The server names this one as `custom:parcel`.
- **Extensions of the [rich editor](../forms/rich-editor.md).** A function that loads the module. Its default export is a list of TipTap extensions.

A name can only be registered once. The name of a component, page or element can't be a built-in one or start with `Halogen/`.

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
| `SelectionBar` | What a user may do with the rows they selected. Its place gives it a height, as a table's header does. |
| `StickyActionBar` | The buttons of a long form, which stay in view. |
| `Banner`, `EmptyState`, `StatusBadge` | A message, a list without content, and a state. Use `size="compact"` for an `EmptyState` in a small area. |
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

`ActionButton` accepts the attributes of a button, such as `type`, `disabled` and `onClick`. It also has these props:

| Prop | Does |
|---|---|
| `view` | `button` by default. The others are `link`, `iconButton` and `badge`. |
| `size` | `sm` by default. The others are `xs`, `md` and `lg`. |
| `color` | A color of the panel, such as `danger`. |
| `pending` | Shows a spinner while your code waits for the server. The button keeps its width and its focus, and it doesn't run twice. |
| `outlined` | Keeps the background neutral and colors the outline. |
| `joined` | Fits the button into a group. |
| `inline` | Fits it into a line of text. |
| `hint` | Fits it into the hint of a field. |

### Filters

`FilterButton` takes the number of active filters as `count`. `FilterChips` takes a list of `chips`. Each has a `key`, a `label`, and an `onRemove` function if the user may remove it.

### Forms [#forms]

You may show one of the panel's forms in a page of your own. `useFormStore` keeps its values, `FormRenderer` draws the fields, and `submit` saves them:

```tsx
const store = useFormStore({ components, operation: 'create' });
const processing = useFormSelector(store, (form) => form.processing);

return (
    <form
        onSubmit={(event) => {
            event.preventDefault();
            store.submit('post', '/admin/orders');
        }}
    >
        <FormRenderer store={store} resourceUrl="/admin/orders" />
        <Button type="submit" disabled={processing}>Save</Button>
    </form>
);
```

`resourceUrl` is where the selects of the form find their options.

`components` are the fields from the server, and `operation` is `create`, `edit` or `view`. These are the other options:

| Option | Does |
|---|---|
| `record`, `errors` | The values and the errors to start with. |
| `endpoint` | The `method` and `url` where the form saves by itself and validates while the user types. |
| `live`, `actions` | Where the form works out its fields, and runs its actions. |
| `locales`, `address` | The languages of a form with translations, and the URL that names the one to open. |
| `draftKey`, `draft` | Keep unsaved values in the browser's history, and start from them. |
| `autosave` | Saves after a pause of `delay` milliseconds, on an `edit` form with an `endpoint`. A change to a field in `except` doesn't start a save. Its value goes along with the next one. |

The store doesn't draw your component again. Read what you need using `useFormSelector`:

```tsx
const isDirty = useFormSelector(store, (form) => form.isDirty);
```

You may read `values`, `submitted`, `errors`, `isDirty`, `processing`, `uploading` and `validating`. `submitted` holds only the values that would be sent. It leaves out disabled fields, and hidden ones unless they have `dehydratedWhenHidden`.

### Changing and saving a form

The store has methods for everything that a user may do in the form. These change its values:

```tsx
store.setValue('status', 'shipped');
store.setLocale('vi');
store.setErrors({ status: 'Choose another status.' });

const { value, error, state } = store.getField('status');
```

If you draw a field yourself, call `changeField(store, field, value)` and `leaveField(store, field, operation)` from core. They also start the live updates and the validation that the field asks for. To follow one field, read it with `useFormSelector(store, () => store.getField('status'))`.

These methods talk to the server:

| Method | Does |
|---|---|
| `submit(method, url, options, wrap)` | Saves the form with `post` or `patch`. `options` are those of an Inertia visit, and `wrap` puts the values into a larger body. |
| `saveAlone(names)` | Saves only these fields of an `edit` form. The other changes stay unsaved. |
| `updateState(name, wait)`, `flushState(name)` | Work out the form after a change to a live field. The first one waits, and the second one runs what is waiting. |
| `validate(names, onValid)`, `validateField(name)` | Check fields without saving. `onValid` runs when they have no errors. |
| `trackUpload()` | Marks an upload as running. Call the function that it returns when the upload ends. |
| `actionState(action)`, `runAction(action)` | Read the state of an action of the form, and run it. |

A form inside the form is a store too. `item(list, index)` returns the one of an item in a repeater, and `related(relationship)` the one of a related record. After you move items, call `moveItems(list, from)`. `from` holds the old position of each item, or `-1` for one that you added.

### Solving conflicts and suggestions

Two people may change the same field. If a save finds this, the snapshot lists the fields in `conflicts`. If the page finds it while the user types, they are in `recordConflicts`. Pass the names of the fields that take the other user's value:

- `resolveConflicts(names)` answers `conflicts`. It takes these values, keeps yours in the other fields, and saves.
- `dismissConflicts()` closes the question, and nothing is saved.
- `resolveRecordConflicts(names)` answers `recordConflicts` without saving.

[`createLiveRecord`](index.md#following-notifications-and-other-users) finds what others save. If you reload the record yourself, pass it to `mergeRecord(record, values)`, with the values of the form from before the reload.

The assistant may suggest values. `suggest(suggestions)` shows them beside the fields. `acceptSuggestion(name)` and `dismissSuggestion(name)` answer one, and `acceptSuggestions()` and `dismissSuggestions()` answer all of them.

### Hooks

These hooks help with the rest of a page:

```tsx
const t = useTranslator();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const saving = useIsWriting();
const isPhone = useIsBelow('sm');

useUnsavedChanges(isDirty);
```

- `useTranslator` returns the function that translates a message, as in `t('controls.results', { count: 1 })`.
- `useFormattingLocale` and `useTimeZone` return text, such as `en` and `Europe/Paris`. Pass them to `formatNumber` and `formatDate`.
- `useIsWriting` returns `true` while a save is on its way.
- `useIsBelow` takes a breakpoint, such as `sm` or `lg`, and returns whether the window is narrower.
- `useUnsavedChanges` takes whether there are unsaved changes, and returns nothing. It keeps the page when the session ends. It also asks before the user leaves, unless [the panel turns the question off](../forms/drafts-and-autosave.md#warning-before-leaving-a-form).

`toast` shows a message. `AppLayout` is the frame of the panel. A custom page already has it.
