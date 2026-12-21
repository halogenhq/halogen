---
title: Show who else is editing
description: Show the people editing a record, indicate their focused fields, and merge their saves without losing your unsaved input.
type: how-to
related:
  - realtime/set-up
  - resources/stale-saves
  - realtime/collaborative-editing
  - users-and-access/authorization
prerequisites:
  - realtime
---

Show staff who else has an order open and keep their unsaved work when a colleague saves. After you [set up broadcasting](set-up.md), connected Edit forms join presence automatically.

## See who has the record open

Use `Panel::user_name_with` to show the editor's name and role together. The closure takes `&User`. Import `HasLabel` for `user.role.label()`.

::include[../../../rust/examples/shop/docs/realtime/src/presence.rs#realtime/presence/1]{meta='title="src/admin/mod.rs"'}

**Also here** shows the other editors' names and avatars. Set `user_avatar_with` to supply the image. Members authorized for the scoped record receive each participant's key, display name and avatar URL.

Record channels use primary keys. A dot or another unsupported channel character prevents a record channel. The resource's list channel can still receive changes.

## See which field each is in

A label such as **Also in Total** identifies another editor's focused field. The `client-focus` event carries the field name only. The marker clears when the editor leaves or after 30 seconds without an update.

Fields whose visibility depends on an expression or ability suppress these markers, even if both users see the field. Setting `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=none` disables focus events while keeping record presence.

## Take the others' saves

Suppose Olivia changes the shipping country while Sam edits the courier notes. When Sam saves, Olivia's browser reloads the order under her own access rules.

1. The notes take Sam's saved value because Olivia left them alone.
2. Olivia's shipping country stays in the form, including any typing during the request.
3. If Sam changed the country too, the form marks a conflict on that field.

**Review changes** opens the [stale-save dialog](../resources/stale-saves.md). Applying a choice changes the form without saving it. The form takes the server's version once all conflicts are resolved. Saving earlier still runs the resource's version check.

## Know who deleted a record

When a colleague deletes the record, the form shows a banner and skips the reload. It uses the actor's name if presence supplies it. Otherwise it says **Someone deleted this record**. Save notices use the same naming rule.

## Write one field together

Presence tracks focus and committed changes. To see another editor's typing in the same rich text field, [set up a shared draft](collaborative-editing.md).

## Troubleshooting

If names appear at the top only, check whether Reverb accepts client events and whether the field has visibility rules. If the entire presence list is empty, inspect channel authorization and the primary key. The route key in the URL can differ.

## See also

- Reference: [Broadcast wire data](../../shared/broadcasts.md)
- How-to: [Authorize fields](../../users-and-access/authorization.md#field-authorization)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
