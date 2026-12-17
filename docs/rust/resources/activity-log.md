---
title: Keep an activity log
description: Record panel writes, action runs and security events, then show authorized field changes in record timelines and a searchable Activity page.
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

Run `halogen:install --activity-log`, which writes the migration and the model. The model derives `halogen::ActivityLogStore` after its `#[model(..)]`. The derive implements `halogen::store::ActivityLogStore` and checks the columns at compile time, with a nullable `user_id` of the user's key type. The actors are `crate::models::User`. When the panel's users are another model, name it with `#[activity_log(user = Member)]`.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/1]{meta='title="src/models/activity_entry.rs"'}

`ActivityEntry` maps to `activity_log`. Each entry names its panel and its event, and may carry the slug of a resource or a page, a record's key, a bulk run's batch and a tenant. The migration indexes the timelines, the actors and the batches.

Deleting a user leaves its entries' actor null. The nullable JSON origin stays empty for the panel's own pages, and the changes column holds a list of `FieldChange` values.

## Register storage and access

Register the store before the page and the retention. This panel lets admins open Activity and keeps entries for a year.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/2]{meta='title="src/admin/mod.rs"'}

Panels at different paths may share the table, and each reads the entries of its own path. `halogen:doctor` reports a missing table.

## Understand recorded events

A create and a delete each write an entry, and an update writes one only when its data changes. A record action records its name, and a bulk run's entries, one per record, share a batch. The changes cover the form's columns, with secrets and values that Halogen can't serialize redacted.

A save of a [schema page](../pages/schema-pages.md), such as the store's settings, writes an entry with the fields that it changed, under the page's slug and without a record. The value of a `password` field, and of any field over a `Secret`, is redacted.

