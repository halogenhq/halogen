---
title: Keep an activity log
description: Record panel writes, actions and security events, then show authorized field changes in record timelines and a searchable Activity page.
type: how-to
related:
  - concepts/writes
  - resources/view-page
  - users-and-access/policies
  - concepts/security
prerequisites:
  - concepts/writes
---

Keep a record of who changed the shop's data, and through what, and show each reader only the history they may see.

Read [The life of a write](../concepts/writes.md) before you attach the log. A resource's [View page](view-page.md) shows a record's timeline.

## Define log storage

`halogen:install --activity-log` writes the model and its migration. The storage attribute checks the model's columns and the user's key type at compilation:

```rust,standalone_crate {title="src/models/activity_entry.rs"}
# use app::*;
use halogen::events::{FieldChange, Origin};
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// An entry of the shop's activity log: who did what to which record, and what changed.
#[model(table = "activity_log")]
#[halogen::activity_log(user = User)]
pub struct ActivityEntry {
    pub id: Ulid,
    pub user_id: Option<i64>,
    pub panel: String,
    pub resource: Option<String>,
    pub record_key: Option<String>,
    pub event: String,
    pub batch: Option<String>,
    pub tenant: Option<String>,
    pub origin: Option<Json<Origin>>,
    pub changes: Json<Vec<FieldChange>>,
    pub created_at: Timestamp,
}
# fn main() {}
```

An entry stores its actor, panel, resource slug, primary key, event, bulk batch, tenant, origin, changes and time. The migration indexes record timelines, actors and batches. A deleted actor leaves a null user reference. The `origin` column is a nullable JSON column, empty for the panel's own pages.

## Register storage and access

Turn on the store, the optional Activity page and a retention:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;
use laravel::auth::policy;
use laravel::time::ToSpan;

use crate::models::{ActivityEntry, User};
use crate::policies::AdminPolicy;

pub struct ActivityPolicy;

#[policy]
impl ActivityPolicy {
    pub fn view_activity(user: &User) -> bool {
        user.is_admin()
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .activity_log::<ActivityEntry>()
        .activity_log_page(ActivityPolicy::view_activity)
        .activity_log_retention(1.year())
}
# fn main() {}
```

The page and the retention need a store, so call `activity_log` first; `halogen:doctor` reports a missing table. Panels at different paths can share one table, since every read selects its panel's path.

## Understand recorded events

Creates, updates that change something and deletes record their kind of write. Actions record their action's ID, and a bulk action writes one entry for each record it reached, all sharing a batch. An update that changes nothing writes no entry. Changes cover the form's columns, with secret and unserializable values redacted.

An entry is written inside the resource's transaction, so a rollback takes the data and its entry back together. Without a resource transaction, the entry follows the write when its event is dispatched. The security events that have an actor are recorded too: login, logout, password reset, authorization denial, export download and import start. A failed login has no actor and goes to the security log alone.

Each entry keeps the [origin](../reference/events.md#write-events) of its write. A write through an AI client of the [MCP server](../integrations/mcp-server.md) reads "Minh Nguyen via Claude" in the timeline and on the Activity page, one through the [HTTP API](../integrations/http-api.md) "via the API", and one by the panel's [assistant](../integrations/assistant.md) "via the assistant". The pages show the client's name and never its token.

`without_activity_log` leaves a resource's writes, exports, imports and timeline out. Writes of your own code outside the panel's routes dispatch no panel events, so they write no entry unless you record one.

## Authorize record history

A timeline loads its first 20 entries once it scrolls into view, and more as the reader scrolls. The resource policy's optional `view_activity` ability decides who reads it, and `view` stands in when the policy has none:

```rust,standalone_crate {title="src/models/order.rs"}
# use app::*;
use laravel::auth::policy;

use crate::models::{Order, User};

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    /// The staff ship orders; only admins read who changed a total.
    pub fn view_activity(user: &User, _order: &Order) -> bool {
        user.is_admin()
    }
}
# fn main() {}
```

Each read narrows an entry's changes to the fields the reader may see then, including restrictions added after the entry was stored. A hidden field shows none of its past values. A secret change reads **changed**, and long content folds behind **Show the change**. A reader who may open the Activity page also gets a link from the timeline to the record's entries there.

## Expose the Activity page

The page's ability decides its navigation item and its route. A resource's entries also need the reader's list access, the record's view and its scope. Filters offer actors, resources, events and dates, and the search finds a record's entries by its primary key. A page holds 25 entries by default, with 50 and 100 to choose from and no total count.

The page's item follows the panel's other items, in the group without a label. Place it in a group of yours with `NavigationItem::activity`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{NavigationItem, Panel};
use halogen_react::React;
# use laravel::auth::policy;

use crate::admin::Department;
use crate::models::{ActivityEntry, User};
use crate::policies::AdminPolicy;
# pub struct ActivityPolicy;
# #[policy]
# impl ActivityPolicy {
#     pub fn view_activity(user: &User) -> bool {
#         user.is_admin()
#     }
# }

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .activity_log::<ActivityEntry>()
        .activity_log_page(ActivityPolicy::view_activity)
        .navigation_item(NavigationItem::activity().group(Department::Sales).sort(3))
}
# fn main() {}
```

