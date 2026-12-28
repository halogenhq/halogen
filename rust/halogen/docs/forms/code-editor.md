# Code Editor

Let your team edit code or JSON with line numbers.

## Introduction

A code editor lets your team edit code with line numbers. In this example, it holds the data that a product page gives to search engines:

```rs title="src/admin/resources/products.rs" preview="A Structured data editor holding six numbered lines of code."
use halogen::form::{CodeEditor, Form};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([CodeEditor::new(Product::structured_data)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

Long lines wrap, and the text is saved as your team wrote it. If the column can be null, an empty editor saves null.

For a list of names and values, a [key-value field](key-value.md) is easier to fill in. Like every field, a code editor has methods for its [label, help and required mark](fields.md).

## Editing JSON

If the text is JSON, say so using the `language` method:

```rs title="src/admin/resources/products.rs" preview="The same editor with the names and values in color."
CodeEditor::new(Product::structured_data).language(Language::Json),
```

The editor then colors the text, and the server refuses text that isn't valid JSON. JSON is the only language that you may choose.

### Using a JSON column

The editor also works on a JSON column, whose type is `serde_json::Value` or an `Option` of one. Your team sees the value with indentation, and Halogen turns the text back into JSON when someone saves the form. If the text isn't valid JSON, the field shows an error.

By default, the text of a JSON column has no colors. Call `language` here too if you want them.

## Setting a default value

You may start the create page with some code using the `default` method. Write it as text, even for a JSON column:

```rs title="src/admin/resources/products.rs" preview="A Structured data editor on a Create form, starting with one line of JSON."
CodeEditor::new(Product::structured_data)
    .language(Language::Json)
    .default(r#"{ "@context": "https://schema.org" }"#),
```

## Available methods

A code editor also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Editor | `CodeEditor::new` | Edit code or a JSON column. |
| Language | `language` | Color the text and check that it's valid JSON. |
| Default | `default` | Start a new record with some code. |
