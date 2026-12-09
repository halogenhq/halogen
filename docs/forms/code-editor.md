---
title: CodeEditor
description: A code editor with numbered lines that writes text as typed, or JSON that the server checks and parses.
type: reference
related:
  - forms/textarea
  - forms/key-value
  - forms/field-basics
  - infolists/code-entry
prerequisites:
  - forms
filament: CodeEditor
preview: A product's form ending in its structured data as highlighted JSON-LD in a code editor with numbered lines.
---

`CodeEditor` is a field that edits code in a monospaced editor with numbered lines, and writes it to one column as text or as JSON.

![A product's structured data in the code editor: numbered lines of indented JSON-LD with its keys highlighted](/previews/forms/code-editor.png)

## Usage

The store's product pages carry schema.org data for search engines. A product that needs more, such as its energy rating, adds it as JSON-LD of its own:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{CodeEditor, Form, Language, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::slug).required().unique(),
            TextInput::new(Product::sku).required().max_length(32).unique(),
            TextInput::new(Product::price).prefix("$").required().min_value(0.0),
            Select::relationship(Product::category_id, Category::name).required(),
            CodeEditor::new(Product::structured_data)
                .label("Structured data")
                .language(Language::Json)
                .helper_text("JSON-LD that the product page adds to its own.")
                .column_span_full(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

The page loads CodeMirror, which draws the editor, in a chunk of its own the first time a form shows one.

**Binds to:** `String`, `serde_json::Value`, or an `Option` of either. On a `String` column the editor writes the code exactly as typed. On a `serde_json::Value` column it shows the column's JSON as indented text, the server refuses text that isn't JSON whatever the language, and the form writes the JSON that the text holds. On a nullable column, an empty editor writes `null`.

**Compiles only on those columns.**

<details>
<summary><code>CodeEditor</code> on an <code>i32</code> column</summary>

```text
error[E0277]: a code editor can't write a column of type `i32`
   |
   |     form.components((CodeEditor::new(Product::stock),))
   |                      --------------- ^^^^^^^^^^^^^^ this column holds neither text nor JSON
   |                      |
   |                      required by a bound introduced by this call
   |
   = help: the trait `halogen::Code` is not implemented for `i32`
   = note: `CodeEditor` takes a `String` column, which it writes the code into as written, or a `serde_json::Value` column, which it parses JSON into, or an `Option` of one
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`language`](#language) | `Language` | Highlights a language, and checks JSON |
| [`default`](#default) | `impl Into<String>` | The code a create form starts with |

`CodeEditor` also takes every [field option](field-basics.md) and the field's [validation rules](validation.md).

## Code

### `language`

Highlights the code as `Language::Json`, the one language the editor knows. On a text column it also has the server refuse text that isn't JSON, with "The structured data field must be a valid JSON string." under the field, while the column still stores the text as typed. Without a language, the editor highlights nothing and checks nothing.

[`CodeEditor::language` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CodeEditor.html#method.language)

### `default`

The code a create form starts with, which a create also writes when the input leaves the field out.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
CodeEditor::new(Product::structured_data)
    .language(Language::Json)
    .default(r#"{ "@context": "https://schema.org" }"#)
# ,)) }
# fn main() {}
```

## Testing

Send the code as text with [`FormData`](../testing/forms.md). Text that isn't JSON fails on the field:

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn structured_data_is_json(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;

    app.halogen()
        .update::<ProductResource>(
            &product.slug,
            FormData::new().set(Product::structured_data, Some("{ unclosed".to_owned())),
        )
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid(&["structured_data"]);
    Ok(())
}
```

## See also

- Reference: [`KeyValue`](key-value.md), for pairs of text that need no JSON
- Reference: [`CodeEntry`](../infolists/code-entry.md), which shows code on a View page
- How-to: [Validate input](validation.md)
- Testing: [Test forms](../testing/forms.md)
- [`CodeEditor` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CodeEditor.html)
