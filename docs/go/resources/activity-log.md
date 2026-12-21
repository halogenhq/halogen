---
title: Keep an activity log
description: Record a panel's writes, action runs and security events, show each reader the changes they may see, and restore earlier values.
type: how-to
related:
  - concepts/writes
  - resources/view-page
  - users-and-access/policies
  - concepts/security
prerequisites:
  - concepts/writes
---

Show who changed an order, which fields changed and where the request came from. Each record's [View page](view-page.md) shows a timeline of its entries, and the Activity page lists the entries of every resource and page that its reader may see.

## Define log storage

Run the installer with the `--activity-log` flag:

```shell
laravel halogen:install --activity-log
```

It writes the store in `admin/activity_log.go` and the migration of its `activity_log` table. The store is a `*activitylog.Log[models.User]`, typed by the panel's user.

::include[../../../go/examples/shop/docs/resources/activity-log/admin/activity_log.go#resources/activity-log/1]{meta='title="admin/activity_log.go"'}

Add the `{Name, Run}` line that the command prints to `All` in `database/migrations/migrations.go`, then run `laravel migrate`.

Each entry has a ULID, its time, its panel's path and its event. It may carry the actor's key, a resource's slug or a page's path, a record's key, a bulk run's batch, a tenant's key and, for a [restore](#restore-an-earlier-value), the ULID of the entry that it restored in `restored_from`. Keys are text whatever the model's key type. The migration indexes the timelines, the actors and the batches. Deleting a user sets its entries' `user_id` to null. `origin` stays null for the panel's own pages, and `changes` holds a list of `halogen.FieldChange` values, whose `Label` is set on what an action reported beyond the form's fields.

The store writes and reads the entries, and the panel narrows what each reader sees. A log that you keep elsewhere, such as in a search engine, implements `halogen.ActivityLogStore[models.User]`. Its `Find` returns a panel's entries by their IDs, in any order, and leaves out an ID that names none. The timeline calls it once per page for the entries that its restores came from.

## Register storage and access

Give the panel the store with `ActivityLog`, then the Activity page's ability with `ActivityLogPage` and the retention with `ActivityLogRetention`. When the panel's package exists, the installer prints the `ActivityLog` setter instead of adding it. This panel keeps entries for a year, and `policies.ViewActivity` lets a user whose role is admin open Activity.

::include[../../../go/examples/shop/docs/resources/activity-log/admin/panel.go#resources/activity-log/2]{meta='title="admin/panel.go"'}

The page and the retention check the store as they're set, so `ActivityLog` comes first. Otherwise the boot fails:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: ActivityLogPage needs ActivityLog and an access ability
```

Panels at different paths may share the table, and each reads the entries of its own path. `laravel halogen:doctor` reports a missing table.

## Understand recorded events

Halogen records the panel's own work as it dispatches its [write events](../reference/events.md#write-events):

- A create and a delete each write an entry. An update writes one only when its data changes.
- [Files of a deleted record](../forms/file-upload.md#without_deleting_files_with_record) that their disk kept write an entry that names them, **Files weren't deleted**, once the delete commits.
- The run of an action on a record has the action's name as its event. A bulk run writes one entry per record, and the entries share a batch.
- A save of a [schema page](../../panels/pages.md#schema-pages), such as the store's settings, writes an entry with the fields that it changed, under the page's path and without a record.
- A save of a [record page](record-pages.md#react-to-a-save), such as a product's Stock page, is its record's update. Its entry holds the form's columns and the page's own fields that changed. A save that changes nothing writes none.
- A [restore](#restore-an-earlier-value) is its record's update too, and its entry's event is `values_restored`, **Restored earlier values**.

The changes cover the form's fields, and a [secret](#keep-a-secret-out) is stored as `[redacted]`. An action's run adds [what the action reports](#record-an-actions-own-changes) that it changed beyond them.

An [action on no record](../../actions/placing-actions.md#run-an-action-on-no-record) writes an entry once its `Handle` succeeds, with the action's name as its event and no changes. Where the action shows decides what the entry is under.

| Where the action shows | The entry's resource |
|---|---|
| A resource's header or toolbar, as `CancelStaleOrders` in the orders' `IndexHeaderActions` | The resource's slug, `orders` |
| The `HeaderActions` of a schema page, a custom page or a dashboard other than the home one | The page's path |
| The user menu, the tenant menu, a multi-factor provider, the home dashboard's header, or an action that the panel's `Actions` adds | None |

A refused run, a failed one and a Precognition request write nothing. A form action such as `UseCustomerCountry` writes an entry with no changes: on the order from its Edit page, under the resource from its Create page, and under the page from a schema page. The country that it fills reaches the order with the save, which has its own entry.

Inside a [write transaction](../concepts/writes.md#transaction-boundaries), an entry commits or rolls back with its write. Without one, Halogen writes it as it dispatches the event.

The log also keeps the [security events](../reference/events.md#security-events) that have an actor: logins, logouts, password resets, refused authorizations, export downloads, and the starts and ends of imports. Their changes hold details in place of fields: the IP address, the request's method and path, the file, or the rows, which an import's end splits into written and refused. Halogen writes them outside any write's transaction, once it commits. A failed login has no actor and leaves no entry.

The [origin](../reference/events.md#write-events) says how the actor made the change. A call of an AI client through the [MCP server](../../integrations/mcp-server.md) reads “Olivia Martin via Claude”, and a script's through the [HTTP API](../../integrations/http-api.md) “Olivia Martin via the API”. The stored origin names the access token by its ID, and the browser receives the client's name alone.

### Leave a resource or a page out

A resource's `WithoutActivityLog`, or a store resource's, leaves out its writes, its record pages' saves, its action runs, exports and imports, and hides its timeline. A schema page's `WithoutActivityLog` leaves out its saves and its header actions' runs. A record page has no such setter, since its saves are its record's updates.

The boot refuses `WithoutActivityLog` on a schema page that has neither a `SubmitFunc` nor `HeaderActions`. Its problem names the page, then says `has no SubmitFunc and no HeaderActions, so the activity log records nothing of it: remove its WithoutActivityLog`. Custom pages and dashboards have no such setter, and the log keeps their header actions' runs.

## Record what an action changed beyond the record [#record-an-actions-own-changes]

An action may write outside its record's columns, as **Set reorder point** does in the Stock alerts plugin's `stock_alert_reorder_points` table. The log reads the record's form before and after the run, so it can't see such a write. The action reports it with `action.Changed`, which takes an `action.NewChange` of the change's name, its label and its values before and after.

::include[../../../go/examples/shop/docs/resources/activity-log/reorder/set_reorder_point.go#resources/activity-log/reorder-point]{meta='title="admin/set_reorder_point.go"'}

List the action on the products with `RecordActions(action.NewRecordAction(SetReorderPoint{}))`. Its entry then holds **Reorder point**, from the product's earlier point, or `null` for one without, to the units entered. Each value is anything that encodes as JSON, and the label is words or a catalog's label, which `Changed` reads in the request's locale.

`Changed` adds the change to the run's `ActionRan`, or to the record's `BulkActionRan` on each record of a bulk run, in [`ActionChanges`](../reference/events.md#write-events). The log stores it after the form's changes, under its name and its label. The timeline and the Activity page show it there to every reader of the entry, since no field's `VisibleFor` covers it. Call `Secret` on a change that no reader may see, and its values that aren't `nil` read `[redacted]`, as a secret field's do.

A change belongs to a run on one record: a record action's, a bulk action's on each record, and those that [`ResourcesFunc`](list-page.md#add-actions-and-columns-to-every-resource) adds. Anywhere else, `Changed` returns an error, which fails the run when `Handle` returns it: a bulk action that receives every record at once, an action on no record and a form action. It also refuses a change without a name or a label, and a value that doesn't encode as JSON. A run that fails or rolls back records none of its changes, and an [undo](../../actions/results.md#undo) puts back the form's fields alone.

## Keep a secret out of the log [#keep-a-secret-out]

The log stores what each changed field held, so a secret in a plain text field is in the log for everyone who can read the table. Settings pages often hold one, such as a payment gateway's key.

| To keep out | Do |
|---|---|
| The value of a model's column | Leave it out of the model's JSON with `json:"-"`, as a `crypt.Encrypted` column is. The log stores `[redacted]`. |
| The value of a schema page's or a record page's field | Bind it to a [`form.Secret`](../forms/text-input.md#secret), or make it a `Password()` input. A repeater with one in its items is redacted whole. |
| A value that an action reports | Call the change's `Secret`. |
| Everything about a resource or a schema page | Call its `WithoutActivityLog`. |

A `form.Secret` puts the secret in the data's type, so every field over it is a password, with no setter to forget. No page or modal sends its value to the browser, and the log stores `[redacted]` for it. An entry that the log already holds keeps its values: delete it from the log's table, and replace the secret.

## Authorize record history

The timeline loads the 20 most recent entries when the View page asks for them, and more as it scrolls. To keep it to admins, give the orders' policy `ViewActivity: policies.ViewOrderActivity` beside its other abilities.

::include[../../../go/examples/shop/docs/resources/activity-log/policies/activity.go#resources/activity-log/3]{meta='title="policies/policies.go"'}

Without `ViewActivity`, the timeline follows View access. Each read applies the reader's field visibility, to older changes too. Hidden values stay out, a secret reads **changed**, and **Show the change** expands a long value. What an action reported shows to every reader of the entry. A reader whom the Activity page admits also gets **View in the activity log**, which opens the record's entries there.

The record's [pages](record-pages.md) narrow each read too, on the timeline and on the Activity page:

- A field that any of the record's pages hides from the reader stays out of every entry, whichever page or form shows it.
- A field that only a record page has shows only to a reader who may view the record and open that page on it, as its `VisibleFor` decides.
- A deleted record's entries show none of its pages' own fields.

## Restore an earlier value

Call `Restorable` on a resource to let a reader put back what an entry of a record's timeline changed. This variant of the orders versions each order by its save counter and restores from its timeline.

::include[../../../go/examples/shop/docs/resources/activity-log/restorable/orders.go#resources/activity-log/restorable]{meta='title="admin/orders.go"'}

**Restore** shows on the entry of an update, of an earlier restore, or of an action's run on the order, to a reader who may read the timeline and update the order. It opens a preview of each field's current value beside the earlier one. On an entry with more than one change to restore, each of those changes has a button of its own. The restore writes the earlier values through the order's form, at the version that the preview read. A field that the entry didn't change keeps its value, so a later edit of the notes stays when the number goes back.

A restore is the order's update. The form's rules check the values, the save hooks run and `RecordUpdated` fires. Its entry's event is `values_restored`, and `RestoredFrom` holds the ULID of the entry that it restored. The timeline shows that entry's time under it, after **From the change of**.

A change that a restore can't write back offers no button, and a request for it answers `422` under the field's name, with the field's label in place of `:label`:

| The change | The message |
|---|---|
| A [secret](#keep-a-secret-out), whose values the log stored as `[redacted]` | `:label is secret, so the log kept no value of it.` |
| A `FileUpload`'s files | `:label holds files, which a restore doesn't put back.` |
| Records that the field links or writes: a belongs-to-many select's links, a repeater's related rows, a layout's record or a plugin's value | `:label links other records, which a restore doesn't put back.` |
| A field that the reader may not change on the order as it stands, through `EditableFor`, a `Disabled` rule or a field they don't see | `You may not change :label.` |
| A field that the entry didn't change, or an entry with no earlier values, such as a create's | `This entry kept no earlier value of :label.` |

A translatable field's change is one per content locale, as `summary.vi`. A restore writes the locales that it names, and the others keep their values.

Both requests go to the entry's `restoreUrl`, `/admin/orders/{record}/activity/{entry}/restore`, named `halogen.admin.orders.activity.restore.show` and `halogen.admin.orders.activity.restore.store`:

- `GET` answers the preview as JSON, `{"changes": [...], "version": 4}`, with every change that the reader may restore, or the one that `?field=notes` names. It writes nothing, and answers `422` on `fields` when the entry has nothing to restore.
- `POST` takes `{"fields": ["notes"], "version": 4}` and redirects back with a toast. An empty `fields` answers `422` on `fields`.

A save of the order since the preview makes the restore write nothing, and a danger toast says that someone changed the order. A restore of values that the order holds already writes nothing either, and its toast says so.

The reader's access decides the answer in this order: `404` for an order that their scope doesn't reach, `403` without timeline access or without `Update`, then `404` for an entry that isn't the order's.

A store resource has no `Restorable`. On a resource whose log is off, it fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its Restorable puts back values that the activity log kept, which its WithoutActivityLog leaves out: remove one of them
```

## Expose the Activity page

The page answers at `/admin/activity`. Its ability guards the route, which answers `403` to anyone else. Each entry then shows to the readers that its place allows.

| Entry | Shows to |
|---|---|
| A record's | Readers with the resource's `ViewAny` and its policy's `View`, or `Update` where the policy sets no `View`, within the record's scope |
| A deleted record's | Readers with the resource's `ViewAny` |
| A resource's without a record, such as an action's run or an export's download | Readers with the resource's `ViewAny` |
| A schema page's save or header action's run | Readers who may open the page, with the fields that it shows them |
| One of no resource and no page, such as a login or a run from the user menu | Everyone admitted to Activity |

Under tenants, a record that exists shows wherever its scope and policy allow. Every other entry shows only under the tenant that wrote it. An entry of no resource and no page written under no tenant, such as a login, shows under each.

A [record store](record-stores.md#declare-capabilities)'s `Find` answers alike for a deleted record and for one outside the reader's reach. The log asks the store's `Exists` about such a record. A store that isn't a `halogen.StoreExister` keeps its entries hidden, since the record may be another user's.

What someone changed on their [profile](../../users-and-access/profile.md) shows to them alone. The other readers see that the profile was saved.

An action's entry reads with the action's label, or with its name in words when the panel has no action of that name.

Filter by actor, resource or page, event or date, and search by a record's key. Pages hold 25 entries, or 50 or 100 by choice. Halogen reads the entries in chunks of 100 and keeps those that the reader may see, so the list has no total, and a deeper page reads every entry before it.

The page has no navigation item of its own. Add one with `NavigationItems`, with its URL from `halogen.ActivityURL` and the page's ability in `VisibleFor`. This item puts Activity third in Sales.

::include[../../../go/examples/shop/docs/resources/activity-log/sales/panel.go#resources/activity-log/4]{meta='title="admin/panel.go"'}

`ActivityURL` returns the page's absolute URL in the request's panel and tenant, and an error in a panel without an Activity page.

## Link to one member's entries

Add **My changes** with a URL built for the signed-in user, and reuse the page's ability in `VisibleFor`, so only users who may follow the link see it.

::include[../../../go/examples/shop/docs/resources/activity-log/changes/panel.go#resources/activity-log/6]{meta='title="admin/panel.go"'}

Each actor that `ActivityURL` receives adds a user to the filter. `ActivityURLIn` builds the URL in another panel. A filter grants nothing, and a refused visit answers `403`.

On a member's record, pass the member to `ActivityURL` in a [URL action](../../actions/placing-actions.md#url-actions).

## Record background work

Halogen records only what the panel dispatches, so the application's own writes and its jobs leave no entry. A job writes its own with the store's `Record`. The queued `RequestProductIndex` job calls `ActivityLog.Record` with a `halogen.Activity`, which records an indexing request for the product without field changes. The entry reads **Index requested**, the event's name in words, unless [`Translations`](../../panels/languages.md#reword-english-messages) words it for the reader's language under `activity.event.index_requested`.

::include[../../../go/examples/shop/docs/resources/activity-log/admin/request_product_index.go#resources/activity-log/7]{meta='title="admin/request_product_index.go"'}

List the job in `Jobs` in `bootstrap/app.go`. The job runs outside the request, so it carries its actor itself: dispatch it from the products' `AfterSave` with `queue.Dispatch(ctx, RequestProductIndex{ProductID: product.ID, Actor: auth.ID(ctx)})`. An `Activity` without an `Origin` takes the one of the request that dispatched the job, so a job that a script's save queued reads “via the API” too. `Record` writes in the context's transaction, if one is open.

This store has no tenant. Under tenants, `tenancy.Key` gives the job the tenant's key to store. Once a record is deleted, its history relies on that stored key, since Halogen has no record left to check against its scope and policy.

## Prune and verify history

Entries stay until the retention expires them. A span that isn't positive fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: ActivityLogRetention needs ActivityLog and a positive duration
```

The panel [schedules its pruning](../deployment/workers.md#schedule-halogenprune) every hour, with no code of yours, so run `laravel schedule:work` or the scheduler's cron entry. `laravel halogen:prune` runs a pass at once. It deletes the stale files first and the expired entries last. A part of the prune that fails is reported with its panel, the rest still runs, and the command exits with a failure. A restore whose source entry expired keeps its own entry, without **From the change of**.

Turn the log on in the test's panel. The test submits a shipping country as staff and finds the entry by the order's key. It starts from an order in another country, with the rest of the form as its Edit page sends it.

::include[../../../go/examples/shop/docs/resources/activity-log/tests/orders_test.go#resources/activity-log/9]{meta='title="tests/orders_test.go"'}

`halogentest.AssertActivityLogged` reads the record's stored entries before visibility applies, and returns the newest that matches. Its `Origin` is the zero `halogen.Origin` for a write from the panel's pages. `AssertActivityNotLogged` checks that a record has none, and `AssertActivityQueued` returns a queued job that writes an entry. Test the timeline's and the Activity page's access apart.

## See also

- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- Reference: [Server events](../reference/events.md)
- How-to: [Handle concurrent edits](stale-saves.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
