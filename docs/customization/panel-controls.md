---
title: Panel Controls
description: Build your components from the buttons, sections, forms and hooks that the panel itself uses.
type: reference
related:
  - customization/custom-components
  - panels/custom-pages
  - customization/design-tokens
  - shared/javascript-packages
---

## Introduction

When you draw a [component](custom-components.md) or a [page](../panels/custom-pages.md) of your own, you often need a button, a dialog or a form. You may use the ones that the panel itself is made of. Your component then looks like the rest of the panel, and follows its theme, its density and dark mode.

The controls come from the npm package of your panel's renderer. In this example, a widget lists the products that run low:

::include[../../packages/{renderer}/samples/customization/panel-controls/halogen/components/low-stock.{ext}]{meta='title="resources/js/halogen/components/low-stock.{ext}"'}

The names on this page are the exports of that package. Leave the package out of your build, as the file that the commands write for Vite does. The panel gives your component its own copy.

## Using them in your framework [#frameworks]

The packages for React, Vue and Svelte export the same names, and the props have the same names too. How you pass content, or read a value, depends on the framework:

| To | React | Vue | Svelte |
|---|---|---|---|
| Fill in content, such as `actions` | A prop: `actions={…}` | A slot: `<template #actions>` | A snippet: `{#snippet actions()}` |
| Follow a change, such as `onOpenChange` | A prop: `onOpenChange={…}` | An event: `@update:open="…"` | A prop: `onOpenChange={…}` |
| Control a value, such as `open` | `open` with `onOpenChange` | `v-model:open` | `bind:open` |
| Read what a hook returns | The value itself | A ref, so write `isPhone.value` in the script and `isPhone` in the template | An object, so write `isPhone.current` |

The tables on this page use the names of the props in React.

## Basic controls [#controls]