The item keeps the page's label, icon and ability unless it sets its own icon, group or sort, and it takes the place of the item that the panel adds. The panel fails to boot when the item has no page to lead to, or when another item leads there too:

```text
the navigation item `NavigationItem::activity()` leads to the Activity page, which the panel doesn't have: open it with `activity_log_page`
two navigation items lead to the Activity page: keep one
```

The page reads entries in chunks and checks each record. A deep page reads the entries before it, so a page number isn't an offset of constant cost. Anyone the page's ability allows sees the security entries that have no record, so keep that ability as narrow as those entries need.

## Link to one member's entries

`ActivityUrl` builds the page's URL with its filters set, such as the entries of one staff member:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::activity_log::ActivityUrl;
use halogen::{Icon, NavigationItem, Panel};
use halogen_react::React;
# use laravel::auth::policy;

use crate::models::{ActivityEntry, User};
use crate::policies::AdminPolicy;
# pub struct ActivityPolicy;
# #[policy]
# impl ActivityPolicy {
#     pub fn view_activity(user: &User) -> bool {
#         user.is_admin()
#     }
# }

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .activity_log::<ActivityEntry>()
        .activity_log_page(ActivityPolicy::view_activity)
        .navigation_item(
            NavigationItem::new("My changes")
                .url_with(|user: &User| ActivityUrl::new().actor(user).url())
                .icon(Icon::ScrollText)
                .visible_for(ActivityPolicy::view_activity),
        )
}
# fn main() {}
```

`actor` presets the page's Actor filter, and each call adds a user. `url` gives the page's absolute URL under the request's tenant, and `url_in::<W>()` the URL in the panel `W`; both fail when the panel has no Activity page. Show the link only to the users whom the page's ability allows, since the page answers anyone else with `403`. A record page links to a member's entries the same way, from a [URL action](../actions/url-actions.md) whose closure receives the member.

## Record background work

Write an entry for work outside the panel's writes with `ActivityLogStore::record`:

```rust,standalone_crate {title="src/jobs/request_product_index.rs"}
# use app::*;
use halogen::activity_log::{ActivityLogStore, NewActivity};
use halogen::events::{ACTOR, Origin, PANEL};
use halogen::json::Value;
use laravel::queue::{Queueable, job};

use crate::models::ActivityEntry;

/// Records that the storefront search index needs this product.
#[derive(Queueable)]
pub struct RequestProductIndex {
    pub product_id: i64,
}

#[job]
impl RequestProductIndex {
    async fn handle(self) -> laravel::Result<()> {
        ActivityEntry::record(NewActivity {
            user: laravel::context::get_hidden::<Value>(ACTOR).unwrap_or_default(),
            origin: Origin::current(),
            panel: laravel::context::get_hidden::<String>(PANEL).unwrap_or_default(),
            resource: Some("products".to_owned()),
            record_key: Some(self.product_id.to_string()),
            event: "index_requested".to_owned(),
            batch: None,
            tenant: None,
            changes: Vec::new(),
        })
        .await
    }
}
# fn main() {}
```

A job that a request dispatches inherits the request's hidden actor, panel and origin, so its entry names the same user and client as the save that queued it. Set the tenant's key too when the work belongs to a tenant. A record that still exists is checked through the current scope and policy, while a deleted record's history relies on its stored tenant key to stay under its tenant.

## Prune and verify history

Without a retention, entries stay. A positive retention span deletes the older ones, and an invalid span panics. Schedule the pruning:

```rust,standalone_crate {title="src/schedule.rs"}
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

A pruning failure is reported while the file cleanup goes on, and the command exits with a failure. Assert the stored event, actor, origin and changes with the test kit:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::events::Origin;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_new_country_is_in_the_orders_history(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    let input = FormData::new().set(Order::shipping_country, "Canada");
    app.halogen()
        .update::<OrderResource>(&order.number, input)
        .acting_as(&staff)
        .await
        .assert_redirect();
    app.halogen()
        .assert_activity_logged::<OrderResource>(&order.id, |entry| {
            entry.event == ActivityEvent::Updated
                && entry.origin == Origin::Panel
                && entry.changed("shipping_country")
                && entry.actor.as_ref().is_some_and(|actor| actor.id == staff.id)
        })
        .await;
    Ok(())
}
```

These assertions read the stored changes before any reader's narrowing. Test the timeline's and the Activity page's access in tests of their own, so that an entry's existence never stands for a reader's right to see it.

## See also

- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- Reference: [Server events](../reference/events.md)
- How-to: [Organize the navigation](../panels/navigation.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
