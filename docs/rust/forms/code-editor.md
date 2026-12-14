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

`CodeEditor` gives source text and JSON line numbers and syntax highlighting.

## Usage

In `ProductResource::form`, use `Language::Json` for the JSON-LD that accompanies a product. `column_span_full` gives the structured data editor its own row below the category select.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/code_editor.rs#forms/code-editor/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form ending in its structured data as highlighted JSON-LD in a code editor with numbered lines."'}

**Binds to:** text and `serde_json::Value` columns, including nullable variants.

**Compiles only on:** columns implementing `Code`. Text stays text. A JSON column shows indented JSON and stores the parsed value. Clearing a nullable field writes `null`.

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
| [Syntax highlighting](#language) | `language` | `Language` | Choose the highlighting language. |
| [Initial value](#default) | `default` | `impl Into<String>` | Seed the editor on Create. |

See [Field basics](field-basics.md) for placement and [Validation rules](validation-rules.md#text-rules) for JSON errors.

## Code

Choose the language for what the user types. The column type determines what you store.

### Syntax highlighting [#language]

`CodeEditor::language(Language::Json)` adds server validation even on a text column like `Product::structured_data`. JSON columns always check JSON. Other highlighting choices neither run nor validate source code.

[`language` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CodeEditor.html#method.language)

### Initial value [#default]

This `Form<Product>` starts the editor with an object containing `@context`. A missing writable Create value uses that text too. Edit loads the saved data.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/code_editor.rs#forms/code-editor/3]{meta='title="src/admin/resources/products.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CodeEditor.html#method.default)

## Testing

Register the editor with JSON highlighting. The [test](../testing/forms.md) sends an unclosed object to the product update route and expects `422` with an error on `structured_data`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/tests/samples/code_editor.rs#forms/code-editor/4]{meta='title="tests/products.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
