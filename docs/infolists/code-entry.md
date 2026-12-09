---
title: CodeEntry
description: An entry that shows code or a JSON value in the panel's monospace font, read-only and highlighted, with a button that copies it.
type: reference
related:
  - infolists/entry-basics
  - forms/code-editor
  - infolists/key-value-entry
  - testing/resources
prerequisites:
  - infolists
filament: CodeEntry
preview: A product's structured data as highlighted JSON-LD with a copy button.
---

`CodeEntry` shows code, or any JSON value, read-only in the panel's monospace font, highlighted as its language.

## Usage

Shop adds JSON-LD to a product's store page for search engines, and the product's View page shows it as JSON:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{CodeEntry, Infolist};
use halogen::form::Language;

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((CodeEntry::new(Product::structured_data)
        .label("Structured data")
        .language(Language::Json)
        .copyable()
        .placeholder("None")
        .column_span_full(),))
}
# fn main() {}
```

The function is the resource's `infolist` (see [Infolists](index.md#an-infolist-in-a-resource)).

**Binds to:** a column of any type. A text column shows its text exactly as stored, and any other value, such as a `Json<T>` column, shows as JSON, indented by two spaces.

The highlighter loads in a separate chunk on the first page that shows code. Pages without code do not download it. A screen reader announces the code by the entry’s label.

## Options

| Method | Takes | Does |
|---|---|---|
| [`language`](#language) | `Language` | Highlights the code |
| [`copyable`](#copyable) | | A button that copies the code |

`CodeEntry` also takes every [entry option](entry-basics.md), such as `label`, `placeholder` and `column_span_full`. It can sit among a form's fields too (see [Entries in forms](entry-basics.md#entries-in-forms)).

## Code

### `language`

Highlights the code as a language: `Language::Json`, from `halogen::form`. Without one, the code shows as plain text in the monospace font.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.CodeEntry.html#method.language)

### `copyable`

Adds a button after the code that copies it, as the page shows it, and confirms with a toast.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.CodeEntry.html#method.copyable)

## Testing

The page receives the value as the record holds it: a text column's text, or a JSON column's value, which `assert_infolist_entry_state` compares as JSON. [Entry basics](entry-basics.md#testing) shows a whole test, and [Test resource pages and writes](../testing/resources.md) covers the rest.

Shop places structured data in a lazy section. Reload that section before checking its value:

```rust,no_run,test_harness {title="tests/product_view.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_shows_its_structured_data(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = create!(Product::factory() {
        structured_data: Some("{}".to_owned()),
    })
    .await?;

    app.halogen()
        .show::<ProductResource>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .reload_only(&["lazyEntries.search-engines"])
        .await
        .equals("lazyEntries.search-engines.values.structured_data", "{}");
    Ok(())
}
```

## See also

- Reference: [Entry basics](entry-basics.md)
- Reference: [`CodeEditor`](../forms/code-editor.md), which edits code with the same highlighter
- Reference: [`KeyValueEntry`](key-value-entry.md), for a JSON map that reads as a table
- Testing: [Test resource pages and writes](../testing/resources.md)
