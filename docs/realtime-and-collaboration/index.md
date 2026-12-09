---
title: Realtime and collaboration
description: How a panel keeps several people's screens in step, and which stores it keeps of what they share beside the records.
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

The shop's team edits the same records at once. Halogen tells each browser when a record changes, then reloads it as the person reading it. Lists stay current, forms keep unsaved input, and discussions sit beside the work they describe.

## The browser reloads as its own user

| Change | What the other browser does |
|---|---|
| A record is written | Shows a refresh pill on its list |
| An open record is saved | Merges saved fields into its edit form |
| A live widget's source changes | Reloads that widget |
| A notification is broadcast | Shows a toast and refreshes the bell's count |

A record-change broadcast carries identifiers and whether the record was deleted. Each browser reloads through its user's query scope, projection and policies. A field hidden from staff stays hidden when an admin changes it.

## Broadcasting connects open pages

Turn on broadcasting and configure the application's Reverb connection:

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

Resource lists and edit forms subscribe without further configuration. A list offers **3 updated · Refresh** instead of moving rows under the pointer. `Table::auto_refresh()` makes it reload on changes. List reloads are throttled to two seconds.

Table widgets follow their resources. Other widgets opt in with `live::<Order>()`, for example, and navigation badges follow their resource's writes. Edit forms show who else is present, take saved values in untouched fields and mark conflicts in fields you changed.

Without a configured Reverb connection, a broadcasting panel's lists poll every 15 seconds. Forms and badges load with the page; widgets can use their own polling interval. Broadcasts use the queue, so run a worker beside Reverb.

## Shared work lives beside the records

| Store | What it keeps | Panel method |
|---|---|---|
| Activity log | Who wrote, acted or signed in, with field changes | `activity_log::<ActivityEntry>()` |
| Discussions | Threads, replies and mentions on records and pages | `discussions::<DiscussionMessage>()` |
| Collaboration drafts | A rich editor's shared document before a save | `collaboration_drafts::<CollaborationDraft>()` |

Each store lives in your application's database. The activity log needs no broadcaster. Discussions poll without one. Collaborative editors need Reverb to share drafts and otherwise behave as plain editors.

## Why it works this way

Broadcasting values would require a separate projection for each recipient. Reloading through the page's own handler applies the same access checks as opening it. The default refresh pill also keeps rows still while someone chooses an action.

## Guides

- [Set up broadcasting](set-up.md): the Reverb connection, the queue, the channels and what each user may join.
- [Keep lists, records and widgets live](live-data.md): the refresh pill, `auto_refresh`, live widgets and badges, polling.
- [Show who else is editing](presence.md): avatars on a form and on its fields, and merging another user's save.
- [Write rich text together](collaborative-editing.md): a shared draft with live carets that saves through the normal update.
- [Discuss records and pages](discussions.md): threads, mentions and notifications that reach only those who may read.
- [Keep an activity log](activity-log.md): who did what, a timeline on each View page, and the Activity page.

## Reference

- [Run realtime in production](../production/realtime.md)
- [Test events, notifications and realtime](../testing/events-and-notifications.md)