You may use controls such as `Button`, `Input`, `Select`, `Combobox`, `Checkbox`, `Dialog`, `DropdownMenu`, `Popover`, `Table`, `Tabs`, `Card` and `Tooltip`. They follow the parts and names of shadcn/ui, so the examples for [React](https://ui.shadcn.com/docs/components), [Vue](https://www.shadcn-vue.com/docs/components) and [Svelte](https://www.shadcn-svelte.com/docs/components) also show how to put them together.

## Pieces of a page

These larger pieces draw what you see on the panel's own pages:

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

A closed section keeps its fields, so a form still sends them.

### Action buttons

An `ActionButton` looks like the button of an [action](../actions/index.md). It accepts the attributes of a button, such as `type` and `disabled`, and these props:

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

`FilterButton` opens the filters, and takes the number of active ones as `count`. `FilterChips` shows the active ones, and takes a list of `chips`. Each chip has a `key`, a `label`, and an `onRemove` function if the user may remove it.

## Forms [#forms]

You may show one of the panel's forms in a page of your own. `useFormStore` keeps its values, `FormRenderer` draws the fields, and `submit` saves them:

::include[../../packages/{renderer}/samples/customization/panel-controls/halogen/components/order-form.{ext}]{meta='title="resources/js/halogen/components/order-form.{ext}"'}

`components` are the fields from the server. `resourceUrl` is where the selects of the form find their options.

In React, you pass the options of the form to `useFormStore` as an object. In Vue and Svelte, you pass a function that returns them, so that the form follows a value that changes.

The store doesn't draw your component again when a value changes. Read what you need using `useFormSelector`, as the button does with `processing`. You may read `values`, `submitted`, `errors`, `isDirty`, `processing`, `uploading` and `validating`. `submitted` holds only the values that would be sent. It leaves out disabled fields, and hidden ones unless they have `dehydratedWhenHidden`.

### Options of a form

`operation` is `create`, `edit` or `view`. These are the other options of `useFormStore`:

| Option | Does |
|---|---|
| `record`, `errors` | The values and the errors to start with. |
| `endpoint` | The `method` and `url` where the form saves by itself and validates while the user types. |
| `live`, `actions` | Where the form works out its fields, and runs its actions. |
| `locales`, `address` | The languages of a form with translations, and the URL that names the one to open. |
| `draftKey`, `draft` | Keep unsaved values in the browser's history, and start from them. |
| `autosave` | Saves after a pause of `delay` milliseconds, on an `edit` form with an `endpoint`. A change to a field in `except` doesn't start a save. Its value goes along with the next one. |

### Changing a form

The store has methods for everything that a user may do in the form. These change its values:

```ts
store.setValue('status', 'shipped');
store.setLocale('vi');
store.setErrors({ status: 'Choose another status.' });

const { value, error, state } = store.getField('status');
```

If you draw a field yourself, call `changeField(store, field, value)` and `leaveField(store, field, operation)` from `@halogenhq/core`. They also start the live updates and the validation that the field asks for. To follow one field, read it with `useFormSelector(store, () => store.getField('status'))`.

### Saving a form

These methods talk to the server:

| Method | Does |
|---|---|
| `submit(method, url, options, wrap)` | Saves the form with `post` or `patch`. `options` are those of an Inertia visit, and `wrap` puts the values into a larger body. |
| `saveAlone(names)` | Saves only these fields of an `edit` form. The other changes stay unsaved. |
| `retry()` | Sends a save that failed again, with the latest values. |
| `updateState(name, wait)`, `flushState(name)` | Work out the form after a change to a live field. The first one waits, and the second one runs what is waiting. |
| `validate(names, onValid)`, `validateField(name)` | Check fields without saving. `onValid` runs when they have no errors. |
| `trackUpload()` | Marks an upload as running. Call the function that it returns when the upload ends. |
| `actionState(action)`, `runAction(action)` | Read the state of an action of the form, and run it. |

A form inside the form is a store too. `item(list, index)` returns the one of an item in a repeater, and `related(relationship)` the one of a related record. After you move items, call `moveItems(list, from)`. `from` holds the old position of each item, or `-1` for one that you added.

### Solving conflicts

Two people may change the same field. If a save finds this, the snapshot lists the fields in `conflicts`. If the page finds it while the user types, they are in `recordConflicts`. Pass the names of the fields that take the other user's value:

- `resolveConflicts(names)` answers `conflicts`. It takes these values, keeps yours in the other fields, and saves.
- `dismissConflicts()` closes the question, and nothing is saved.
- `resolveRecordConflicts(names)` answers `recordConflicts` without saving.

[`createLiveRecord`](../shared/index.md#following-notifications-and-other-users) finds what others save. If you reload the record yourself, pass it to `mergeRecord(record, values)`, with the values of the form from before the reload.

### Showing suggestions

The [assistant](../ai-and-api/assistant.md) may suggest values. `suggest(suggestions)` shows them beside the fields. `acceptSuggestion(name)` and `dismissSuggestion(name)` answer one, and `acceptSuggestions()` and `dismissSuggestions()` answer all of them.

## Hooks

Hooks give your component what the panel knows, such as the user's language. Vue calls them composables. This one shows a number of results in words, or as a short number on a phone:

::include[../../packages/{renderer}/samples/customization/panel-controls/halogen/components/result-count.{ext}]{meta='title="resources/js/halogen/components/result-count.{ext}"'}

These hooks are available:

| Hook | Returns |
|---|---|
| `useTranslator()` | The function that translates a message, as in `t('controls.results', { count: 1 })`. You call it directly in every framework. |
| `useFormattingLocale()`, `useTimeZone()` | Text such as `en` and `Europe/Paris`. Pass them to [`formatNumber` and `formatDate`](../shared/javascript-packages.md#numbers-and-dates). |
| `useIsWriting()` | `true` while a save is on its way. |
| `useIsBelow(breakpoint)` | Whether the window is narrower than a breakpoint, such as `sm` or `lg`. |
| `useUnsavedChanges(isDirty)` | Nothing. While `isDirty` is `true`, it keeps the page when the session ends, and asks before the user leaves, unless [the panel turns the question off](../forms/drafts-and-autosave.md#warning-before-leaving-a-form). |

In Vue, `isDirty` may be a ref or a function. In Svelte, `isDirty` and `breakpoint` are functions, as in `useIsBelow(() => 'sm')`.

## Messages and the frame of the page

`toast` shows a message in the corner of the panel. `AppLayout` is the frame of the panel, with the sidebar and the top bar. A custom page already has it.
