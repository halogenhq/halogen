---
title: Activity log
description: Record panel activity, restrict access to a record's timeline and let editors restore earlier field values.
type: how-to
related:
  - resources/lifecycle-hooks
  - resources/soft-deletes
  - reference/events
  - test-and-deploy/workers
---

The activity log shows who changed a record, which values changed and where the write came from.

## Define log storage

Run `laravel halogen:install --activity-log`.

:::rust
The installer writes the `ActivityEntry` model and the migration for `activity_log`. Run `laravel migrate`.
:::

:::go
Add the migration entry the installer prints to `All` in `database/migrations/migrations.go`. Run `laravel migrate` and point the store at the migrated table.
:::

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/1]{meta='title="src/models/activity_entry.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/admin/activity_log.go#resources/activity-log/1]{meta='title="admin/activity_log.go"'}

## Register storage and access

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/admin/panel.go#resources/activity-log/2]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Store | `activity_log` | `ActivityLog` | Record panel events and show timelines on View. |
| Activity page | `activity_log_page` | `ActivityLogPage` | Require a panel ability to open the combined history. |
| Retention | `activity_log_retention` | `ActivityLogRetention` | Set a positive age for pruning entries. |
| Opt out | `without_activity_log` | `WithoutActivityLog` | Exclude a resource or schema page from the log. |
| Timeline | `view_activity` | `ViewActivity` | Restrict history beyond permission to view the record. |
| Recovery | `restorable` | `Restorable` | Let editors restore earlier form values. |

Register the store before configuring the page or retention. Panels may share storage. Each reads its own entries. Run `laravel halogen:doctor` to check for a missing table.

## Understand recorded events

An entry identifies its panel, actor and event. The resource slug and record key locate a record. A batch groups related writes. A tenant key keeps the entry with the tenant that wrote it. An origin can distinguish an API or assistant request from a panel visit.

The panel logs record writes, action runs, import starts and finishes, and export downloads. It also records sign-ins, sign-outs, password resets and access denials with an actor. A write inside a transaction commits or rolls back together with its entry.

An action without a record uses the resource or page slug when available. A user menu action has neither. A schema page save uses the page slug. A change to a record through a [record page](record-pages.md) appears in the record's history.

## Record what an action changed [#record-an-actions-own-changes]

Shop stores a product's reorder point separately. Report the old and saved values from the action handler with :rust[`action::changed`]:go[`action.Changed`]. Construct the change with :rust[`ActionChange::new`]:go[`action.NewChange`]. Give the change a label that readers can recognize.

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/reorder-point]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/reorder/set_reorder_point.go#resources/activity-log/reorder-point]{meta='title="admin/set_reorder_point.go"'}

A bulk action reports each record's changes separately. These values appear beside the form changes. A restore can only write back form fields.

## Keep a secret out of the log [#keep-a-secret-out]

The log redacts model columns excluded from serialization. On record and schema pages, bind sensitive fields to :rust[`Secret`]:go[`form.Secret`] or configure a :rust[`password`]:go[`Password`] input. Mark a change you report yourself with :rust[`ActionChange::secret`]:go[`Change.Secret`].

:::warning
Everyone who can read an entry can read the values an action reports unless you mark them secret.
:::

## Authorize record history

The timeline follows View access unless you add a separate ability. Halogen checks which fields the reader may see when reading history, including older entries.

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/3]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/policies/activity.go#resources/activity-log/3]{meta='title="policies/policies.go"'}

## Restore an earlier value

Enable restoration on the resource. Open the order's timeline, choose **Restore** for the entry or a single field and review the proposed changes.

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/restorable]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/restorable/orders.go#resources/activity-log/restorable]{meta='title="admin/orders.go"'}

The preview compares earlier values with the current record. Keep any current values you want to preserve. The save checks update permission, field access, validation, [hooks and the record version](lifecycle-hooks.md). If someone edits the record after the preview, open the preview again.

A successful restore creates its own entry linked to the source. For a translated value, restoration applies to the changed locale.

<details>
<summary>When a field can't be restored</summary>

The field must still exist on Edit, have an earlier value in the entry and be writable by the reader. The log can't restore redacted values, files or relationship links. Use the ordinary form to replace them.

</details>

## Expose the Activity page

Add a navigation item with :rust[`navigation_item`]:go[`NavigationItems`]. Apply the page ability to the item with :rust[`visible_for`]:go[`VisibleFor`].

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/sales/panel.go#resources/activity-log/4]{meta='title="admin/panel.go"'}

Page access alone doesn't grant access to every entry. Readers must be able to list the resource and reach and view an existing record. A deleted record's history requires list access. A [record store](record-stores.md) must distinguish missing records from inaccessible ones. Schema page entries require access to that page.

## Link to one member's entries

Build an actor filter with :rust[`ActivityUrl::new().actor(user)` and call `url` or `url_in`]:go[`ActivityURL` or `ActivityURLIn`]. The filter leaves the reader's permissions intact.

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/changes/panel.go#resources/activity-log/6]{meta='title="admin/panel.go"'}

## Record background work

A job that writes directly must log its own event. Use :rust[`ActivityLogStore::record`]:go[`ActivityLog.Record`] with the actor and panel. Preserve the origin when available. Pass the tenant key too when the work belongs to a tenant.

::include[../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/7]{meta='title="src/jobs/request_product_index.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/admin/request_product_index.go#resources/activity-log/7]{meta='title="admin/request_product_index.go"'}

## Prune and verify history

Without retention the log keeps every entry. Run [`halogen:prune`](../test-and-deploy/workers.md#schedule-halogenprune) to remove expired entries.

:::rust
Schedule the command hourly.
:::

:::go
The panel schedules pruning hourly. Run the application's scheduler.
:::

::include[../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/8]{meta='title="src/schedule.rs"'}

Check the actor and the changed values after a staff member edits an order.

::include[../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/9]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/tests/orders_test.go#resources/activity-log/9]{meta='title="tests/orders_test.go"'}
