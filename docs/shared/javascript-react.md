---
title: "@halogenhq/react"
description: The components, patterns, primitives, hooks and toasts that the React renderer exports for your own components.
type: reference
related:
  - shared/javascript-core
  - extending/custom-components
  - panels/pages
  - extending/themes
---

Use `@halogenhq/react` to build components that run inside a Halogen page. They draw the same parts that the panel draws.

| Import from | What you need |
|---|---|
| `@halogenhq/react` | [Pages and forms](#pages-and-data), [patterns](#patterns), [primitives](#primitives), [hooks](#hooks) and [toasts](#toasts) |
| [`@halogenhq/core`](javascript-core.md#contract-and-component-types) | Wire types, formatters, colors and the props your components receive |
| [`@halogenhq/react/app.css`](#styles) | The panel's styles, for your theme |

## Package use

Install both packages at the release your panel uses.

```shell
npm install --save-dev @halogenhq/core @halogenhq/react
```

Keep the [browser import map's entries](renderer-contract.md#the-import-map) external in the generated [asset module](asset-module-contract.md#shared-imports) build, so your components share the panel's runtime. The hooks read Inertia's page props and the persistent layout. Call them from components that the panel renders.

## Pages and forms [#pages-and-data]

| Export | Purpose |
|---|---|
| `AppLayout` | The persistent panel layout |
| `LayoutProps` | Types the title, heading, description, breadcrumbs, actions, header filters and maximum content width |
| `CustomPage<P>` | Types a [custom page](../panels/pages.md#draw-a-custom-page), which receives `CustomPageProps<P>` and can set a `layout` callback |
| `useFormStore`, `UseFormStoreOptions` | Opens a form and returns its store |
| `useFormSelector` | Reads what a component shows of the store |
| `FormRenderer` | Draws a form's schema over the store you pass as `store` |
| `Icon` | Draws a Lucide or registered custom [icon](icons.md) by its schema name |
| `UnknownComponent` | Names a component that is missing or failed to load |

A custom page's [layout callback](../panels/pages.md#draw-a-custom-page) returns `LayoutProps`. The renderer places the server's authorized header actions after your page's actions.

### Forms

Call `useFormStore({ components, operation, record, errors, endpoint, live, actions, draft, draftKey, autosave })`. Only `components` and `operation` are required. The hook binds [core's](javascript-core.md#feature-entries) `createFormSession` to React and keeps edits across renders.

| Option | Effect |
|---|---|
| `errors` | Shows the errors that the page came with, until the form has its own |
| `draft` | Starts the form with these values, unsaved, over the record's |
| `draftKey` | Keeps the unsaved values in the page's history entry under this key, as [drafts](javascript-core.md#browser-storage-and-drafts) do |
| `autosave` | `{ delay, except }` saves an edit form `delay` milliseconds after its last change. Changes to the fields in the set `except` start no save. |

The store is one object for as long as your component is mounted, so a letter that the user types draws its field and nothing of yours. Read the state with `useFormSelector(store, select)`, which draws your component when what `select` returns changes. In an event handler, read `store.getSnapshot()`.

```tsx
const store = useFormStore({ components: form.components, operation: 'create' });
const processing = useFormSelector(store, (form) => form.processing);

return (
    <form
        onSubmit={(event) => {
            event.preventDefault();
            store.submit('post', url);
        }}
    >
        <FormRenderer store={store} resourceUrl={url} />
        <Button type="submit" disabled={processing}>
            Send
        </Button>
    </form>
);
```

`select` takes a `FormSnapshot`. Return a value that the snapshot holds, a string, a number or a boolean, or a list of them.

| Snapshot field | Value |
|---|---|
| `values` | Every field's value, by its name |
| `submitted` | What a save sends, without the fields that are hidden or disabled |
| `errors` | The messages by field, or by path inside a list, as `members.0.name` |
| `isDirty` | Whether a value differs from the one the form started with |
| `processing`, `uploading`, `validating` | Whether a save, an upload or a check of the fields is in flight |

The store's `setValue(name, value)` writes a field, `setErrors(errors)` replaces the errors, and `submit(method, url, options)` saves the form with Inertia's visit options.

## Patterns

A pattern draws one part of a page. Each is the component that the panel's own pages use, with its spacing, states and [CSS hooks](css-hooks.md). The package exports the types beside the components, and the installed declarations give every prop.

| Export | What the user sees |
|---|---|
| `PageHeader` | Breadcrumbs, heading, description, actions and filters |
| [`Section`](#sections), `SectionProps`, `SectionVariant` | Content under a title, with a description, actions, a footer and a toggle |
| [`ActionButton`](#action-buttons), `ActionButtonProps` | A button, link, icon or badge in a schema color |
| [`FilterButton`, `FilterChips`](#filters), `FilterChip` | The button that opens filters, and a removable chip for each active one |
| `Toolbar`, `ToolbarItem` | Actions that move into a **More** menu when the row runs out of room |
| `SelectionBar` | The count of selected records, with their actions |
| `StickyActionBar` | Form actions that stay at the bottom of the window |
| `EmptyState` | An icon, title, description and actions where a region has no content |
| `Banner`, `BannerTone` | A message across a region |
| `DescriptionList`, `DescriptionItem` | Labels beside their values |
| `StatusBadge` | Status text on its color's tint, with an optional icon |
| [`ResponsiveDialog`, `ResponsiveDialogContent`](#dialogs-and-sheets) | A centered dialog, or a bottom sheet below the `sm` breakpoint |

A [custom column](../extending/custom-components.md#draw-a-column-or-entry) draws its cell alone, since the table supplies the header. This one shows the stock as a status.

```tsx {title="resources/js/halogen/components/stock-level.tsx"}
import type { CustomColumnProps } from '@halogenhq/core';
import { StatusBadge } from '@halogenhq/react';

export default function StockLevel({ value }: CustomColumnProps<unknown, number>) {
    if (value === null) return null;
    return <StatusBadge color={value > 0 ? 'success' : 'danger'}>{value}</StatusBadge>;
}
```

### Sections

`Section` draws the card of a form or an infolist section. Its `title` names the section as a group for assistive technology, and `headingLevel={3}` sets the title a level down inside another section.

| Prop | Effect |
|---|---|
| `variant` | `card` by default, `compact` for tighter padding or `flat` without a card |
| `secondary` | Puts a card on the inset surface |
| `aside` | Sets the title beside the content once the section is wide enough for both |
| `collapsible` | Adds a toggle at the header's end. The `title` names it, so a collapsible section needs one. |
| `open`, `defaultOpen`, `onOpenChange` | Control the toggle, or set how it starts |

A collapsed section keeps its content mounted, so its fields still submit.

### Action buttons

`ActionButton` draws an action's trigger. It takes `Button`'s props, with these in place of `variant`.

| Prop | Values |
|---|---|
| `view` | `button` by default, `link`, `iconButton` or `badge` |
| `size` | `xs`, `sm` by default, `md` or `lg`, which follow the [density](design-tokens.md#density) |
| `color` | A built-in color, or `custom:<name>` for one that the panel registers |
| `outlined` | Draws the color as an outline on the neutral surface |

Without a color, a button takes the neutral outline. Give an `iconButton` an `aria-label`. Return a promise from `onClick` to keep the button pending until it settles. Until then it ignores further presses, and after a second it announces the wait in the panel's language.

```tsx
<ActionButton color="success" onClick={() => restock(product)}>
    Restock
</ActionButton>
```

### Filters

`FilterButton` takes the `count` of active filters and shows it after its label. `FilterChips` takes `chips`, each with a `key`, a `label` and an `onRemove` callback. A chip with no `onRemove` stays, as a fixed filter's does. Children follow the chips, such as a button that clears them all.

### Dialogs and sheets

`DialogContent` and `SheetContent` name their close button in the panel's language and carry its CSS hook. Set `showCloseButton={false}` to leave the button out. Use them inside `Dialog` and `Sheet`, or use `ResponsiveDialog` with `ResponsiveDialogContent` for a dialog that becomes a bottom sheet on a phone.

## Primitives

Compose other controls from these exports. The panel's import map has no entries for `@ui-sdk/*`, so import them from here.

| Use | Primitive families |
|---|---|
| Messages and identity | `Alert`, `Avatar`, `Badge`, `Skeleton` |
| Navigation and layout | `Breadcrumb`, `Card`, `Collapsible`, `Separator`, `Table`, `Tabs` |
| Fields and actions | `Button`, `Checkbox`, `Combobox`, `Field`, `Input`, `InputGroup`, `Label`, `RadioGroup`, `Select`, `Switch`, `Textarea`, `ToggleGroup` |
| Dialogs and menus | `AlertDialog`, `Dialog`, `DropdownMenu`, `Popover`, `Sheet`, `Tooltip` |

Named parts such as `CardHeader`, `DialogTitle`, `FieldError` and `ComboboxItem` come from the same entry. `useComboboxAnchor` returns a ref for the combobox anchor.

## Hooks

| Export | What it does |
|---|---|
| `useTranslator` | Returns the translator for the page's [catalog](catalog.md#browser-translation) |
| `useFormattingLocale`, `useTimeZone` | Read the panel's locale for numbers and dates, and the request's time zone |
| `useIsWriting` | Reports whether a write is in flight, such as a save or an action |
| `useUnsavedChanges` | Keeps the page of an [ended session](javascript-core.md#an-ended-session) while a form is dirty, and prompts before leaving the form when the panel enables alerts |
| `useIsBelow` | Reports whether the window is narrower than a breakpoint |

## Toasts

Pass a `Notification` to `toast` to show it in the panel's toaster. The function returns a `Promise<void>`.

```ts {title="resources/js/halogen/stock-feedback.ts"}
import { toast } from '@halogenhq/react';

export function showStockSaved(): Promise<void> {
    return toast({ status: 'success', title: 'Saved.' });
}
```

Give a toast an `id` to change it while it shows: another call with that `id` takes its place.

In a translated application, put the message in your catalog. For a server write, let the panel show the [flashed notifications](flash-and-errors.md#flash-keys) in order. A second call to `toast` would repeat the message.

## Styles

Import `@halogenhq/react/app.css` [in your theme](../extending/themes.md#compile-a-custom-theme) so its utilities read the panel's [design tokens](design-tokens.md). The panel loads [`@halogenhq/core/fonts.css`](javascript-core.md#css-and-catalog-entries) beside the theme.

Compose the patterns rather than their classes. A pattern's class names and markup belong to the renderer and change with it. [CSS hooks](css-hooks.md) are the selectors that stay.

## See also

- How-to · [Draw custom components](../extending/custom-components.md#draw)
- Reference · [CSS hooks](css-hooks.md)
- Reference · [Design tokens](design-tokens.md)
- Testing · [Test frontend contracts and accessibility](frontend-conformance.md)
