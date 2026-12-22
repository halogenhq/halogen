---
title: Schema
description: Read the data that describes a resource, name things as the server does, and evaluate the conditions of a field.
type: reference
related:
  - shared/index
  - shared/page-props
  - shared/records-and-queries
  - shared/renderer-contract
---

## Introduction

The schema is the part of a page that describes your resources, forms and tables. It says which columns a table has, which fields a form has, and when each of them shows. For example, this is a text field of a product:

```json
{
  "component": "TextInput",
  "name": "name",
  "label": "Name",
  "required": true,
  "maxLength": 255
}
```

The definitions are JSON Schema files in the [contract](https://github.com/halogenhq/halogen/tree/main/contract/v1). If you write TypeScript, you don't have to read them, because `@halogenhq/core` exports a type for each one.

## Reading the contract files

The files follow JSON Schema 2020-12. Load each one under its file name, and resolve every `$ref` from the file that holds it. The files have no `$id`.

These are the files, with what each one defines:

| File | Defines |
|---|---|
| `schema` | Resources, pages, fields, columns, filters, actions and widgets. |
| `pages`, `shared` | The props of each page, and the props that every page has. |
| `records`, `paginator`, `query` | Rows, pages of rows, and the state of a list. |
| `flash`, `errors` | Messages after a save, and answers that report a problem. |
| `uploads` | Where a file goes, and the answer to it. |
| `broadcast` | The events that reach an open page. |
| `catalog`, `icons` | Translated messages and icons. |
| `assistant`, `screens` | The assistant's conversations and the screens it builds. |
| `api` | The HTTP API. |

The [contract's README](https://github.com/halogenhq/halogen/blob/main/contract/README.md) explains how the files are written and how to change them.

## Reading a component

A resource or a page holds the forms, infolists, tables, actions and widgets that it uses. Each field, column and filter has a `component` property, which tells you what to draw.

If the value is a built-in name, such as `TextInput`, the contract lists every property that the component may have. Any other name belongs to an application or a plugin. The contract calls these `OpenComponent`, `OpenColumn` and `OpenFilter`. Their own data is in `props`. The author of the component may describe it in a JSON Schema and [check it in a test](../customization/custom-components.md#testing-the-component). The server doesn't check it when it sends the page. A built-in name can't be used for a custom component.

### Properties that are left out

The server leaves out a property that has its default value. A flag is off when it is missing. For example, a table can only be reordered by hand if `reorderable` is there.

Some features are on by default. Their flags start with `without`, so you turn the feature off when you see one. A repeater allows reordering unless `withoutReordering` is `true`.

A missing property and a `null` don't mean the same thing. A guest still has an `auth.user`, and its value is `null`. The contract lists the properties that are always there under `required`.

### Ranges of numbers

A few properties accept only some numbers:

| Property | Accepts |
|---|---|
| `firstDayOfWeek` | 0 for Sunday, through 6 for Saturday. |
| Hour steps | 1 to 23. |
| Minute and second steps | 1 to 59. |
| Grid columns, numeric spans, `lineClamp`, the length of a one-time code | 1 or more. |

## Identifiers

A resource, page, action or widget has an ID, which appears in URLs and in the schema. The server makes the ID from the name in the code, unless the developer sets one. Every language follows the same rule, so a panel keeps its URLs when it moves from one to another.

The rule splits a name into words, and writes them in lowercase:

1. Take the name without its package. For a page or a cluster, remove `Page` or `Cluster` from its end.
2. Split where there is anything but a letter or a digit.
3. Split before a capital letter that follows a lowercase letter or a digit.
4. In a row of capitals, split before the last one if a lowercase letter follows it.

These examples show the results:

| Name | Used as | Result |
|---|---|---|
| `OrderItem` | Resource | `order-items` |
| `HTTPLog` | Resource | `http-logs` |
| `MarkAsShipped` | Action | `mark-as-shipped` |
| `ReportsPage` | Page | `reports` |
| `OrderItem` | Label of the model | `order item` |

A resource uses the plural of the last word. Actions, widgets, pages and clusters keep the name as it is. Labels join the words with spaces, and the menu shows the plural label with capital letters.

An ID holds lowercase letters, digits and single hyphens. It must match `^[a-z0-9]+(-[a-z0-9]+)*$` and be the only one of its kind in its place. If a name can't become an ID, the application doesn't start until the developer sets one.

Some keys come from a label and not from a name, such as the key of a tab. They keep letters of any language, as in `bài-viết`, and change when the label changes.

The [naming cases](https://github.com/halogenhq/halogen/blob/main/conformance/vectors/names.json) list more names with their results.

## Versioning [#versioning]

The schemas of resources, of dashboards and of the pages that a developer built have a version in `v`, which is `1`. This is a part of a resource:

```json
{ "v": 1, "slug": "orders" }
```

Before Halogen 1.0, a minor release may change the contract without changing this number. Use the same release for the server and for the renderer, as the [support policy](../prologue/support-policy.md) explains.

From 1.0, version 1 only grows. A release may add an optional property, and older renderers ignore it. Removing or renaming a property, requiring it, allowing fewer values or changing its meaning needs another version.

## Expressions [#expressions]

An expression is a condition that both the browser and the server can check. A field may have one in `visibleWhen`, `hiddenWhen`, `requiredWhen` or `disabledWhen`. This one is true when the product has at least one unit in stock:

```json
{ "op": "gte", "field": "stock", "than": { "value": 1 } }
```

`op` names the test, and `field` the field to read. A field that the form doesn't have counts as `null`. For a translatable field, read the text in the first content locale.

These are the operators:

| Operator | True when |
|---|---|
| `isTrue` | The value is `true`. |
| `filled` | The value isn't `null`, [blank text](#comparing-values), an empty list or an empty object. `false` and `0` are filled. |
| `eq` | The value equals `value`. |
| `isIn` | The value is one of `values`. For a list, one of its items is. |
| `gt` | The value is greater than `than`. |
| `gte` | The value is greater than `than`, or equal to it. |
| `lt` | The value is less than `than`. |
| `lte` | The value is less than `than`, or equal to it. |
| `contains` | The text contains `value`. |
| `startsWith` | The text starts with `value`. |
| `countGt` | The list has more than `count` items. |
| `and`, `or` | All, or any, of `exprs` are true. |
| `not` | `expr` is false. |

### Comparing values

The four comparisons take `than`, which holds a fixed `value` or the name of another `field`. For example, an end date must come after its start date:

```json
{ "op": "gt", "field": "ends_at", "than": { "field": "starts_at" } }
```

They compare numbers with numbers and dates with dates. If the two values are of different kinds, the test is false.

- **Numbers.** A decimal may arrive as text, such as `"12.50"`. Compare it as a number, also in `eq` and `isIn`. The text may have a minus, digits and a decimal part.
- **Lists and objects.** `eq` compares them item by item.
- **Two texts.** `eq` and `isIn` compare them as they are, so `"1.0"` and `"1"` are different.
- **Dates.** A date such as `2026-12-22` counts as midnight. A date with a time may have seconds with up to nine decimals, and a `Z` at the end. It can't have another offset.
- **Text.** `contains` and `startsWith` tell capital letters from lowercase ones.
- **Blank text.** A text is blank when it only has characters with the Unicode property `White_Space`. The `trim` method of JavaScript uses a slightly different set, so call `isBlankText` from core.

### Applying the conditions of a form

A field is hidden when its `visibleWhen` is false or its `hiddenWhen` is true. `requiredWhen` and `disabledWhen` don't hide it.

A disabled field is never sent. A hidden field isn't sent either, unless it has `dehydratedWhenHidden`. A field that isn't sent counts as `null` for the other conditions, so hiding one field may hide another. Evaluate the form again until nothing changes.

The conditions that hide or disable fields can't depend on each other in a circle. If they do, the application doesn't start, and the error names the fields. Your renderer still needs a limit, in case a form never settles. Stop after one round more than the form has fields. Then disable the fields that still change and leave them out. The server refuses such a save with a `422`.

In core, `fieldState` evaluates the conditions of one field, and `createFormSession` applies them to the whole form. The shared cases for [expressions](https://github.com/halogenhq/halogen/blob/main/conformance/vectors/expr-cases.json) and for [whole forms](https://github.com/halogenhq/halogen/blob/main/conformance/vectors/field-state-cases.json) test them in every language.
