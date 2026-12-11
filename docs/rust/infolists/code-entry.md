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

`CodeEntry` displays stored text or a serialized JSON value in a read-only code block.

## Usage

Show the product’s structured data with JSON highlighting and a clipboard button.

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

**Binds to:** Any serializable model column. Strings retain their text; other values display indented JSON.

**Compiles only on:** a column of the infolist’s model; it imposes no text-only value bound.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Code language](#language) | `language` | `Language` | Selects syntax highlighting. |
| [Clipboard copying](#copyable) | `copyable` | — | Adds a copy button. |

Also use the shared [entry options](entry-basics.md).

## Code

### Code language [#language]

Set `language(Language::Json)` from `halogen::form` to highlight JSON. Without a language the block uses plain monospace text. The highlighter loads when code first appears, and the entry label identifies the block.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.CodeEntry.html#method.language)

### Clipboard copying [#copyable]

Call `copyable()` to copy the displayed code. Strings copy their text; objects use indented JSON and arrays copy comma-separated items. Success produces a confirmation toast.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.CodeEntry.html#method.copyable)

## Testing

Shop defers structured data in its Search engines section. Request `lazyEntries.search-engines` with `reload_only`, then compare its `values.structured_data` string before syntax highlighting. [Test resource pages and writes](../testing/resources.md) covers partial reload assertions.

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

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
