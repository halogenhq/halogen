---
title: Realtime and collaboration
description: Keep shared records current across browsers, merge concurrent work, and store discussions, rich-text drafts and activity beside your records.
type: concept
related:
  - realtime-and-collaboration/set-up
  - realtime-and-collaboration/live-data
  - realtime-and-collaboration/presence
  - realtime-and-collaboration/discussions
  - realtime-and-collaboration/activity-log
prerequisites:
  - core-concepts/writes
---

Halogen keeps the shop's team working from the same records. A write tells other browsers which record changed. Each browser fetches what its own user may read, while forms preserve unsaved input and identify conflicting edits.

## The browser reloads as its own user

| What happens | What another browser shows |
|---|---|
| A resource record changes | A refresh pill on the list |
| An open record is saved | Saved values in untouched fields and conflicts in edited fields |
| A live widget's source changes | The widget's refreshed content |
| A notification is broadcast | A toast and a refreshed bell count |

The record-change event carries identifiers and a deletion flag. Reloading applies the reader's query scope, projection and policies, so an admin's save doesn't expose a field hidden from staff.

## Broadcasting connects open pages

Enable broadcasting on the panel and configure the application's Reverb connection:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .broadcasting()
}
# fn main() {}
```

Resource lists and edit forms subscribe automatically. Lists collect changes behind **3 updated · Refresh**; `Table::auto_refresh()` reloads them without waiting for a click. Table widgets and navigation badges follow their resources. Other widgets choose their sources with `live::<Order>()`.

Edit forms show the people present and the fields they're using. A save merges into each open form field by field. A collaborative rich editor shares typing and carets within one field, while its document remains a draft until a form saves.

A broadcasting panel without a configured Reverb connection polls lists every 15 seconds. Widgets can poll at their configured intervals; forms and badges load with the page. Record-change broadcasts use the queue, so Reverb needs a queue worker alongside it.

## Shared work lives beside the records

Your application's database holds each store:

| Store | Contents | Panel method |
|---|---|---|
| Activity log | Writes, actions and security events with field changes | `activity_log::<ActivityEntry>()` |
| Discussions | Messages, replies and mentions on a record or page | `discussions::<DiscussionMessage>()` |
| Collaboration drafts | Shared rich-text documents awaiting a save | `collaboration_drafts::<CollaborationDraft>()` |

Activity logging works without broadcasting. Discussions poll when they have no live connection. Collaborative fields act as plain editors without Reverb.

## Why it works this way

A page reload uses the same authorization path as opening that page. Sending record values over a shared channel would need a separate projection for every recipient. The refresh pill lets users choose when list rows move while they're selecting records or actions.

## Guides

- [Set up broadcasting](set-up.md): connect Reverb, run the queue and authorize channels.
- [Keep lists, records and widgets live](live-data.md): choose refresh behavior and polling intervals.
- [Show who else is editing](presence.md): follow other editors and resolve field conflicts.
- [Write rich text together](collaborative-editing.md): configure shared drafts and carets.
- [Discuss records and pages](discussions.md): add threads, mentions and notifications.
- [Keep an activity log](activity-log.md): record writes and read their history.

## Reference

- [Run realtime in production](../production/realtime.md): operate the connection and workers.
- [Test events, notifications and realtime](../testing/events-and-notifications.md): assert broadcasts and shared work.
