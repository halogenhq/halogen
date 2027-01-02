# Personal Data

See what the panel stores about people, choose how long it stays, and find or remove one person.

## Introduction

Your records are yours to manage. This page covers the copies and traces that the panel itself keeps, such as who changed a customer's address and what it was before. You need it when a person asks for their data, or asks you to erase it, under a law such as the GDPR.

## Setting how long to keep data

Set the periods on your panel:

```php title="app/Providers/AdminPanelProvider.php"
->activityLog()
->activityLogRetention(days: 365)
->collaborationDrafts()
->collaborationDraftRetention(days: 7)
->exportsRetention(days: 2);
```

This panel keeps its activity log for a year, shared drafts for a week after the last edit, and export and import files for two days.

Nothing is deleted until the `halogen:prune` command runs, so check that your [scheduler](queues-and-files.md#running-the-scheduler) is on. It only deletes what is older than the period, so a shorter period also clears old data the next time it runs.

## What the panel stores

Most of these features are off until you turn them on:

| What | Holds | Stays |
|---|---|---|
| [Activity log](../resources/activity-log.md) | Who changed what and when, the title of the record, and the values before and after. For a login or a change to an account, the IP address. | Forever, unless you set `activityLogRetention`. |
| [Assistant](../ai-and-api/assistant.md) | The questions, the answers and the records that the assistant read. They are encrypted. | 90 days after the last message, or the assistant's `retention`. With `withoutRetention`, forever. |
| The assistant's usage | How many tokens each user spent. It outlives a conversation that they delete. | Two days. |
| [Saved screens](../ai-and-api/assistant-screens.md) | The screens a user kept, encrypted. | Until they or their account are deleted. |
| [Saved views](../tables/tabs-and-saved-views.md#saved-views) | The filters and searches a user kept, which may contain a name. | Until they or their account are deleted. |
| [Dashboard layouts](../widgets/dashboards.md#layouts) | Which widgets a user shows, in which order and how wide. | Until they reset the dashboard or their account is deleted. |
| [Notifications](../panels/notifications.md) | The text of each message and who received it. | Forever, unless you [delete old ones](../panels/notifications.md#removing-old-messages). |
| [Discussions](../panels/collaboration.md#discussions) | The messages, their authors and the people they mention, and the [assistant's answers](../panels/collaboration.md#assistant) with the names of the columns that it read. A message that somebody deletes is hidden, but its text stays. | Until the record is gone. The discussion of a page has no record, so it stays forever. |
| [Muted discussions](../panels/collaboration.md#mute) | Which discussions send a user no message. | Until they unmute them or their account is deleted. |
| [Shared drafts](../panels/collaboration.md) | Text that people write together and haven't saved. | 30 days after the last edit, or `collaborationDraftRetention`. |
| [Exports](../resources/exporting.md) and [imports](../resources/importing.md) | Files with copies of your records. | A week, or `exportsRetention`. |
| [Files that actions make](../actions/results-and-undo.md#kept-files) | What the action writes in them. | The same time as an export. |
| Unsaved uploads | Files that a user chose in a form and never saved. | A day. |
| [Access tokens](../ai-and-api/access-tokens.md) | The token's name, its owner and when it was last used. The token itself is stored as a hash. | A day after it expires. A revoked one is deleted at once. |
| [Connected apps](../ai-and-api/oauth.md) | Which apps a user let in, and what for. | Until the user disconnects the app. |
| The tokens of those apps | A hash of each token, and whose it is. | A day after the token is revoked, or after both the token and the one that renews it have expired. |
| The [Documents plugin](https://halogenhq.dev/plugins/documents) | The PDF files that you keep, which show what the record held when each was made, and the address that each email went to. | Until you delete the file, or the document's `retention`. |
| The [Redirects plugin](https://halogenhq.dev/plugins/redirects) | The addresses that visitors asked for, and the page that each came from, without its query string. It stores no IP address and no browser, but an address may hold a name. | A redirect until you delete it. A missing page for 30 days after the last visit, or until you delete it if you ignored it. |
| The [Webhooks plugin](https://halogenhq.dev/plugins/webhooks) | What each webhook sent, and the start of each answer. The calls that your application receives are in Spatie's table. Either may hold a customer's data. | What was sent, for 30 days or the plugin's `retention`. What was received, until `model:prune` deletes it. |
| The [Signature plugin](https://halogenhq.dev/plugins/signature) | The name of each signer, a picture of the signature, the words that they agreed to, and who was signed in on the device. | Until the record is gone or somebody clears the signature. |
| Logins through your [identity provider](../ai-and-api/oauth.md#enterprise) | Which person there is which user here. | Until their account is deleted. |

A plugin may keep rows of its own. [Operations](https://halogenhq.dev/plugins/operations) keeps the key of the user who started a task or a queued action in `halogen_operations_runs`, in `user_id`. A task's run stays for a year, and a finished job for a week unless you choose another period.

Three more places aren't in these tables:

- **Your application's log.** Halogen writes each login to it with the user's ID and IP address. A failed login and a request for a new password also have the login or the email address that was typed. A refused request has the user's ID and the address they asked for, and a download has the user's ID and the file. All this stays as long as your log files or your logging service keep it.
- **Your application's sessions.** With the `database` session driver, each has the user's ID, IP address and browser, which the [profile lists](../users/profile.md#devices). Laravel deletes them some time after they end.
- **The user's browser.** It keeps their choices, such as the columns of a table. The panel clears them when they log out.

### Where it is stored

These are the tables of Halogen's migrations.

| Table | The person is in |
|---|---|
| `halogen_activity_log` | `user_id` for who did it, and `origin` for who [acted as them](../users/impersonation.md). `record_key`, `record_title` and `changes` for whom it is about. |
| `halogen_conversations` | `user_id` |
| `halogen_conversation_messages` | The conversation of `conversation_id` |
| `halogen_conversation_tokens`, `halogen_screens`, `saved_views`, `dashboard_layouts`, `halogen_discussion_mutes` | `user_id` |
| `notifications` | `notifiable_id`, with the model in `notifiable_type` |
| `halogen_discussion_messages` | `user_id` for the author, or for the person who asked if the row is an answer, `mentions` for the people it mentions, and `body` |
| `halogen_collaboration_drafts` | No column names a writer. `resource` and `record_key` name the record. |
| `halogen_access_tokens` | `tokenable_id`, with the model in `tokenable_type` |
| `halogen_documents` | No column holds a user's ID. `record_type` and `record_key` name the record, `made_by` the user, and `name` the file, which may hold a name. |
| `halogen_document_sends` | `recipient` for the address, and `sent_by` for the name of the user who sent it. The activity log holds the address too. |
| `halogen_redirects` | No column names a person, but `from_path` and `to_path` may hold a name. |
| `halogen_missing_pages` | No column names a person, but `path` and `linked_from` may hold a name. |
| `halogen_webhook_deliveries`, `halogen_webhook_attempts` | No column names a person, but `payload` and `response_body` may hold what your events carry. |
| `webhook_calls` | No column names a person, but `payload` and `headers` may hold what the sender wrote. |
| `halogen_signatures` | `signer` for who signed, and `collected_by` for the ID of the user who was signed in on the device, or of the one who [acted as them](../users/impersonation.md). The picture is the file at `path` on the disk in `disk`. |
| `halogen_oauth_consents`, `halogen_oauth_tokens`, `halogen_oauth_codes`, `halogen_oauth_identities` | `user_id`, with the model in `user_type` |

## Finding what you hold about a person

Look before you delete anything, because some of these searches need the ID of a record that is still there.

**For a user of the panel**, open the [Activity page](../resources/activity-log.md#adding-the-activity-page) and filter it by person. It shows what they did. For the rest, search the tables above for their ID.

**For a record about a person**, such as a customer, open the record and read its history. In the database, use the resource's slug and the record's primary key:

```sql
SELECT created_at, user_id, event, changes
FROM halogen_activity_log
WHERE resource = 'customers' AND record_key = '42';
```

**For someone named in other data**, such as the notes of an order, search the log for their name and email address:

```sql
SELECT id, event, record_title, changes
FROM halogen_activity_log
WHERE record_title LIKE '%Olivia Martin%'
   OR CAST(changes AS CHAR(10000)) LIKE '%olivia@example.com%';
```

Search the `body` column of the discussions in the same way. You can't search the assistant's conversations, because they are encrypted. Keep their period short instead.

## Removing a user

Users may [delete their own account](../users/profile.md#delete-the-account), and Halogen then clears its own tables of them. Before you delete a user yourself, erase them from those tables with one call:

```php title="app/Actions/EraseUser.php"
use App\Models\User;
use Halogen\Accounts\PersonalData;

final readonly class EraseUser
{
    public function __construct(private PersonalData $data) {}

    public function handle(User $user): void
    {
        $this->data->forget(User::class, $user->id);
        $user->delete();
    }
}
```

Or run the [command](../reference/commands.md#halogenforget-user) with the user's ID:

```sh
php artisan halogen:forget-user 7
```

This goes through every panel whose users have that model, in one transaction. It returns how many rows it changed in each table. Here is what it does:

| What | After the call |
|---|---|
| Notifications, conversations, saved screens, saved views, dashboard layouts and [muted discussions](../panels/collaboration.md#mute) | Deleted. |
| Access tokens, connected apps and logins through your identity provider | Deleted, so programs that used them are logged out. |
| Messages in the discussions that the user wrote, and answers that they asked for | Empty, and shown as deleted. |
| Messages of others that mention the user | Without the user in the list of who is mentioned. The text stays. |
| The activity log | Their entries stay, without the user's ID. |

The user's own row stays until you delete it. 

:::warning
Deleting a user through a resource doesn't make this call. Make it in its [`beforeDelete` hook](../resources/lifecycle-hooks.md).
:::

### What is left for you

The call only reaches rows that hold the user's ID. These are yours to check:

- **Names in text.** Somebody may have written the user's name in a message, a notification or a shared draft. No column says who a shared draft or a notification is about. Drafts go when their period ends.
- **Files.** The files of their exports, imports and actions stay until their period ends.
- **Your own tables,** and those of your plugins. The `notifications` table may hold messages that your application sent itself, which stay too.
- **The places outside the tables,** such as [your log](#what-the-panel-stores) and [your backups](#what-stays-outside-the-panel).

To look for the name in the discussions, search the text of the messages:

```sql
SELECT id, body
FROM halogen_discussion_messages
WHERE body LIKE '%Olivia Martin%';
```

### Entries about the user

Some entries of the activity log are about the user: a change to them in the panel, with their name and email address, and the deletion of their account, with their ID and IP address. A login keeps its IP address too. Find the entries by the ID, after you delete the user:

```sql
SELECT id, event, changes
FROM halogen_activity_log
WHERE (resource = 'users' AND record_key = '7')
   OR CAST(changes AS CHAR(10000)) LIKE '%"7"%';
```

The second condition may find another record with the same number, so read `changes` before you delete an entry by its `id`.

If the user [acted as colleagues](../users/impersonation.md), the `origin` of those entries holds their ID as `impersonator`. After you delete the user, the panel shows "by another user" in place of their name.

## Removing a record about a person

Delete the record in the panel. If the resource has a [trash](../resources/deleting-records.md), delete it from there too, because a record in the trash is still in the table.

The activity log keeps the customer's name in the title of the record, and each address they had in the changes. Delete those entries:

```sql
DELETE FROM halogen_activity_log
WHERE resource = 'customers' AND record_key = '42';
```

Notifications about the customer stay until you delete them. The next `halogen:prune` deletes the discussion of the record. A shared draft and the files of an export or an action go when their period ends. The PDF files that the [Documents plugin](https://halogenhq.dev/plugins/documents) kept stay, so delete those on its page.

If other records have to point to the customer, such as orders you must keep for the tax office, you may [replace the personal data](../resources/lifecycle-hooks.md#deleting-a-record) instead of deleting the row. The log then holds the values from before, so delete those entries as well.

## What stays outside the panel

Deleting a row in the database doesn't reach these places:

- **Backups.** A backup keeps everyone who was in the database when it was made. Decide how long you keep backups, and write down who you removed. If you restore one, remove them again.
- **Downloaded files.** An export that somebody downloaded is on their computer. The `ExportDownloaded` [event](health-checks.md#watching-for-security-events) tells you who did.
- **The AI provider.** The assistant sends it the questions and the records it reads. A question in a discussion sends the messages there too, with the names of their authors. How long it keeps them is in your contract with the provider. You may [keep a field from the assistant](../ai-and-api/resource-access.md#keep-fields-from-every-ai).
- **Your mail service.** Password resets and notifications that you send by email have the person's address.
