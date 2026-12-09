---
title: Accessibility
description: The WCAG 2.2 AA target every panel page meets, what the builders require of you, how focus and announcements work, and testing your parts.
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

Some of Shop's team work by keyboard alone, some with a screen reader, some zoomed to 200 % on a laptop or on a phone at the packing table. Every page a panel renders aims at WCAG 2.2 level AA for them, in light and dark mode, and the parts that only you can supply, such as a label or an image's description, are required by the builders rather than left to an audit.

## The target and how it's held

The target is WCAG 2.2 level AA on every page the panel renders, in light and dark mode, at both densities. It is checked at three levels:

- **The design tokens.** A test measures every pair of colors the panel uses for text against 4.5:1, and every control's boundary and focus ring against 3:1, in both themes and both densities. A brand color you give the panel gets accessible shades and foregrounds derived from it (see [Colors](colors.md)).
- **The renderer.** Headless browser tests run axe-core with the WCAG 2.0 to 2.2 A and AA rules on the login, list, create, edit and View pages, and fail on any serious or critical violation. They also measure what axe can't: the contrast of each field's boundary, and the size of every control's target.
- **Every renderer.** The conformance suite renders the schema corpus, every built-in component in each of its states, through the renderer and runs axe over it, so a renderer other than React meets the same bar (see [Renderers](../extending/renderers.md)).

These cover Halogen's own pages and components. Your custom pages and components are yours to test, as [Test your own parts](#test-your-own-parts) shows.

## What the builders require

An accessible name is something only you can write, so the builders ask for it where you declare the control.

**Every control has a label.** A field, an entry, a column, a filter, an action and a field of an action's modal take a label from their column's name unless you give another, and a label that is empty or blank fails the boot, naming the resource and the control:

```text
ProductResource has an empty label on the form's `sku` (TextInput): give each a label, as in `.label("Title")`
```

A label is a string chosen at run time, so a type can't rule out an empty one, and the boot check does. A `Hidden` field shows nothing and needs none.

