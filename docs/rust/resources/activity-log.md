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
roadmap: [P53]
---

Keep a record of who changed shop data and expose only the history each reader is authorized to see.

Read [The life of a write](../concepts/writes.md) before attaching the log. A resource [View page](view-page.md) provides the record timeline.

## Define log storage

`halogen:install --activity-log` generates the model and migration. Its storage attribute checks required columns and the optional user key at compilation:

```rust,standalone_crate {title="src/models/activity_entry.rs"}
# use app::*;
use halogen::events::FieldChange;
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
    pub changes: Json<Vec<FieldChange>>,
    pub created_at: Timestamp,
}
# fn main() {}
```

Entries store actor, panel, resource slug, primary key, event, bulk batch, tenant, changes and event time. The migration indexes record timelines, actors and batches. A deleted actor can leave a null user reference.

## Register storage and access

Enable the store, an optional Activity page and retention:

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

Page and retention configuration require a store. Call `activity_log` first; the doctor reports a missing table. Distinct panel paths can share storage because reads select the panel path.

## Understand recorded events

Creates, changed updates and deletes record their write kind. Actions record their action ID; bulk actions create one entry per reached record with a shared batch. Unchanged updates add no entry. Form-column changes redact secret and nonserialized values.

Write entries participate in the resource transaction. A rollback removes both data and log work. Without a resource transaction, logging follows the write at event dispatch. Security events with an actor include login, logout, password reset, authorization denial, export download and import start; failed logins without an actor belong to the security log.

`without_activity_log` excludes the resource's writes, exports, imports and timeline. Application writes outside panel routes don't emit panel events automatically.

## Authorize record history

A timeline loads its first 20 entries when visible and more on scroll. The resource's optional `view_activity` ability controls access, defaulting to view:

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

Changes are projected through fields visible to the reader, including restrictions applied after an entry was stored. Hidden fields contribute no historical values. Secret changes display **changed**, and long content can fold behind **Show the change**.

## Expose the Activity page

The page's ability controls its navigation item and route. Resource entries also require list access, record view and scope. Filters offer actors, resources, events and dates; record-key search uses the primary key. Default pages contain 25 entries, with 50 and 100 available and no total count.

Place the Activity navigation item explicitly when needed:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::{NavigationItem, Panel};
use halogen_react::React;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .activity_log::<ActivityEntry>()
        .activity_log_page(ActivityPolicy::view_activity)
        .navigation_item(NavigationItem::activity().group(Department::Sales).sort(3))
}
```

Reads scan chunks and apply record checks. Deep pages can scan preceding entries, so page number isn't a constant-cost offset. Non-record security entries are visible to anyone allowed onto Activity; restrict that ability accordingly.

## Record background work

Use `ActivityLogStore::record` for work outside panel writes:

```rust,standalone_crate {title="src/jobs/request_product_index.rs"}
# use app::*;
use halogen::activity_log::{ActivityLogStore, NewActivity};
use halogen::events::{ACTOR, PANEL};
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

Dispatched jobs inherit hidden actor/panel context. Supply the tenant key too when the event belongs to a tenant. Existing records are checked through current scope and policy; deleted-record history relies on its stored tenant key for isolation.

## Prune and verify history

Without retention, entries remain indefinitely. A positive retention span limits them; invalid spans panic. Schedule pruning:

```rust,standalone_crate {title="src/schedule.rs"}
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

Pruning failures are reported while file cleanup continues, and the command returns failure. Assert stored event, actor and changes with the test kit:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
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
                && entry.changed("shipping_country")
                && entry.actor.as_ref().is_some_and(|actor| actor.id == staff.id)
        })
        .await;
    Ok(())
}
```

These assertions inspect stored changes before reader projection. Test timeline and Activity access separately so the log's existence doesn't imply unauthorized visibility.


## See also

- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
