---
title: Method Names
description: Learn how Halogen names its methods, so that you can guess the one you need.
type: reference
related:
  - forms/fields
  - forms/conditional-fields
  - users/authorization
  - reference/panel-methods
  - reference/resource-methods
---

## Introduction

Halogen names its methods in the same way everywhere. Once you know the endings, you can often guess a method without looking it up.

For example, :rust[`label`]:go[`Label`] takes a text or its key in a [catalog](../panels/languages.md#label-your-own-fields-from-a-catalog). A name that ends in :rust[`_with`]:go[`Func`] usually takes a function that runs on the server. This holds for a field, a column, a widget or the panel.

## Endings

The ending tells you what to pass:

| Option | Rust | Go | Does |
|---|---|---|---|
| A fixed value | `label("SKU")` | `Label("SKU")` | Set the value. |
| Nothing | `required()` | `Required()` | Turn a feature on. |
| Without | `without_trim()` | `WithoutTrim()` | Turn a default off. |
| On a page | `required_on(..)` | `RequiredOn(..)` | Apply only while creating, editing or viewing. |
| When | `visible_when(..)` | `VisibleWhen(..)` | Apply while a [condition](../forms/conditional-fields.md) on the form is true. |
| Your function | `default_with(..)` | `DefaultFunc(..)` | Ask a function that runs on the server. |
| For some users | `visible_for(..)` | `VisibleFor(..)` | Ask a [policy](../users/authorization.md). |
| From a width | `visible_from(..)` | `VisibleFrom(..)` | Apply when the table or the dashboard has at least this width. |

Not every method has all of these. A field has only the ones that make sense for it, and its page lists them.

## Choosing between them

Several endings may answer the same question, such as whether a field is visible. Choose by what the answer depends on:

- **The page.** If the field matters only while someone creates a record, use :rust[`visible_on`]:go[`VisibleOn`]. To require it only then, use :rust[`required_on(Operation::Create)`]:go[`RequiredOn(schema.OperationCreate)`]. :rust[Call it once for each page.]:go[It takes several pages at once.]
- **Another field.** If the answer changes as the user types, use :rust[`visible_when`]:go[`VisibleWhen`]. The browser reacts at once, and the server checks the same condition again.
- **The user.** If only some of your team may see it, use :rust[`visible_for`]:go[`VisibleFor`]. The value then never reaches the browser of the others.

## Methods that run at a moment

When a method takes a function that runs at a certain moment, its name starts with :rust[`before_`, `after_` or `on_`]:go[`Before`, `After` or `On`]. For example, :rust[`after_state_updated`]:go[`AfterStateUpdated`] runs after the user changes a field, and :rust[`on_boot`]:go[`OnBoot`] runs when the panel starts.

The same words may also name a place or a state. For example, :rust[`after_label`]:go[`AfterLabel`] puts something beside the label of a field, and :rust[`on_icon`]:go[`OnIcon`] is the icon of a switch that is on.

## Methods named after Laravel

A [validation rule](../forms/validation.md) keeps the name it has in Laravel, even when its ending means something else here. In :rust[`required_with`]:go[`RequiredWith`], for example, you pass another field and not a function.

The names of fields, columns and actions come from Filament. If you know them from there, use the [Filament map](filament-map.md).

## Looking up a signature [#package-apis]

Each page of these docs explains what a method does. For its exact arguments, open the documentation of the code:

:::rust
| Crate | Holds |
|---|---|
| [halogen](https://docs.rs/halogen/latest/halogen/) | Panels, resources, forms, tables and the test helpers |
| [halogen-macros](https://docs.rs/halogen-macros/latest/halogen_macros/) | The attributes, such as `#[halogen::resource]` |
| [halogen-schema](https://docs.rs/halogen-schema/latest/halogen_schema/) | The types that a renderer receives |
| [halogen-react](https://docs.rs/halogen-react/latest/halogen_react/) | The renderer |

You may also open it on your computer, for the version you use. Name the [optional features](configuration.md#optional-features) whose methods you want to see:

```sh
cargo doc --open -p halogen --features search,testing
```
:::

:::go
| Area | Packages |
|---|---|
| Panels and pages | [halogen](https://pkg.go.dev/halogenhq.dev/halogen), [navigation](https://pkg.go.dev/halogenhq.dev/halogen/navigation), [react](https://pkg.go.dev/halogenhq.dev/halogen/react), [views](https://pkg.go.dev/halogenhq.dev/halogen/views) |
| Constants and types | [schema](https://pkg.go.dev/halogenhq.dev/halogen/schema) |
| Forms, tables and actions | [form](https://pkg.go.dev/halogenhq.dev/halogen/form), [table](https://pkg.go.dev/halogenhq.dev/halogen/table), [entries](https://pkg.go.dev/halogenhq.dev/halogen/entries), [action](https://pkg.go.dev/halogenhq.dev/halogen/action), [widgets](https://pkg.go.dev/halogenhq.dev/halogen/widgets), [richcontent](https://pkg.go.dev/halogenhq.dev/halogen/richcontent) |
| Users and languages | [ability](https://pkg.go.dev/halogenhq.dev/halogen/ability), [accounts](https://pkg.go.dev/halogenhq.dev/halogen/accounts), [tenancy](https://pkg.go.dev/halogenhq.dev/halogen/tenancy), [i18n](https://pkg.go.dev/halogenhq.dev/halogen/i18n) |
| Data the panel keeps | [activitylog](https://pkg.go.dev/halogenhq.dev/halogen/activitylog), [savedviews](https://pkg.go.dev/halogenhq.dev/halogen/savedviews), [databasenotifications](https://pkg.go.dev/halogenhq.dev/halogen/databasenotifications), [collaboration](https://pkg.go.dev/halogenhq.dev/halogen/collaboration), [discussions](https://pkg.go.dev/halogenhq.dev/halogen/discussions) |
| Exports and imports | [export](https://pkg.go.dev/halogenhq.dev/halogen/export), [export/xlsx](https://pkg.go.dev/halogenhq.dev/halogen/export/xlsx), [imports](https://pkg.go.dev/halogenhq.dev/halogen/imports), [imports/xlsx](https://pkg.go.dev/halogenhq.dev/halogen/imports/xlsx) |
| AI and API | [ai](https://pkg.go.dev/halogenhq.dev/halogen/ai), [api](https://pkg.go.dev/halogenhq.dev/halogen/api), [assistant](https://pkg.go.dev/halogenhq.dev/halogen/assistant), [mcp](https://pkg.go.dev/halogenhq.dev/halogen/mcp) |
| Commands and tests | [console](https://pkg.go.dev/halogenhq.dev/halogen/console), [halogentest](https://pkg.go.dev/halogenhq.dev/halogen/halogentest), [halogentest/conformance](https://pkg.go.dev/halogenhq.dev/halogen/halogentest/conformance) |

You may also read it in your terminal, for the version you use:

```sh
go doc halogenhq.dev/halogen/form.TextInput
```
:::

If you write a renderer of your own, the [schema reference](../shared/schema.md) describes what the server sends.
