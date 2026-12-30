# Method Names

Learn how Halogen names its methods, so that you can guess the one you need.

## Introduction

A Halogen method's ending tells you what to pass to it. Once you know the endings, you can often guess a method without looking it up.

For example, `label` takes a text, which you may [translate](../panels/languages.md#translating-your-own-texts). A name that ends in `_with` usually takes a function that runs on the server. This holds for a field, a column, a widget or the panel.

## Endings

The ending tells you what to pass:

| Option | Method | Does |
|---|---|---|
| A fixed value | `label("SKU")` | Set the value. |
| Nothing | `required()` | Turn a feature on. |
| Without | `without_trim()` | Turn a default off. |
| On a page | `required_on(..)` | Apply only while creating, editing or viewing. |
| When | `visible_when(..)` | Apply while a [condition](../forms/conditional-fields.md) on the form is true. |
| Your function | `default_with(..)` | Ask a function that runs on the server. |
| For some users | `visible_for(..)` | Ask a [policy](../users/authorization.md). |
| From a width | `visible_from(..)` | Apply when the table or the dashboard has at least this width. |

Not every method has all of these. A field has only the ones that make sense for it, and its page lists them.

## Choosing between them

Several endings may answer the same question, such as whether a field is visible. Choose by what the answer depends on:

- **The page.** If the field matters only while someone creates a record, use `visible_on`. To require it only then, use `required_on(Operation::Create)`. Call it once for each page.
- **Another field.** If the answer changes as the user types, use `visible_when`. The browser reacts at once, and the server checks the same condition again.
- **The user.** If only some of your team may see it, use `visible_for`. The value then never reaches the browser of the others.

## Methods that run at a moment

When a method takes a function that runs at a certain moment, its name starts with `before_`, `after_` or `on_`. For example, `after_state_updated` runs after the user changes a field, and `on_boot` runs when the panel starts.

The same words may also name a place or a state. For example, `after_label` puts something beside the label of a field, and `on_icon` is the icon of a switch that is on.

## Methods named after Laravel

A [validation rule](../forms/validation.md) keeps the name it has in Laravel, even when its ending means something else here. In `required_with`, for example, you pass another field and not a function.

The names of fields, columns and actions come from Filament. If you know them from there, use the [Filament map](filament-map.md).

## Looking up a signature

Each page of these docs explains what a method does. For its exact arguments, open the documentation of the code:

| Crate | Holds |
|---|---|
| [halogen](https://docs.rs/halogen/latest/halogen/) | Panels, resources, forms, tables and the test helpers |
| [halogen-macros](https://docs.rs/halogen-macros/latest/halogen_macros/) | The attributes, such as `#[halogen::resource]` |
| [halogen-schema](https://docs.rs/halogen-schema/latest/halogen_schema/) | The types that a renderer receives |
| [halogen-react](https://docs.rs/halogen-react/latest/halogen_react/), [halogen-vue](https://docs.rs/halogen-vue/latest/halogen_vue/), [halogen-svelte](https://docs.rs/halogen-svelte/latest/halogen_svelte/) | The renderers |

You may also open it on your computer, for the version you use. Name the [optional features](configuration.md#optional-features) whose methods you want to see:

```sh
cargo doc --open -p halogen --features search,testing
```

If you write a renderer of your own, the [schema reference](../shared/schema.md) describes what the server sends.
