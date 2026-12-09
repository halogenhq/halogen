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

A shop's team works the same records at once: two people ship from the Pending tab, an admin fixes a product's price while someone else reads it, a customer's complaint about an order is talked over by whoever picks it up. Halogen keeps their screens in step and keeps a record of what they did, so nobody works from a stale list or saves over a colleague's change unseen.

## What's live with no code of yours

Turn on `broadcasting()` on the panel, give the application a Reverb connection, and these follow each write of the panel with no further code:

- **Lists.** A resource's list counts the records that others changed in a **3 updated · Refresh** pill, or refreshes at once when its table asks for it.
- **Edit forms.** A record's edit form shows who else has it open and the field each of them is in, takes the fields that another user saved, and keeps the ones you changed.
- **Widgets and badges.** A table widget follows its resource, and a stats widget or a navigation badge over a resource reloads when its records change.
- **Notifications.** A notification sent with `Notification::broadcast` shows as a toast in every panel tab its user has open.

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).broadcasting()
}
# fn main() {}
```

## Each refresh re-runs each user's query

A broadcast carries IDs and nothing else: the panel, the resource, the record's key, who wrote it and whether the write deleted it. No value of a record ever goes over the socket. Each browser that shows the record asks the server again, as its own user, and the server answers with the resource's query scope, its projection and its policies applied for that user.

So a member of the staff never learns a field that an admin's save changed and that the staff may not see, and a record that a scope keeps from someone never appears in their list after a refresh. The cost is one request per open page per change, throttled to one every two seconds per list so a bulk action's burst refreshes it once.

## What needs a broadcaster

Everything above runs over Reverb, Laravel for Rust's WebSocket server, through the application's default broadcast connection. Without one, as with `BROADCAST_CONNECTION=log` in development and in tests, a panel keeps working: a list polls its records every 15 seconds, forms, widgets and badges load with the page, and collaborative fields edit as plain editors. Broadcasts go through the queue, so production needs a queue worker beside the Reverb server.

## What the panel keeps of the team's work

Three stores keep what people share beside the records, each in a table of your application and each one call on the panel:

| Store | What it keeps | Turned on by |
|---|---|---|
| Activity log | Every write, action and sign-in, with the fields each write changed | `activity_log::<ActivityEntry>()` |
| Discussions | Threads about a record or a page, with replies and mentions | `discussions::<DiscussionMessage>()` |
| Collaboration drafts | The shared document of a rich editor that several people write at once | `collaboration_drafts::<CollaborationDraft>()` |

The activity log needs no broadcaster. Discussions work without one and poll; collaborative fields need it.

## Why it works this way

Filament's tables follow changes by polling, and its broadcasts carry notifications rather than record changes. Halogen broadcasts IDs and lets Inertia's live props reload what each page shows, because a record's values depend on who reads them: the projection, `visible_to` and the query scope all differ per user, and a broadcast of values would have to repeat every one of those checks per recipient. The list doesn't move rows under the pointer by default, because a row that jumps while someone clicks it ships the wrong order.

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
