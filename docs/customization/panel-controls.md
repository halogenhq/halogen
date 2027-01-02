---
title: Panel Controls
description: Build your components from the buttons, sections, forms and hooks that the panel itself uses.
---

## Introduction

When you write a [component](custom-components.md) or a [page](../panels/custom-pages.md), you often need a button, a dialog or a form. You may use the ones that the panel is made of. They follow the panel's theme, density and dark mode.

Import them from the npm package of your panel's renderer. This widget lists the products that run low:

::include[../../packages/{renderer}/samples/customization/panel-controls/halogen/components/low-stock.{ext}]{meta='title="resources/js/halogen/components/low-stock.{ext}"'}

Every name on this page is an export of that package, and all its exports follow the [support policy](../prologue/support-policy.md#additions). Don't bundle the package with your components, since the panel provides its own copy. The Vite file that the commands write already leaves it out.

## Using them in your framework [#frameworks]

The packages for React, Vue and Svelte export the same names, with the same props. They also export hooks, which are functions that tell your component what the panel knows. Vue calls them composables. Content and values are passed the way each framework does it:

| To | React | Vue | Svelte |
|---|---|---|---|
| Fill in content, such as `actions` | A prop: `actions={…}` | A slot: `<template #actions>` | A snippet: `{#snippet actions()}` |
| Follow a change, such as `onOpenChange` | A prop: `onOpenChange={…}` | An event: `@update:open="…"` | A prop: `onOpenChange={…}` |
| Control a value, such as `open` | `open` with `onOpenChange` | `v-model:open` | `bind:open` |
| Give a hook a value that changes | The value itself | A function that returns it | A function that returns it, also for a fixed value: `useIsBelow(() => 'sm')` |
| Read what a hook returns | The value itself | A ref, so write `isPhone.value` in the script and `isPhone` in the template | An object, so write `isPhone.current` |

When a hook returns a function, as `useTranslator` does, call that function directly in all three frameworks. The tables on this page use React's names for the props.

## Basic controls [#controls]

The package has controls such as `Button`, `Input`, `Select`, `Combobox`, `Checkbox`, `Dialog`, `DropdownMenu`, `Popover`, `Table`, `Tabs`, `Card` and `Tooltip`. They have the same parts and names as shadcn/ui, so you may follow its examples for [React](https://ui.shadcn.com/docs/components), [Vue](https://www.shadcn-vue.com/docs/components) and [Svelte](https://www.shadcn-svelte.com/docs/components).

## Pieces of a page

You may also use the larger pieces that the panel's own pages are built from:

| Component | Use it for |
|---|---|
| `PageHeader` | The title of a page, with its buttons. |
| `Section` | A titled part of a page. |
| `DescriptionList` | Names and values, as on a View page. |
| `Toolbar` | A row of tools above a table. |
| `FilterButton`, `FilterChips` | Opening filters, and showing the active ones. |
| `SelectionBar` | What a user may do with the rows they selected. Set its height where you place it, as the header of a table does. |
| `StickyActionBar` | The buttons of a long form, which stay in view. |
| `Banner`, `EmptyState`, `StatusBadge` | A message, a list without content, and a state. Use `size="compact"` for an `EmptyState` in a small area. |
| `ResponsiveDialog`, `ResponsiveDialogContent` | A dialog that becomes a sheet on a phone. |
| `DialogContent`, `SheetContent` | The content of a `Dialog` or a `Sheet`. |
| `ActionButton` | A button that looks like an action. |
| `Icon`, `UnknownComponent` | An icon by its name, and the notice for a missing component. |

### Sections

A `Section` puts a title above a part of a page. It accepts these props:

| Prop | Does |
|---|---|
| `title`, `description`, `icon` | Fill in the header. |
| `actions`, `footer` | Add content at the end of the header and below the content. |
| `variant` | `card` by default. `compact` has less space, and `flat` has no frame. |
| `secondary` | Uses a quieter background. |
| `aside` | Puts the title on the page, beside the card or above it when there is no room. |
| `headingLevel` | 2 by default. Use 3 for a section inside another. |
| `collapsible` | Lets the user close it. It then needs a `title`. |
| `defaultOpen` | Whether it starts open. The default is `true`. |
| `open`, `onOpenChange` | Control it yourself. |

A closed section keeps its fields, so a form still sends their values.

### Action buttons

An `ActionButton` looks like the button of an [action](../actions/index.md). It accepts the attributes of a button, such as `type` and `disabled`, and these props:

| Prop | Does |
|---|---|
| `view` | `button` by default. The others are `link`, `iconButton` and `badge`. |
| `size` | `sm` by default. The others are `xs`, `md` and `lg`. |
| `color` | A color of the panel, such as `danger`. |
| `pending` | Shows a spinner while your code waits for the server. The button keeps its width and its focus, and can't be clicked again. |
| `outlined` | Keeps the background neutral and colors the outline. |
| `joined` | Fits the button into a group. |
| `inline` | Fits it into a line of text. |
| `hint` | Fits it into the hint of a field. |

### Filters

`FilterButton` opens the filters. Pass the number of active filters as `count`. `FilterChips` shows the active filters from a list of `chips`. Each chip has a `key` and a `label`. Add an `onRemove` function if the user may remove it.

## Forms [#forms]

You may show a form of the panel on your own page. `useFormStore` keeps the values, `FormRenderer` draws the fields, and `submit` saves them:

::include[../../packages/{renderer}/samples/customization/panel-controls/halogen/components/order-form.{ext}]{meta='title="resources/js/halogen/components/order-form.{ext}"'}

Pass the fields that your server sent as `components`, and `create`, `edit` or `view` as the `operation`. The selects of the form load their options from `resourceUrl`.

A change to a value doesn't draw your component again. To follow a value, read it with `useFormSelector`, as the button does with `processing`. You may read `values`, `submitted`, `errors`, `isDirty`, `processing`, `uploading` and `validating`. `submitted` holds only the values that the form sends. It leaves out disabled fields, and hidden fields without `dehydratedWhenHidden`.

### Options of a form

`useFormStore` also accepts these options:

| Option | Does |
|---|---|
| `record`, `errors` | The values and the errors to start with. |
| `entryStatesOn` | The page, `edit` or `view`, that Halogen sent `record` for, with the values of its entries. Without it, an entry shows its Markdown or HTML as text. |
| `endpoint` | The `method` and `url` where the form saves by itself and validates while the user types. |
| `live`, `actions` | Where the form works out its fields, and runs its actions. |
| `locales`, `address` | The languages of a form with translations, and the URL that names the one to open. |
| `draftKey`, `draft` | Keep unsaved values in the browser's history, and start from them. |
| `autosave` | Saves after a pause of `delay` milliseconds, on an `edit` form with an `endpoint`. A change to a field in `except` doesn't start a save. Its value goes along with the next one. |

### Changing a form

You may change the values of a form through its store:

```ts
store.setValue('status', 'shipped');
store.setLocale('vi');
store.setErrors({ status: 'Choose another status.' });

const { value, error, state } = store.getField('status');
```

If you draw a field yourself, call `changeField(store, field, value)` when its value changes and `leaveField(store, field, operation)` when the user leaves it. Both come from `@halogenhq/core`, and start the live updates and validation that the field asks for. To follow one field, use `useFormSelector(store, () => store.getField('status'))`.

### Saving a form

These methods send requests to the server:

| Method | Does |
|---|---|
| `submit(method, url, options, wrap)` | Saves the form with `post` or `patch`. `options` are those of an Inertia visit, and `wrap` puts the values into a larger body. |
| `saveAlone(names)` | Saves only these fields of an `edit` form. The other changes stay unsaved. |
| `retry()` | Sends a save that failed again, with the latest values. |
| `updateState(name, wait)`, `flushState(name)` | Work out the form after a change to a live field. The first one waits, and the second one runs what is waiting. |
| `validate(names, onValid)`, `validateField(name)` | Check fields without saving. `onValid` runs when they have no errors. |
| `trackUpload()` | Marks an upload as running. Call the function that it returns when the upload ends. |
| `actionState(action)`, `runAction(action)` | Read the state of an action of the form, and run it. |

If a form has [buttons that set some fields](../resources/drafts-and-publishing.md), they are in its `saveButtons`. To save with one of them, add `_button` and its name to the `url`, as in `/admin/products/9?_button=publish`.

A repeater and a related record have stores of their own. `item(list, index)` returns the store of one item in a repeater, and `related(relationship)` returns the store of a related record. After you move items, call `moveItems(list, from)`. `from` holds the old position of each item, or `-1` for an item that you added.

### Solving conflicts

Another user may change a field while someone edits the same record. When a save finds this, the snapshot of the store lists the fields in `conflicts`. When the page finds it before a save, they are in `recordConflicts`. You answer with the names of the fields that take the other user's value:

- `resolveConflicts(names)` answers `conflicts`. It takes the other user's values for these fields, keeps yours for the rest, and saves.
- `dismissConflicts()` closes the question without saving.
- `resolveRecordConflicts(names)` answers `recordConflicts` without saving.

To find what other users save, use [`createLiveRecord`](../shared/index.md#following-notifications-and-other-users). If you reload the record yourself, pass it to `mergeRecord(record, values)`, where `values` are those of the form before the reload.

### Showing suggestions

The [assistant](../ai-and-api/assistant.md) may suggest values for a form. `suggest(suggestions)` shows them beside the fields. Use `acceptSuggestion(name)` or `dismissSuggestion(name)` to answer one, and `acceptSuggestions()` or `dismissSuggestions()` to answer all of them.

## Hooks

Hooks give your component the panel's language, the state of a save and the width of the window. This component shows a number of results in words, or as a short number on a phone:

::include[../../packages/{renderer}/samples/customization/panel-controls/halogen/components/result-count.{ext}]{meta='title="resources/js/halogen/components/result-count.{ext}"'}

You may use these hooks:

| Hook | Returns |
|---|---|
| `useTranslator()` | The function that translates a message, as in `t('controls.results', { count: 1 })`. |
| `useFormattingLocale()`, `useTimeZone()` | Text such as `en` and `Europe/Paris`. Pass them to [`formatNumber` and `formatDate`](../shared/javascript-packages.md#numbers-and-dates). |
| `useIsWriting()` | `true` while a save is on its way. |
| `useIsBelow(breakpoint)` | Whether the window is narrower than a breakpoint, such as `sm` or `lg`. |
| `useUnsavedChanges(isDirty)` | Nothing. While `isDirty` is `true`, it keeps the page when the session ends, and asks before the user leaves, unless [the panel turns the question off](../forms/drafts-and-autosave.md#warning-before-leaving-a-form). |

## Messages and the frame of the page

Call `toast` to show a message in the corner of the panel, as in `toast({ status: 'success', title: 'Order shipped' })`. The `status` may also be `info`, `warning` or `danger`. `AppLayout` is the frame of the panel, with the sidebar and the top bar. A custom page already has it, so you don't need to add it.
