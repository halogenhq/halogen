---
title: Personal Data
description: See what the panel stores about people, choose how long it stays, and find or remove one person.
type: how-to
related:
  - production/queues-and-files
  - production/security
  - users/profile
  - resources/activity-log
  - ai-and-api/assistant
---

## Introduction

Your records are yours to manage. This page covers the copies and traces that the panel itself keeps, such as who changed a customer's address and what it was before.

## Setting how long to keep data

Set the periods on your panel:

::include[../../rust/examples/shop/docs/test-and-deploy/src/personal_data.rs#production/personal-data/periods]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/personal-data/admin/panel.go#production/personal-data/periods]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Production/Periods/AdminPanelProvider.php#production/personal-data/periods]{meta='title="app/Providers/AdminPanelProvider.php"'}

This panel keeps its activity log for a year, shared drafts for a week after the last edit, and export and import files for two days.

Nothing is deleted until the `halogen:prune` command runs, so check that your [scheduler](queues-and-files.md#running-the-scheduler) is on. It only deletes what is older than the period, so a shorter period also clears old data the next time it runs.

## What the panel stores

Most of these features are off until you turn them on:

| What | Holds | Stays |
|---|---|---|
| [Activity log](../resources/activity-log.md) | Who changed what and when, with the old and new values. For a login or a change to an account, the IP address. | Forever, unless you set :rust[`activity_log_retention`]:go[`ActivityLogRetention`]:php[`activityLogRetention`]. |
| [Assistant](../ai-and-api/assistant.md) | The questions, the answers and the records that the assistant read. They are encrypted. | 90 days after the last message, or the assistant's :rust[`retention`]:go[`Retention`]:php[`retention`]. |
| [Saved screens](../ai-and-api/assistant-screens.md) | The screens a user kept, encrypted. | Until they or their account are deleted. |
| [Saved views](../tables/tabs-and-saved-views.md#saved-views) | The filters and searches a user kept, which may contain a name. | Until they or their account are deleted. |
| [Notifications](../panels/notifications.md) | The text of each message and who received it. | Forever, unless you [delete old ones](../panels/notifications.md#removing-old-messages). |
| [Discussions](../panels/collaboration.md#discussions) | The messages, their authors and the people they mention. | Until the record is gone. |
| [Shared drafts](../panels/collaboration.md) | Text that people write together and haven't saved. | 30 days after the last edit, or :rust[`collaboration_draft_retention`]:go[`CollaborationDraftRetention`]:php[`collaborationDraftRetention`]. |
| [Exports](../resources/exporting.md) and [imports](../resources/importing.md) | Files with copies of your records. | A week, or :rust[`exports_retention`]:go[`ExportsRetention`]:php[`exportsRetention`]. |
| Unsaved uploads | Files that a user chose in a form and never saved. | A day. |
| [Access tokens](../ai-and-api/access-tokens.md) | The token's name, its owner and when it was last used. The token itself is stored as a hash. | :rust[A day after it expires or is revoked.]:go[A day after it expires or is revoked.]:php[A day after it expires. A revoked one is deleted at once.] |
| [Connected apps](../ai-and-api/oauth.md) | Which apps a user let in, and what for. | Until the user disconnects the app. Its codes and tokens go a day after they expire or are revoked. |

Two more places aren't in these tables:

- **Your application's log.** Halogen writes logins, refused requests and downloads to it, with the user's ID and IP address. It stays as long as your log files or your logging service keep it.
- **The user's browser.** It keeps their choices, such as the columns of a table. The panel clears them when they log out.

## Finding what you hold about a person

Look before you delete anything, because some of these searches need the ID of a record that is still there.

**For a user of the panel**, open the [Activity page](../resources/activity-log.md#adding-the-activity-page) and filter it by person. It shows what they did. In the database, their ID is in the `user_id` column of each table:php[, or in `tokenable_id` and `notifiable_id`].

**For a record about a person**, such as a customer, open the record and read its history. In the database, use the resource's slug and the record's primary key:

:::rust
```sql
SELECT created_at, user_id, event, changes
FROM activity_log
WHERE resource = 'customers' AND record_key = '42';
```
:::

:::go
```sql
SELECT created_at, user_id, event, changes
FROM activity_log
WHERE resource = 'customers' AND record_key = '42';
```
:::

:::php
```sql
SELECT created_at, user_id, event, changes
FROM halogen_activity_log
WHERE resource = 'customers' AND record_key = '42';
```
:::

A person can also be named in someone else's data, such as the notes of an order. Search the `changes` column of the log and the `body` column of the discussions for their name and email address. You can't search the assistant's conversations this way, because they are encrypted. Keep their period short instead.

## Removing a user

Users may [delete their own account](../users/profile.md#delete-the-account), or you may delete them as you delete any record. :rust[With the user go their access tokens, connected apps, conversations, saved screens, saved views and notifications.]:go[With the user go their access tokens, connected apps, conversations, saved screens, saved views and notifications.]:php[With the user go their conversations, saved screens and saved views.]

:::rust
Their entries in the activity log and their messages in discussions stay, without their name. The text of a message may still say who wrote it. To remove the text too, run this first, with the user's ID:

```sql
UPDATE halogen_discussion_messages
SET body = '', deleted_at = CURRENT_TIMESTAMP
WHERE user_id = 7;
```

If the log has to forget the user completely, delete the entries with their `user_id` before you delete the account.
:::

:::go
Their entries in the activity log and their messages in discussions stay, without their name. The text of a message may still say who wrote it. To remove the text too, run this first, with the user's ID:

```sql
UPDATE halogen_discussion_messages
SET body = '', deleted_at = CURRENT_TIMESTAMP
WHERE user_id = 7;
```

If the log has to forget the user completely, delete the entries with their `user_id` before you delete the account.
:::

:::php
Their messages in discussions stay without an author, but the text may still say who wrote them. To remove the text too, run this before you delete the user, with their ID:

```sql
UPDATE halogen_discussion_messages
SET body = '', deleted_at = CURRENT_TIMESTAMP
WHERE user_id = 7;
```

The other tables have no foreign key to your users, so the user's ID stays in them. Delete those rows too:

```sql
DELETE FROM halogen_access_tokens WHERE tokenable_id = 7;
DELETE FROM halogen_oauth_tokens WHERE user_id = 7;
DELETE FROM halogen_oauth_codes WHERE user_id = 7;
DELETE FROM halogen_oauth_consents WHERE user_id = 7;
DELETE FROM halogen_oauth_identities WHERE user_id = 7;
DELETE FROM notifications WHERE notifiable_id = 7;

UPDATE halogen_activity_log SET user_id = NULL WHERE user_id = '7';
```

If several models use one of these tables, also compare its `tokenable_type`, `user_type` or `notifiable_type`.
:::

To do this for every user who leaves, put it in :rust[`delete_account`]:go[a function that you pass to `OnAccountDeletion`]:php[a closure that you pass to `onAccountDeletion`]. It [runs before the user is deleted](../users/profile.md#cleaning-up-first), in the same transaction.

## Removing a record about a person

Delete the record in the panel. If the resource has a [trash](../resources/deleting-records.md), delete it from there too, because a record in the trash is still in the table.

The activity log keeps the old values, so the customer's name and address are still in it. Delete those entries:

:::rust
```sql
DELETE FROM activity_log
WHERE resource = 'customers' AND record_key = '42';
```
:::

:::go
```sql
DELETE FROM activity_log
WHERE resource = 'customers' AND record_key = '42';
```
:::

:::php
```sql
DELETE FROM halogen_activity_log
WHERE resource = 'customers' AND record_key = '42';
```
:::

The next `halogen:prune` deletes the discussion of the record. A shared draft and the files of an export go when their period ends.

If other records have to point to the customer, such as orders you must keep for the tax office, you may [replace the personal data](../resources/lifecycle-hooks.md#deleting-a-record) instead of deleting the row. The log then holds the old values, so delete those entries as well.

## What stays outside the panel

Deleting a row in the database doesn't reach these places:

- **Backups.** A backup keeps everyone who was in the database when it was made. Decide how long you keep backups, and write down who you removed. If you restore one, remove them again.
- **Downloaded files.** An export that somebody downloaded is on their computer. The `ExportDownloaded` [event](health-checks.md#watching-for-security-events) tells you who did.
- **The AI provider.** The assistant sends it the questions and the records it reads. How long it keeps them is in your contract with the provider. You may [keep a field from the assistant](../ai-and-api/resource-access.md#keep-fields-from-every-ai).
- **Your mail service.** Password resets and notifications that you send by email have the person's address.
