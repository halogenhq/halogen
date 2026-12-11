---
title: Keep an activity log
description: Record panel writes, actions and security events, then show authorized field changes in record timelines and a searchable Activity page.
type: how-to
related:
  - core-concepts/writes
  - resources/view-page
  - users-and-access/policies
  - production/security
prerequisites:
  - core-concepts/writes
roadmap: [P53]
---

Give the shop's team a history of who changed an order, what they changed and when.

Before you start: add a resource [View page](../resources/view-page.md) to display its record timeline.

## Keep the log

Run `laravel halogen:install --activity-log` to generate the model, its export from `crate::models` and the `activity_log` migration:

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

`#[halogen::activity_log(user = User)]` implements `halogen::activity_log::ActivityLogStore` using your model's typed queries. Each row stores one event:

| Column | Purpose |
|---|---|
| `id` | ULID used to order entries |
| `user_id` | Actor's key; null after the account is deleted |
| `panel` | Panel path |
| `resource`, `record_key` | Resource slug and primary key as text, when the event concerns a record |
| `event` | Write kind, action name or security event name |
| `batch` | Identifier shared by entries from one bulk run |
| `tenant` | Tenant key as text, when the write runs under a tenant |
| `changes` | Field names and values before and after the write |
| `created_at` | Event time |

The migration indexes record timelines, actor history and bulk batches. The macro reports missing columns and a `user_id` that isn't an `Option` of the user's key type at compile time.

## Turn it on

Register the store with `Panel::activity_log::<ActivityEntry>()`. Add `activity_log_page` to expose a panel-wide history to a policy ability, and `activity_log_retention` to limit storage:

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

This example declares an admin-only ability beside the panel. You can place it in your application's `AdminPolicy` instead.

Call `activity_log` before the page or retention methods; either method without a store fails the boot check. Panels with distinct paths can share the model because queries select entries by panel path. [`halogen:doctor`](../production/doctor.md) reports a missing log table.

## Know what's recorded

The log listens to the panel's [write events](../core-concepts/writes.md):

- Creates, updates and deletes record `created`, `updated` and `deleted` entries.
- Record actions use the action's name.
- Bulk actions create one entry per record reached, sharing a batch. Shipping 20 orders produces 20 entries labelled **Mark as shipped on 20 records**.

Entries contain changes to form columns. Secret values are stored as `[redacted]` for `PasswordHash`, `Encrypted` and non-serialized columns. An update with no changes creates no entry.

Write entries participate in the write's transaction. A rollback removes both the record change and its history. Without a resource transaction, the log entry is written when the event dispatches after the record write.

The log also records [security events](../production/security.md) that have an actor:

| Event | Details |
|---|---|
| `logged_in`, `password_reset` | Request IP address |
| `logged_out` | No extra details |
| `authorization_denied` | Request method and path |
| `export_downloaded` | Downloaded file |
| `import_started` | Row count |

These entries have no record key. A failed login has no actor and remains in the security event log rather than the activity log.

Set `without_activity_log` in `#[halogen::resource(..)]` to exclude a resource's writes, exports and imports and remove its timeline.

## Read a record's timeline

The View page's **Activity** section lists entries newest first with the actor's avatar, name and event. Relative times show an exact time in the panel's time zone on hover. Changes use the form's field labels and value formatters; secrets show **changed**, and long or rich text folds behind **Show the change**.

The section fetches its first 20 entries when it scrolls into view and loads further pages as the user scrolls. A user who doesn't reach the section triggers no timeline query.

The resource policy's `view_activity` controls access and defaults to `view`. To restrict the timeline to admins, add this method beside the policy's other abilities:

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

Each read narrows changes to the form fields visible to that reader. Fields hidden by [`visible_for`](../forms/field-authorization.md) or operation settings contribute no values, including values recorded before a policy restriction. The timeline links to the Activity page filtered by the record when the reader can open that page.

## List the whole log

`activity_log_page(ActivityPolicy::view_activity)` adds `{panel}/activity` and an **Activity** navigation item for allowed users. The table shows time, actor, event, resource and record, newest first. Rows expand to their authorized field changes and link to a record's View page when available.

Filter by several actors, resources or events, or by a date range. **Search by record key** finds entries for a primary key. Pages show 25 entries by default, with 50 and 100 as alternatives. There is no total count; a full page offers the next page.

The page checks `view_any` for resources, then record `view` access and [query scope](../resources/scoping.md). It omits entries for existing records the viewer can't reach. Resource and action filter options follow resource access. Entries without a record, such as logins, are available to everyone allowed onto the Activity page, so restrict that ability to users permitted to read those details.

To fill a page, the source reads chunks of 100 entries and checks record access. Deep pages also scan preceding entries; page numbers don't provide a constant-cost database offset. Deleted records have no View link and use the tenant rule below.

## Place the Activity page's item

The Activity item appears first in the sidebar without a group. Use `NavigationItem::activity()` with `Panel::navigation_item` to give it a group and sort position:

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

The supplied item replaces the default item. For navigation built with `navigation_with`, include it in a group's items. The page's ability still determines who sees it.

## Record writes made outside the panel

Jobs, console commands and other routes don't dispatch the panel's write events automatically. Use the model's `ActivityLogStore::record` when their work belongs in the history.

A job dispatched by a resource's `after_save` inherits the request's hidden actor and panel context. This job records a product-indexing request:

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

An event name that matches no resource action becomes a readable label: `index_requested` displays **Index requested**. For a tenant-aware job, also fill `tenant` with the tenant key from its inherited context.

## Keep the log under tenants

In a panel with [tenants](../panels/tenancy.md), automatic entries store the current tenant key as text. Jobs dispatched by the request inherit that context.

Existing records are checked through their policy and tenant query scope. Once a record is deleted, its entries can only be associated with a tenant through the stored key. An Activity page under a tenant therefore shows deleted-record entries only for that tenant. A panel without tenancy applies no tenant restriction to those entries.

## Prune old entries

Entries remain indefinitely unless you set `activity_log_retention`. Retention must be positive; any other span panics when the panel is built. Calendar spans count back from the prune time, so `1.year()` uses a calendar year.

Schedule `halogen:prune` in your application:

```rust,standalone_crate {title="src/schedule.rs"}
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

The command reports deleted entries alongside its upload cleanup. If activity pruning fails, it reports the error, continues file cleanup and returns a failure.

## Test it

Use `assert_activity_logged::<R>` to find an entry by the record's primary key and inspect its event, actor and changes:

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

The closure receives `LoggedActivity`, including `event`, `actor`, `batch`, `tenant`, `changed(field)` and `change(field)`. Action events can be matched with `ActivityEvent::action::<MarkAsShipped>()`. Use `assert_activity_not_logged::<R>(&key)` to assert that no entry exists.

Assertions inspect stored changes before a reader's field projection. A failure lists the record's entries. [Test events, notifications and realtime](../testing/events-and-notifications.md) covers timelines, the Activity page and retention.

## See also

- Concept: [The life of a write](../core-concepts/writes.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Production: [Security](../production/security.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
