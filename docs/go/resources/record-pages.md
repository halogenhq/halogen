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

Give stock counts a page of their own under each product. The page shares the [resource's](index.md) breadcrumbs and navigation, and its own ability narrows the access further once the user opens the product.

## Register the destinations

Pass `RecordSubNavigation` a `panels.NewSubNavigation`, and add `StockPage()` after `View()` and `Edit()`. The file also defines the `StockLevel` data and the `Restock` ability. The page reads the current count and writes the submitted number of units.

::include[../../../go/examples/shop/docs/resources/record-pages/stock/products.go#resources/record-pages/1]{meta='title="admin/products.go"'}

`Restock` lets the whole team count stock. The resource above still takes `Update` for View, since its policy has no `View`. To admit staff who can't edit products, give the policy [a `View` of its own](view-page.md#separate-reading-from-editing) too.

| Registration | Access it needs |
|---|---|
| `View()` | The policy's `View` when it has one, `Update` otherwise |
| `Edit()` | The policy's `Update` |
| `Page(page)` | View access to the record and the page's `VisibleFor` |
| `Relation(manager)` | View access to the record, the manager's `VisibleFunc` and the related resource's `ViewAny` |
| `Resource(nested)` | View access to the record and the [nested resource](nested-resources.md)'s `ViewAny` |

Halogen leaves out the items that the user is denied. A direct visit checks [authorization](../concepts/authorization.md) too, and a denial is a `403`.

## Add a record form [#add-a-record-page]

`panels.NewRecordPage[D, M](title)` returns a `*halogen.RecordPage[D, M, models.User]`: a form over the data `D` for one record of the model `M`. The resource whose sub-navigation lists the page gives the user type, and finds the record in its query scope and tenant, so a key out of reach is a `404`. The page's functions receive the record as a typed `*M`, so a mismatch with the resource's model fails to compile.

| Setter | Responsibility |
|---|---|
| `Form(func(*D) *form.Form)` | The form and its layout, over a probe of `D` |
| `MountFunc(ctx, user, record)` | The starting data, or `nil` to start from the fields' defaults |
| `SubmitFunc(ctx, user, record, data)` | Write the validated values and return the toast, or `nil` for **Saved.** |
| `SubmitFor(func(*M) auth.Ability)` | Who saves, the policy's `Update` by default |
| `VisibleFor(func(*M) auth.Ability)` | Who opens the page, beside the record's View access |
| `HeadingFunc(user, record, data)` | The heading, the title unless set |

Without `SubmitFunc`, the page shows its form read-only and its save route answers `404`. A save that `SubmitFor` denies leaves the form read-only under the denial's reason. A save carries the record's version for [conflict resolution](stale-saves.md), and [live validation](../forms/validation.md#validate-a-field-as-the-user-leaves-it) sends a Precognition request that writes nothing.

The title gives the slug and the navigation label, and `Slug`, `NavigationLabel`, `NavigationIcon`, `MaxContentWidth` and `SubmitLabel` set others. The resource owns the page's registration and its navigation. A record page has no table, widgets, header actions, subheading or badge, which `RecordPage` has no setter for. Its form has no table and never sends its state, so the panel refuses to boot when the form holds a `Unique`, a server form action or an `AfterStateUpdated`, as [the resource boot errors](../reference/boot-resources.md#a-record-pages-form-that-sends-no-state) show.

### React to a save

A record page's save is its record's update, under the page's own rules rather than the edit page's.

| Concern | On a record page |
|---|---|
| Who saves | `SubmitFor`, here `Restock`, in place of the policy's `Update` |
| The resource's `BeforeSave` and `AfterSave` | They don't run, since they belong to the edit form |
| The event | One [`RecordUpdated`](../reference/events.md#write-events) once `SubmitFunc` succeeds, and no `PageSaved` |

The panel reads the record again after `SubmitFunc`. The event's changes hold the columns of the resource's form that the save changed, with a column that the model's JSON leaves out stored as `[redacted]`, as an edit page's save stores it. They also hold the page's own fields that the resource's form doesn't have, from what `MountFunc` gave to what `SubmitFunc` received, with a `Password` field redacted. Here `stock` is such a field, since the product form above has the name alone. A save that changes nothing dispatches none.

To act on every change to a product, whichever page made it, listen for `RecordUpdated`. In the [activity log](activity-log.md#authorize-record-history), the page's own fields show only to readers who may open the page on that product.

A record page has no `WithoutActivityLog`, since its saves are its record's updates. The resource's `WithoutActivityLog` leaves them out.

## Choose related records, check unique values and upload files

For a second task on a product, register `ShelfPage()` with `Page`. Its `Shelf` data holds the SKU, the category's key, an optional PDF's path and the `Category` relationship that the select reads. The page loads the three values from the product and updates them together.

::include[../../../go/examples/shop/docs/resources/record-pages/shelf/shelf.go#resources/record-pages/2]{meta='title="admin/shelf.go"'}

The [select](../forms/select.md)'s `Relationship` asks `GET /admin/products/{product}/shelf/fields/category_id/options`. Search sends `?search=` and [dependent options](../forms/dependent-options.md) send `?parent=`. The categories resource gives the scope and checks `ViewAny`, and the user picks an offered category or keeps the current one. Without a categories resource on the panel, or for a user whom its `ViewAny` denies, the route answers `403`.

The page loads with the current category's name, unless the categories' `ViewAny` denies the user. The options route checks the page's abilities and its save's. A hidden or locked field is a `403`, as is any field of a page that the user may only read, and an unknown field is a `404`. The SKU's [`UniqueIn`](../forms/validation-rules.md#database-checks) names the products' column, ignores this product and keeps to the tenant's products when a resource that tenants own keeps them.

The [upload](../forms/file-upload.md) goes to `POST /admin/uploads` with the page's path, such as `products/aria-headphones/shelf`, in `page`. The token belongs to that page and field, and the save keeps the file in `manuals` on the public disk.

## Give related records a page [#show-a-manager-on-its-own-page]

Build `OrdersManager` with `panels.NewRelationManager` over the customer's `Orders`. `Relation(OrdersManager())` puts its table and actions at the `orders` segment, beside the customer's View and Edit.

::include[../../../go/examples/shop/docs/resources/record-pages/relation/customers.go#resources/record-pages/4]{meta='title="admin/customers.go"'}

On a relation page, a write needs View access to the customer and the related resource's ability for the operation. In the resource's `RelationManagers`, on the edit page, it needs the customer's `Update`. Give each manager one place. The manager's `VisibleFunc` hides its item, and its page and endpoints answer `404` for a customer that it rejects.

## Position shared navigation

Put the panel's sub-navigation above the content with `SubNavigationPosition`.

::include[../../../go/examples/shop/docs/resources/record-pages/position/panel.go#resources/record-pages/5]{meta='title="admin/panel.go"'}

`schema.SubNavigationPositionStart` is the default, and `SubNavigationPositionEnd` places it after the content. The positions apply to [clusters](../panels/clusters.md) too. The breadcrumbs keep the resource and the record.

## Check routes and access

The panel refuses to boot with an item listed twice, a record page whose slug is one of a record's [own segments](labels-and-urls.md#avoid-the-panels-own-paths), such as `edit`, and a nested resource that doesn't nest under the record's:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its sub-navigation lists stock twice
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its record page "Stock" has the slug edit, which a record's own path takes: give it another with Slug
```

Test a record out of scope apart from one in scope whose page's `VisibleFor` denies the user.

## See also

- How-to: [Link to pages and actions](linking.md)
- How-to: [Build a page from fields, tables and widgets](../pages/schema-pages.md)
- How-to: [Keep an activity log](activity-log.md)
- Reference: [Validation rules](../forms/validation-rules.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
