---
title: Show who else is editing
description: Show the people editing a record, indicate their focused fields, and merge their saves without losing your unsaved input.
type: how-to
related:
  - realtime/set-up
  - resources/stale-saves
  - realtime/collaborative-editing
  - forms/field-authorization
prerequisites:
  - realtime
---

Show other editors on an order and retain local input when a colleague saves. [Set up broadcasting](set-up.md) first; connected edit forms join presence automatically.

## See who has the record open

Configure the panel's user display:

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
        .user_name_with(|user: &User| format!("{} ({})", user.name, user.role.label()))
}
# fn main() {}
```

**Also here** shows other editors' avatars and names. `user_name_with` and `user_avatar_with` supply that identity. The presence channel shares the user's key, display name and avatar URL with members allowed to open the scoped record.

A primary key containing a dot or unsupported channel character prevents a record channel. Resource-level list broadcasts can still work for that record.

## See which field each is in

Focused fields show other editors with text such as **Also in Total**. The indication clears when they leave or after 30 seconds without a focus update. The `client-focus` event sends a field name, never its value.

Fields with ability-based or expression-based visibility suppress focus indicators, including between users who can both see the field. When `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=none`, record presence works but field-focus events do not.

## Take the others' saves

A saved record reloads as the receiving user and merges field by field:

1. Untouched fields adopt saved values.
2. Locally edited fields retain their input.
3. A field changed both locally and on the server receives a conflict.
4. Typing during the reload is retained.

For example, Olivia changes shipping country while Sam edits courier notes. Sam's save can supply the notes without replacing Olivia's country input.

**Review changes** opens the [stale-save dialog](../resources/stale-saves.md). Applying choices updates the form without saving. The form adopts the record version when no conflicts remain. An attempted save before resolution still meets the resource's version check.

## Know who deleted a record

A deletion produces a banner instead of reloading missing data. It identifies the actor when their presence membership supplies the name; otherwise it says **Someone deleted this record**. Save notices use the same fallback.

## Write one field together

Presence coordinates saved records and focused fields. To merge simultaneous typing within a rich-text field, add a [collaborative editor](collaborative-editing.md) and its persisted draft store.

## Troubleshooting

If avatars appear only at the form's top, check client-event configuration and field visibility restrictions. If nobody appears, inspect channel authorization and the record's primary key rather than its route key.

## See also

- Reference: [Broadcast wire data](../../shared/broadcasts.md)
- How-to: [Authorize fields](../forms/field-authorization.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
