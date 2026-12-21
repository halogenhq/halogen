---
title: Add pages under a record
description: Add record forms and relation pages to a record's sub-navigation, with scoped records, related selects, uploads and separate submit authorization.
type: how-to
related:
  - resources/relation-managers
  - resources/nested-resources
  - panels/pages
  - testing/resources
prerequisites:
  - resources
filament: Record sub-navigation
---

Give stock counts a page of their own under each product. The page shares the [resource's](index.md) breadcrumbs and the record's sub-navigation, and its own policy decides who opens it on each product.

## Register the destinations

In `record_sub_navigation`, list `StockPage` after View and Edit. The same file defines the page's `StockLevel` input and `StockPolicy::restock`. The page reads the product's stock and writes the number of units that the user submits.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/1]{meta='title="src/admin/resources/products.rs"'}

`ProductPolicy::view` lets the whole team read a product, and `StockPolicy::restock` lets them open the Stock page and save it, while only an admin edits the catalog. A policy without a `view` takes `update` for View, which would keep staff who can't edit products out of every page under the record. [Separate reading from editing](view-page.md#separate-reading-from-editing) shows the `view` method.

| Registration | Access it needs |
|---|---|
| `view()` | The resource's `view` when it has one, `update` otherwise |
| `edit()` | The resource's `update` |
| `page::<P>()` | View access to the record and the page's policy |
| `relation::<M>()` | View access to the record and the related resource's `view_any` |
| `resource::<N>()` | View access to the record and the [nested resource](nested-resources.md)'s `view_any` |

