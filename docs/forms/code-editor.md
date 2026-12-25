---
title: Code Editor
description: Let your team edit code or JSON with line numbers.
type: reference
related:
  - forms/textarea
  - forms/key-value
  - forms/markdown-editor
  - forms/validation
filament: CodeEditor
api:
  rust: halogen::form::CodeEditor
  go: halogenhq.dev/halogen/form.CodeEditor
---

## Introduction

A code editor lets your team edit code with line numbers. In this example, it holds the data that a product page gives to search engines:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/code_editor.rs#forms/rich-editor/code-editor-1]{meta='title="src/admin/resources/products.rs" preview="A Structured data editor holding six numbered lines of code."'}

::include[../../go/examples/shop/docs/forms/rich-editor/code-editor/admin/resource.go#forms/rich-editor/code-editor-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Forms/CodeEditor/ProductResource.php#forms/rich-editor/code-editor-1]{meta='title="app/Admin/ProductResource.php"'}

Long lines wrap, and the text is saved as your team wrote it. :rust[If the column can be null, an empty editor saves null.]:go[If the column can be null, an empty editor saves null.]:php[If you call the `nullable` method, an empty editor saves null.]

For a list of names and values, a [key-value field](key-value.md) is easier to fill in. Like every field, a code editor has methods for its [label, help and required mark](fields.md).

## Editing JSON

If the text is JSON, say so using the :rust[`language`]:go[`Language`]:php[`language`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/code_editor.rs#forms/rich-editor/code-editor-language]{meta='title="src/admin/resources/products.rs" preview="The same editor with the names and values in color."'}

::include[../../go/examples/shop/docs/forms/rich-editor/code-editor/admin/products.go#forms/rich-editor/code-editor-language]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/code-editor.php#forms/rich-editor/code-editor-language]{meta='title="app/Admin/ProductResource.php"'}

The editor then colors the text, and the server refuses text that isn't valid JSON. JSON is the only language that you may choose.

### Using a JSON column

The editor also works on a JSON column, :rust[whose type is `serde_json::Value` or an `Option` of one]:go[such as a `db.JSON[map[string]any]` field or a pointer to one]:php[which your model casts to `array`]. Your team sees the value with indentation, and Halogen turns the text back into JSON when someone saves the form. If the text isn't valid JSON, the field shows an error.

By default, the text of a JSON column has no colors. Call :rust[`language`]:go[`Language`]:php[`language`] here too if you want them.

## Setting a default value

You may start the create page with some code using the :rust[`default`]:go[`Default`]:php[`default`] method. Write it as text, even for a JSON column:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/rich_editor/code_editor.rs#forms/rich-editor/code-editor-3]{meta='title="src/admin/resources/products.rs" preview="A Structured data editor on a Create form, starting with one line of JSON."'}

::include[../../go/examples/shop/docs/forms/rich-editor/code-editor/admin/products.go#forms/rich-editor/code-editor-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/code-editor.php#forms/rich-editor/code-editor-3]{meta='title="app/Admin/ProductResource.php"'}

## Available methods

A code editor also has the [methods fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Editor | `CodeEditor::new` | `NewCodeEditor` | `CodeEditor::make` | Edit code or a JSON column. |
| Language | `language` | `Language` | `language` | Color the text and check that it's valid JSON. |
| Default | `default` | `Default` | `default` | Start a new record with some code. |
