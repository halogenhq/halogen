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

Give stock counts a page of their own under each product. The page shares the [resource's](index.md) breadcrumbs and navigation, and its policy narrows the access further once the user opens the product.

## Register the destinations

In `record_sub_navigation`, add `StockPage` after View and Edit. The file also defines the `StockLevel` input and `StockPolicy::restock`. The page reads the current count and writes the submitted number of units.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/1]{meta='title="src/admin/resources/products.rs"'}

The page's policy lets the team count stock. The resource above still takes `update` for View. To admit staff who can't edit products, give the resource [an ability of its own for View](view-page.md#separate-reading-from-editing) too.

| Registration | Access it needs |
|---|---|
| `view()` | The resource's `view` when it has one, `update` otherwise |
| `edit()` | The resource's `update` |
| `page::<P>()` | View access to the record and the page's policy |
| `relation::<M>()` | View access to the record and the related `view_any` |
| `resource::<N>()` | View access to the record and the nested `view_any` |

Halogen leaves out the items that the user is denied. A direct visit checks [authorization](../concepts/authorization.md) too, and a denial is a `403`.

## Add a record form [#add-a-record-page]

`#[halogen::page(resource = ProductResource)]` goes on the page's `impl halogen::RecordPage`. The resource gives the user type and finds the record in its query scope and tenant, and a key out of reach is a `404`. Each method of the `impl` is a hook of the `RecordPage` trait, so a misspelt one fails to compile.

| Method | Responsibility |
|---|---|
| `components(Form<Data>)` | The form and its layout, required |
| `mount(user, record)` | `async`, the starting data, required |
| `submit(user, record, data)` | `async`, write the typed values and return an `ActionResult` |
| `authorize_submit(user, record)` | `async`, the save's `Access`, the resource's `update` by default |
| `heading(user, record, data)` | The heading |

Without `submit`, the page is read-only and its save route a `404`. A submit that `authorize_submit` denies leaves the form read-only under the reason. A save carries the record's version for [conflict resolution](stale-saves.md), and [live validation](../forms/validation.md#validate-a-field-as-the-user-leaves-it) sends a Precognition request that writes nothing.

The policy, the slug, the title, the navigation label, the icon and the content width are the page's arguments. The resource owns its registration and its navigation. A record page has no table, widgets, header actions, subheading or badge, which `RecordPage` has no hook for, and the boot check refuses live fields and server form actions.

### React to a save

A record page's save is its record's update, under the page's own rules rather than the Edit page's.

| Concern | On a record page |
|---|---|
| Who saves | `authorize_submit`, here `StockPolicy::restock`, in place of the resource's `update` |
| The resource's `before_save` and `after_save` | They don't run, since they belong to the Edit form |
| The event | One [`RecordUpdated`](../reference/events.md#write-events) once `submit` succeeds, and no `PageSaved` |

The panel reads the record again after `submit`. The event's changes hold the columns of the resource's form that the save changed, masked as an Edit page's save masks them. They also hold the page's own fields that the resource's form doesn't have, from what `mount` gave to what `submit` received, with a `password` field masked. Here `stock` is such a field, since the product form above has the name alone. A save that changes nothing dispatches none.

To act on every change to a product, whichever page made it, listen for `RecordUpdated`. In the [activity log](activity-log.md#authorize-record-history), the page's own fields show only to readers who may open the page on that product.

`#[halogen::page(.., without_activity_log)]` on a record page fails to compile, since its saves are its record's updates. The resource's `without_activity_log` leaves them out.

## Choose related records, check unique values and upload files

For a second task on a product, register `ShelfPage` with `page::<ShelfPage>()`. Its `Shelf` input holds the SKU, the category's key and an optional PDF's path. The page loads all three from the product and updates them together.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/2]{meta='title="src/admin/pages/shelf.rs"'}

The [relationship select](../forms/relationship-select.md) asks `GET /admin/products/{product}/shelf/fields/category_id/options`. Search sends `?search=` and [dependent options](../forms/dependent-options.md) send `?parent=`. The category resource gives the scope and checks `view_any`, and the user picks an offered category or keeps the current one.

The options route checks the page's abilities and its submit's. A hidden or locked field is a `403`, and an unknown field a `404`. The SKU's check, `unique_in(Product::sku)`, ignores this product and keeps to the tenant's.

The [upload](../forms/file-upload.md) goes to `POST /admin/uploads` with the page's path, such as `products/aria-headphones/shelf`. The token belongs to that page and field. A submit that succeeds keeps the file in `manuals` on the public disk, and one that fails discards it.

The boot check names the fields it can't serve.

```text
ProductResource's record page `shelf` can't show `sku`: a `unique` rule needs a table: name the column it checks with `unique_in`
ProductResource's record page `shelf` can't show `category_id`: a page serves no option form: create and edit the record on its resource's pages
the `products` resource's record page `shelf`'s `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers
```

An input without a table takes `unique_in`. Create and edit options on the related resource, and register that resource on the panel.

## Give related records a page [#show-a-manager-on-its-own-page]

Bring `OrdersRelationManager` into the customer resource's module. `relation::<OrdersRelationManager>()` puts its table and actions at the `orders` segment.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/4]{meta='title="src/admin/resources/customers.rs"'}

On a relation page, a write needs View access to the customer and the related operation's ability. On an Edit tab, it needs the customer's `update`. Give each manager one place. Only a tab reads `is_visible`.

## Position shared navigation

With `User` and `AdminPolicy` in scope, put the panel's sub-navigation above the content.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/5]{meta='title="src/admin/mod.rs"'}

The start, end and top positions apply to clusters too. The breadcrumbs keep the resource and the record.

## Check routes and access

The boot check refuses a registration made twice and a [reserved slug](labels-and-urls.md#avoid-the-panels-own-paths). Test a record out of scope apart from one in scope whose page policy denies the user.

## See also

- How-to: [Link to pages and actions](linking.md)
- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- How-to: [Keep an activity log](activity-log.md)
- Reference: [Validation rules](../forms/validation-rules.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
