---
title: Add pages under a record
description: Add record forms and relation pages to a record's sub-navigation, with scoped records, related selects, uploads and separate submit authorization.
type: how-to
related:
  - resources/relation-managers
  - resources/nested-resources
  - pages/schema-pages
  - testing/resources
prerequisites:
  - resources
filament: Record sub-navigation
---

Give stock counts their own page under each product. The page shares the [resource's](index.md) breadcrumbs and navigation. Its policy can narrow access further once the user can open the product.

## Register the destinations

In `record_sub_navigation`, add `StockPage` after View and Edit. This file also defines the `StockLevel` input and `StockPolicy::restock`. The page reads the current count and writes the submitted number of units.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/1]{meta='title="src/admin/resources/products.rs"'}

The page policy allows the team to count stock. The resource above still uses `update` for View. To admit staff who can't edit products, enable [separate View access](view-page.md#separate-reading-from-editing) on the resource too.

| Registration | Required access |
|---|---|
| `view()` | Resource `view` when enabled, otherwise `update` |
| `edit()` | Resource `update` |
| `page::<P>()` | Record View access and the page policy |
| `relation::<M>()` | Record View access and related `view_any` |
| `resource::<N>()` | Record View access and nested `view_any` |

Halogen omits denied items. A direct visit still checks [authorization](../concepts/authorization.md) and returns `403` on denial.

## Add a record form [#add-a-record-page]

Declare `#[halogen::page(resource = ProductResource, record)]`. The resource supplies the user type and finds the record within its query scope and tenant. An inaccessible key returns `404`.

| Method | Responsibility |
|---|---|
| `components(Form<Data>)` | Define the required form and layout |
| `mount(user, record)` | Supply initial data |
| `submit(user, record, data)` | Write typed values and return an `ActionResult` |
| `authorize_submit(user, record)` | Decide who can save. Defaults to the resource's `update`. |
| `title(user, record, data)` | Compute a heading |

Omit `submit` for a read-only page whose save route returns `404`. A submit denial leaves the form read-only with the reason. Saves carry a version for [conflict resolution](stale-saves.md). [Live validation](../forms/validation.md#validate-a-field-as-the-user-leaves-it) sends a Precognition request without writing.

Set the policy, slug, title, navigation label, icon and content width on the page. The resource owns registration and navigation grouping. Record pages omit tables, widgets, header actions, subheadings and badges. Boot rejects live fields and server form actions.

## Choose related records, check unique values and upload files

For a second product task, register `ShelfPage` with `page::<ShelfPage>()`. Its `Shelf` input holds the SKU, category key and optional PDF path. The page loads all three from the product and updates them together.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/2]{meta='title="src/admin/pages/shelf.rs"'}

The [relationship select](../forms/relationship-select.md) requests `GET /admin/products/{product}/shelf/fields/category_id/options`. Search uses `?search=` and [dependent options](../forms/dependent-options.md) use `?parent=`. The category resource supplies the scope and checks `view_any`. Users can choose an offered category or keep the existing one.

The options route checks the page and submit abilities. Hidden or locked fields return `403`. An unknown field returns `404`. The SKU check uses `unique_in(Product::sku)` to ignore this product and respect tenant ownership.

The [upload](../forms/file-upload.md) goes to `POST /admin/uploads` with a page path such as `products/aria-headphones/shelf`. The token belongs to that page and field. A successful submission keeps the file in `manuals` on the public disk. A failed submission discards it.

Boot identifies fields it can't serve.

```text
ProductResource's record page `shelf` can't show `sku`: a `unique` rule needs a table: name the column it checks with `unique_in`
ProductResource's record page `shelf` can't show `category_id`: a page serves no option form: create and edit the record on its resource's pages
the `products` resource's record page `shelf`'s `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers
```

Use `unique_in` for an input with no table. Create or edit options on the related resource and register that resource on the panel.

## Give related records a page [#show-a-manager-on-its-own-page]

Bring `OrdersRelationManager` into the customer resource module. Use `relation::<OrdersRelationManager>()` to put its table and actions at the `orders` segment.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/4]{meta='title="src/admin/resources/customers.rs"'}

On a relation page, writes require View access to the customer and the related operation's ability. On an Edit tab, they require customer update access. Choose one placement per manager. Only tabs use `is_visible`.

## Position shared navigation

With `User` and `AdminPolicy` in scope, set the panel's sub-navigation above the content.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/5]{meta='title="src/admin/mod.rs"'}

Start, end and top positions apply to clusters too. Breadcrumbs retain the resource and record.

## Check routes and access

Boot rejects duplicate registrations and [reserved slugs](labels-and-urls.md#avoid-the-panels-own-paths). Test an out-of-scope record separately from an in-scope record whose page policy denies the user.

## See also

- How-to: [Link to pages and actions](linking.md)
- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- Reference: [Validation rules](../forms/validation-rules.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
