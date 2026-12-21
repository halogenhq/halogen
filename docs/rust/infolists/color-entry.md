---
title: ColorEntry
description: Display CSS colors as labeled swatches, with copying and wrapping for lists.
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

`ColorEntry` shows a CSS colour alongside its swatch so the value remains readable even when the browser can't draw it.

## Usage

In a product infolist, bind the entry to `Product::colors`. This function lets users copy the list and wraps it across lines. An empty list shows **One color only**.

::include[../../../rust/examples/shop/docs/infolists/src/color_entry.rs#infolists/color-entry/1]{meta='title="src/admin/resources/products.rs" preview="A product’s colors as three swatches."'}

**Binds to:** `String`, `Vec<String>`, `Json<Vec<String>>` and their optional forms.

**Compiles only on:** Values that implement `Colors`. Wrapping also requires a list. The integer in `Product::stock` fails the colour bound.

<details>
<summary>Why stock can't supply a colour</summary>

::include[../../../rust/examples/shop/tests/compile_fail/infolists/color_entry/usage_2.rs#infolists/color-entry/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a color column or entry can't show a column of type `i32`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Clipboard copying](#copyable) | `copyable` | None | Copy the stored colour text. |
| [Wrapping](#wrap) | `wrap` | None | Allow a swatch list to use more lines. |

See [entry options](entry-basics.md) for empty values and placement.

## Swatches

### Clipboard copying [#copyable]

`ColorEntry::copyable()` adds one copy button. A list goes to the clipboard as comma-separated text. Users can also read the value beside each swatch.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ColorEntry.html#method.copyable)

### Wrapping [#wrap]

Use `ColorEntry::wrap()` on a list to move swatches onto another line when space runs out. The entry keeps each colour value intact.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ColorEntry.html#method.wrap)

## Testing

Create a product with one colour in its JSON list. The [View test](../testing/resources.md) opens the product as an admin and compares the `colors` state with an array containing `#1f2937`. It checks the data independently of browser rendering.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/color_entry.rs#infolists/color-entry/4]{meta='title="tests/product_view.rs"'}

## See also

- How-to: [Add a View page](../../resources/pages.md#view-page)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
