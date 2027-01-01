---
title: Personal Data
description: See what the panel stores about people, choose how long it stays, and find or remove one person.
---

## Introduction

Your records are yours to manage. This page covers the copies and traces that the panel itself keeps, such as who changed a customer's address and what it was before. You need it when a person asks for their data, or asks you to erase it, under a law such as the GDPR.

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
| [Activity log](../resources/activity-log.md) | Who changed what and when, the title of the record, and the values before and after. For a login or a change to an account, the IP address. | Forever, unless you set :rust[`activity_log_retention`]:go[`ActivityLogRetention`]:php[`activityLogRetention`]. |
| [Assistant](../ai-and-api/assistant.md) | The questions, the answers and the records that the assistant read. They are encrypted. | 90 days after the last message, or the assistant's :rust[`retention`]:go[`Retention`]:php[`retention`]. :php[With `withoutRetention`, forever.] |
| The assistant's usage | How many tokens each user spent. It outlives a conversation that they delete. | Two days. |
| [Saved screens](../ai-and-api/assistant-screens.md) | The screens a user kept, encrypted. | Until they or their account are deleted. |
| [Saved views](../tables/tabs-and-saved-views.md#saved-views) | The filters and searches a user kept, which may contain a name. | Until they or their account are deleted. |
| [Dashboard layouts](../widgets/dashboards.md#layouts) | Which widgets a user shows, in which order and how wide. | Until they reset the dashboard or their account is deleted. |
| [Notifications](../panels/notifications.md) | The text of each message and who received it. | Forever, unless you [delete old ones](../panels/notifications.md#removing-old-messages). |
| [Discussions](../panels/collaboration.md#discussions) | The messages, their authors and the people they mention, and the [assistant's answers](../panels/collaboration.md#assistant) with the names of the columns that it read. A message that somebody deletes is hidden, but its text stays. | Until the record is gone. The discussion of a page has no record, so it stays forever. |
| [Shared drafts](../panels/collaboration.md) | Text that people write together and haven't saved. | 30 days after the last edit, or :rust[`collaboration_draft_retention`]:go[`CollaborationDraftRetention`]:php[`collaborationDraftRetention`]. |
| [Exports](../resources/exporting.md) and [imports](../resources/importing.md) | Files with copies of your records. | A week, or :rust[`exports_retention`]:go[`ExportsRetention`]:php[`exportsRetention`]. |
| [Files that actions make](../actions/results-and-undo.md#kept-files) | What the action writes in them. | The same time as an export. |
| Unsaved uploads | Files that a user chose in a form and never saved. | A day. |
| [Access tokens](../ai-and-api/access-tokens.md) | The token's name, its owner and when it was last used. The token itself is stored as a hash. | :rust[A day after it expires or is revoked.]:go[A day after it expires or is revoked.]:php[A day after it expires. A revoked one is deleted at once.] |
| [Connected apps](../ai-and-api/oauth.md) | Which apps a user let in, and what for. | Until the user disconnects the app. |
| The tokens of those apps | A hash of each token, and whose it is. | A day after the token is revoked, or after both the token and the one that renews it have expired. |
| The [Redirects plugin](https://halogenhq.dev/plugins/redirects) | The addresses that visitors asked for, and the page that each came from, without its query string. It stores no IP address and no browser, but an address may hold a name. | A redirect until you delete it. A missing page for 30 days after the last visit, or until you delete it if you ignored it. |
| The [Webhooks plugin](https://halogenhq.dev/plugins/webhooks) | What each webhook sent, and the start of each answer. The calls that your application receives are in Spatie's table. Either may hold a customer's data. | What was sent, for 30 days or the plugin's :rust[`retention`]:go[`Retention`]:php[`retention`]. What was received, until :rust[Spatie's `webhook-client:prune`]:go[Spatie's `webhook-client:prune`]:php[`model:prune`] deletes it. |
| The [Signature plugin](https://halogenhq.dev/plugins/signature) | The name of each signer, a picture of the signature, the words that they agreed to, and who was signed in on the device. | Until the record is gone or somebody clears the signature. |
| Logins through your [identity provider](../ai-and-api/oauth.md#enterprise) | Which person there is which user here. | Until :rust[their account is deleted]:go[their account is deleted]:php[you delete it]. |

A plugin may keep rows of its own. [Operations](https://halogenhq.dev/plugins/operations) keeps the key of the user who started a task or a queued action in `halogen_operations_runs`, in `user_id`. A task's run stays for a year, and a finished job for a week unless you choose another period.

Three more places aren't in these tables:

- **Your application's log.** Halogen writes each login to it with the user's ID and IP address. A failed login and a request for a new password also have the login or the email address that was typed. A refused request has the user's ID and the address they asked for, and a download has the user's ID and the file. All this stays as long as your log files or your logging service keep it.
- **Your application's sessions.** With the `database` session driver, each has the user's ID, IP address and browser, which the [profile lists](../users/profile.md#devices). Laravel deletes them some time after they end.
- **The user's browser.** It keeps their choices, such as the columns of a table. The panel clears them when they log out.

### Where it is stored

:rust[These are the tables that Halogen's commands write. If you gave one another name, use yours.]:go[These are the tables that Halogen's commands write. If you gave one another name, use yours.]:php[These are the tables of Halogen's migrations.]

| Table | The person is in |
|---|---|
| :rust[`activity_log`]:go[`activity_log`]:php[`halogen_activity_log`] | `user_id` for who did it, and `origin` for who [acted as them](../users/impersonation.md). `record_key`, `record_title` and `changes` for whom it is about. |
| `halogen_conversations` | `user_id` |
| `halogen_conversation_messages` | The conversation of `conversation_id` |
| `halogen_conversation_tokens`, `halogen_screens`, `saved_views`, `dashboard_layouts` | `user_id` |
| `notifications` | :rust[`user_id`]:go[`user_id`]:php[`notifiable_id`, with the model in `notifiable_type`] |
| `halogen_discussion_messages` | `user_id` for the author, or for the person who asked if the row is an answer, `mentions` for the people it mentions, and `body` |
| `halogen_collaboration_drafts` | No column names a writer. `resource` and `record_key` name the record. |
| `halogen_access_tokens` | :rust[`user_id`]:go[`user_id`]:php[`tokenable_id`, with the model in `tokenable_type`] |
| `halogen_redirects` | No column names a person, but `from_path` and `to_path` may hold a name. |
| `halogen_missing_pages` | No column names a person, but `path` and `linked_from` may hold a name. |
| `halogen_webhook_deliveries`, `halogen_webhook_attempts` | No column names a person, but `payload` and `response_body` may hold what your events carry. |
| `webhook_calls` | No column names a person, but `payload` and `headers` may hold what the sender wrote. |
| `halogen_signatures` | `signer` for who signed, and `collected_by` for the ID of the user who was signed in on the device, or of the one who [acted as them](../users/impersonation.md). The picture is the file at `path` on the disk in `disk`. |
| `halogen_oauth_consents`, `halogen_oauth_tokens`, :rust[`halogen_oauth_authorization_codes`]:go[`halogen_oauth_authorization_codes`]:php[`halogen_oauth_codes`], `halogen_oauth_identities` | `user_id`:php[, with the model in `user_type`] |

## Finding what you hold about a person

Look before you delete anything, because some of these searches need the ID of a record that is still there.

**For a user of the panel**, open the [Activity page](../resources/activity-log.md#adding-the-activity-page) and filter it by person. It shows what they did. For the rest, search the tables above for their ID.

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

**For someone named in other data**, such as the notes of an order, search the log for their name and email address:

:::rust
```sql
SELECT id, event, record_title, changes
FROM activity_log
WHERE record_title LIKE '%Olivia Martin%'
   OR CAST(changes AS CHAR(10000)) LIKE '%olivia@example.com%';
```
:::

:::go
```sql
SELECT id, event, record_title, changes
FROM activity_log
WHERE record_title LIKE '%Olivia Martin%'
   OR CAST(changes AS CHAR(10000)) LIKE '%olivia@example.com%';
```
:::

:::php
```sql
SELECT id, event, record_title, changes
FROM halogen_activity_log
WHERE record_title LIKE '%Olivia Martin%'
   OR CAST(changes AS CHAR(10000)) LIKE '%olivia@example.com%';
```
:::

Search the `body` column of the discussions in the same way. You can't search the assistant's conversations, because they are encrypted. Keep their period short instead.

## Removing a user

Users may [delete their own account](../users/profile.md#delete-the-account), or you may delete them as you delete any record. :rust[With the user go their access tokens, connected apps, conversations, saved screens, saved views, dashboard layouts and notifications.]:go[With the user go their access tokens, connected apps, conversations, saved screens, saved views, dashboard layouts and notifications.]:php[With the user go their conversations, saved screens, saved views and dashboard layouts.] :rust[Two places need more: the discussions and the activity log.]:go[Two places need more: the discussions and the activity log.]:php[Three places need more: the discussions, the tables without a foreign key and the activity log.]

### Clearing the tables

A message stays without its author, but the text may still say who wrote it. Empty the user's messages before you delete the account, while you can still find them by its ID:

```sql
UPDATE halogen_discussion_messages
SET body = '', mentions = '[]', deleted_at = CURRENT_TIMESTAMP
WHERE user_id = 7;
```

Then find the messages of others that mention them:

```sql
SELECT id, body, mentions
FROM halogen_discussion_messages
WHERE CAST(mentions AS CHAR(1000)) LIKE '%7%';
```

This also finds the users 17 and 70, so read the list of each message. If it is `[7, 12]`, write it back without the 7, and take the name out of `body` if it is there:

```sql
UPDATE halogen_discussion_messages
SET mentions = '[12]'
WHERE id = '01kdcv3w9m6q2x8t5r1n7h4zpb';
```

:::php
The tokens, the connected apps and the notifications have no foreign key to your users, so the user's ID stays in them. Delete the rows:

```sql
DELETE FROM halogen_access_tokens WHERE tokenable_id = 7;
DELETE FROM halogen_oauth_tokens WHERE user_id = 7;
DELETE FROM halogen_oauth_codes WHERE user_id = 7;
DELETE FROM halogen_oauth_consents WHERE user_id = 7;
DELETE FROM halogen_oauth_identities WHERE user_id = 7;
DELETE FROM notifications WHERE notifiable_id = 7;
```

If several models use one of these tables, also compare its `tokenable_type`, `user_type` or `notifiable_type`.
:::

### Clearing the activity log

Do this last, because deleting an account writes an entry of its own. :rust[What the user did stays in the log without their ID.]:go[What the user did stays in the log without their ID.]:php[What the user did stays in the log with their ID, so take it out:]

:::php
```sql
UPDATE halogen_activity_log SET user_id = NULL WHERE user_id = '7';
```
:::

Other entries are about the user: a change to them in the panel, with their name and email address, and the deletion itself. Find them by the ID:

:::rust
```sql
SELECT id, event, changes
FROM activity_log
WHERE (resource = 'users' AND record_key = '7')
   OR CAST(changes AS CHAR(10000)) LIKE '%"7"%';
```
:::

:::go
```sql
SELECT id, event, changes
FROM activity_log
WHERE (resource = 'users' AND record_key = '7')
   OR CAST(changes AS CHAR(10000)) LIKE '%"7"%';
```
:::

:::php
```sql
SELECT id, event, changes
FROM halogen_activity_log
WHERE (resource = 'users' AND record_key = '7')
   OR CAST(changes AS CHAR(10000)) LIKE '%"7"%';
```
:::

The second condition may find another record with the same number, so read `changes` before you delete an entry by its `id`.

If the user [acted as colleagues](../users/impersonation.md), the `origin` of those entries holds their ID as `impersonator`. The panel then shows "by another user" in place of their name.

### Cleaning up after every user who leaves

:::rust
Put the statements in `delete_account`, which [runs before the user is deleted](../users/profile.md#cleaning-up-first), in the same transaction. The entry of the deletion is in the log by then, so you may delete the user's entries there too.
:::

:::go
Put the statements in a function that you pass to `OnAccountDeletion`. It [runs before the user is deleted](../users/profile.md#cleaning-up-first), in the same transaction. The entry of the deletion is in the log by then, so you may delete the user's entries there too.
:::

:::php
Put the statements for the discussions and the other tables in a closure that you pass to `onAccountDeletion`. It [runs before the user is deleted](../users/profile.md#cleaning-up-first), in the same transaction.

The entry of the deletion comes after that. Clear the activity log in a queued listener for `Halogen\Events\AccountDeleted`, whose `actor` is the user's ID.
:::

## Removing a record about a person

Delete the record in the panel. If the resource has a [trash](../resources/deleting-records.md), delete it from there too, because a record in the trash is still in the table.

The activity log keeps the customer's name in the title of the record, and each address they had in the changes. Delete those entries:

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

Notifications about the customer stay until you delete them. The next `halogen:prune` deletes the discussion of the record. A shared draft and the files of an export or an action go when their period ends.

If other records have to point to the customer, such as orders you must keep for the tax office, you may [replace the personal data](../resources/lifecycle-hooks.md#deleting-a-record) instead of deleting the row. The log then holds the values from before, so delete those entries as well.

## What stays outside the panel

Deleting a row in the database doesn't reach these places:

- **Backups.** A backup keeps everyone who was in the database when it was made. Decide how long you keep backups, and write down who you removed. If you restore one, remove them again.
- **Downloaded files.** An export that somebody downloaded is on their computer. The `ExportDownloaded` [event](health-checks.md#watching-for-security-events) tells you who did.
- **The AI provider.** The assistant sends it the questions and the records it reads. A question in a discussion sends the messages there too, with the names of their authors. How long it keeps them is in your contract with the provider. You may [keep a field from the assistant](../ai-and-api/resource-access.md#keep-fields-from-every-ai).
- **Your mail service.** Password resets and notifications that you send by email have the person's address.
