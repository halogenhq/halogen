---
title: Keep an activity log
description: Record a panel's writes, action runs and security events, then show the changes each reader may see on record timelines and a filterable Activity page.
type: how-to
related:
  - concepts/writes
  - resources/view-page
  - users-and-access/policies
  - concepts/security
prerequisites:
  - concepts/writes
---

Show who changed an order, which fields changed and where the request came from: in a timeline on the record's [View page](view-page.md), and on the Activity page, a searchable history across resources and pages.

## Define log storage

Run `laravel halogen:install --activity-log`, which writes the store and the migration of its table. The store is a `*activitylog.Log[models.User]`, typed by the panel's user, over the `activity_log` table:

::include[../../../go/examples/shop/docs/resources/activity-log/admin/activity_log.go#resources/activity-log/1]{meta='title="admin/activity_log.go"'}

The command prints the line that adds the migration to `All` in `database/migrations/migrations.go`. Run `laravel migrate` after it. Each entry has a ULID, its time, its panel's path and its event, and may carry the actor's key, a resource's slug or a page's path, a record's key, a bulk run's batch and a tenant's key. Keys are text whatever the model's key type, and the migration indexes the timelines, the actors and the batches.

Deleting a user sets its entries' actor to null. The nullable JSON `origin` stays empty for the panel's own pages, and `changes` holds a list of `halogen.FieldChange` values.

The store writes and reads entries, and the panel draws the timeline and the page from them and narrows both to what their reader may see. A log that you keep elsewhere, such as in a search engine, implements `halogen.ActivityLogStore[models.User]`.

## Register storage and access

Give the panel the store with `ActivityLog`, then the Activity page's ability with `ActivityLogPage` and the retention with `ActivityLogRetention`. This panel lets admins open Activity and keeps entries for a year.

::include[../../../go/examples/shop/docs/resources/activity-log/policies/activity.go#resources/activity-log/2]{meta='title="policies/policies.go"'}

::include[../../../go/examples/shop/docs/resources/activity-log/admin/panel.go#resources/activity-log/2]{meta='title="admin/panel.go"'}

The page and the retention check the store as they're set, so `ActivityLog` comes first. Otherwise the boot fails:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: ActivityLogPage needs ActivityLog and an access ability
```

Panels at different paths may share the table, and each reads the entries of its own path. `laravel halogen:doctor` reports a missing table.

## Understand recorded events

A create and a delete each write an entry, and an update one only when its data changes. A record action records its name, and a bulk run's entries, one per record, share a batch. The changes cover the form's columns. A column that the model's JSON leaves out, such as a password's hash, is stored as `[redacted]`.

A save of a [schema page](../pages/schema-pages.md), such as the store's settings, writes an entry with the fields that it changed, under the page's path and without a record. The value of a `Password` field, and of any field over a `form.Secret`, is stored as `[redacted]`.

A save of a [record page](record-pages.md#react-to-a-save), such as a product's Stock page, is its record's update, with the form's columns and the page's own fields that it changed. A save that changes nothing writes none.

An [action on no record](../actions/placing-actions.md#run-an-action-on-no-record) writes an entry once its `Handle` succeeds, with the action's name as its event and no changes. Where the action shows decides what the entry is under.

| Where the action shows | The entry's resource |
|---|---|
| A resource's header or toolbar, as `CancelStaleOrders` in the orders' `IndexHeaderActions` | The resource's slug, `orders` |
| The `HeaderActions` of a schema page, a custom page or a dashboard other than the home one | The page's path |
| The user menu, the tenant menu, a multi-factor provider, the home dashboard's header, or an `action.Panel` that the panel's `Actions` adds | None |

A refused run, a failed one and a Precognition request write nothing. A form action such as `UseCustomerCountry` writes an entry with no changes: on the order of the edit page, or under the resource from the create page. The country it fills reaches the order with the save, which has its own entry.

Inside a [write transaction](../concepts/writes.md#transaction-boundaries), the entry rolls back with the write. Without one, the log writes it as Halogen dispatches the [write event](../reference/events.md#write-events).

The log also keeps logins, logouts, password resets, refused authorizations, export downloads, and the starts and ends of imports that have an actor, after the request commits. Their details are the IP address, the request's method and path, the file, or the number of rows, which an import's end splits into written and refused. A failed login has no actor and leaves no entry.

The [origin](../reference/events.md#write-events) tells readers how the actor made the change. An AI client's call to the [MCP server](../integrations/mcp-server.md) reads “Olivia Martin via Claude”, and a script's to the [HTTP API](../integrations/http-api.md) “Olivia Martin via the API”. Neither holds the access token's ID.

### Leave a resource or a page out

A resource's `WithoutActivityLog` leaves its writes, record pages' saves, action runs, exports, imports and timeline out. A schema page's `WithoutActivityLog` leaves its saves and its header actions' runs out. A record page has no such setter, since its saves are its record's updates.

The boot refuses `WithoutActivityLog` on a schema page that has neither a `SubmitFunc` nor `HeaderActions`. Its problem names the page, then says `has no SubmitFunc and no HeaderActions, so the activity log records nothing of it: remove its WithoutActivityLog`. Custom pages and dashboards have no such setting, and the log keeps their header actions' runs. Record the application's work outside the panel yourself.

## Keep a secret out of the log [#keep-a-secret-out]

The log stores what each changed field held, so a secret in a plain text field is in the log for everyone who can read the table. Settings pages often hold one, such as a payment gateway's key.

| To keep out | Do |
|---|---|
| The value of a model's column | Leave it out of the model's JSON with `json:"-"`, as a `crypt.Encrypted` column is. The log stores `[redacted]`. |
| The value of a schema page's or a record page's field | Bind it to a [`form.Secret`](../forms/text-input.md#secret), or make it a `Password()` input. A repeater with one in its items is redacted whole. |
| Everything about a resource or a schema page | Call its `WithoutActivityLog`. |

A `form.Secret` puts the secret in the data's type, so every field over it is a password, with no setter to forget. No page or modal sends its value to the browser, and the log stores `[redacted]` for it. An entry that the log already holds keeps its values. Delete it from the log's table, and replace the secret.

## Authorize record history

The timeline loads the 20 most recent entries when the View page asks for them, and more as it scrolls. To keep it to admins, give the orders' policy `ViewActivity: policies.ViewOrderActivity` beside its other abilities.

::include[../../../go/examples/shop/docs/resources/activity-log/policies/activity.go#resources/activity-log/3]{meta='title="policies/policies.go"'}

Without that ability, the timeline follows View access. Each read applies the reader's field visibility, to older changes too: hidden values stay out, and a redacted value reads as changed without its values. Users who may open Activity also get a link to the record's entries there.

The record's [pages](record-pages.md) narrow each read too, on the timeline and on the Activity page:

- A field that any of the record's pages hides from the reader stays out of every entry, whichever page or form shows it.
- A field that only a record page has shows only to a reader who may view the record and open that page on it, as its `VisibleFor` decides.
- A deleted record's entries show none of its pages' own fields.

## Expose the Activity page

The page's ability guards its route, `/admin/activity`, which answers `403` to anyone else. Each entry then shows to the readers that its place allows.

| Entry | Shows to |
|---|---|
| A record's | Readers with the resource's `ViewAny` and its policy's `View`, or `Update` where the policy sets no `View`, within the record's scope |
| A deleted record's | Readers with the resource's `ViewAny` |
| A resource's without a record, such as an action's run or an export's download | Readers with the resource's `ViewAny` |
| A schema page's save or header action's run | Readers who may open the page, with the fields that it shows them |
| One of no resource and no page, such as a login or a run from the user menu | Everyone admitted to Activity |

Under tenants, a record that exists shows wherever its scope and policy allow. Every other entry shows only under the tenant that wrote it. An entry of no resource and no page written under no tenant, such as a login, shows under each.

A [record store](record-stores.md#declare-capabilities)'s `Find` answers alike for a deleted record and for one outside the reader's reach. The log asks the store's `Exists` about such a record. A store that isn't a `halogen.StoreExister` keeps its entries hidden, since the record may be another user's.

What someone changed on their [profile](../users-and-access/profile.md) shows to them alone. The other readers see that the profile was saved.

An action's entry reads with the action's label and has the kind `action`. When the panel has no action of that name, the entry reads with the name in words.

Filter by actor, resource or page, event or date, and search by a record's key. Pages hold 25 entries, or 50 or 100 by choice. Halogen checks the records in chunks of 100 without a total, so a deeper page reads the entries before it.

The page has no navigation item of its own. Add one with `NavigationItems`, with its URL from `halogen.ActivityURL` and the page's ability in `VisibleFor`. This item puts Activity third in Sales.

::include[../../../go/examples/shop/docs/resources/activity-log/sales/panel.go#resources/activity-log/4]{meta='title="admin/panel.go"'}

`ActivityURL` returns the page's absolute URL in the request's panel and tenant, and an error in a panel without an Activity page.

## Link to one member's entries

Add **My changes** with a URL built for the signed-in user, and reuse the page's ability in `VisibleFor`, so only users who may follow the link see it.

::include[../../../go/examples/shop/docs/resources/activity-log/changes/panel.go#resources/activity-log/6]{meta='title="admin/panel.go"'}

Each actor that `ActivityURL` receives adds a user to the filter. `ActivityURLIn` builds the URL in another panel. A filter grants nothing, and a refused visit is a `403`.

On a member's record, pass the member to `ActivityURL` in a [URL action](../actions/url-actions.md).

## Record background work

The queued `RequestProductIndex` job calls `ActivityLog.Record` with a `halogen.Activity`, which records an indexing request for the product's ID without field changes. `Record` writes in the context's transaction, if one is open.

::include[../../../go/examples/shop/docs/resources/activity-log/admin/request_product_index.go#resources/activity-log/7]{meta='title="admin/request_product_index.go"'}

List the job in `Jobs` in `bootstrap/app.go`. Dispatch it from the products' `AfterSave` with `queue.Dispatch(ctx, RequestProductIndex{ProductID: product.ID, Actor: auth.ID(ctx)})`, since the job runs outside the request and carries its actor itself. `Record` takes the origin from the job's context, so a job that a script's save dispatched reads “via the API” too. Set the entry's `Origin` to record another.

This store has no tenant. Tenant work gives the tenant's key too, which a job that a request dispatched reads with `tenancy.Key`. Once a record is deleted, its history relies on that stored key, since Halogen has no record left to check against its scope and policy.

## Prune and verify history

Entries stay until a positive retention span expires them. A span that isn't positive fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: ActivityLogRetention needs ActivityLog and a positive duration
```

The panel [schedules its pruning](../deployment/workers.md#schedule-halogenprune) every hour, with no code of yours, so run `laravel schedule:work` or the scheduler's cron entry. `laravel halogen:prune` runs a pass at once. It deletes the stale files first and the expired entries last. An error stops the pass, and the command exits with a failure that names the panel.

Turn the log on in the test's panel. The test submits a shipping country as staff and finds the entry by the order's key, starting from an order in another country with the rest of the form as its Edit page sends it.

::include[../../../go/examples/shop/docs/resources/activity-log/tests/orders_test.go#resources/activity-log/9]{meta='title="tests/orders_test.go"'}

`halogentest.AssertActivityLogged` reads the record's stored entries before visibility applies and returns the newest that matches, whose `Origin` is the zero `halogen.Origin` for a write from the panel's pages. `AssertActivityNotLogged` checks a record that stays out, and `AssertActivityQueued` returns a queued job that writes an entry. Test the timeline's and the Activity page's access apart.

## See also

- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- Reference: [Server events](../reference/events.md)
- How-to: [Organize the navigation](../panels/navigation.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
