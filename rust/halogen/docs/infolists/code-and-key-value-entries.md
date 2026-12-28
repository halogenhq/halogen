# Code & Key-Value Entries

Show JSON with its syntax highlighted, or a product's specifications as a table of two columns.

## Introduction

A code entry shows text the way a programmer reads it. A key-value entry shows names and values as a table. For example, a product's page may show the data it sends to search engines and the product's specifications.

## Showing code

Pass the field to `CodeEntry::new` and name its language using `language`:

```rs title="src/admin/resources/products.rs" preview="Highlighted JSON with the product’s type, brand and barcode."
use halogen::entries::{CodeEntry, Infolist};
use halogen::form::{Form, Language, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            CodeEntry::new(Product::structured_data).language(Language::Json)
        ])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

JSON is the only language that Halogen highlights. Without a language, the entry shows plain text in a monospace font.

The field may hold text or a JSON value. Text appears exactly as you stored it, including its line breaks and spaces. A JSON value is indented for you.

### Copying the code

You may add a copy button using `copyable`:

```rs title="src/admin/resources/products.rs" preview="Highlighted JSON beside a copy button."
CodeEntry::new(Product::structured_data)
    .language(Language::Json)
    .copyable(),
```

## Showing keys and values

Pass a field that holds a map of text to `KeyValueEntry::new`:

```rs title="src/admin/resources/products.rs" preview="A table with Battery, Bluetooth and Weight beside their values under the headings Key and Value."
KeyValueEntry::new(Product::specifications),
```

The column holds the map as JSON, such as `Json<BTreeMap<String, String>>`. If the order of the rows matters, store a list of pairs, such as `Json<Vec<(String, String)>>`.

A key without a value shows a dash. To let your team edit the same pairs, use a [key-value field](../forms/key-value.md).

### Naming the columns

By default, the headings are Key and Value. You may change them using `key_label` and `value_label`:

```rs title="src/admin/resources/products.rs" preview="The same table under the headings Specification and Detail."
KeyValueEntry::new(Product::specifications)
    .key_label("Specification")
    .value_label("Detail"),
```

The compiler rejects a column that holds plain text, such as a description:

```rust,compile_fail title="src/admin/resources/products.rs"
use halogen::entries::{Infolist, KeyValueEntry};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([KeyValueEntry::new(Product::description)])
}
```

The compiler reports:

```text
error[E0277]: a key-value field can't edit a column of type `Option<String>`
```

## Available methods

Both entries also have the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Code | `CodeEntry::new` | Show text or a JSON value as code. |
| Language | `language` | Highlight JSON. |
| Copy | `copyable` | Copy the code. |
| Keys and values | `KeyValueEntry::new` | Show a map or a list of pairs as a table. |
| Headings | `key_label`, `value_label` | Replace Key and Value. |
