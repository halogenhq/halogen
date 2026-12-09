---
title: Accessibility
description: Understand the WCAG 2.2 AA target, required labels and image alternatives, focus, announcements, and tests for your components.
type: concept
related:
  - tables/image-column
  - panels/languages
  - extending/element-contract
  - testing/browser-tests
  - reference/keyboard-shortcuts
prerequisites:
  - panels
---

Halogen targets WCAG 2.2 level AA across its pages, in light and dark mode and at both densities. Builders establish labels and image alternatives; renderers manage focus, announcements and interaction. Custom content needs the same checks because its behavior belongs to your application.

## The target and how it's held

Accessibility checks cover three layers:

| Layer | Checks |
|---|---|
| Design tokens | Text contrast of 4.5:1 and control boundaries and focus rings of 3:1 across modes |
| Browser tests | axe rules on account and resource pages, plus measured contrast, target sizes and interaction behavior |
| Renderer conformance | The schema corpus and element fixtures, including axe checks for rendered component states |

Configured brand colors receive derived contrast shades; see [Colors](colors.md). [Renderers](../extending/renderers.md) describes the shared contract. These checks cover Halogen's content. [Test your own parts](#test-your-own-parts) to cover application components and themes.

## What the builders require

Fields, entries, columns and filters infer labels from typed columns. Actions supply their own labels. Boot checks reject blank labels, identifying the resource and control:

```text
ProductResource has an empty label on the form's `sku` (TextInput): give each a label, as in `.label("Title")`
```

`Hidden` fields need no visible label. Icon-only actions retain their labels as accessible names and default tooltip text. A custom element receives its field's label through [the element contract](../extending/element-contract.md).

An `ImageColumn` or `ImageEntry` needs `alt(..)` or `decorative()` before it can join a table or infolist. Leaving both out fails compilation:

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::table::{ImageColumn, Table, TextColumn};

use crate::models::Product;

fn table(table: Table<Product>) -> Table<Product> {
    table.columns((
        ImageColumn::new(Product::images).disk("public"),
        TextColumn::new(Product::name).searchable(),
    ))
}
# fn main() {}
```

<details>
<summary>The compiler's error</summary>

```text
= note: an `ImageColumn` is a column once `alt(..)` describes its images or `decorative()` says they need no description
```

</details>

Supply alternative text when an image carries information:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::table::{ImageColumn, Table};
# use crate::models::Product;
# fn table(table: Table<Product>) -> Table<Product> {
#     table.columns((
ImageColumn::new(Product::images).alt("Product photo").disk("public"),
#     ))
# }
# fn main() {}
```

A constant such as "Product photo" identifies purpose rather than describing the individual image. Write a useful description where the image adds details. Choose `decorative()` when adjacent content already conveys everything it contributes.

## Focus

The layout begins with **Skip to content**. A visit to another URL focuses the page heading and announces its title; same-URL interactions preserve focus. Failed saves focus the first invalid field in page order.

Dialogs contain focus while open and make the surrounding page inert. Closing returns focus to the opening control, or its menu trigger. After a list delete, focus moves to the replacement row, the last row or the caption, in that order. Bulk deletion focuses the caption. A redirect to another URL uses normal heading focus.

Focus rings maintain 3:1 contrast. Controls provide targets of at least 24 by 24 CSS pixels for fine pointers and 44 by 44 for coarse pointers. The sidebar rail has an equivalent top-bar toggle. [Keyboard shortcuts](../reference/keyboard-shortcuts.md) lists controls and the switch that disables character shortcuts.

## Announcements

Live regions expose changes that occur without a full page load:

| Change | Announcement |
|---|---|
| Search, filter, tab or pagination results | Result summary after a 500 ms delay that coalesces rapid updates |
| Toast | Title and body in Notifications; danger interrupts |
| Rejected optimistic write | Rollback result |
| Undo or restore | Outcome, unless a toast already announces it |
| Network loss | Offline banner |

Form tabs include error counts in their accessible names. Sortable headers expose sort state. Tables include visually hidden captions and action-column headings.

## Motion, zoom and direction

Reduced motion removes menu and dialog movement, stops switch and skeleton animation, and disables chart animation. At 400% zoom, available width drives reflow, including mobile navigation; see [Set the layout](layout.md).

The request locale sets document language and direction. Right-to-left languages mirror directional layout and controls as described in [Translate a panel](languages.md).

## Test your own parts

Audit [custom pages](custom-pages.md), [custom components](../extending/custom-components.md) and themes in your browser tests:

```ts {title="e2e/accessibility.spec.ts"}
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

test('the products list has no serious violations', async ({ page }) => {
    await page.goto('/admin/products');
    const results = await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
        .analyze();
    const serious = results.violations.filter((violation) =>
        ['serious', 'critical'].includes(violation.impact ?? ''),
    );
    expect(serious).toEqual([]);
});
```

[Test in a browser](../testing/browser-tests.md) explains server, database and login setup. Automated checks find only part of the problem. Also navigate by keyboard, zoom the page and read it with a screen reader.

## Why it works this way

The compiler can require an image builder to declare its alternative-text intent. It can't judge a runtime string, so boot checks catch blank labels instead. The renderer owns shared interaction behavior because applications shouldn't have to implement focus and announcements for each form.

This division catches mistakes at the earliest layer that can inspect them. It still requires your judgment: neither types nor automated audits can determine whether a label explains the control or alternative text conveys the image's meaning.

## See also

- Reference: [`ImageColumn`](../tables/image-column.md)
- How-to: [Test in a browser](../testing/browser-tests.md)
- Reference: [Keyboard shortcuts](../reference/keyboard-shortcuts.md)
