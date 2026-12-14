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

Show who changed an order, which fields changed and where the request came from. Use the record's [View page](view-page.md) for a timeline and the Activity page for a searchable history across resources.

## Define log storage

Run `halogen:install --activity-log` to generate the migration and model. The `activity_log` attribute checks the storage columns and the key type of `User` at compile time.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/1]{meta='title="src/models/activity_entry.rs"'}

`ActivityEntry` maps to `activity_log`. Each entry identifies the panel and event. It can also carry a resource slug, primary key, bulk batch and tenant. The migration indexes timelines, actors and batches.

Deleting a user leaves a null actor reference. The nullable JSON origin stays empty for panel page writes. The changes column holds a list of `FieldChange` values.

## Register storage and access

Register the store before configuring the page or retention period. This panel lets admins open Activity and keeps entries for one year.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/2]{meta='title="src/admin/mod.rs"'}

Panels at different paths can share a table. Reads select entries for the requesting panel's path. Run `halogen:doctor` to check for a missing table.

## Understand recorded events

Create and Delete produce entries. Update produces one only when data changes. An action records its ID. Bulk runs share a batch across per-record entries. Changes cover form columns and redact secrets and values Halogen can't serialize.

Inside a [write transaction](../concepts/writes.md), the entry rolls back with the record. Otherwise Halogen records the entry when it dispatches the event after writing.

The log also covers login, logout, password reset, authorization denial, export download and import start when there's an actor. Failed login attempts have no actor and go to the security log alone.

The [origin](../reference/events.md#write-events) tells readers how the actor made the change. An [MCP](../integrations/mcp-server.md) entry can read “Olivia Martin via Claude”. [API](../integrations/http-api.md) and [assistant](../integrations/assistant.md) entries say “via the API” and “via the assistant”. Client tokens stay private.

Set `without_activity_log` to exclude a resource's writes, exports, imports and timeline. Record application work outside the panel explicitly.

## Authorize record history

The timeline loads 20 entries when it comes into view and fetches more on scroll. To restrict it to admins, add `view_activity` to the existing order policy. Keep the other operation methods.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/3]{meta='title="src/models/order.rs"'}

Without this ability, the timeline uses View access. Each read applies the reader's field visibility, even to older changes. Hidden values stay out. Secrets show **changed**. Expand **Show the change** to read long values. Users with Activity access also get a link to the record's entries.

## Expose the Activity page

The page ability protects both navigation and the route. Record entries also require list access, record visibility and scope. Anyone admitted to Activity can read security entries without a record.

Filter by actor, resource, event or date. Search by primary key. Pages show 25 entries by default or 50 or 100 by choice. Halogen checks records in chunks without a total. Deeper pages require reading earlier entries.

By default, Activity follows other items in the unlabelled group. Move it to position three in Sales with `NavigationItem::activity()`.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/4]{meta='title="src/admin/mod.rs"'}

The explicit item replaces the default. It retains the label, icon and access check unless you customize presentation. Register the page and give it only one Activity item.

```text
the navigation item `NavigationItem::activity()` leads to the Activity page, which the panel doesn't have: open it with `activity_log_page`
two navigation items lead to the Activity page: keep one
```

## Link to one member's entries

Add **My changes** with a URL built for the signed-in user. Reuse the page ability in `visible_for` so the link appears only for users who can follow it.

::include[../../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/6]{meta='title="src/admin/mod.rs"'}

Each `actor` adds a user to the filter. `url` builds an absolute URL for the request's tenant. Use `url_in::<W>()` for panel `W`. Both require an Activity page. Filtering doesn't grant access. A denied visit returns `403`.

On a member's record, pass the member to `actor` in a [URL action](../actions/url-actions.md).

## Record background work

Import `ActivityLogStore` so the queued `RequestProductIndex` job can call `ActivityEntry::record`. It records an indexing request for the product ID with no field changes.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/7]{meta='title="src/jobs/request_product_index.rs"'}

A job dispatched by a request inherits its actor, panel and origin. This store has no tenant. For tenant work, supply the tenant key too. History relies on that stored key after deletion, when Halogen can't check the live record's scope and policy.

## Prune and verify history

Entries remain indefinitely unless you set a positive retention span. An invalid span panics. Schedule `halogen:prune` hourly to remove expired entries.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/8]{meta='title="src/schedule.rs"'}

A pruning error leaves file cleanup running and makes the command exit with failure.

Enable the log on the test panel. The test submits a shipping country as staff and looks up the entry by primary key. Use an order with a different starting country and include the other fields your Edit form requires.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/9]{meta='title="tests/orders.rs"'}

The assertion checks the event, origin, changed field and actor before visibility filtering. Test timeline and Activity access separately.

## See also

- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
- Reference: [Server events](../reference/events.md)
- How-to: [Organize the navigation](../panels/navigation.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
