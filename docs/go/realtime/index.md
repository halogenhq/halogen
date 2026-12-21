---
title: Realtime and collaboration
description: Keep shared records current across browsers, merge concurrent work, and store discussions, rich-text drafts and activity beside your records.
type: explanation
related:
  - realtime/set-up
  - realtime/live-data
  - realtime/presence
  - realtime/discussions
  - resources/activity-log
prerequisites:
  - concepts/writes
---

Choose when teammates see each other's work. A shipping list usually needs committed changes. Two people writing a product description may need each keystroke. A discussion keeps their conversation beside the record.

## Connected pages

Call `Broadcasting` on the panel that serves the team. Shop's panel keeps its `policies.ViewPanel` access check and its React renderer:

::include[../../../go/examples/shop/docs/realtime/set-up/admin/panel.go#realtime/index/1]{meta='title="admin/panel.go"'}

Connect Reverb and run a queue worker, as [Set up broadcasting](set-up.md) shows. Open lists and edit forms then subscribe to the channels of their resources and records. A widget names the models whose writes change it with `Live`. Table widgets and navigation badges follow their resources with no declaration.

A panel that broadcasts without a Reverb connection polls its lists every 15 seconds. A configured socket that disconnects doesn't start that fallback. For data that changes outside the panel, such as a storefront's checkout, use an event of your own, a table's `Poll` or a widget's poll interval.

## Saved values and drafts

A list collects the changes that arrive behind a refresh pill, unless its table's `AutoRefresh` reloads it at once. An edit form merges a colleague's saved values into the fields that its user left alone and keeps the user's own edits. A field that both of them changed waits for the user's review, and the resource's version check refuses a save over a record that changed since the form loaded it.

The user's unsaved input is a draft in their own browser, which [Keep drafts and autosave](../forms/drafts-and-autosave.md) recovers and saves. A [collaborative rich editor](collaborative-editing.md) keeps its shared draft apart from the record, and the save still checks access and validates the record. [Discussions](discussions.md) store messages and replies with their own access checks. An [activity log](../../resources/activity-log.md) records each committed write, whether or not the panel broadcasts.

## Why it works this way

A colleague may see other orders, or other fields of the same order. Sending record values to every subscriber would need a projection for each recipient. A broadcast names a change by its IDs alone, and each browser reloads the record under its own user's scope, field visibility and policy. The refresh pill also keeps rows still while someone selects them.

The panel broadcasts from its own listeners of the write events that a host's listeners receive too: `halogen.RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`. Each runs once its write commits, so a rolled-back write tells nobody. [The life of a write](../concepts/writes.md) explains when the panel dispatches them.

## Guides

- [Set up broadcasting](set-up.md) to connect the panel and its worker.
- [Keep lists, records and widgets live](live-data.md) to choose when to reload.
- [Show who else is editing](presence.md) to coordinate changes to one order.
- [Write rich text together](collaborative-editing.md) to share a draft.
- [Discuss records and pages](discussions.md) to add threads and mentions.

## Reference

- [Channels, events and broadcast payloads](../../shared/broadcasts.md)

## See also

- How-to: [Keep an activity log](../../resources/activity-log.md)
- How-to: [Run realtime in production](../deployment/realtime.md)
- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
