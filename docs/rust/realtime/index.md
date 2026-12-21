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

Choose when teammates should see each other's work. A shipping list usually needs committed changes. Two people writing a product description may need to see each keystroke. A discussion keeps their conversation alongside the record.

## Connected pages

Call `Panel::broadcasting` on the panel that serves the team. This `panel` function keeps Shop's `AdminPolicy::view_panel` access check and React renderer.

::include[../../../rust/examples/shop/docs/realtime/src/index.rs#realtime/index/1]{meta='title="src/admin/mod.rs"'}

Connect Reverb and run a queue worker. Open lists and edit forms subscribe to the channels they need. A widget declares which models affect it. Table widgets and navigation badges follow their resources.

With broadcasting enabled and no Reverb connection configured, lists poll every 15 seconds by default. A disconnected socket doesn't start polling. For changes outside the panel, such as a storefront checkout, choose an application event or a polling interval.

## Saved values and drafts

A list collects updates until the user chooses **Refresh**, unless you enable automatic refresh. Edit forms take saved changes to untouched fields. They keep local edits and flag conflicts for review.

A collaborative rich editor persists the shared draft separately. Saving still checks access and validates the record. Discussions store messages and replies with their own access checks. The activity log can track committed operations independently of broadcasting.

## Why it works this way

A colleague may see different orders or different fields on the same order. A change event identifies what changed. Each browser requests the data again under its user's scope and policy. The refresh control also keeps rows still while someone selects them.

[The life of a write](../concepts/writes.md) explains when the panel dispatches the events.

## Guides

- [Set up broadcasting](set-up.md) to connect the panel and worker.
- [Keep lists, records and widgets live](live-data.md) to choose when to reload.
- [Show who else is editing](presence.md) to coordinate changes to one order.
- [Write rich text together](collaborative-editing.md) to share a draft.
- [Discuss records and pages](discussions.md) to add threads and mentions.

## Reference

- [Channels, events and broadcast payloads](../../shared/broadcasts.md)

## See also

- How-to: [Keep an activity log](../../resources/activity-log.md)
- How-to: [Run realtime in production](../deployment/realtime.md)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
