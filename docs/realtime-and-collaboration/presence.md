---
title: Show who else is editing
description: Show the people editing a record, indicate their focused fields, and merge their saves without losing your unsaved input.
type: how-to
related:
  - realtime-and-collaboration/set-up
  - resources/stale-saves
  - realtime-and-collaboration/collaborative-editing
  - forms/field-authorization
prerequisites:
  - realtime-and-collaboration
---

Let the shop's team edit an order together while each person sees the other editors and keeps their own unsaved work.

Before you start: [Set up broadcasting](set-up.md); edit forms subscribe automatically in a connected panel.

## See who has the record open

Configure the panel's user display alongside broadcasting:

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
        .user_name_using(|user: &User| format!("{} ({})", user.name, user.role.label()))
}
# fn main() {}
```

Open edit forms show the other editors' avatars under **Also here**, with names in tooltips. Presence uses the panel's `user_name_using` and `user_avatar_using`, so the example includes each user's role in their name.

The form joins `presence-halogen.{panel}.{resource}.{key}`. Membership requires the same scoped View or edit access as the record's private channel. Members share their key, display name and avatar URL.

## See which field each is in

A field shows the avatars of editors focused in it, labelled with text such as **Also in Total**. The indicator clears when the editor leaves the field or page, or after 30 seconds without a focus update.

Focus travels between browsers through Reverb's `client-focus` event. It contains a field name and never a value. Fields restricted by `visible_to`, or shown conditionally with `visible_when` or `hidden_when`, send no focus indicator. This applies even between two users who can both see a restricted field.

If Reverb has `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=none`, presence still shows who has the form open, but fields show no focus indicators.

## Take the others' saves

Another browser's save reloads the record and merges its values into your form:

- An untouched field takes the saved value.
- An edited field keeps your input. If the saved value differs too, the field shows a conflict such as **Sam Rivera saved another value**.
- Typing made while the reload runs stays in the form.

A conflict adds **Sam Rivera saved this · Review changes** above the form. **Review changes** opens the [stale-save dialog](../resources/stale-saves.md), where you choose a value for each conflicting field. **Apply** updates the form without saving it.

The form adopts the record's version when there are no conflicts or after you resolve them. Saving before resolution still encounters the version check, which prevents an unseen overwrite.

For example, Olivia changes an order's shipping country while Sam adds courier instructions. After Sam saves, Olivia's form takes his note and keeps her country. Her save writes both values.

## Know who deleted a record

An open form shows a deletion banner instead of trying to reload a missing record: **Olivia Martin deleted this record**. The name comes from the writer's presence membership. Without that membership, the banner reads **Someone deleted this record**. Save banners use **Someone saved this** in the same case.

## Write one field together

Field merging handles separate saves. For simultaneous typing inside one rich-text field, configure a [collaborative field](collaborative-editing.md). Its shared draft merges edits as people type.

## Troubleshooting

### Avatars show at the top but never on fields

Check `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM` on the Reverb server. Also check whether the fields have visibility restrictions or conditions that suppress focus events.

### A record's form never shows anyone

Check its primary key. A dot or an unsupported channel character, such as a space, prevents a record channel. Resource-level list broadcasts still work for that record.

## See also

- Concept: [Realtime and collaboration](index.md)
- Guide: [Write rich text together](collaborative-editing.md)
- Guide: [Handle concurrent edits](../resources/stale-saves.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
