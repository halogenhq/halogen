---
title: CodeEntry
description: Display text or JSON in a read-only code block with optional highlighting and a copy button.
type: reference
related:
  - infolists/entry-basics
  - forms/code-editor
  - infolists/key-value-entry
  - testing/resources
prerequisites:
  - infolists
filament: CodeEntry
---

`CodeEntry` displays stored text or a JSON value in a read-only code block.

## Usage

Show a product's structured data as JSON in the resource's `infolist`:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's structured data as highlighted JSON-LD with a copy button."}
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

**Binds to:** any model column. Strings keep their stored text; other values are serialized as JSON with two-space indentation.

[Infolists](index.md#an-infolist-in-a-resource) shows where this function belongs in a resource.

## Options

| Method | Takes | Does |
|---|---|---|
| [`language`](#language) | `Language` | Selects syntax highlighting |
| [`copyable`](#copyable) | — | Adds a copy button |

`CodeEntry` accepts the shared [entry options](entry-basics.md), including support for [entries in forms](entry-basics.md#entries-in-forms).

## Code

### `language`

Set `Language::Json`, imported from `halogen::form`, to highlight JSON. Without a language, the block displays plain monospace text. The highlighter loads in a separate chunk when code first appears; assistive technology identifies the block by its entry label.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.CodeEntry.html#method.language)

### `copyable`

Add a button that copies the stored text or serialized value and confirms with a toast. An array copies its items separated by commas; other JSON objects copy with two-space indentation.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.CodeEntry.html#method.copyable)

## Testing

Shop puts structured data in a lazy section. Reload `lazyEntries.search-engines`, then check its `values.structured_data` prop. The assertion compares the stored string, before syntax highlighting. See [Entry basics](entry-basics.md#testing) and [Test resource pages and writes](../testing/resources.md) for response assertions.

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
