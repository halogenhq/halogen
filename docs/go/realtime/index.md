---
title: Realtime and collaboration
description: Keep shared records current across browsers, merge a colleague's saves into an open form, and show who else has a record open.
type: explanation
related:
  - realtime/set-up
  - realtime/live-data
  - notifications/broadcast
  - deployment/realtime
prerequisites:
  - concepts/writes
---

Realtime keeps the team's open pages connected to committed records. A broadcast names a change by its IDs, and each browser that shows the record reloads it through its user's own scoped query and policies.

Lists, widgets, navigation badges and edit forms follow saved data. What a user types stays theirs until they save it, beside the saves of the colleagues who have the same record open.

## Connected pages

Enable broadcasting on a panel:

::include[../../../go/examples/shop/docs/realtime/set-up/admin/panel.go#realtime/index/1]{meta='title="admin/panel.go"'}

Configure Reverb and a queue worker using [Set up broadcasting](set-up.md). Lists and edit forms then subscribe to the channels of their resources and records. A widget names the models whose writes change it with `Live`, while table widgets and navigation badges follow their resources with no declaration.

A panel that broadcasts without a Reverb connection polls its lists every 15 seconds. A table's `Poll` and a widget's poll interval cover data that changes outside the panel. A configured socket that disconnects doesn't start that fallback.

## Saved values and drafts

Lists collect the changes that arrive behind a refresh pill, unless their table's `AutoRefresh` reloads them at once. An edit form merges a colleague's saved values into the fields that its user left alone and keeps the user's own edits. A field that both of them changed waits for the user's review, and the resource's version check refuses a save over a record that changed since the form loaded it.

The user's unsaved input is a draft in their own browser, which [Keep drafts and autosave](../forms/drafts-and-autosave.md) recovers and saves. An activity log records each committed write on its own, whether or not the panel broadcasts.

## Why it works this way

Sending record values to every subscriber would need a separate projection for each recipient. A broadcast of IDs alone lets the ordinary request path apply the reader's field visibility, scope and current access. The list's refresh pill also lets users decide when rows move under a selection.

The panel broadcasts from its own listeners of the write events that a host's listeners receive too: `halogen.RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`. Each runs once its write commits, so a rolled-back write tells nobody.

## Guides

- [Set up broadcasting](set-up.md)
- [Keep lists, records and widgets live](live-data.md)

## Reference

- [Broadcast wire data](../../shared/broadcasts.md)

## See also

- How-to: [Broadcast a notification](../notifications/broadcast.md)
- How-to: [Run realtime in production](../deployment/realtime.md)
- How-to: [Keep drafts and autosave](../forms/drafts-and-autosave.md)
