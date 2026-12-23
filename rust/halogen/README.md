# halogen

[![crates.io](https://img.shields.io/crates/v/halogen)](https://crates.io/crates/halogen) [![docs.rs](https://img.shields.io/docsrs/halogen)](https://docs.rs/halogen)

Open-source admin panels for Laravel.

This crate is Halogen for Laravel Rust. Declare an admin panel with typed model columns and policy methods, and the crate handles requests, validates input and sends an Inertia schema to your renderer. The `halogen-react` crate embeds the browser assets.

## Install

```shell
cargo add halogen halogen-react
```

Keep the database driver in your application. In `src/app.rs`, register `halogen::HalogenServiceProvider::<halogen_react::React>::new()` in `with_providers`. Run `laravel halogen:install` and replace that provider with `admin::panel()`. Follow [installation](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) to set access and create an account.

## Example

Shop's `app` crate supplies the product and its policy. Bind the editor and list to the same typed column.

```rust,standalone_crate
use app::models::{self, Product, ProductPolicy};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

#[halogen::resource(model = Product, policy = ProductPolicy)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).sortable().searchable(),))
    }
}

fn main() {}
```

Register the resource with `.resource::<ProductResource>()` on the panel. The [quickstart](https://halogenhq.dev/rust/docs/0.x/getting-started/quickstart) adds the remaining product fields, runs a smoke test and records the resource's schema.

## Builders

[Forms](https://halogenhq.dev/rust/docs/0.x/forms) collect values. [Tables](https://halogenhq.dev/rust/docs/0.x/tables) display records and apply filters. Use `Select::tree` for a `TreeSelect` and supply a writable form field for each editable column.

| Fields | `halogen::form` |
|---|---|
| Text and code | `TextInput`, `Textarea`, `OneTimeCodeInput`, `RichEditor`, `MarkdownEditor`, `CodeEditor` |
| Choices | `Select`, `TreeSelect`, `MorphToSelect`, `Radio`, `CheckboxList`, `ToggleButtons` |
| Flags | `Checkbox`, `Toggle` |
| Dates and times | `DatePicker`, `DateTimePicker`, `DateRangePicker`, `TimePicker` |
| Other values | `PhoneInput`, `ColorPicker`, `IconPicker`, `Slider`, `Hidden`, `FileUpload` |
| Collections | `TagsInput`, `KeyValue`, `Repeater`, `Builder` |

| Columns | `halogen::table` |
|---|---|
| Display | `TextColumn`, `IconColumn`, `ImageColumn`, `ColorColumn` |
| Inline edits | `CheckboxColumn`, `ToggleColumn`, `SelectColumn`, `TextInputColumn` |

| Filters | `halogen::table` |
|---|---|
| Values | `SelectFilter`, `TernaryFilter`, `DateFilter` |
| Record state | `TrashedFilter`, `UntranslatedFilter` |
| Queries | `QueryFilter`, `QueryBuilder` |
| Custom input | `HostFilter` |

## Releases

Match the Laravel minor to the Halogen minor. Before 1.0, a minor release can change public APIs. Review the [support policy](https://halogenhq.dev/rust/docs/0.x/prologue/support-policy) and [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade) when changing versions.

## License

[MIT](LICENSE.md)
