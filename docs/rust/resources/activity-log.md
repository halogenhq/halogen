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

Show who changed an order, which fields changed and where the request came from: in a timeline on the record's [View page](view-page.md), and on the Activity page, a searchable history across resources.

## Define log storage

Run `halogen:install --activity-log`, which writes the migration and the model. The model derives `halogen::ActivityLogStore` after its `#[model(..)]`, which implements `halogen::store::ActivityLogStore` and checks its columns at compile time, with a nullable `user_id` of the user's key type. The actors are `crate::models::User`. When the panel's users are another model, name it with `#[activity_log(user = Member)]`.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/1]{meta='title="src/models/activity_entry.rs"'}

`ActivityEntry` maps to `activity_log`. Each entry names its panel and its event, and may carry the slug of a resource or a page, a record's key, a bulk run's batch and a tenant. The migration indexes the timelines, the actors and the batches.

Deleting a user leaves its entries' actor null. The nullable JSON origin stays empty for the panel's own page writes, and the changes column holds a list of `FieldChange` values.

## Register storage and access

Register the store before the page and the retention. This panel lets admins open Activity and keeps entries for a year.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/2]{meta='title="src/admin/mod.rs"'}

Panels at different paths may share the table, and each reads the entries of its own path. `halogen:doctor` reports a missing table.

## Understand recorded events

A create and a delete each write an entry, and an update writes one only when its data changes. An action records its ID, and a bulk run's entries, one per record, share a batch. The changes cover the form's columns, with secrets and values that Halogen can't serialize redacted.

A save of a [schema page](../pages/schema-pages.md), such as the store's settings, writes an entry with the fields that it changed, under the page's slug and without a record. A `password` field's value is redacted.

Inside a [write transaction](../concepts/writes.md), the entry rolls back with the record. Otherwise Halogen records it when it dispatches the event after the write.

The log also keeps the logins, logouts, password resets, refused authorizations, export downloads, and the starts and ends of imports that have an actor. An import's end gives the rows written and refused. A failed login has none and goes to the security log alone.

The [origin](../reference/events.md#write-events) tells readers how the actor made the change: an [MCP](../integrations/mcp-server.md) entry reads “Olivia Martin via Claude”, and [API](../integrations/http-api.md) and [assistant](../integrations/assistant.md) entries read “via the API” and “via the assistant”. Client tokens stay private.

`#[halogen::resource(.., without_activity_log)]` leaves a resource's writes, exports, imports and timeline out, and `#[halogen::page(.., without_activity_log)]` a page's saves. Record the application's work outside the panel yourself.

## Keep a secret out of the log [#keep-a-secret-out]

The log stores what each changed field held, so a secret in a plain text field is in the log for everyone who can read the table. Settings pages often hold one, such as a payment gateway's key.

| To keep out | Do |
|---|---|
| The value of a model's column | Give it a type that Halogen redacts: `PasswordHash` or `Encrypted`. A column that the model doesn't serialize is redacted too. |
| The value of a schema page's field | Make the field a `password()` input. A repeater with one in its items is redacted whole. |
| Everything about a resource or a page | Add `without_activity_log` to its declaration. |

Halogen can't tell that a plain text field named `api_key` is one, so check the settings' form before you turn the log on. An entry that the log already holds keeps its values. Delete it from `activity_log`, and replace the secret.

## Authorize record history

The timeline loads 20 entries once it comes into view and more as it scrolls. To keep it to admins, add `view_activity` to the order policy beside its other methods.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/3]{meta='title="src/models/order.rs"'}

Without that ability, the timeline follows View access. Each read applies the reader's field visibility, to older changes too: hidden values stay out, secrets read **changed**, and **Show the change** expands a long value. Users who open Activity also get a link to the record's entries there.

## Expose the Activity page

The page's ability guards its navigation item and its route. A record's entries also need list access, the record's visibility and its scope, while anyone admitted to Activity reads the security entries that have no record.

A page's entries show to the readers who may open the page, with the fields that it shows them, and under tenants in the tenant that the save ran under. What someone changed on their [profile](../users-and-access/profile.md) shows to them alone. The other readers see that the profile was saved.

Filter by actor, resource, event or date, and search by a record's key. Pages hold 25 entries, or 50 or 100 by choice. Halogen checks the records in chunks without a total, so a deeper page reads the entries before it.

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
