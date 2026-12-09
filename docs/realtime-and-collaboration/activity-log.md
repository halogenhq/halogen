---
title: Keep an activity log
description: Record who changed which record and which fields, show each record's timeline with its diffs, and list the whole log on an Activity page.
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

Answer "who changed this order's total, and when?" from the panel: every write and action leaves an entry with the fields it changed, each record's View page shows its own timeline, and an Activity page lists the whole log.

Before you start: the timeline shows on a resource's [View page](../resources/view-page.md), so a resource whose history you want to read needs one.

## Keep the log

`laravel halogen:install --activity-log` writes the log's model to `src/models/activity_entry.rs`, exports it from `crate::models`, and writes the migration of its table, `activity_log`:

```rust,standalone_crate {title="src/models/activity_entry.rs"}
# use app::*;
use halogen::events::FieldChange;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// An entry of the shop's activity log: who did what to which record, and which fields changed.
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

`#[halogen::activity_log(user = User)]` implements `halogen::activity_log::ActivityLogStore` for the model: typed queries of the entries by panel, resource, record, user, event and date, so the `halogen` crate itself needs no database driver. One row is one entry:

| Column | Holds |
|---|---|
| `id` | A ULID, which orders the entries by when they were written |
| `user_id` | The user's key, nullable and set to null when the user is deleted, so the record of what happened outlives the account |
| `panel`, `resource`, `record_key` | The panel's path, the resource's slug and the record's key, as text; a login has neither resource nor key |
| `event` | `created`, `updated`, `deleted`, an action's name such as `mark-as-shipped`, or a security event's such as `logged_in` |
| `batch` | Shared by the entries of one bulk run |
| `tenant` | The key of the tenant the write ran under, as text, in a panel with tenants |
| `changes` | The changed fields, each with its value before and after |

The migration indexes the panel, resource, record and time for the timeline, the user and time for the Activity page's filter, and the batch for counting a bulk run's records. The macro names a missing column, or a `user_id` that isn't an `Option` of the user's key type, as it compiles.

## Turn it on

`Panel::activity_log::<ActivityEntry>()` turns the log on. `activity_log_page` adds the Activity page for the users a policy method allows, and `activity_log_retention` sets how long entries stay:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use laravel::auth::policy;
use laravel::time::ToSpan;

use crate::models::{ActivityEntry, User};

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn view_panel(_user: &User) -> bool {
        true
    }

    /// Admins review the team's changes and sign-ins.
    pub fn view_activity(user: &User) -> bool {
        user.is_admin()
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .activity_log::<ActivityEntry>()
        .activity_log_page(AdminPolicy::view_activity)
        .activity_log_retention(1.year())
}
# fn main() {}
```

`activity_log_page` or `activity_log_retention` without `activity_log` fails the boot check, naming the call that's missing. Each panel of an application names its log's model, which may be the same one: the entries carry their panel's path, so two panels share the table and never read each other's entries. [`halogen:doctor`](../production/doctor.md) reports a panel whose log has no table to write to.

## Know what's recorded

The panel records an entry for each of its [write events](../core-concepts/writes.md):

- a record created, updated or deleted, as `created`, `updated` and `deleted`;
- an action run on one record, under the action's name;
- a bulk action, once for each record the run reached, the entries sharing a batch, so shipping 20 orders is 20 entries that read **Mark as shipped on 20 records**.

An entry keeps the form's columns that the write changed, with their values before and after. A secret reads `[redacted]`: a `PasswordHash` or `Encrypted` column, or one the model doesn't serialize. An update that changes nothing leaves no entry.

Inside a write's transaction the entry commits with the write, or rolls back with it when a hook or another listener fails, so a failed save leaves nothing behind. A resource without a transaction writes its entry as the event is dispatched, after the record's own write.

The panel's [security events](../production/security.md) that have a user are recorded too, without a record: a login and a password reset with the address the request came from, a logout, a refused request with its method and path, a downloaded export with its file, and a started import with its count of rows. A failed login has no user, so it stays in the security events' own log.

A resource marked `#[halogen::resource(.., without_activity_log)]` records nothing, neither its writes nor its exports and imports, and has no timeline.

## Read a record's timeline

A record's View page ends with an **Activity** section: its entries, newest first, each with the user's avatar and name, what happened, and the time since, with the exact time in the user's time zone on hover. Under each entry, each changed field shows its label and its values before and after, formatted as the record's field formats them. A secret reads **changed**, and long or rich text folds behind **Show the change**.

The section loads as it scrolls into view, then 20 entries at a time as the user scrolls on, so a View page that nobody scrolls reads none of the log.

It shows to the users whom the resource's policy lets `view_activity` the record. A policy without that method lets those who may `view` the record read its timeline:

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

**The changes are narrowed when read.** Each reading of the timeline keeps only the fields of the record's form that the reader may see then. A field that [`visible_to`](../forms/field-authorization.md) or the form's operation hides from them is left out, whatever the user who wrote it could see, and when a policy later hides a field, its old values are hidden too. When the reader may open the Activity page, the section links to it filtered by the record.

## List the whole log

