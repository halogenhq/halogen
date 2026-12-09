---
title: Save and share views
description: Store named list queries and column layouts, choose per-user defaults and share views through a resource policy.
type: how-to
related:
  - tables/tabs
  - tables/layout
  - panels/tenancy
  - testing/tables
prerequisites:
  - tables
filament: Saved views
---

Let staff save frequently used list queries and let authorized users share views with their team.

Before you start: register a panel resource as described in [Tables](index.md).

## Store the views

Generate the application's saved-view model and migration:

```sh
laravel halogen:install --saved-views
```

The model implements the store through `#[halogen::saved_view(user = User)]`:

```rust,standalone_crate {title="src/models/saved_view.rs"}
# use app::*;
use halogen::schema::props::TableState;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A list's state that a user keeps under a name, which the list's Views menu applies.
#[model(table = "saved_views")]
#[halogen::saved_view(user = User)]
pub struct SavedView {
    pub id: Ulid,
    pub user_id: i64,
    pub panel: String,
    pub resource: String,
    pub name: String,
    pub state: Json<TableState>,
    pub shared: bool,
    pub is_default: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
# fn main() {}
```

The migration stores the ULID, owner, panel, resource slug, name, JSON state, sharing flag, default flag and timestamps. Its owner foreign key cascades on deletion, and an index covers panel, resource and user. Register the model on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use laravel::model::model;
# #[model(table = "saved_views")]
# #[halogen::saved_view(user = User)]
# pub struct SavedView {
#     pub id: laravel::str::Ulid,
#     pub user_id: i64,
#     pub panel: String,
#     pub resource: String,
#     pub name: String,
#     pub state: laravel::db::Json<halogen::schema::props::TableState>,
#     pub shared: bool,
#     pub is_default: bool,
#     pub created_at: laravel::time::Timestamp,
#     pub updated_at: laravel::time::Timestamp,
# }
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).saved_views::<SavedView>()
}
# fn main() {}
```

Each resource list gets **Views** inside **View**. [`halogen:doctor`](../production/doctor.md) reports a missing storage table.

## What a view keeps

Views preserve search, column searches, filters, sort, group, tab and page size. They omit the current page and cursor. They also store the [column layout](layout.md#let-users-arrange-their-columns): visibility, order, pins, widths and density.

Applying a view writes its query into the URL. The table validates state both when saving and applying it, discarding unavailable filters, columns, sorts, groups and tabs. Even if all saved filter names are unavailable, applying that view suppresses the table's default filters.

## Save, rename and set a default

Users can save the current state, overwrite one of their views, rename or delete it, change its sharing, and choose a default. The menu lists owned views first, then colleagues' shared views, alphabetically within each group. It marks the active query.

Each user has at most one default per list. A visit to the bare list from navigation, the command palette or a bookmark applies that default before the browser's remembered query. Visits made within the list retain the query the user chose, including a cleared search.

## Share views with the team

Add the optional `share_views` policy method to allow sharing. A user needs both `view_any` and `share_views`:

```rust,standalone_crate {title="src/models/order.rs"}
# use app::*;
use laravel::auth::policy;

use crate::models::User;

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    /// Admins share their views of the orders with the team.
    pub fn share_views(user: &User) -> bool {
        user.is_admin()
    }
}
# fn main() {}
```

Colleagues can apply shared views or save their own copies. Only the owner can modify a view; attempts to modify another user's view return `404`.

In a panel with [tenants](../panels/tenancy.md), views belong to the tenant key and are shared only within that tenant. Changing a tenant's slug preserves its views.

## Leave a list without views

Disable saved views and browser query persistence separately in the resource's `table`:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table.without_saved_views().without_query_persistence()
# }
# fn main() {}
```

`without_saved_views()` removes the menu and makes its endpoints return `404`. `without_query_persistence()` prevents the browser from restoring the last query. Guest users have no saved-view menu.

## The endpoints

| Request | Does |
|---|---|
| `POST {panel}/{resource}/saved-views` | Saves a view |
| `PATCH {panel}/{resource}/saved-views/{id}` | Renames it, saves the list into it, shares it or makes it the default |
| `DELETE {panel}/{resource}/saved-views/{id}` | Deletes it |

Tenant panels place these routes under the tenant path. Each request checks `view_any` and redirects to the list. Mutations wait for other requests in flight before submitting. [Test tables](../testing/tables.md) demonstrates saving, updating and applying a view.

## See also

- Guide: [Lay out a table on every screen](layout.md)
- Guide: [Add tabs to a list](tabs.md)
- Guide: [Multi-tenancy](../panels/tenancy.md)
- Testing: [Test tables](../testing/tables.md)
