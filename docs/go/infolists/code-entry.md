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

Show the product's structured data with JSON highlighting and a clipboard button:

::include[../../../go/examples/shop/docs/infolists/code-entry/admin/products.go#infolists/code-entry/1]{meta='title="admin/products.go"'}

`Resource.Infolist` takes the function, as [Add a View page](../resources/view-page.md) shows.

**Binds to:** any field of the infolist's model. A `string` or `*string` keeps its text, and any other value, such as a `db.JSON[T]`, shows as indented JSON.

**Checked at boot:** that the field is a column of the infolist's model. The entry takes any value type, so it checks no text-only type.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Code language](#language) | `Language` | `schema.Language` | Selects syntax highlighting. |
| [Clipboard copying](#copyable) | `Copyable` | — | Adds a copy button. |

`Label`, `Placeholder`, `ColumnSpanFull` and the other setters that every entry shares are in the [entries package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/entries).

## Code

### Code language [#language]

`Language(schema.LanguageJSON)` highlights the code as JSON. Without a language the block shows plain monospace text. The highlighter loads when code first appears, and the entry's label names the block.

[`CodeEntry.Language` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#CodeEntry.Language)

### Clipboard copying [#copyable]

`Copyable` adds a button that copies the code. Text copies as it is, an object as indented JSON and a list as comma-separated items. A toast confirms the copy.

[`CodeEntry.Copyable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#CodeEntry.Copyable)

## Testing

Shop's products load their structured data with the **Search engines** section, which waits until it shows. Ask for `lazyEntries.search-engines` with a partial reload, then compare its `values.structured_data`, the text before highlighting:

::include[../../../go/examples/shop/docs/infolists/code-entry/tests/products_test.go#infolists/code-entry/2]{meta='title="tests/products_test.go"'}

`ReloadOnly` and `AssertProp` are Laravel for Go's assertions of [partial reloads](https://laravel.com/go/docs/0.x/inertia#testing-partial-reloads).

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [CodeEditor](../forms/code-editor.md)
- Reference: [KeyValueEntry](key-value-entry.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
