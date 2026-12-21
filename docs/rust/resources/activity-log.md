---
title: Keep an activity log
description: Record panel writes, action runs and security events, show authorized changes in record timelines and an Activity page, and restore earlier values.
type: how-to
related:
  - concepts/writes
  - resources/view-page
  - users-and-access/policies
  - resources/stale-saves
  - concepts/security
prerequisites:
  - concepts/writes
---

Show who changed an order, which fields changed and where the request came from. Each record's [View page](view-page.md) shows a timeline of its entries, and the Activity page lists the entries of every resource and page that its reader may see.

## Define log storage

Run `laravel halogen:install --activity-log`. It writes the `ActivityEntry` model and the migration of its `activity_log` table.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/1]{meta='title="src/models/activity_entry.rs"'}

`#[derive(halogen::ActivityLogStore)]` implements `halogen::store::ActivityLogStore` for the model and checks its columns at compile time. `user_id` is nullable and takes the key type of the panel's user, `crate::models::User` unless `#[activity_log(user = Member)]` names another model.

Each entry names its panel and its event. It may carry the slug of a resource or a page, a record's key as text, a bulk run's batch and a tenant's key. The migration indexes the timelines, the actors and the batches. Deleting a user sets its entries' `user_id` to null. `origin` stays null for the panel's own pages, and `changes` holds a list of `FieldChange` values, where an action's reported change carries its `label`. `restored_from` holds the ID of the entry whose values a [restore](#restore-an-earlier-value) put back.

## Register storage and access

Give the panel the store with `activity_log::<ActivityEntry>()`, then the Activity page's ability with `activity_log_page` and the retention with `activity_log_retention`. This panel lets admins open Activity and keeps entries for a year.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/2]{meta='title="src/admin/mod.rs"'}

The page and the retention need the store, so `activity_log` comes first. Otherwise the boot fails with ``the Activity page lists the panel's activity log: call `activity_log::<S>()` first``, or the retention's matching problem.

Panels at different paths may share the table, and each reads the entries of its own path. `halogen:doctor` reports a missing table.

## Understand recorded events

Halogen records the panel's own work as it dispatches its [write events](../reference/events.md#write-events):

- A create and a delete each write an entry. An update writes one only when its data changes.
- A [restore](#restore-an-earlier-value) writes an update's entry under the event `values_restored`, which reads **Restored earlier values** and names the entry that it restored from.
- [Files of a deleted record](../forms/file-upload.md#without_deleting_files_with_record) that their disk kept write an entry that names them, **Files weren't deleted**, once the delete commits.
- The run of an action on a record has the action's name as its event. A bulk run writes one entry per record, and the entries share a batch.
- A save of a [schema page](../../panels/pages.md#schema-pages), such as the store's settings, writes an entry with the fields that it changed, under the page's slug and without a record.
- A save of a [record page](record-pages.md#react-to-a-save), such as a product's Stock page, is its record's update. Its entry holds the form's columns and the page's own fields that changed. A save that changes nothing writes none.

The changes cover the form's fields, then what an action [reported](#record-an-actions-own-changes) that it changed beyond them. A [secret](#keep-a-secret-out) is stored as `[redacted]`.

An [action on no record](../../actions/placing-actions.md#run-an-action-on-no-record) writes an entry once its `handle` succeeds, with the action's name as its event and no changes. Where the action shows decides what the entry is under.

| Where the action shows | The entry's resource |
|---|---|
| A resource's header or toolbar, as `CancelStaleOrders` on the orders list | The resource's slug, `orders` |
| The header of a schema page, a custom page or a dashboard other than the home one | The page's slug under its cluster's |
| The user menu, the tenant menu, a multi-factor provider, the home dashboard's header, or a `PanelAction` that `Panel::action` adds | None |

A refused run, a failed one and a Precognition request write nothing. A form action such as `UseCustomerCountry` writes an entry with no changes: on the order from its Edit page, under the resource from its Create page, and under the page from a schema page. The country that it fills reaches the order with the save, which has its own entry.

Inside a [write transaction](../concepts/writes.md), an entry commits or rolls back with its write. Without one, Halogen writes it as it dispatches the event.

The log also keeps the [security events](../reference/events.md#security-events) that have an actor: logins, logouts, password resets, refused authorizations, export downloads, and the starts and ends of imports. Their changes hold details in place of fields: the IP address, the request's method and path, the file, or the rows, which an import's end splits into written and refused. Halogen writes them as they're dispatched, outside any transaction. A failed login has no actor and leaves no entry.

The [origin](../reference/events.md#write-events) says how the actor made the change. A call of an AI client through the [MCP server](../../integrations/mcp-server.md) reads “Olivia Martin via Claude”, a script's through the [HTTP API](../../integrations/http-api.md) “Olivia Martin via the API”, and one of the [assistant](../../integrations/assistant.md) “Olivia Martin via the assistant”. The stored origin names the access token by its ID, and the browser receives the client's name alone.

### Leave a resource or a page out

`#[halogen::resource(.., without_activity_log)]` leaves out a resource's writes, its record pages' saves, its action runs, exports and imports, and hides its timeline. `#[halogen::page(.., without_activity_log)]` leaves out a schema page's saves and its header actions' runs. A record page refuses the flag at compile time, since its saves are its record's updates.

The boot refuses the flag on a schema page that has neither a `submit` nor header actions. Its problem names the page's type, then says `` has no `submit` and no header actions, so the activity log records nothing of it: remove its `without_activity_log` ``. Custom pages and dashboards have no such flag, and the log keeps their header actions' runs.

## Record what an action changed beyond the record [#record-an-actions-own-changes]

An action's entry holds the form's columns that its run changed. An action that writes elsewhere, such as a plugin's own table or a permissions package's roles, reports each change with `halogen::action::changed`. `SetReorderPoint` sets a product's reorder point from its row, in the Stock alerts plugin's table, and reports the point before and after.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/reorder-point]{meta='title="src/admin/resources/products.rs"'}

`ActionChange::new` takes a name, a label and the values before and after. The label is words or a catalog's key, which the run's locale words as the action runs. `secret()` keeps `[redacted]` in place of each value that isn't `null`, and the entry then shows that the value changed alone.

The record's `ActionRan` carries the reported changes in `action_changes`, beside the form's `changes`. A bulk run gives each record's `BulkActionRan` the changes that its own run reported. The timeline and the Activity page show them after the form's fields, under their labels, to every reader of the entry. An [undo](../../actions/results.md#undo) and a restore put back the form's fields alone.

`changed` returns an error for a change without a name or a label. It returns one outside a run on one record as well: in a bulk collection action's `handle`, which runs once for every record, in a form action's, and in an action on no record.

## Keep a secret out of the log [#keep-a-secret-out]

The log stores what each changed field held, so a secret in a plain text field is in the log for everyone who can read the table. Settings pages often hold one, such as a payment gateway's key.

| To keep out | Do |
|---|---|
| The value of a model's column | Give it a type that Halogen redacts: `PasswordHash` or `Encrypted`. A column that the model doesn't serialize is redacted too. |
| The value of a schema page's or a record page's field | Bind it to a [`Secret`](../forms/text-input.md#secret) member, or make it a `password()` input. A repeater with one in its items is redacted whole. |
| A value that an action reports | Call `secret()` on its `ActionChange`. |
| Everything about a resource or a schema page | Add `without_activity_log` to its declaration. |

A `Secret` puts the secret in the member's type, so every field over it is a password, with no setter to forget. No page or modal sends its value to the browser, and the log stores `[redacted]` for it. An entry that the log already holds keeps its values: delete it from `activity_log`, and replace the secret.

## Authorize record history

The timeline loads 20 entries when it comes into view, and more as it scrolls. To keep it to admins, add `view_activity` to the order policy beside its other methods.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/3]{meta='title="src/models/order.rs"'}

Without `view_activity`, the timeline follows `view`. Each read applies the reader's field visibility, to older changes too. Hidden values stay out, a secret reads **changed**, and **Show the change** expands a long value. A reader whom the Activity page admits also gets **View in the activity log**, which opens the record's entries there.

The record's [pages](record-pages.md) narrow each read too, on the timeline and on the Activity page:

- A field that any of the record's pages hides from the reader stays out of every entry, whichever page or form shows it.
- A field that only a record page has shows only to a reader who may view the record and open that page on it, as the page's policy decides.
- A deleted record's entries show none of its pages' own fields.

## Restore an earlier value

Add `restorable` to the resource's declaration to let its editors put back values that the log kept. This order resource lets the staff restore an order's notes after a bad edit.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/restorable]{meta='title="src/admin/resources/orders.rs"'}

An entry of an update, of a restore or of an action's run on the record offers **Restore** on the timeline when the reader may restore one of its changes. It restores each of them. When the entry has more than one, a button beside each field restores that field alone. A translatable field's change restores its own locale and leaves the others as they are.

The panel previews the restore against the order as it stands, in the dialog of a [stale save](stale-saves.md#resolve-competing-edits), with each earlier value chosen. The reader may keep a field's current value instead. A field that holds its earlier value already stays out of the preview, and when none is left, a toast says **Nothing to restore: these values are the current ones.**

The restore is the order's update, through the same [write path](../concepts/writes.md) as the Edit page: the policy's `update`, the reader's field access, validation, the hooks and the version check. A field that the entry didn't change keeps its later value. When someone saves the order after the preview, the restore writes nothing, and its toast says that the order changed. A restore that writes leaves an entry of its own, which reads **From the change of** the entry it restored from.

A reader whom the policy denies `update` sees no **Restore**, and both routes answer `403`. The restore refuses a field, with `422` and a message under it, when the log has nothing that it can put back. Each message takes the field's label, and [`Panel::translations`](../../panels/languages.md#reword-english-messages) rewords it under its key:

| The field | Key | Message |
|---|---|---|
| A password, or a column that the log [redacts](#keep-a-secret-out) | `activity.restore.secret` | `:label is secret, so the log kept no value of it.` |
| A file upload | `activity.restore.file` | `:label holds files, which a restore doesn't put back.` |
| A relationship, such as a `belongs_to_many` select or a related repeater | `activity.restore.relation` | `:label links other records, which a restore doesn't put back.` |
| One that the entry didn't change, or that the edit form doesn't have | `activity.restore.not_kept` | `This entry kept no earlier value of :label.` |
| One that the reader can't write: hidden or disabled on Edit, or locked by `editable_for` | `activity.restore.forbidden` | `You may not change :label.` |

The routes sit under the record, at `GET` and `POST` `/admin/orders/{order}/activity/{entry}/restore`. The `GET` answers the preview as JSON, its `changes` and the `version` that it read, for every restorable change or for one `field`. The `POST` takes the `fields` and that `version`. A record page can't take the slug `activity`.

`restorable` needs the log's entries and a model's writes. The macro refuses it beside `without_activity_log`, on a resource without pages and on a [record store](record-stores.md)'s resource. The first reads ``` `restorable` puts back values that the activity log kept, which `without_activity_log` leaves out: remove one of them ```.

## Expose the Activity page

The page answers at `/admin/activity`. Its ability guards the route and the navigation item, and the route answers `403` to anyone else. Each entry then shows to the readers that its place allows.

| Entry | Shows to |
|---|---|
| A record's | Readers who may list the resource, view the record and reach it in their scope |
| A deleted record's | Readers who may list the resource |
| A resource's without a record, such as an action's run or an export's download | Readers who may list the resource |
| A schema page's save or header action's run | Readers who may open the page, with the fields that it shows them |
| One of no resource and no page, such as a login or a run from the user menu | Everyone admitted to Activity |

Under tenants, a record that exists shows wherever its scope and policy allow. Every other entry shows only under the tenant that wrote it. An entry of no resource and no page written under no tenant, such as a login, shows under each.

A [record store](record-stores.md#declare-capabilities)'s `find` answers alike for a deleted record and for one outside the reader's reach. The log asks the store's `exists` about such a record. A store that doesn't declare `Exists` keeps its entries hidden, since the record may be another user's.

What someone changed on their [profile](../../users-and-access/profile.md) shows to them alone. The other readers see that the profile was saved.

An action's entry reads with the action's label, or with its name in words when the panel has no action of that name.

Filter by actor, resource or page, event or date, and search by a record's key. Pages hold 25 entries, or 50 or 100 by choice. Halogen reads the entries in chunks of 100 and keeps those that the reader may see, so the list has no total, and a deeper page reads every entry before it.

The page's item follows the panel's other items, in the group without a label. `NavigationItem::activity()` places it, here third in Sales.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/4]{meta='title="src/admin/mod.rs"'}

The item takes the page's label and icon unless it sets its own, and shows only to the users whom the page's ability allows. The panel checks the items at boot:

```text
the navigation item `NavigationItem::activity()` leads to the Activity page, which the panel doesn't have: open it with `activity_log_page`
two navigation items lead to the Activity page: keep one
```

## Link to one member's entries

Add **My changes** with a URL built for the signed-in user, and reuse the page's ability in `visible_for`, so only users who may follow the link see it.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/6]{meta='title="src/admin/mod.rs"'}

Each `actor` of an `ActivityUrl` adds a user to the filter. `url` builds an absolute URL in the request's panel and tenant, and `url_in::<W>()` one in panel `W`. Both fail in a panel without an Activity page. A filter grants nothing, and a refused visit answers `403`.

On a member's record, pass the member to `actor` in a [URL action](../../actions/placing-actions.md#url-actions).

## Record background work

Halogen records only what the panel dispatches, so the application's own writes and its jobs leave no entry. A job writes its own with the store's `record`. The queued `RequestProductIndex` job imports `halogen::store::ActivityLogStore` and calls `ActivityEntry::record` with a `NewActivity`, which records an indexing request for the product without field changes. The entry reads **Index requested**, the event's name in words, unless [`Panel::translations`](../../panels/languages.md#reword-english-messages) words it for the reader's language under `activity.event.index_requested`.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/7]{meta='title="src/jobs/request_product_index.rs"'}

A job that a panel request dispatches carries the request's actor and panel in the hidden context, under `ACTOR` and `PANEL`, and `Origin::current()` reads the request's origin. `record` writes in the open transaction, if there is one.

This store has no tenant. Under tenants, `halogen::tenancy::key::<T>()` gives the job the tenant's key to store. Once a record is deleted, its history relies on that stored key, since Halogen has no record left to check against its scope and policy.

## Prune and verify history

Entries stay until the retention expires them, and `activity_log_retention` panics on a span that isn't positive. [Schedule `halogen:prune`](../deployment/workers.md#schedule-halogenprune) hourly to delete the expired entries with the panel's stale files. A restore's entry keeps its `restored_from` after the prune deletes the entry it names, and the timeline then shows no **From the change of**.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/8]{meta='title="src/schedule.rs"'}

A part of the prune that fails is reported, the rest still runs, and the command exits with a failure.

Turn the log on in the test's panel. The test submits a shipping country as staff and finds the entry by the order's key. It starts from an order in another country, with the other fields that the Edit form requires.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/9]{meta='title="tests/orders.rs"'}

`assert_activity_logged` reads the record's stored entries before visibility applies, and checks the event, the origin, the changed field and the actor. A restore's entry has the event `ActivityEvent::ValuesRestored` and names its source's `id` in `restored_from`. `assert_activity_not_logged` checks that a record has none. Test the timeline's and the Activity page's access apart.

## See also

- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- How-to: [Merge stale saves](stale-saves.md)
- Reference: [Server events](../reference/events.md)
- How-to: [Organize the navigation](../../panels/navigation.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
