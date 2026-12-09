---
title: ColorEntry
description: An entry that shows a CSS color as a swatch beside its text, or a swatch for each color of a list.
type: reference
related:
  - infolists/entry-basics
  - tables/color-column
  - forms/color-picker
  - testing/resources
prerequisites:
  - infolists
filament: ColorEntry
---

`ColorEntry` shows a CSS color as a swatch beside the color's text, or a swatch for each color of a list.

![A product's View page: three swatches, charcoal, sand and sage, each beside its hex code](/previews/infolists/color-entry.png)

## Usage

A product in Shop comes in a few colors, which its View page shows as swatches:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{ColorEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((ColorEntry::new(Product::colors)
        .placeholder("One color only")
        .copyable()
        .wrap(),))
}
# fn main() {}
```

The function is the resource's `infolist` (see [Infolists](index.md#an-infolist-in-a-resource)). The text beside each swatch names the color for everyone who can't tell swatches apart, and the swatch itself is hidden from assistive technology.

**Binds to:** a `String`, a `Vec<String>` or a `Json<Vec<String>>` of CSS colors, such as `#1f2937` or `rgb(31 41 55)`, or an `Option` of any of them. A value that isn't a color shows its text beside an empty swatch.

**Compiles only on text.** A column of another type is a compile error:

<details>
<summary><code>ColorEntry</code> on a number column</summary>

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{ColorEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((ColorEntry::new(Product::stock),))
}
# fn main() {}
```

```text
error[E0277]: a color column or entry can't show a column of type `i32`
 --> src/admin/resources/products.rs:6:26
  |
6 |     infolist.components((ColorEntry::new(Product::stock),))
  |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column doesn't hold colors as text
  |
  = help: the trait `halogen::table::Colors` is not implemented for `i32`
  = note: `ColorColumn::new` and `ColorEntry::new` take a `String` or `Json<Vec<String>>` column, or an `Option` of one, holding CSS colors such as `#2563eb`
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`copyable`](#copyable) | | A button that copies the colors |
| [`wrap`](#wrap) | | Lets a list's swatches run onto more lines |

`ColorEntry` also takes every [entry option](entry-basics.md), such as `label`, `placeholder` and `inline_label`. It can sit among a form's fields too, as a read-only swatch (see [Entries in forms](entry-basics.md#entries-in-forms)).

### `copyable`

Adds a button after the swatches that copies the color, or a list's colors joined by commas, and confirms with a toast.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ColorEntry.html#method.copyable)

### `wrap`

Lets the swatches of a list run onto more lines when they don't fit on one. Only on a list.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ColorEntry.html#method.wrap)

## Testing

The page receives the colors as the record holds them, so `assert_infolist_entry_state("colors", ["#1f2937", "#d6c7a1"])` checks a list. [Entry basics](entry-basics.md#testing) shows a whole test, and [Test resource pages and writes](../testing/resources.md) covers the rest.

## See also

- Reference: [Entry basics](entry-basics.md)
- Reference: [`ColorColumn`](../tables/color-column.md), the same swatches on a list
- Reference: [`ColorPicker`](../forms/color-picker.md), which edits a color
- Testing: [Test resource pages and writes](../testing/resources.md)
