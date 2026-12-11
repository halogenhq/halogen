---
title: CodeEditor
description: CodeEditor edits source text or a JSON value with line numbers and syntax highlighting.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: CodeEditor
---

`CodeEditor` edits source text or a JSON value with line numbers and syntax highlighting.

## Usage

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

**Binds to:** text and `serde_json::Value` columns, including nullable variants.

**Compiles only on:** `Code` columns. Text remains code as entered. JSON columns display indented JSON, reject malformed JSON text and save the parsed value. Clearing a nullable editor writes `null`.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Syntax highlighting](#language) | `language` | `Language` | Choose a `Language` for highlighting. |
| [Initial value](#default) | `default` | `impl Into<String>` | Use a fixed Create value, including when a writable field is omitted from the create request. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Code

Choose highlighting for what the user writes. A JSON column validates JSON regardless of the selected highlighting language.

### Syntax highlighting [#language]

Choose a `Language` for highlighting. `Language::Json` also validates JSON text on the server; highlighting other languages does not execute or validate the code.

[`language` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CodeEditor.html#method.language)

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
