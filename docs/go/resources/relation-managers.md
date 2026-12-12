---
title: Manage related records
description: Define owner-scoped related tables, modal forms, relationship actions and manager tabs on resource pages.
type: how-to
related:
  - resources/record-pages
  - resources/nested-resources
  - actions/built-in-actions
  - testing/resources
prerequisites:
  - resources
filament: RelationManager
---

Place related records beneath their owner, with table controls and modal forms scoped to that relationship.

Register a resource for both the owner and the related model. The related resource's policy and scope remain the access boundary.

## Generate a related table

```shell
laravel make:halogen-relation-manager Customer Orders
```

```text
Relation manager created at `admin/customer_orders.go`.
Order has no name or title column to show its records by: name one with RecordTitleAttribute before adding an attach or an associate.
List it with `.RelationManagers(CustomerOrders())` on the customer resource, beside a resource of Order in the panel.
```

The generator reads the `Orders` field of the `Customer` struct in your `models` package and writes a manager with an empty form, a table of the related records' keys, and the rows' **Edit** and **Delete**, or for a `belongs_to_many` relation an **Attach** in its header and a **Detach** on each row. It generates a manager of a `has_many` or a `belongs_to_many` relation; `halogen.NewHasOneRelationManager` declares one of a `has_one`. `--dir` names the panel's package directory, `admin` by default.

## Declare and register the manager

A manager supplies its own form and table over the related model, and the owner's resource lists it with `RelationManagers`:

::include[../../../go/examples/shop/docs/resources/relation-managers/admin/customers.go#resources/relation-managers/3]{meta='title="admin/customers.go"'}

`halogen.NewRelationManager` takes the owner's relation field and names the panel's user type; Go infers the owner and related models from the field. The manager's label is the relation's name as a headline, **Orders**. On the edit page, its header creates an order and each row edits or deletes one. Creation supplies the owner's foreign key on the server.

The edit page's managers need the owner's `Update` ability, and the View page's its `View`. On the View page a manager only reads: its rows offer **View** alone, and its header and toolbar offer nothing. A manager whose related model has no resource in the panel stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource's orders relation manager: the panel has no resource of Order, whose policy and scope bound the manager's records: register one
```

## Choose actions

| Method | Takes | Default |
|---|---|---|
| `HeaderActions` | `...halogen.ActionItem` | Create. |
| `RecordActions` | `...halogen.ActionItem` | Edit and Delete, in a menu. |
| `ToolbarActions` | `...halogen.ActionItem` | None. |

Header actions can create, attach or associate. Rows can edit, view, delete, detach, dissociate or run your own record actions. Toolbars can run bulk actions, bulk detach and bulk dissociate among them. The boot refuses an attach or a detach on a relation without a join table, and an associate or a dissociate on a `belongs_to_many`, each with the action to use instead.

## Attach existing records

A `belongs_to_many` relation stores links in its join table. This supplier model declares the relation that the manager links through:

::include[../../../go/examples/shop/docs/resources/relation-managers/models/supplier.go#resources/relation-managers/4]{meta='title="models/supplier.go"'}

The suppliers' resource lists a manager of that relation, which attaches products from its header and detaches them from each row and from the toolbar:

::include[../../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/relation-managers/5]{meta='title="admin/suppliers.go"'}

Attach and detach need a `belongs_to_many` relation and the related resource's `Update` ability over each record. Detach deletes the link's row of the join table and keeps the record; bulk detach checks each selected record and confirms first.

| Picker method | Behaviour |
|---|---|
| `Preload` | Loads the first options when the modal opens. |
| `SearchColumns` | Searches the named columns as the user types, in place of the record title attribute. |
| `QueryFunc` | Narrows the choices inside the related resource's scope, for the user. |
| `AllowDuplicates` | Offers the records already linked, for a join table that holds a pair more than once. Attach alone takes it. |
| `SlideOver`, `ModalWidth` | Changes the modal's presentation. |

The picker offers the related resource's records that the owner has none of yet. Create takes no picker setter, and only Attach takes `AllowDuplicates`, so the compiler refuses either elsewhere.

## Associate through a foreign key

`action.NewAssociateAction` and `action.NewDissociateAction` set and clear the foreign key of a `has_many` or a `has_one` relation, such as the order's `customer_id`. Dissociation needs a foreign key that holds `NULL`, a pointer field, or the boot stops. Both operations require the related resource's `Update` ability over each record.

## Run application actions

An action over the related model runs in a manager as it does on its resource. List it in the manager's `RecordActions`, here Shop's `MarkAsShipped` beside **Edit** and **Delete**:

::include[../../../go/examples/shop/docs/resources/relation-managers/shipping/orders.go#resources/relation-managers/7]{meta='title="admin/customers.go"'}

A row's action runs on a record of the owner's relation. The action's `Authorize` and the related resource's `Update` ability must both allow it. A toolbar's bulk action runs on the selected records of the relation, within the related resource's scope. A run refreshes the manager's table.

## Arrange and count managers

One manager appears as a section; several become tabs, which the URL's `relation` query selects, such as `?relation=orders`. `halogen.NewRelationGroup` collects managers into one tab, one under the other. The resource's `CombineRelationManagersWithFormTabs` shows the record's form as the first of the tabs. `Eager` sends a manager's table with the page; a manager otherwise loads when its tab shows.

`BadgeFunc` shows a badge on the manager's tab, and `VisibleFunc` decides which owners show the manager:

::include[../../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/relation-managers/8]{meta='title="admin/customers.go"'}

The page loads the badges after it shows, so a badge that counts holds up no visit. A badge reads the owner's records itself, outside the related resource's scope, so scope its query as the resource does. Visibility runs as the page builds; a hidden manager's tab is absent, and its endpoints answer `404`.

## Choose declarations and placement

A manager's setters cover its label, icon, record title attribute, form, table, actions, badge, visibility and eager load. It takes its own rules (`RulesFunc`), mutations (`MutateBeforeFill`, `MutateBeforeCreate`, `MutateBeforeSave`), hooks (`BeforeCreate` to `AfterDelete`), lock (`FormLockedFunc`) and notifications (`CreatedNotificationFunc`, `SavedNotificationFunc`), and Create's `CreateFunc` replaces its create. The related resource's hooks don't run on a manager's writes, so an invariant that both keep is a hook of each. Its saves keep the related resource's version check. Infolists, query scopes, navigation and global search belong to the related resource.

## See also

- How-to: [Add a View page](view-page.md)
- How-to: [Write an action](../actions/write-an-action.md)
- Reference: [Relationship and aggregate columns](../tables/relationship-columns.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