The sub-navigation leaves out the items that the user is denied. A direct visit checks [authorization](../../users-and-access/authorization.md#policies-and-scopes) too, and a denial is a `403`. The compiler checks that each page and nested resource belongs to this resource: a page of a product can't be listed under a customer.

## Add a record form [#add-a-record-page]

`#[halogen::page(resource = ProductResource)]` goes on the page's `impl halogen::RecordPage`. The resource gives the user type and finds the record in its query scope and tenant, and a key out of reach is a `404`. Each method of the `impl` is a hook of the `RecordPage` trait, so a misspelt one fails to compile.

| Method | Responsibility |
|---|---|
| `components(Form<Data>)` | The form and its layout, required |
| `mount(user, record)` | `async`, the form's starting data, required |
| `submit(user, record, data)` | `async`, write the validated values and return an `ActionResult` |
| `authorize_submit(user, record)` | `async`, the save's `Access`, the resource's `update` by default |
| `heading(user, record, data)` | The heading, the title by default |

Without `submit`, the page shows its form read-only and its save route answers `404`. A save that `authorize_submit` denies leaves the form read-only under the denial's reason. A save carries the record's version for [conflict resolution](stale-saves.md), and the record's row stays locked from the check to the write. [Live validation](../../forms/validation.md#validate-a-field-as-the-user-leaves-it) sends a Precognition request that writes nothing.

The page's arguments are `policy`, which decides who opens it, the resource's `view` by default, and `slug`, `title`, `navigation_label`, `navigation_icon` and `max_content_width`. The title defaults to the type's name without `Page`, `Shelf` for `ShelfPage` below, and the slug to its kebab case, `shelf`. The resource owns the page's registration and its navigation, so a record page takes none of the sidebar's arguments. It has no table, widgets, header actions, subheading or badge, which `RecordPage` has no hook for. Its form sends no state, so the boot check refuses its `after_state_updated`, a step's `after_validation` and a server form action, as [the resource boot errors](../reference/boot-resources.md#a-record-pages-form-that-sends-no-state) show.

### React to a save

A record page's save is its record's update, under the page's own rules rather than the Edit page's.

| Concern | On a record page |
|---|---|
| Who saves | `authorize_submit`, here `StockPolicy::restock`, in place of the resource's `update` |
| The resource's `before_save` and `after_save` | They don't run, since they belong to the Edit form |
| The event | One [`RecordUpdated`](../reference/events.md#write-events) once `submit` succeeds, and no `PageSaved` |

The panel reads the record again after `submit`. The event's changes hold the columns of the resource's form that the save changed, masked as an Edit page's save masks them. They also hold the page's own fields that the resource's form doesn't have, from what `mount` gave to what `submit` received, with a `password` field masked. Here `stock` is such a field, since the product form above has the name alone. A save that changes nothing dispatches no event.

To act on every change to a product, whichever page made it, listen for `RecordUpdated`. In the [activity log](activity-log.md#authorize-record-history), the page's own fields show only to readers who may open the page on that product.

`#[halogen::page(.., without_activity_log)]` on a record page fails to compile, since its saves are its record's updates. The resource's `without_activity_log` leaves them out.

## Choose related records, check unique values and upload files

For a second task on a product, register `ShelfPage` with `page::<ShelfPage>()`. Its `Shelf` input holds the SKU, the category's key and an optional PDF's path. The page loads all three from the product and updates them together.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/2]{meta='title="src/admin/pages/shelf.rs"'}

The [relationship select](../../forms/relationship-select.md) asks `GET /admin/products/{product}/shelf/fields/category_id/options`. A search sends `?search=` and [dependent options](../../forms/expressions.md#dependent-options) send `?parent=`. The categories' resource gives the scope and checks `view_any`, and the user picks an offered category or keeps the current one.

The options route checks the page's `policy` and its `authorize_submit`, so a user whom `authorize_submit` denies gets a `403`. A hidden or locked field is a `403` too, and an unknown field a `404`. The SKU's [`unique_in(Product::sku)`](../../forms/validation.md#database-checks) names the products' column, ignores this product and keeps to the tenant's products.

The [upload](../../forms/file-upload.md) goes to `POST /admin/uploads` with the page's path, such as `products/aria-headphones/shelf`, in `page`. The upload's token belongs to that page and field, under the same checks. A save that succeeds keeps the file in `manuals` on the public disk, and one that fails discards it.

The boot check names the fields that a page can't serve:

```text
ProductResource's record page `shelf` can't show `sku`: a `unique` rule needs a table: name the column it checks with `unique_in`
ProductResource's record page `shelf` can't show `category_id`: a page serves no option form: create and edit the record on its resource's pages
the `products` resource's record page `shelf`'s `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers
```

A page's input has no table, so a uniqueness rule takes `unique_in`. Create and edit the related records on their resource's pages, and register that resource on the panel.

## Give related records a page [#show-a-manager-on-its-own-page]

Bring `OrdersRelationManager` into the customer resource's module. `relation::<OrdersRelationManager>()` puts its table and actions at the `orders` segment, beside the customer's View and Edit.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/4]{meta='title="src/admin/resources/customers.rs"'}

On a relation page, a write needs View access to the customer and the related resource's ability for the operation. On a tab of the Edit page, it needs the customer's `update`. Give each manager one place. A manager with `is_visible` stays a tab of `relation_managers`, since the boot check refuses it [as a page](../reference/boot-resources.md#a-conditional-relation-manager-used-as-a-page).

## Position shared navigation

With `User` and `AdminPolicy` in scope, put the panel's sub-navigation above the content with `sub_navigation_position`.

::include[../../../rust/examples/shop/docs/resources-structure/src/record_pages.rs#resources/record-pages/5]{meta='title="src/admin/mod.rs"'}

`SubNavigationPosition::Start` is the default, and `End` places the sub-navigation after the content. The positions apply to [clusters](../../panels/navigation.md#clusters) too. The breadcrumbs keep the resource and the record.

## Check routes and access

The boot check refuses a page listed twice and a record page whose slug is one of a record's [own segments](labels-and-urls.md#avoid-the-panels-own-paths), such as `edit`:

```text
OrderResource's sub-navigation lists `edit` twice
```

Test a record out of scope apart from one in scope whose page policy denies the user: the first is a `404`, the second a `403`.

## See also

- How-to: [Link to pages and actions](linking.md)
- How-to: [Build a page from fields, tables and widgets](../../panels/pages.md#schema-pages)
- How-to: [Keep an activity log](activity-log.md)
- Reference: [Validation rules](../../forms/validation.md#validation-rules)
- Testing: [Test resource pages and writes](../testing/resources.md)