A save of a [record page](record-pages.md#react-to-a-save), such as a product's Stock page, is its record's update, with the form's columns and the page's own fields that it changed. A save that changes nothing writes none.

An [action on no record](../actions/placing-actions.md#run-an-action-on-no-record) writes an entry once its `handle` succeeds, with the action's name as its event and no changes. Where the action shows decides what the entry is under.

| Where the action shows | The entry's resource |
|---|---|
| A resource's header or toolbar, as `CancelStaleOrders` on the orders list | The resource's slug, `orders` |
| The header of a schema page, a custom page or a dashboard other than the home one | The page's slug under its cluster's |
| The user menu, the tenant menu, a multi-factor provider, the home dashboard's header, or a `PanelAction` that `Panel::action` adds | None |

A refused run, a failed one and a Precognition request write nothing. A form action such as `UseCustomerCountry` writes an entry with no changes: on the order of the edit page, or under the resource from the create page. The country it fills reaches the order with the save, which has its own entry.

Inside a [write transaction](../concepts/writes.md), the entry rolls back with the write. Otherwise Halogen records it as it dispatches the [write event](../reference/events.md#write-events).

The log also keeps the logins, logouts, password resets, refused authorizations, export downloads, and the starts and ends of imports that have an actor. An import's end gives the rows written and refused. A failed login has none and goes to the security log alone.

The [origin](../reference/events.md#write-events) tells readers how the actor made the change: an [MCP](../integrations/mcp-server.md) entry reads “Olivia Martin via Claude”, and [API](../integrations/http-api.md) and [assistant](../integrations/assistant.md) entries read “via the API” and “via the assistant”. Client tokens stay private.

### Leave a resource or a page out

`#[halogen::resource(.., without_activity_log)]` leaves a resource's writes, record pages' saves, action runs, exports, imports and timeline out. `#[halogen::page(.., without_activity_log)]` leaves a schema page's saves and its header actions' runs out. On a record page, it fails to compile, since that page's saves are its record's updates.

The boot refuses the flag on a schema page that has neither a `submit` nor header actions. Its problem names the page's type, then says `` has no `submit` and no header actions, so the activity log records nothing of it: remove its `without_activity_log` ``. Custom pages and dashboards have no such setting, and the log keeps their header actions' runs. Record the application's work outside the panel yourself.

## Keep a secret out of the log [#keep-a-secret-out]

The log stores what each changed field held, so a secret in a plain text field is in the log for everyone who can read the table. Settings pages often hold one, such as a payment gateway's key.

| To keep out | Do |
|---|---|
| The value of a model's column | Give it a type that Halogen redacts: `PasswordHash` or `Encrypted`. A column that the model doesn't serialize is redacted too. |
| The value of a schema page's or a record page's field | Bind it to a [`Secret`](../forms/text-input.md#secret) member, or make it a `password()` input. A repeater with one in its items is redacted whole. |
| Everything about a resource or a schema page | Add `without_activity_log` to its declaration. |

A `Secret` puts the secret in the member's type, so every field over it is a password, with no setter to forget. No page or modal sends its value to the browser, and the log stores `[redacted]` for it. An entry that the log already holds keeps its values. Delete it from `activity_log`, and replace the secret.

## Authorize record history

The timeline loads 20 entries once it comes into view and more as it scrolls. To keep it to admins, add `view_activity` to the order policy beside its other methods.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/3]{meta='title="src/models/order.rs"'}

Without that ability, the timeline follows View access. Each read applies the reader's field visibility, to older changes too: hidden values stay out, secrets read **changed**, and **Show the change** expands a long value. Users who open Activity also get a link to the record's entries there.

The record's [pages](record-pages.md) narrow each read too, on the timeline and on the Activity page:

- A field that any of the record's pages hides from the reader stays out of every entry, whichever page or form shows it.
- A field that only a record page has shows only to a reader who may view the record and open that page on it, as the page's policy decides.
- A deleted record's entries show none of its pages' own fields.

## Expose the Activity page

The page's ability guards its navigation item and its route. Each entry then shows to the readers that its place allows.

| Entry | Shows to |
|---|---|
| A record's | Readers who may list the resource, see the record and reach it in their scope |
| A deleted record's | Readers who may list the resource |
| A resource's without a record, such as an action's run or an export's download | Readers who may list the resource |
| A schema page's save or header action's run | Readers who may open the page, with the fields that it shows them |
| One of no resource and no page, such as a login or a run from the user menu | Everyone admitted to Activity |

Under tenants, a record that exists shows wherever its scope and policy allow. Every other entry shows only under the tenant that wrote it. An entry of no resource and no page written under no tenant, such as a login, shows under each.

A [record store](record-stores.md#declare-capabilities)'s `find` answers alike for a deleted record and for one outside the reader's reach. The log asks the store's `exists` about such a record. A store that doesn't declare `Exists` keeps its entries hidden, since the record may be another user's.

What someone changed on their [profile](../users-and-access/profile.md) shows to them alone. The other readers see that the profile was saved.

An action's entry reads with the action's label and has the kind `action`. When the panel has no action of that name, the entry reads with the name in words.

Filter by actor, resource or page, event or date, and search by a record's key. Pages hold 25 entries, or 50 or 100 by choice. Halogen checks the records in chunks without a total, so a deeper page reads the entries before it.

Activity follows the other items of the unlabelled group, and `NavigationItem::activity()` moves it to the third place in Sales.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/4]{meta='title="src/admin/mod.rs"'}

The explicit item replaces the default one, and keeps its label, icon and access check unless you change them. The panel registers the page and checks that it has one Activity item:

```text
the navigation item `NavigationItem::activity()` leads to the Activity page, which the panel doesn't have: open it with `activity_log_page`
two navigation items lead to the Activity page: keep one
```

## Link to one member's entries

Add **My changes** with a URL built for the signed-in user, and reuse the page's ability in `visible_for`, so only users who may follow the link see it.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/6]{meta='title="src/admin/mod.rs"'}

Each `actor` of an `ActivityUrl` adds a user to the filter. `url` builds an absolute URL in the request's tenant, and `url_in::<W>()` one in panel `W`, and both need an Activity page. A filter grants nothing, and a refused visit answers `403`.

On a member's record, pass the member to `actor` in a [URL action](../actions/url-actions.md).

## Record background work

The queued `RequestProductIndex` job imports `halogen::store::ActivityLogStore` to call `ActivityEntry::record`, which records an indexing request for the product's ID without field changes.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/7]{meta='title="src/jobs/request_product_index.rs"'}

A job that a request dispatches carries its actor, panel and origin. This store has no tenant, and tenant work gives the tenant's key too. Once a record is deleted, its history relies on that stored key, since Halogen has no record left to check against its scope and policy.

## Prune and verify history

Entries stay until a positive retention span expires them, and an invalid span panics. Schedule `halogen:prune` hourly to delete the expired entries.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/8]{meta='title="src/schedule.rs"'}

A failed prune still cleans the files up, and the command exits with a failure.

Enable the log on the test panel. The test submits a shipping country as staff and finds the entry by the order's key, starting from an order in another country with the other fields that the edit form requires.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/9]{meta='title="tests/orders.rs"'}

The assertion checks the event, the origin, the changed field and the actor before visibility applies. Test the timeline's and the Activity page's access apart.

## See also

- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- Reference: [Server events](../reference/events.md)
- How-to: [Organize the navigation](../panels/navigation.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
