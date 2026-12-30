# Method Names

Learn how Halogen names its methods, so that you can guess the one you need.

## Introduction

A Halogen method's ending tells you what to pass to it. Once you know the endings, you can often guess a method without looking it up.

For example, `Label` takes a text, which you may [translate](../panels/languages.md#translating-your-own-texts). A name that ends in `Func` usually takes a function that runs on the server. This holds for a field, a column, a widget or the panel.

## Endings

The ending tells you what to pass:

| Option | Method | Does |
|---|---|---|
| A fixed value | `Label("SKU")` | Set the value. |
| Nothing | `Required()` | Turn a feature on. |
| Without | `WithoutTrim()` | Turn a default off. |
| On a page | `RequiredOn(..)` | Apply only while creating, editing or viewing. |
| When | `VisibleWhen(..)` | Apply while a [condition](../forms/conditional-fields.md) on the form is true. |
| Your function | `DefaultFunc(..)` | Ask a function that runs on the server. |
| For some users | `VisibleFor(..)` | Ask a [policy](../users/authorization.md). |
| From a width | `VisibleFrom(..)` | Apply when the table or the dashboard has at least this width. |

Not every method has all of these. A field has only the ones that make sense for it, and its page lists them.

## Choosing between them

Several endings may answer the same question, such as whether a field is visible. Choose by what the answer depends on:

- **The page.** If the field matters only while someone creates a record, use `VisibleOn`. To require it only then, use `RequiredOn(schema.OperationCreate)`. It takes several pages at once.
- **Another field.** If the answer changes as the user types, use `VisibleWhen`. The browser reacts at once, and the server checks the same condition again.
- **The user.** If only some of your team may see it, use `VisibleFor`. The value then never reaches the browser of the others.

## Methods that run at a moment

When a method takes a function that runs at a certain moment, its name starts with `Before`, `After` or `On`. For example, `AfterStateUpdated` runs after the user changes a field, and `OnBoot` runs when the panel starts.

The same words may also name a place or a state. For example, `AfterLabel` puts something beside the label of a field, and `OnIcon` is the icon of a switch that is on.

## Methods named after Laravel

A [validation rule](../forms/validation.md) keeps the name it has in Laravel, even when its ending means something else here. In `RequiredWith`, for example, you pass another field and not a function.

The names of fields, columns and actions come from Filament. If you know them from there, use the [Filament map](filament-map.md).

## Looking up a signature

Each page of these docs explains what a method does. For its exact arguments, open the documentation of the code:

| Area | Packages |
|---|---|
| Panels and pages | [halogen](https://pkg.go.dev/halogenhq.dev/halogen), [navigation](https://pkg.go.dev/halogenhq.dev/halogen/navigation), [react](https://pkg.go.dev/halogenhq.dev/halogen/react), [vue](https://pkg.go.dev/halogenhq.dev/halogen/vue), [svelte](https://pkg.go.dev/halogenhq.dev/halogen/svelte), [views](https://pkg.go.dev/halogenhq.dev/halogen/views) |
| Constants and types | [schema](https://pkg.go.dev/halogenhq.dev/halogen/schema) |
| Forms, tables and actions | [form](https://pkg.go.dev/halogenhq.dev/halogen/form), [table](https://pkg.go.dev/halogenhq.dev/halogen/table), [entries](https://pkg.go.dev/halogenhq.dev/halogen/entries), [action](https://pkg.go.dev/halogenhq.dev/halogen/action), [widgets](https://pkg.go.dev/halogenhq.dev/halogen/widgets), [richcontent](https://pkg.go.dev/halogenhq.dev/halogen/richcontent) |
| Users and languages | [ability](https://pkg.go.dev/halogenhq.dev/halogen/ability), [accounts](https://pkg.go.dev/halogenhq.dev/halogen/accounts), [tenancy](https://pkg.go.dev/halogenhq.dev/halogen/tenancy), [i18n](https://pkg.go.dev/halogenhq.dev/halogen/i18n) |
| Data the panel keeps | [activitylog](https://pkg.go.dev/halogenhq.dev/halogen/activitylog), [savedviews](https://pkg.go.dev/halogenhq.dev/halogen/savedviews), [dashboardlayouts](https://pkg.go.dev/halogenhq.dev/halogen/dashboardlayouts), [databasenotifications](https://pkg.go.dev/halogenhq.dev/halogen/databasenotifications), [collaboration](https://pkg.go.dev/halogenhq.dev/halogen/collaboration), [discussions](https://pkg.go.dev/halogenhq.dev/halogen/discussions) |
| Exports and imports | [export](https://pkg.go.dev/halogenhq.dev/halogen/export), [export/xlsx](https://pkg.go.dev/halogenhq.dev/halogen/export/xlsx), [imports](https://pkg.go.dev/halogenhq.dev/halogen/imports), [imports/xlsx](https://pkg.go.dev/halogenhq.dev/halogen/imports/xlsx) |
| AI and API | [ai](https://pkg.go.dev/halogenhq.dev/halogen/ai), [api](https://pkg.go.dev/halogenhq.dev/halogen/api), [assistant](https://pkg.go.dev/halogenhq.dev/halogen/assistant), [mcp](https://pkg.go.dev/halogenhq.dev/halogen/mcp) |
| Commands and tests | [console](https://pkg.go.dev/halogenhq.dev/halogen/console), [halogentest](https://pkg.go.dev/halogenhq.dev/halogen/halogentest), [halogentest/conformance](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance) |

You may also read it in your terminal, for the version you use:

```sh
go doc halogenhq.dev/halogen/form.TextInput
```

If you write a renderer of your own, the [schema reference](../shared/schema.md) describes what the server sends.
