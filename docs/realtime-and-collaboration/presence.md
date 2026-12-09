---
title: Show who else is editing
description: Show the others who have a record's form open and the field each is in, and merge their saves into your form field by field.
type: how-to
related:
  - realtime-and-collaboration/set-up
  - resources/stale-saves
  - realtime-and-collaboration/collaborative-editing
  - forms/field-authorization
prerequisites:
  - realtime-and-collaboration
---

Let two people edit one order without saving over each other: each sees who else has the form open and which field they're in, and each form takes the other's saves where it can.

Before you start: [Set up broadcasting](set-up.md). A record's edit form is live in any panel that broadcasts, with no option on the resource.

## See who has the record open

In a panel that broadcasts, a record's edit form shows the avatars of the others who have it open at its top, under **Also here**, each named by its tooltip. The form joins the record's presence channel, `presence-halogen.{panel}.{resource}.{key}`, which the same users may join as the record's own channel: those who may open its View or edit page.

Presence shares the user's key, name and avatar, and nothing else. The name and the avatar are the ones the panel shows elsewhere, so a panel that sets `user_name` or `user_avatar` shows them here too:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{HasLabel, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .broadcasting()
        .user_name(|user: &User| format!("{} ({})", user.name, user.role.label()))
}
# fn main() {}
```

## See which field each is in

Each form tells the others the field its user is in, and shows on each field the avatars of the others in it, with **Also in Total** as their label. An avatar stays until its user leaves the field or the page, or for 30 seconds without word.

The form sends the field's name and never its value, as a client event over Reverb (`client-focus`), which goes from browser to browser without reaching your application. A field that a policy shows to some users alone (`visible_to`), or that a condition shows or hides (`visible_when`, `hidden_when`), sends nothing, so nobody learns of a field they may not see. A field that only admins may see sends no focus indicator, even to another admin.

Reverb accepts client events from a channel's members unless `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=none` turns them off. The forms then show who is there, without the fields they're in.

## Take the others' saves

A save that another user makes reloads the record on every other open form, and each form merges it field by field, against the values it held when the reload began:

- A field you left alone takes the saved value.
- A field you changed keeps your value. When the save changed it too, the field's heading reads **Sam Rivera saved another value**, and a banner reads **Sam Rivera saved this · Review changes**.
- What you type while the reload runs stays.

**Review changes** opens the choice of the value to keep in each conflicting field, the same choice as after a [stale save](../resources/stale-saves.md), and **Apply** puts the chosen values in the form without saving it.

The form takes the record's latest version only when no field conflicts, or once you've chosen. A save before then still meets the version check and its dialog, so it never overwrites the other user's value unseen.

At Shop, Olivia corrects an order's shipping country while Sam adds a note for the courier. When Sam saves, Olivia's form takes his note and keeps her country, and her save then writes both.

## Know who deleted a record

A record that another user deletes shows a banner on every open form, **Olivia Martin deleted this record**. The banner uses the writer's name when they're on the presence channel. Otherwise it reads **Someone deleted this record**; a conflicting save uses **Someone saved this** in the same case.

## Write one field together

The merge above works field by field: when two people type into the same field, the second save meets the first. A long text that several people write at once, such as a product's description, is a [collaborative field](collaborative-editing.md) instead, whose edits merge as they're typed.

## Troubleshooting

### Avatars show at the top but never on fields

The Reverb app refuses client events. Check `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM` on the Reverb server.

### A record's form never shows anyone

The record has no channel of its own: its primary key holds a dot or a character that a channel's name can't hold, such as a space. Its list still follows its writes.

## See also

- Guide: [Set up broadcasting](set-up.md)
- Guide: [Write rich text together](collaborative-editing.md)
- Guide: [Handle concurrent edits](../resources/stale-saves.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
