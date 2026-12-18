---
title: IconEntry
description: Display values as labeled icons, including boolean checks and crosses or lists of icons.
type: reference
related:
  - infolists/entry-basics
  - tables/icon-column
  - panels/icons
  - testing/resources
prerequisites:
  - infolists
filament: IconEntry
---

`IconEntry` pairs a value with a symbol and a label that assistive technology can read.

## Usage

Build an `Infolist<Product>` with two entries. `ProductStatus` supplies the icon, colour and label for each status. The featured flag gets a check or cross and wording specific to the storefront.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/1]{meta='title="src/admin/resources/products.rs" preview="A product’s status as a green check icon and its Featured state as a check icon."'}

**Binds to:** A model column containing a value or list of values.

**Compiles only on:** Serializable values for mappings and values implementing `Boolean` for the true and false options. `ProductStatus` is an enum, so give it an icon map.

<details>
<summary>Why the status enum can't use boolean display</summary>

::include[../../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/usage_2.rs#infolists/icon-entry/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a boolean component can't show a column of type `ProductStatus`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Boolean display](#boolean) | `boolean` | None | Show a check or cross. |
| [True icon](#true_icon) | `true_icon` | `Icon` | Replace the check. |
| [False icon](#false_icon) | `false_icon` | `Icon` | Replace the cross. |
| [True color](#true_color) | `true_color` | `Color` | Choose a tone for true. |
| [False color](#false_color) | `false_color` | `Color` | Choose a tone for false. |
| [Value icons](#icons) | `icons` | value and `Icon` pairs | Choose a symbol per value. |
| [Value colors](#colors) | `colors` | value and `Color` pairs | Choose a tone per value. |
| [Value labels](#labels) | `labels` | value and label pairs | Give values readable names. |
| [Icon without visible text](#icon_only) | `icon_only` | None | Show labels on hover and focus. |
| [Size](#size) | `size` | `IconSize` | Choose the symbol size. |
| [Wrapping](#wrap) | `wrap` | None | Let a list use several lines. |

See [entry options](entry-basics.md) for labels and placement shared by all entries.

## Booleans

Each true or false override enables boolean display on its own.

### Boolean display [#boolean]

Add this entry to the product infolist's component tuple. `IconEntry::boolean()` uses a success check for true and a gray cross for false. The default labels are **Yes** and **No**.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/4]{meta='title="src/admin/resources/products.rs" preview="A Featured entry with a green check and the label Yes for the headphones."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.boolean)

### True icon [#true_icon]

Import `halogen::Icon`. Use `true_icon` to mark a featured product with a star. The same entry uses a minus for other products.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/5]{meta='title="src/admin/resources/products.rs" preview="A Featured entry with a green star and the label Yes for the headphones."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.true_icon)

### False icon [#false_icon]

`false_icon` changes the false case independently. Omit `true_icon` if you want to keep the check.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_icon)

### True color [#true_color]

With `halogen::Color` in scope, set `true_color` to `Color::Info`. This product infolist keeps the default false colour.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/6]{meta='title="src/admin/resources/products.rs" preview="Featured shows a blue check beside Yes."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.true_color)

### False color [#false_color]

In a customer infolist, repeat the stored addresses. Import `RepeatableEntry` and `TextEntry` beside `IconEntry` and use `Address` and `Customer` from your models. `false_color(Color::Gray)` names the cross's color on secondary addresses, which is gray by default.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/7]{meta='title="src/admin/resources/customers.rs" preview="Home shows a green check with Yes, and Office shows a gray cross with No."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_color)

## Icons for values

Mappings use the column's value type. For each mapping, the last pair for a key wins. A value that fails JSON serialization prevents boot.

### Value icons [#icons]

For an order, import `OrderStatus` and `Order` and use the same `HasIcon`, `HasColor` and `HasOptions` traits as for products. Add this entry to the order infolist. A value missing from `icons` has no mapped symbol.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/8]{meta='title="src/admin/resources/orders.rs" preview="A Status entry with a truck icon in the primary colour and the label Shipped for the first order."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.icons)

### Value colors [#colors]

`colors` takes pairs of values and `Color` tokens. `OrderStatus::colors()` reuses the enum's palette so a shipment has the same tone on the list and View page.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.colors)

### Value labels [#labels]

`labels` gives each icon a readable name. Supply pairs directly, as for the featured flag, or use `OrderStatus::options()`. An unmapped value keeps its own representation.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.labels)

## Look

### Icon without visible text [#icon_only]

Use `icon_only` for a compact product summary. The label remains accessible and appears on hover or focus.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/9]{meta='title="src/admin/resources/products.rs" preview="Featured shows a green check without adjacent Yes text."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.icon_only)

### Size

Import `IconSize` from `halogen::table`. The default is `IconSize::Large`. This component chooses `Medium` for the featured flag.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/10]{meta='title="src/admin/resources/products.rs" preview="A Featured entry with a medium-sized green check and the label Yes for the headphones."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.size)

### Wrapping [#wrap]

Use `wrap` when the customer has several contact channels. The function below enables line wrapping for the list. It supplies no icon mapping of its own.

::include[../../../rust/examples/shop/docs/infolists/src/icon_entry.rs#infolists/icon-entry/11]{meta='title="src/admin/resources/customers.rs"'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.wrap)

## Testing

In a [View test](../testing/resources.md), create a featured product and request it by slug. `assert_infolist_entry_state` checks the Boolean `true`. Look in the schema for the symbol and label mappings.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/icon_entry.rs#infolists/icon-entry/12]{meta='title="tests/product_view.rs"'}

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