`activity_log_page(AdminPolicy::view_activity)` adds the Activity page at `{panel}/activity` and an **Activity** item in the navigation, for the users the policy method allows. The page lists the entries newest first:

- the time, the user, what happened, the resource and the record;
- filters by user, resource, event and a range of dates, each taking several values;
- a search by record key, **Search by record key**;
- 25 entries a page, with 50 and 100 to choose from. The page counts no entries, and offers the next page while this one is full.

A row links to its record's View page while the record exists and the user may view it, and to nothing once it's deleted. Each row expands to the fields its entry changed, narrowed as the timeline narrows them.

**Each user reads only what they may see.** The page leaves out the entries of every resource whose list the user may not open, and of each record the user may not `view` or that the resource's [query scope](../resources/scoping.md) keeps from them. The filters offer only those resources and their actions. Entries without a record, such as logins, show to everyone who may open the page, so give it to those who may read who signed in and from where.

## Place the Activity page's item

The Activity page's item leads the sidebar in no group unless you place it. `NavigationItem::activity()` is that item, which takes a group and a sort like any other in a navigation that `navigation_using` builds:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::{NavigationGroup, NavigationItem, Panel};

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .activity_log::<ActivityEntry>()
        .activity_log_page(AdminPolicy::view_activity)
        .navigation_using(|builder, _user: &User| {
            builder.group(
                NavigationGroup::new(Department::Sales),
                [
                    NavigationItem::resource::<OrderResource>(),
                    NavigationItem::resource::<CustomerResource>(),
                    NavigationItem::activity().sort(3),
                ],
            )
        })
}
```

The item still shows only to the users whom the page's ability allows.

## Record writes made outside the panel

Only the panel dispatches the write events, so the log records only the panel's own writes. A write of a job, a console command or another route leaves no entry. When such a write belongs in a record's history, write its entry through the model's `ActivityLogStore::record`.

Shop pushes a product's price and stock to the storefront's search index after each save, in a job that the resource's `after_save` dispatches. The job knows who saved, and in which panel, from the request's hidden context, which the panel sets and the queued job inherits:

```rust,standalone_crate {title="src/jobs/sync_product.rs"}
# use app::*;
use halogen::activity_log::{ActivityLogStore, NewActivity};
use halogen::events::{ACTOR, PANEL};
use halogen::json::Value;
use laravel::queue::{Queueable, job};

use crate::models::ActivityEntry;

/// Sends a saved product to the storefront's search index, and notes it in the product's history.
#[derive(Queueable)]
pub struct SyncProduct {
    pub product_id: i64,
}

#[job]
impl SyncProduct {
    async fn handle(self) -> laravel::Result<()> {
        ActivityEntry::record(NewActivity {
            user: laravel::context::get_hidden::<Value>(ACTOR).unwrap_or_default(),
            panel: laravel::context::get_hidden::<String>(PANEL).unwrap_or_default(),
            resource: Some("products".to_owned()),
            record_key: Some(self.product_id.to_string()),
            event: "synced".to_owned(),
            batch: None,
            tenant: None,
            changes: Vec::new(),
        })
        .await
    }
}
# fn main() {}
```

An entry under a name that no action of the resource has reads as the name itself: **Synced**. In a panel with tenants, write the tenant's key as text in `tenant`, read from the context the job inherits, so the Activity page keeps the entry to its tenant once the record is gone.

## Keep the log under tenants

In a panel with [tenants](../panels/tenancy.md), each entry records the tenant its write ran under, from the request's context, which the jobs the request dispatches inherit. The key is stored as text, so the model needs no type of the tenant's.

While a record exists, its policy and query scope keep it out of another tenant's Activity page. A deleted record has neither, so under a tenant the page keeps a deleted record's entries to the tenant they were written under. A panel without tenants shows them all.

## Prune old entries

The log keeps its entries until `activity_log_retention` sets a span. Then `halogen:prune`, which your application schedules, deletes the panel's older entries. A span of months or years counts back on the calendar from the moment of the prune, so `1.year()` keeps everything since the same date last year. A retention that isn't positive panics when the panel is built.

```rust,standalone_crate {title="src/schedule.rs"}
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

`halogen:prune` reports how many entries it deleted. When the entries can't be deleted, it reports the error, deletes the stale files it prunes anyway, and fails.

## Test it

`assert_activity_logged::<R>(&key, |entry| ..)` passes when the log holds an entry of the record of `R` whose primary key is `key` that the closure accepts, and `assert_activity_not_logged::<R>(&key)` when it holds none. The closure reads a `LoggedActivity`: its `event` (`ActivityEvent::Updated`, `ActivityEvent::action::<MarkAsShipped>()`…), its `actor`, its `batch`, its `tenant`, and its changes through `changed(field)` and `change(field)`:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_new_country_is_in_the_orders_history(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .update::<OrderResource>(&order.number, FormData::new().set(Order::shipping_country, "Canada"))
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

The entries hold the changes as the write's event carried them, before any reader narrows them. A failed assertion lists the record's entries. [Test events, notifications and realtime](../testing/events-and-notifications.md) covers the timeline, the Activity page and retention.

## See also

- Concept: [The life of a write](../core-concepts/writes.md)
- Guide: [Add a View page](../resources/view-page.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
