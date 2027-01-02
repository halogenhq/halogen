---
title: Activity Log
description: Keep a history of who changed each record, show it on the record's page and restore earlier values.
---

## Introduction

The activity log keeps a history of what your team does in the panel. Each entry says who changed which record, when, and which values they changed. An order shows its history on its View page, so your team can answer "who changed this total?" without asking around.

The log covers these events:

- creating, updating, deleting and restoring a record
- attaching and detaching records in a [relation manager](managing-relationships.md)
- [reordering](../tables/reordering.md) the records of a list
- saving a [page with a form](../panels/custom-pages.md)
- running an action, on a record or on a whole page
- starting and finishing an import, and downloading an export
- failing to delete the files of a record that's gone
- being refused access, if the user is signed in
- signing in and out, a failed second step, and every [change to how a user signs in](#changes-to-an-account)

An entry says what happened, such as "Deleted" or "Restored". For an action of your own, it says "Ran Cancel order", or the words that you give with [:rust[`past_label`]:go[`PastLabel`]:php[`pastLabel`]](../actions/index.md#naming-what-it-did).

While an admin [acts as a colleague](../users/impersonation.md), each entry names both: "Sam Rivera, by Minh Nguyen".

An entry also keeps the [title of its record](labels-and-urls.md#name-individual-records), such as "Order 1042". The title stays readable after someone deletes the record.

An entry names the resource by its whole slug. A resource in a [cluster](../panels/navigation.md) has the cluster's slug first, as in `catalog/products`. A [nested resource](nested-resources.md) has its parent's, as in `orders/order-items`.

Each write leaves one entry. When someone deletes ten selected records, each record has an entry of its own that says "Deleted with 9 other records". When someone moves a record in a list, only that record has an entry, and not the ones that made room for it.

If a write is inside a database transaction that is undone, it leaves no entry.

### Items and related records

Many forms edit more than the record itself. An order has items, and a post has tags. When someone saves the order, the entry says what they did to each item:

- "Item 2: Quantity 5 → 8", when they change a value of an item
- "Added Desk lamp" or "Removed Desk lamp", when they add or remove an item
- "Changed the order", when they only move items

An item goes by its label in the form, or else by its place in the list. An entry shows up to ten changed items, and a button shows the others.

A field that chooses related records shows their titles: "Added Rust, Go" for tags, and "Lan Phan → Minh Nguyen" for a reviewer. The entry keeps the titles, so you can still read what a deleted tag was called.

A [relation manager](managing-relationships.md) works the same way. When someone attaches two tags to a post, the post's history says "Added Rust, Go" under the manager's title, "Tags". Detaching them says "Removed Rust, Go". Each attach is one entry, however many records it adds, and so is detaching several selected records. The tags' own histories don't change.

The history covers relationships with a join table. If the related records hold the key of their owner, as an order's payments do, associating one changes that record, so the entry is in its own history. The history doesn't tell the values of the join table's other columns.

### Logins [#logins]

A login on the panel's own page is in the log as the user signs in. If they sign in [on a page of your application](../users/login.md#using-your-applications-login-page), or through [your own guard](../users/index.md#using-another-guard), the entry is written when they first open the panel. It holds the IP address of that visit.

Each login has one entry, in the panel that the user opens first. If two of your panels share their users, opening the second one adds nothing. A user whom your [access rule](../users/index.md#panel-access) refuses has no entry for a login, and one who still has to pass a second factor has none until they do.

The log can't tell everything that happens outside the panel:

- A login by someone who never opens a panel isn't in it.
- A wrong password on your application's page isn't in it, and neither is a logout there. To keep those, listen for :rust[`LoginFailed` and `LoggedOut` in `laravel::auth::events`]:go[Laravel's `auth.LoginFailed` and `auth.LoggedOut`]:php[Laravel's `Failed` and `Logout` events].
- A guard that reads a token or a header on each request logs nobody in, so Laravel has no event for it. The entry says when the browser's session first showed that user. A client that keeps no cookies has a session, and so an entry, for each request.

:::rust
If someone signs in again without signing out first, the log only knows when your page calls `record_login`.
:::

:::go
If someone signs in again without signing out first, the log only knows when your page calls `accounts.RecordLogin`.
:::

### Changes to an account [#changes-to-an-account]

Someone who takes over an account often changes its password or adds a passkey of their own. The log tells you what changed, when and from which IP address, so an admin can answer "who turned off my second factor?":

| Entry | Written when | Also holds |
|---|---|---|
| Changed their password | A user sets a new password on their [profile](../users/profile.md). | |
| Reset their password | A user sets one through a [reset link](../users/password-reset.md). | |
| Turned on two-factor authentication, Turned off two-factor authentication | A user changes their [second factors](../users/multi-factor-authentication.md). | Which factor |
| Failed the second step of a login | Someone gives the right password and then a wrong code or passkey. Further wrong answers in the same login add no entry. | Which factor |
| Replaced their recovery codes | A user asks for a fresh set. | |
| Added a passkey, Removed a passkey | A user changes their passkeys. | |
| Asked to change their email address | The new address gets its link. | |
| Changed their email address | The user opens that link. | |
| Undid an email address change | Someone opens the link that the old address got. | |
| Started acting as another user, Stopped acting as another user | An admin [acts as a colleague](../users/impersonation.md). The entry is the admin's. | The colleague's ID |
| An account was deleted | A user deletes their own account. | The account's ID |
| Created an access token, Revoked an access token | A user changes their [access tokens](../ai-and-api/access-tokens.md), or an admin revokes one. A password reset revokes them all. | The token's name, and its scopes or whose it was |
| Connected an app, Disconnected an app, Gave an app more access | A user changes their [connected apps](../ai-and-api/oauth.md), or an admin disconnects one. A password reset disconnects them all. | The app's name and ID, and its scopes or whose it was |

No entry holds a password, a code, a token or another secret.

## Setting up the log

:rust[The entries need a table. Run the installer:]:go[The entries need a table. Run the installer:]:php[The entries need a table. Publish its migration, then create it:]

:::rust
```sh
laravel halogen:install --activity-log
```

It writes a migration and the `ActivityEntry` model. Run `laravel migrate` to create the table. The model derives `ActivityLogStore`, which tells Halogen how to store an entry:
:::

:::go
```sh
laravel halogen:install --activity-log
```

It writes a migration and lists it in `database/migrations/migrations.go`. Run `laravel migrate` to create the table. The installer also creates the log with the table's name:
:::

:::php
```sh
php artisan vendor:publish --tag=halogen-activity-log-migrations
php artisan migrate
```

If you don't have a panel yet, `php artisan halogen:install --activity-log` writes one with its log.
:::

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/1]{meta='title="src/models/activity_entry.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/admin/activity_log.go#resources/activity-log/1]{meta='title="admin/activity_log.go"'}

Then turn it on for the panel using the :rust[`activity_log`]:go[`ActivityLog`]:php[`activityLog`] method:

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/admin/panel.go#resources/activity-log/2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/ActivityLog/Snippets.php#resources/activity-log/2]{meta='title="app/Providers/AdminPanelProvider.php"'}

The other two methods are optional. One adds [a page with every entry](#adding-the-activity-page), which you may also let people [export](#exporting-the-entries). The other [deletes old entries](#deleting-old-entries). :rust[Call them after `activity_log`.]:go[Call them after `ActivityLog`.]:php[`activityLogPageFor` takes the name of an ability, which you [define as a gate](../users/authorization.md).]

Several panels may share one table. Each panel only shows its own entries.:rust[ If the table or its `record_title` column is missing, `laravel halogen:doctor` tells you.]:go[ If the table or its `record_title` column is missing, `laravel halogen:doctor` tells you.]:php[ To keep the entries elsewhere, such as in another database, extend the `ActivityLogEntry` model and pass your class to `activityLog`.]

### Leaving a resource out

If a resource changes often and nobody needs its history, you may leave it out using :rust[`without_activity_log`]:go[`WithoutActivityLog`]:php[`hasActivityLog`]:

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/without]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/restorable/orders.go#resources/activity-log/without]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/ActivityLog/CategoryResource.php#resources/activity-log/without]{meta='title="app/Admin/CategoryResource.php"'}

A nested resource, a resource in a cluster and a [page with a form](../panels/custom-pages.md) have the same option. If the panel shows one model in two resources, each has its own log, so leave out each of them.

## Deciding who can read a record's history

By default, everyone who can view a record can read its history. You may ask for another permission by adding :rust[`view_activity`]:go[a `ViewActivity` ability]:php[`viewActivity`] to the policy:

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/3]{meta='title="src/models/order.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/policies/activity.go#resources/activity-log/3]{meta='title="policies/activity.go"'}

::include[../../php/examples/shop/docs/app/ActivityLog/OrderPolicy.php#resources/activity-log/3]{meta='title="app/Policies/OrderPolicy.php"'}

:::go
Then add it to the resource's `Policy` as `ViewActivity: policies.ViewOrderActivity`. The rule has no effect until you do.
:::

The history shows each reader what the form shows them:

- If a field is hidden from the reader, the history hides its changes too. This also covers entries from before you hid the field.
- An item shows the fields that the reader's form has. If a save only changed other fields of an item, the reader doesn't see that change.
- A related record shows its title if the reader can list its resource and the resource's query includes that record. Otherwise, they see its ID.
- What a relation manager attached or detached shows if the reader can list its resource and the manager is visible on the record.
- A deleted record shows the title that the entry keeps, if the reader can list its resource. If the resource or the field narrows its query with :rust[`query`, `scope` or `query_with`]:go[`Scope` or `QueryFunc`]:php[`query`], they see its ID, because Halogen can't tell whether they could see the record.

The title of the entry's own record follows the form too. If it is a column that the reader can't see, they see the record's ID instead, and the search doesn't find the title for them. If you compose the title yourself with :rust[`record_title`]:go[`RecordTitleFunc`]:php[`recordTitleUsing`], Halogen can't tell which columns you read. A reader from whom any field is hidden then sees the ID.

## Recording more changes

### Recording what an action changed [#record-an-actions-own-changes]

The log records that an action ran and what it changed on the record. It can't see what your code wrote elsewhere. In this example, a product's reorder point is in another table, so the handler reports the change using :rust[`action::changed`]:go[`action.Changed`]:php[`changed`]:

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/reorder-point]{meta='title="src/admin/actions/set_reorder_point.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/reorder/set_reorder_point.go#resources/activity-log/reorder-point]{meta='title="admin/set_reorder_point.go"'}

::include[../../php/examples/shop/docs/app/ActivityLog/SetReorderPoint.php#resources/activity-log/reorder-point]{meta='title="app/Admin/Actions/SetReorderPoint.php"'}

:rust[`ActionChange::new`]:go[`action.NewChange`]:php[`ActionChange::make`] takes a name, a label for the reader, and the values before and after. It only works while an action runs on a record. A bulk action reports the changes of each record in turn.

### Keeping a secret out of the log [#keep-a-secret-out]

If a value is secret, the entry says that it changed, without showing it. Halogen does this for a password field and for a column that the model leaves out of its JSON. :rust[If the items of a repeater or a builder take a password, it masks the whole list. If another field on a page holds a secret, bind it to `Secret`.]:go[If the items of a repeater or a builder take a password, it masks the whole list. If another field on a page holds a secret, bind it to `form.Secret`.]:php[A column with an encrypted or a hashed cast is masked too.]

::::rust
Halogen can't tell whether a change you report is private. Mark it using `secret`:

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/secret]{meta='title="src/admin/actions/rotate_api_key.rs"'}

:::warning
Everyone who can read the history can read a reported value that isn't marked as a secret.
:::
::::

::::go
Halogen can't tell whether a change you report is private. Mark it using `Secret`:

::include[../../go/examples/shop/docs/resources/activity-log/reorder/rotate_key.go#resources/activity-log/secret]{meta='title="admin/rotate_api_key.go"'}

:::warning
Everyone who can read the history can read a reported value that isn't marked as a secret.
:::
::::

::::php
Halogen can't tell whether a change you report is private. Mark it using `secret`:

::include[../../php/examples/shop/docs/app/ActivityLog/RotateKey.php#resources/activity-log/secret]{meta='title="app/Admin/Actions/RotateKey.php"'}

:::warning
Everyone who can read the history can read a reported value that isn't marked as a secret. The same goes for a column that holds one. If the column isn't hidden, encrypted or hashed, add it to the model's `#[Hidden]`.
:::
::::

A title is kept in the same way. If the title comes from one secret column, the entry has no title.

:::warning
The log saves a title that you compose yourself as you return it. Never put a secret in it.
:::

### Recording work outside the panel

The panel doesn't see what a queued job writes, so the job records its own entry. Call :rust[`ActivityEntry::record`]:go[`ActivityLog.Record`]:php[`ActivityLog::record`] with the panel, the record and the person who started the work. Name the resource by its whole slug, such as `products` or `orders/order-items`:

::include[../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/7]{meta='title="src/jobs/request_product_index.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/admin/request_product_index.go#resources/activity-log/7]{meta='title="admin/request_product_index.go"'}

::include[../../php/examples/shop/docs/app/ActivityLog/RequestProductIndex.php#resources/activity-log/7]{meta='title="app/Jobs/RequestProductIndex.php"'}

If the panel has [tenants](../users/tenancy.md), :rust[pass the tenant's key too.]:go[pass the tenant's key too.]:php[pass the tenant too.] Otherwise, its members won't see the entry.

## Restoring an earlier value

You may let your team put back a value from the history. Turn this on for a resource using :rust[`restorable`]:go[`Restorable`]:php[`isRestorable`]:

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/restorable]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/restorable/orders.go#resources/activity-log/restorable]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/ActivityLog/OrderResource.php#resources/activity-log/restorable]{meta='title="app/Admin/OrderResource.php"'}

A user who can update the order then sees **Restore** beside an entry, for one field or for all of them. A preview compares the earlier values with the current ones, and the user chooses which to put back. Entries about creating or deleting a record hold no earlier value, so they have no **Restore**.

Restoring is a normal save. It needs permission to update the record, and it runs the validation and the [hooks](lifecycle-hooks.md). If someone edits the record after the preview opens, the user has to open it again. The restore becomes an entry of its own, which links to the entry it came from.

Some values can't be restored:

- a field that isn't on the Edit form, or that the user can't edit
- a masked value
- a file, a link to another record or the items of a relationship
- what a relation manager attached or detached
- a change that an action reported, since it isn't a form field

:::php
A change of a page with a form can't be restored either.
:::

For a translated field, only the language that changed is restored.

A resource needs its log for this. If you also :rust[call `without_activity_log`, the code doesn't compile]:go[call `WithoutActivityLog`, the panel doesn't start]:php[leave the resource out, `assertPanelBoots` fails].

## Adding the Activity page

The Activity page lists the entries of every resource in the panel. Pass an ability to :rust[`activity_log_page`]:go[`ActivityLogPage`]:php[`activityLogPageFor`] to add it, as the setup above does. Then link to it from the sidebar:

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/sales/panel.go#resources/activity-log/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/ActivityLog/Snippets.php#resources/activity-log/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::rust
`NavigationItem::activity` takes the page's label and icon. It only appears to the people that the page's ability allows.
:::

:::go
The item is a normal link, so pass the page's ability to `VisibleFor`. Otherwise, everyone sees a link that some of them can't open.
:::

:::php
The item is a normal link, so pass the page's ability to `visibleFor`. Otherwise, everyone sees a link that some of them can't open.
:::

A row says what happened, such as "Marked as spam". It names the record, such as "Comment by Arjun Mehta", with its kind under it, then the person and the time. A click on the row opens the record, as long as it exists and the user may view it. If the entry changed fields that the user may see, an arrow at the start of the row shows their values before and after.

A bulk action writes an entry for each record. Each names its own record and counts the others, such as "Approved with 2 other records".

### Finding an entry

The search looks for a record by its title or its ID. The title is the one that the record had when the entry was written, so you can still find a record that is gone. After a rename, each entry keeps the title of its time.

The filters narrow the list by person, by resource, by event and by date.

Your team signs in every day, and these entries would hide the others. By default, the page opens with the **Logins** filter on **Hidden**. To see the logins too, remove the filter. To see nothing else, choose **Only logins**. A [link to one person's entries](#linking-to-one-persons-entries) sets a filter of its own, so it includes their logins.

### Deciding who sees which entries

Someone who opens the page doesn't see every entry:

- For a record, they must be able to list the resource, view that record and [read its history](#deciding-who-can-read-a-records-history).
- For a record in the trash, the same rules hold.
- For a record that is deleted for good, permission to list the resource is enough.
- For a page with a form, they need access to that page.

A login or a [change to an account](#changes-to-an-account) belongs to no record, so everyone who opens the page can read those. Only give the page's ability to people who may.

If the panel has [tenants](../users/tenancy.md), the page belongs to one of them. A login, a password reset or a change to an account only appears if its user may open that tenant. It doesn't appear once the user leaves the tenant or their account is deleted. The filter by person offers the same users.

If a resource uses a [custom data source](custom-data-sources.md), the source must be able to [tell a deleted record from a private one](custom-data-sources.md#telling-a-deleted-record-from-a-private-one). Otherwise, the page leaves those entries out.

### Exporting the entries

By default, nobody can export the page. To add an **Export** button, pass an ability to :rust[`activity_log_export`]:go[`ActivityLogExport`]:php[`activityLogExportFor`]:

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/export]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/exports/panel.go#resources/activity-log/export]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/ActivityLog/Snippets.php#resources/activity-log/export]{meta='title="app/Providers/AdminPanelProvider.php"'}

The button appears for a user whom both this ability and the page's allow. They choose the columns, then download a CSV file of the entries that the page shows them with its search and filters, from every page of the list.

The file has a row for each field that an entry changed, with its value before and after. An entry without changes has one row. A secret value says only that it changed. The time of an entry is in the reader's time zone.

A person may export ten times a minute, and the file must be ready within five minutes. For a long log, filter it by date first.

Each export is an entry of the log too, with **Activity** as its resource.

### Linking to one person's entries

You may link to the page with a filter for one person using :rust[`ActivityUrl`]:go[`ActivityURL`]:php[`ActivityLog::url`]. This example gives each admin a link to their own changes:

::include[../../rust/examples/shop/docs/resources-data/src/activity_log.rs#resources/activity-log/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/changes/panel.go#resources/activity-log/6]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/ActivityLog/Snippets.php#resources/activity-log/6]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[Pass a user to `actor` to show their entries, and call it again to include another person. Then `url` returns the address in this panel. If the page is in another panel, call `url_in` with that panel's type, as in `url_in::<Write>()`.]:go[Pass more people to include their entries too. Use `ActivityURLIn` to link to another panel's page.]:php[Pass more people to include their entries too.]

## Deleting old entries

By default, the log keeps every entry. You may set how long to keep them using :rust[`activity_log_retention`]:go[`ActivityLogRetention`]:php[`activityLogRetention`], as in the setup above. :rust[The length of time must be more than zero.]:go[The length of time must be more than zero.]:php[It takes a number of days.] The [`halogen:prune`](../production/queues-and-files.md#schedule-halogenprune) command then deletes older ones.

:::rust
Run the command every hour from your application's schedule:
:::

:::go
The panel adds this command to your schedule and runs it every hour. You only need to run the scheduler.
:::

:::php
Run the command every hour from your application's schedule:
:::

::include[../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/8]{meta='title="src/schedule.rs"'}

::include[../../php/examples/shop/docs/routes/prune.php#resources/activity-log/8]{meta='title="routes/console.php"'}

## Testing the log

A test may check who made a change and which field it was:

::include[../../rust/examples/shop/docs/resources-data/tests/samples/activity_log.rs#resources/activity-log/9]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/resources/activity-log/tests/orders_test.go#resources/activity-log/9]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrderHistoryTest.php#resources/activity-log/9]{meta='title="tests/Feature/OrderHistoryTest.php"'}

## What an entry holds

If you read the table yourself, each entry has these parts:

| Part | Holds |
|---|---|
| Panel, resource and record key | Where the record is. A page with a form has its own name in place of the resource. An action without a record has only the resource or the page. An action of the whole panel has neither. |
| Record title | What the record was called when the entry was written. It is empty for an entry without a record, and for a title that is secret. |
| Actor | The person who made the change. While an admin acts as a colleague, it is the colleague. |
| Origin | Whether the change came from the panel, the API, the assistant or an MCP client. While an admin acts as a colleague, it has the admin's ID. |
| Batch | A key shared by the entries of one bulk action. |
| Tenant | The tenant in which the change was made. |
| Changes | Each field with its value before and after, and the titles of the related records that it names. In a list of related records, a record that the save didn't change is only its key. For a login or a change to an account, what the entry [also holds](#changes-to-an-account), such as `ip`. |

## Available methods

These methods keep the log and decide who reads it.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Log | `activity_log`, `ActivityLogStore` | `ActivityLog`, `activitylog.New` | `activityLog`, `ActivityLogEntry` | Record events and show timelines. |
| Page | `activity_log_page` | `ActivityLogPage` | `activityLogPageFor` | Add a page with every entry. |
| Export | `activity_log_export` | `ActivityLogExport` | `activityLogExportFor` | Let people export the page. |
| Age | `activity_log_retention` | `ActivityLogRetention` | `activityLogRetention` | Set how long entries are kept. |
| Off | `without_activity_log` | `WithoutActivityLog` | `hasActivityLog` | Leave out a resource or a page. |
| Permission | `view_activity` | `ViewActivity` | `viewActivity` | Decide who reads a record's history. |
| Page link | `NavigationItem::activity` | `NewItem`, `VisibleFor` | `NavigationItem::make`, `visibleFor` | Link to the page from the sidebar. |
| Page address | `ActivityUrl`, `actor`, `url`, `url_in` | `ActivityURL`, `ActivityURLIn` | `ActivityLog::url` | Link to the entries of some people. |
| Restore | `restorable` | `Restorable` | `isRestorable` | Let your team put back earlier values. |
| Action's change | `action::changed`, `ActionChange::new` | `action.Changed`, `action.NewChange` | `changed`, `ActionChange::make` | Report a value that an action wrote. |
| Secret | `ActionChange::secret` | `Change.Secret` | `ActionChange::secret` | Hide the values of a reported change. |
| Own entry | `ActivityLogStore::record` | `Log.Record` | `ActivityLog::record` | Record work outside the panel. |
