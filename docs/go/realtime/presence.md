---
title: Show who else is editing
description: Identify other editors, show which fields they have open and preserve local input when a colleague saves.
type: how-to
related:
  - realtime/set-up
  - users-and-access/authorization
  - resources/stale-saves
  - realtime/collaborative-editing
prerequisites:
  - realtime
---

When Olivia and Sam edit the same order, each can see the other person's name above the form. [Set up broadcasting](set-up.md) so connected Edit pages can join the record's presence channel.

## See who has the record open

Use `UserNameFunc` to distinguish colleagues with the same name. Add `UserAvatarFunc` to supply a portrait.

::include[../../../go/examples/shop/docs/realtime/presence/admin/panel.go#realtime/presence/1]{meta='title="admin/panel.go"'}

**Also here** lists other editors. Members admitted to the scoped record's presence channel receive each participant's key, display name and avatar URL. A primary key with a dot or another unsupported channel character prevents a record channel. List broadcasts can still reach the resource channel.

## See which field each is in

**Also in Total** means a colleague has focus in Total. The `client-focus` event carries the field name and leaves out the value. The indicator clears when the editor leaves or after 30 seconds without an update.

Fields whose visibility depends on an ability or expression suppress focus indicators, even for two people who can both see them. With `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=none`, the form can show participants but receives no field-focus events.

## Take the others' saves

Suppose Olivia changes the shipping country while Sam edits the courier notes. When Sam saves, Olivia's form reloads under her permissions. It takes Sam's notes and keeps her country. It also keeps any edits she makes during the reload.

If both change the country, **Review changes** lets Olivia choose a value for each conflict. Applying her choices leaves the form open. Once the conflicts are resolved the form takes the refreshed version. A save still passes through the resource's version check.

## Know who deleted a record

When someone deletes the order, the form shows a banner instead of trying to reload it. When presence supplies the actor's name the banner identifies them. Otherwise it says **Someone deleted this record**. Save notices use the same identity lookup.

## Write one field together

To merge typing within a product description, register a draft store with `CollaborationDrafts` on the broadcasting panel and call `Collaborative()` on the rich editor. The shared draft holds the edits until someone saves the record.

## Troubleshooting

If the names appear only above the form, check client events and the field's visibility rules. If no names appear, check access to the scoped record and inspect the primary key used for the channel. A slug in the browser address can differ from that key.

## See also

- Reference: [Broadcast wire data](../../shared/broadcasts.md)
- How-to: [Authorize fields](../../users-and-access/authorization.md#field-authorization)
- Explanation: [The life of a write](../concepts/writes.md)
