---
title: Save and share views
description: Store named list queries and column layouts, choose per-user defaults and share views through a resource policy.
type: how-to
related:
  - tables/tabs
  - tables/layout
  - tenancy
  - testing/tables
prerequisites:
  - tables
filament: Saved views
---

Let staff store frequently used list queries, restore a personal default and share useful views with their team.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Store the views

Generate a saved-view model and migration, then register the model with the panel. The model uses `#[halogen::saved_view(user = User)]`. Its storage includes owner, panel, resource, name, JSON state, sharing and default flags, and timestamps. Index panel, resource and user; the owner foreign key cascades on deletion. `halogen:doctor` reports missing storage.

```sh
laravel halogen:install --saved-views
```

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

## What a view keeps

A view stores search, column searches, filters, sort, group, tab and page size, together with column visibility, order, pins, widths and density. It omits the current page and cursor. Applying it writes query state into the URL.

Saving and applying both discard unavailable names. A saved view whose filters have all become unavailable still suppresses the table’s default filters.

## Save, rename and set a default

Inside **View**, **Views** lets users save, overwrite, rename, delete or share their own views. Owned views appear before colleagues’ shared views, alphabetically within each group. Each user has at most one default per list.

A bare-list visit applies that default before the browser’s remembered query. Navigation within the list preserves the chosen state, including an explicitly cleared search.

## Share views with the team

Allow sharing through the optional record-free `share_views` policy method. The user also needs `view_any`. Colleagues may apply shared views or copy them; only their owner may modify them. Attempts against another owner return `404`.

Tenant panels scope views by tenant key. Sharing stays within that tenant, and a changed tenant slug does not lose the views.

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

## Leave a list without views

Call `without_saved_views()` to remove the menu and make saved-view endpoints return `404`. `without_query_persistence()` separately prevents restoring the browser’s last query. Guest users have no saved-view menu.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table.without_saved_views().without_query_persistence()
# }
# fn main() {}
```

## The endpoints

Saved views use POST on `{panel}/{resource}/saved-views` to create, PATCH on its `/{id}` to update, and DELETE on that path to delete. Tenant paths include the tenant segment. Each request checks `view_any` and redirects to the list; mutations wait for other in-flight requests.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
