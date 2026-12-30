# Method Names

Learn how Halogen names its methods, so that you can guess the one you need.

## Introduction

A Halogen method's ending tells you what to pass to it. Once you know the endings, you can often guess a method without looking it up.

For example, `label` takes a text, which you may [translate](../panels/languages.md#translating-your-own-texts). A name that ends in `Using` usually takes a function that runs on the server. This holds for a field, a column, a widget or the panel.

## Endings

The ending tells you what to pass:

| Option | Method | Does |
|---|---|---|
| A fixed value | `label('SKU')` | Set the value. |
| Nothing | `required()` | Turn a feature on. |
| Without | `withoutTrim()` | Turn a default off. |
| On a page | `requiredOn(..)` | Apply only while creating, editing or viewing. |
| When | `visibleWhen(..)` | Apply while a [condition](../forms/conditional-fields.md) on the form is true. |
| Your function | `defaultUsing(..)` | Ask a function that runs on the server. |
| For some users | `visibleFor(..)` | Ask a [policy](../users/authorization.md). |
| From a width | `visibleFrom(..)` | Apply when the table or the dashboard has at least this width. |

On a resource, a page and a widget you write the methods yourself, so they have no such endings. A method that starts with `is` or `has` answers `true` or `false`, as in `hasCreatePage`. Any other name says what it returns, as in `modelLabel`.

Not every method has all of these. A field has only the ones that make sense for it, and its page lists them.

## Choosing between them

Several endings may answer the same question, such as whether a field is visible. Choose by what the answer depends on:

- **The page.** If the field matters only while someone creates a record, use `visibleOn`. To require it only then, use `requiredOn(Operation::Create)`. It takes several pages at once.
- **Another field.** If the answer changes as the user types, use `visibleWhen`. The browser reacts at once, and the server checks the same condition again.
- **The user.** If only some of your team may see it, use `visibleFor`. The value then never reaches the browser of the others.

## Methods that run at a moment

When a method takes a function that runs at a certain moment, its name starts with `before`, `after` or `on`. For example, `afterStateUpdated` runs after the user changes a field, and `onBoot` runs when the panel starts.

The same words may also name a place or a state. For example, `afterLabel` puts something beside the label of a field, and `onIcon` is the icon of a switch that is on.

## Methods named after Laravel

A [validation rule](../forms/validation.md) keeps the name it has in Laravel, even when its ending means something else here. In `requiredWith`, for example, you pass another field and not a function.

The names of fields, columns and actions come from Filament. If you know them from there, use the [Filament map](filament-map.md).

## Looking up a signature

Each page of these docs explains what a method does. For its exact arguments, open the documentation of the code:

| Namespace | Holds |
|---|---|
| `Halogen` | Panels, resources, pages, dashboards and plugins |
| `Halogen\Schema` | Icons, colors, widths and other enums |
| `Halogen\Form`, `Halogen\Table`, `Halogen\Entries`, `Halogen\Action`, `Halogen\Widgets` | The parts of a page |
| `Halogen\Eloquent` | The columns that your methods receive |
| `Halogen\Navigation`, `Halogen\Appearance` | The menu and the look of the panel |
| `Halogen\Accounts`, `Halogen\Tenancy`, `Halogen\I18n` | Users, stores and languages |
| `Halogen\Export`, `Halogen\Imports` | Files that your team downloads and uploads |
| `Halogen\Ai`, `Halogen\Api`, `Halogen\Mcp`, `Halogen\Assistant` | AI and scripts |
| `Halogen\Testing` | The test helpers |

Your editor shows the arguments of each method as you type. A class or a method marked `@internal` belongs to Halogen itself and may change in any release.

If you write a renderer of your own, the [schema reference](../shared/schema.md) describes what the server sends.
