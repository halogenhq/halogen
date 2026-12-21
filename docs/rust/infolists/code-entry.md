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

`CodeEntry` shows a column's text or serialized value in a read-only code block.

## Usage

Import `CodeEntry` and `Infolist` from `halogen::entries` and `Language` from `halogen::form`. This product infolist gives structured data the full grid width and displays **None** when the value is empty.

::include[../../../rust/examples/shop/docs/infolists/src/code_entry.rs#infolists/code-entry/1]{meta='title="src/admin/resources/products.rs" preview="A product’s structured data as highlighted JSON-LD with a copy button."'}

**Binds to:** A serializable model column. Strings keep their original text. Other values appear as indented JSON.

**Compiles only on:** A `ModelColumn` of the infolist's model. The builder doesn't require a string value.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Code language](#language) | `language` | `Language` | Choose highlighting for the block. |
| [Clipboard copying](#copyable) | `copyable` | None | Let users copy its contents. |

Use [entry options](entry-basics.md) for the label, placeholder and column span.

## Code

### Code language [#language]

`CodeEntry::language(Language::Json)` highlights JSON. Omit the language for plain monospace text. The renderer loads the code viewer on first use and gives it the entry's label.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.CodeEntry.html#method.language)

### Clipboard copying [#copyable]

`CodeEntry::copyable()` adds a clipboard button. It copies strings as text, objects as indented JSON and list items separated by commas. A toast confirms the copy.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.CodeEntry.html#method.copyable)

## Testing

Shop places this value in a lazy **Search engines** section. The [View test](../testing/resources.md) stores the string `{}`, opens the product by slug and requests only `lazyEntries.search-engines`. It compares the value before the browser applies highlighting.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/code_entry.rs#infolists/code-entry/2]{meta='title="tests/product_view.rs"'}

## See also

- How-to: [Add a View page](../../resources/pages.md#view-page)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