**Every image has a text alternative, or says it needs none.** An `ImageColumn` and an `ImageEntry` become a table's column or an infolist's entry only once `alt(..)` describes their images or `decorative()` says they add nothing the row doesn't say. Leaving both out doesn't compile:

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
error[E0277]: `ImageColumn<Product, Option<Json<Vec<String>>>>` isn't a column of a `Table<Product>`
  --> src/admin/resources/products.rs:7:9
   |
 6 |     table.columns((
   |           ------- required by a bound introduced by this call
 7 |         ImageColumn::new(Product::images).disk("public"),
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column isn't bound to a column of `Product`
   |
   = note: a table's columns take its own model's columns, as in `TextColumn::new(Post::title)` in a `Table<Post>`
   = note: an `ImageColumn` is a column once `alt(..)` describes its images or `decorative()` says they need no description
help: the trait `TableColumn<Product>` is not implemented for `ImageColumn<_, _, Undescribed>`
      but it is implemented for `ImageColumn<_, _, Described>`
```

</details>

The product's photo describes the product, so the column takes the product's alternative text:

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

A photo beside the product's name in the same row adds nothing a screen reader needs, so `decorative()` would suit it as well.

**Every icon button is named.** An action shown as its icon alone keeps its label as its accessible name and its tooltip, and an action's label can't be empty, so an icon button needs nothing more. A narrow table that shows its row actions as icons keeps them named the same way.

A [custom element](../extending/element-contract.md) of yours gets its field's label as the name of its control, through the element contract that every renderer follows.

## Focus

A keyboard user always knows where they are, and a page never traps them:

- **Skip to content.** The first Tab stop of every page is a link that moves the focus to the page's heading.
- **After a visit**, such as a click in the sidebar, the focus moves to the new page's heading and the page's title is announced. A visit that stays on its URL, such as a sort or a page of the list, leaves the focus where it was.
- **After a failed save**, the focus moves to the first field with an error, in the order of the page.
- **In a dialog**, a modal, a confirmation or a slide-over, the focus stays inside, and the page behind it is inert until it closes. The focus then returns to the control that opened it, or to the menu's trigger when the control was a menu item.
- **After a delete from the list**, the focus moves to the row that took the deleted row's place, or else to the last row, or else to the table's caption.
- **The focus ring** is a solid 2 px outline outside the control, at 3:1 against what is around it in both themes.

Every control is a target of at least 24 by 24 pixels, as WCAG 2.5.8 measures it, and 44 on a touch screen, without changing the layout. [Keyboard shortcuts](../reference/keyboard-shortcuts.md) lists the keys, and a switch in their sheet turns every single-key shortcut off, for users who dictate to the browser or press keys by accident (WCAG 2.1.4).

## Announcements

What changes without a page load is announced, so a screen reader user hears it as a sighted user sees it:

| Change | What is announced |
|---|---|
| A search, a filter, a tab or a page of a list | The result summary, such as "Showing 1 to 10 of 12 results", 500 ms after the records arrive, once however fast the user types |
| A toast | Its title and body, in a region named Notifications; a danger toast interrupts what the screen reader was saying |
| An optimistic change that the server refused, such as **Mark as shipped** on an order that shipped meanwhile | That the change was rolled back |
| An undo or a restore | Its result, unless a toast already says it |
| The browser going offline | The banner under the top bar |

A tab of a form whose fields hold errors is named with its count, such as "Shipping, 1 error", rather than its label and a number read as one word. A sortable column's header says how the list is sorted, and a table has a caption and a header for its actions' column, both hidden from sight and read by screen readers.

## Motion, zoom and direction

- **Reduced motion.** With `prefers-reduced-motion` set, menus and dialogs appear without sliding or zooming, the switch's thumb and the loading skeleton's pulse stop, and charts draw without animation.
- **Zoom and reflow.** The layout follows the room it has rather than the device, so a page zoomed to 400 % lays itself out as on a phone, with the navigation behind its button (see [Set the layout](layout.md)).
- **Language and direction.** `<html lang dir>` follows the request's locale, and a right-to-left language mirrors the layout (see [Translate a panel](languages.md)).

## Test your own parts

Halogen's tests cover its pages and components. A [custom page](custom-pages.md), a [custom component](../extending/custom-components.md) or a theme of yours changes what the user meets, so test it the way Halogen tests its own: in a browser, with axe. With Playwright and `@axe-core/playwright`, a test of Shop's own page reads:

```ts {title="e2e/accessibility.spec.ts"}
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

test('the packing slip page has no serious violations', async ({ page }) => {
    await page.goto('/admin/packing-slip');
    const results = await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
        .analyze();
    const serious = results.violations.filter((violation) =>
        ['serious', 'critical'].includes(violation.impact ?? ''),
    );
    expect(serious).toEqual([]);
});
```

[Test in a browser](../testing/browser-tests.md) sets up the server, the database and the login such a test needs. axe finds about half of what WCAG asks. Tab through the page, zoom it, and listen to it with a screen reader as well.

## Why it works this way

An accessibility audit finds a missing label after it ships. Halogen moves each requirement to the earliest point that can hold it:

- **A type, where the requirement is about the code's shape.** An image with neither a description nor the word that it needs none is a builder in another state, so the compiler catches it. A boot check could have read the schema instead, but the typestate fails earlier and needs no inspection, at the cost of one more type parameter.
- **The boot check, where it depends on a value.** A label is a string, so its emptiness is a value, and the boot check reads every label of every resource before the panel serves a page.
- **The renderer, for everything the user never declares.** Focus, announcements, contrast and target sizes are the same for every panel, so the renderer owns them and its tests gate them.

The limit is what none of these can judge: whether a label says what the field is for, or whether an image's description says what matters in it. Those stay yours.

## See also

- Reference: [`ImageColumn`](../tables/image-column.md)
- Reference: [The custom element contract](../extending/element-contract.md)
- How-to: [Test in a browser](../testing/browser-tests.md)
- Reference: [Keyboard shortcuts](../reference/keyboard-shortcuts.md)
