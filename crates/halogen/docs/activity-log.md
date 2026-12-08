# Activity log

- [Introduction](#introduction)
- [Turning the log on](#turning-the-log-on)
- [What the log records](#what-the-log-records)
- [Writes outside the panel](#writes-outside-the-panel)
- [A record's timeline](#a-records-timeline)
- [The Activity page](#the-activity-page)
- [Tenants](#tenants)
- [Retention](#retention)
- [Testing](#testing)
- [Reference](#reference)

## Introduction

The activity log answers who did what to which record, when, and which fields changed. Every write of the panel and every action it runs on a record leaves an entry, and so do the logins, logouts, password resets, refused requests, downloaded exports and started imports of the panel's users. A record's View page shows the record's own entries as a timeline, and the panel's Activity page lists them all, with filters.

The log is built on the panel's [write events](resources.md#transactions-and-write-events). The panel listens to its own events inside each write's transaction, so an entry commits or rolls back with the write it records, and a save that fails leaves no entry behind. The entries live in a table of your application, whose model Halogen implements the queries for, so the `halogen` crate itself needs no database driver.

## Turning the log on

`laravel halogen:install --activity-log` writes the log's model to `src/models/activity_entry.rs`, exports it from `crate::models`, and writes the migration of its table. The model is marked `#[halogen::activity_log(user = User)]`, which implements `halogen::activity_log::ActivityLogStore` for it: typed queries of the entries, filtered by panel, resource, record, user, event and date. The Forge keeps its newsroom's log in this model:

```rust,standalone_crate
# use app::*;
use halogen::events::FieldChange;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// An entry of the newsroom's activity log: who did what to which record, and which fields changed.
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

The table holds one row for each entry:

- a ULID key, which orders the entries by the time they were written;
- the user's key, of the user model's key type. It is nullable, and set to null when the user is deleted, so that the record of what happened outlives the account;
- the panel's path, the resource's slug and the record's key, as text. An entry without a record, such as a login, has neither a resource nor a key;
- the event: `created`, `updated` or `deleted`, an action's name, such as `publish`, or a security event's, such as `logged_in`;
- the batch that the entries of one bulk run share;
- the key of the tenant that the write ran under, as text, in a panel with [tenancy](#tenants), and null elsewhere;
- the changed fields, as JSON, each with its value before and after;
- the time it was written.

Its indexes serve the timeline, on the panel, the resource, the record and the time, and the Activity page's filter by user, on the user and the time. A third index, on the batch, counts a bulk run's records. The model must have every one of these columns, and `user_id` must be an `Option` of the user's key type. The macro names a missing column, or a `user_id` that isn't nullable, as it compiles.

`Panel::activity_log::<ActivityEntry>()` turns the log on, and `activity_log_page` adds the Activity page for the users whom a policy method allows. The Forge's admins review the newsroom's changes there, the board members and analysts read them, and the magazine keeps a year of them:

```rust,standalone_crate
# use app::*;
use halogen::Panel;
use laravel::time::ToSpan;

use crate::models::{ActivityEntry, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .database_transactions()
        .activity_log::<ActivityEntry>()
        .activity_log_page(AdminPolicy::view_activity)
        .activity_log_retention(1.year())
}
# fn main() {}
```

Each panel of an application that keeps a log names its own model, which may be the same one: the entries carry their panel's path, so the staff's panel at `/admin` and a contributors' portal at `/write` share the table and never read each other's entries. [`halogen:doctor`](deployment.md#checking-a-release) reports a panel whose log has no table to write to.

## What the log records

The panel records an entry for each of its write events:

- `RecordCreated`, `RecordUpdated` and `RecordDeleted`, as `created`, `updated` and `deleted`;
- `ActionRan`, under the action's name, for a run on one record;
- `BulkActionRan`, under the bulk action's name, once for each record that the run reached. The entries of one run share a batch, so a moderator's approval of 20 comments is 20 entries of one batch, and each reads "Approve on 20 records".

An entry keeps the changes as the event carries them: the form's columns that the write changed, with their values before and after. A secret reads `[redacted]`, whether it is a `PasswordHash` or `Encrypted` column or one that the model doesn't serialize. An update that changes nothing dispatches no event, and leaves no entry.

The listeners run at dispatch. Inside a write's [transaction](resources.md#transactions-and-write-events), the entry commits with the write, or rolls back with it when a hook or another listener fails. A resource without a transaction writes its entry as the event is dispatched, after the record's own write.

The panel's [security events](security.md#security-events) that have a user are recorded too, without a record: `LoggedIn` and `PasswordReset` with the address the request came from, `LoggedOut`, `AuthorizationDenied` with the refused request's method and path, `ExportDownloaded` with the file, and `ImportStarted` with its count of rows. A failed login has no user, so the log leaves it to the security events' own log.

A resource that `#[halogen::resource(.., without_activity_log)]` leaves out records nothing, neither its writes nor its exports and imports, and has no timeline.

## Writes outside the panel

Only the panel dispatches the write events, so the log records only the panel's own writes. A write of your application's code, a job's, a console command's or another route's leaves no entry, even on a record of a resource that the log keeps.

When such a write belongs in a record's history, write its entry through the model's `ActivityLogStore::record`. The Forge reindexes a post on the website's search after each save, in a job that the resource's `after_save` dispatches. The job knows who saved, and in which panel, from the request's hidden context, which the panel's `Authenticate` sets and which the queued job inherits:

```rust,standalone_crate
# use app::*;
use halogen::activity_log::{ActivityLogStore, NewActivity};
use halogen::events::{ACTOR, PANEL};
use laravel::queue::{Queueable, job};
use serde_json::Value;

use crate::models::ActivityEntry;

/// Updates the website's search index with a saved post, and notes in the post's history who saved it.
#[derive(Queueable)]
pub struct ReindexPost {
    pub post_id: i64,
}

#[job]
impl ReindexPost {
    async fn handle(self) -> laravel::Result<()> {
        ActivityEntry::record(NewActivity {
            user: laravel::context::get_hidden::<Value>(ACTOR).unwrap_or_default(),
            panel: laravel::context::get_hidden::<String>(PANEL).unwrap_or_default(),
            resource: Some("posts".to_owned()),
            record_key: Some(self.post_id.to_string()),
            event: "reindexed".to_owned(),
            batch: None,
            tenant: None,
            changes: Vec::new(),
        })
        .await
    }
}
# fn main() {}
```

An entry under a name that no action of the resource has reads as the name itself, "Reindexed" here. In a panel with tenancy, an entry that your code writes names its tenant's key as text in `tenant`, which the job reads from the context that it inherits as the panel's own code does, so that the Activity page keeps the entry to its tenant once its record is gone.

## A record's timeline

A record's [View page](resources.md#the-view-page) of a resource that the log keeps ends with an Activity section: the record's entries, newest first, with the user's avatar and name, what happened, and the time since, whose exact time in the user's time zone shows on hover. A bulk run's entry names its count of records. Under each entry, each field that it changed shows its label and its value before and after, formatted as the record's form field formats it. A secret reads "changed", and long or rich text folds behind "Show the change".

The timeline is an optional prop, which the page asks for only as the section scrolls into view, and then 20 entries at a time as the user scrolls on. A View page that nobody scrolls down reads none of the log.

The section shows to the users whom the resource's policy allows to `view_activity` of the record. A policy without the method lets the users who may `view` the record see its timeline. The Forge's posts take `view`, so a board member reads a post's history as they read the post.

**The changes are narrowed when read.** An entry keeps the changes that the write's event carried, and each reading of the timeline keeps only the fields of the record's form that the reader may see now. A field hidden from them by `visible_to` or by the form's operation is left out, whatever the user who wrote it could see. When a policy later hides a field, the old values of the field are hidden too. At The Forge, the writers' fee is the admins' alone: the admin who sets it sees the change in the post's timeline, and a board member sees that the post was updated, without the fee.

When the user may open the Activity page, the section links to it, filtered by the record.

## The Activity page

`activity_log_page(AdminPolicy::view_activity)` adds the panel's Activity page at `{panel}/activity`, for the users whom the policy method allows, and a navigation item to it, "Activity", at the start of the sidebar. The panel won't boot with an Activity page and no log.

The page lists the log's entries, newest first, in a table:

- the time, as the time since, the user, what happened, the resource and the record;
- filters by user, resource, event and a range of dates, each of several values at once;
- a search by record key;
- 25 entries a page, with 50 and 100 to choose from. The page counts no entries, and offers the next page while this one is full.

A row links to its record's View page while the record exists and the user may view it, and to nothing once the record is deleted. Each row expands to the fields that its entry changed, narrowed as the timeline narrows them.

**Each user reads only what they may see.** The page leaves out the entries of every resource whose list the user may not open, and the entries of each record that the user may not `view` or that the resource's [query scope](resources.md#scoping-the-records) keeps from them. The resource and event filters offer only those resources and their actions. The entries without a record, such as logins, show to every user who may open the page, so give the page to those who may read who logged in and from where.

## Tenants

In a panel with tenancy, each entry records the tenant that its write ran under, which the panel's tenant middleware keeps in the request's context and which the jobs that the request dispatches inherit. The log stores the tenant's key as text, so the model needs no type of the tenant's.

The policy and the query scope keep a record of another tenant out of the page while the record exists. A deleted record has neither, so its entries would show to everyone who may list its resource, whatever tenant it belonged to. Under a tenant, the page keeps the entries of a record that no longer exists to the tenant they were written under. The Forge's editors never see a deleted post of The Anvil in their Activity page, while those of The Anvil see it in theirs. A panel without tenancy shows them all.

## Retention

The log keeps its entries until `activity_log_retention` sets how long. `halogen:prune`, which your application schedules, then deletes the panel's entries older than that. A span of months or years counts back on the calendar from the moment of the prune, so `1.year()` keeps everything since the same date last year. A retention that isn't positive fails the panel's build.

```rust,standalone_crate
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

`halogen:prune` reports how many entries it deleted, beside the stale files that it deletes too (see [Uploads and files](deployment.md#uploads-and-files)). When the entries can't be deleted, it reports the error to the error log, deletes the files anyway, and fails.

## Testing

`halogen::testing::ActivityLogAssertions`, which the testing prelude brings in, reads the log of the panel that a test's requests go to, as those requests leave it: `app.halogen()` reads the log of `halogen::Admin`, and `app.halogen().panel::<Write>()` the log of `Write`.

- `assert_activity_logged::<R>(&key, |entry| ..)` passes when the log holds an entry of the record of `R` whose key is `key` that the closure accepts;
- `assert_activity_not_logged::<R>(&key)` passes when it holds none.

The closure reads a `LoggedActivity`: its `event`, an `ActivityEvent` (`Created`, `Updated`, `Deleted`, `ActivityEvent::action::<Publish>()` for an action's run, or `ActivityEvent::bulk_action::<ApproveSelected>()` for one record's part of a bulk run), its `actor`, its `batch`, its `tenant`, its `changes` with `change(field)` and `changed(field)`, and its `created_at`. A failed assertion lists the record's entries. The entries keep the changes as the write's event carried them, before any reader narrows them, and a write that rolled back left none:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_post_keeps_its_history(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let post = create!(Post::factory() { user: &editor, title: "Mine" }).await?;
    let taken = create!(Post::factory() { user: &editor, title: "Taken" }).await?;

    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Fresh"))
        .acting_as(&editor)
        .await
        .assert_redirect();
    app.halogen()
        .assert_activity_logged::<PostResource>(&post.id, |entry| {
            entry.event == ActivityEvent::Updated
                && entry.changed("title")
                && entry.actor.as_ref().is_some_and(|actor| actor.id == editor.id)
        })
        .await;

    // The post's `after_save` finds the slug taken, so the save and its entry roll back.
    app.halogen()
        .update::<PostResource>(taken.id, FormData::new().set(Post::title, "Fresh"))
        .acting_as(&editor)
        .await
        .assert_redirect();
    app.halogen().assert_activity_not_logged::<PostResource>(&taken.id).await;
    Ok(())
}
```

The timeline and the Activity page are pages like any other: `show::<R>(key)` and then `reload_only(&["activity"])` read a timeline as a user scrolls to it, and `app.get("/admin/activity?search=..")` reads the page (see [Testing](testing.md#asserting-on-pages)). `app.travel(..)` and `app.command("halogen:prune")` test the retention.

## Reference

| Item | Effect |
|---|---|
| `#[halogen::activity_log(user = User)]` | Implements `ActivityLogStore` for the log's model, whose columns `halogen:install --activity-log` writes. |
| `Panel::activity_log::<ActivityEntry>()` | Turns the log on over the model's table. |
| `Panel::activity_log_page(AdminPolicy::view_activity)` | Adds the Activity page and its navigation item for the users whom the policy method allows. |
| `Panel::activity_log_retention(1.year())` | Lets `halogen:prune` delete the entries older than the span. |
| `#[halogen::resource(.., without_activity_log)]` | Leaves a resource's writes, exports and imports out of the log, with no timeline. |
| A policy's `view_activity(user, record)` | Decides who sees a record's timeline, in place of `view`. |
| `ActivityLogStore::record(NewActivity { .. })` | Writes an entry from your own code, such as a job's, with its tenant's key in a panel with tenancy. |
| `ActivityLogAssertions`, `LoggedActivity`, `ActivityEvent` | Assert on the log of the panel that a test's requests go to. |
