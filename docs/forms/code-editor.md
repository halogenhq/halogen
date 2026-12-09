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
---

`CodeEditor` provides a monospaced input with numbered lines for text or JSON.

## Usage

Use it for the JSON-LD stored with a product:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's form ending in its structured data as highlighted JSON-LD in a code editor with numbered lines."}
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

CodeMirror loads in a separate renderer chunk when the form first displays a code editor.

**Binds to:** `String`, `serde_json::Value` and nullable versions of either. Text columns retain the entered source. JSON columns appear as indented JSON and receive the parsed value on save. Clearing a nullable input writes `null`.

**Compiles only on:** text or JSON columns.

<details>
<summary>Compiler rejection</summary>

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

Labels, visibility and placement use the shared [field options](field-basics.md). Add [validation rules](validation.md) for other constraints.

## Code

### `language`

`CodeEditor::language` selects syntax highlighting. `Language::Json` is the supported language and also adds JSON validation to text columns. The source text stays intact after validation. Invalid input reports "The structured data field must be a valid JSON string."

Omitting a language leaves highlighting off. A JSON column still requires valid JSON.

[`language` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CodeEditor.html#method.language)

### `default`

`CodeEditor::default` fills the Create editor with source text and supplies that text if the create request omits the field:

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

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CodeEditor.html#method.default)

## Testing

Submit malformed source through [`FormData`](../testing/forms.md) to check server validation independently of the editor:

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
