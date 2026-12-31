---
title: Release Notes
description: See what each release of Halogen added, and where to read about it.
---

## Introduction

This page lists the features of each minor release, with links to the pages that explain them. For every change and fix, read the [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md).

:php[The first release for Laravel PHP is 0.7.0. It has the features of the earlier releases too, apart from what a line says is for another language. ]Before you move to another minor release, follow its [upgrade guide](upgrade/index.md). [Support Policy](support-policy.md) tells you which releases receive fixes.

## Halogen 0.10

Version 0.10.0 came out on December 31, 2026. It runs on Laravel 0.7 in Rust and Go, as 0.9 does, and on Laravel 13.49 or later in PHP:

- **Files over the HTTP API.** A script may [download the files of a record](../ai-and-api/http-api.md#downloading-files) with its token. A private file reads as the link to it.
- **Related records in the user's language.** A list and a select show the [translated title or column](../forms/translatable-fields.md) of a related record in the language of the page, and sort and search by it.
- **Files of related records.** A private file of a [related record](../forms/file-upload.md#visibility) shows to a user whom that record's own policy lets view it.
- **Fewer reasons not to start.** A table with [`reorderable`](../tables/reordering.md) or [`tree`](../tables/tree.md) needs no other setting, and an option that has nothing to act on keeps no panel from starting.
- **A badge that fails stays alone.** If the query of a [badge](../panels/navigation.md) fails, the page still loads, and your error reporting gets the error.
:::rust
- **Smaller builds.** The commands write the tests of a panel [as one program](upgrade/0-10.md#tests-of-one-panel-in-one-program), which keeps `target/` smaller.
:::

Follow [Upgrade to 0.10](upgrade/0-10.md) to move from 0.9.

## Halogen 0.9

Version 0.9.0 came out on December 29, 2026. It runs on Laravel 0.7 in Rust and Go, and on Laravel 13.47 or later in PHP, as 0.8 does:

- **A dashboard for each user.** Users may [arrange a dashboard](../widgets/dashboards.md#layouts): move, widen, remove and add its widgets.
- **Records in a tree.** A table may show each record [under its parent](../tables/tree.md). Your team drags a record to another place or another parent.
- **Dates that move.** A [date filter](../tables/filters.md#date-filter) keeps a range such as "Last 7 days" by its name, so a link and a saved view follow today.
- **Sorting by a total.** A list may [sort by a sum, an average](../tables/relationship-columns.md#sorting-by-a-total), or the smallest or largest value of its related records.
- **More ways to save.** A form may have [buttons beside its own save](../resources/creating-records.md#adding-your-own-buttons), such as "Publish", that set some of its fields.
- **Money in cents.** A [money input](../forms/text-input.md#saving-amounts-in-cents) edits an amount that its column keeps in cents.
- **Two languages side by side.** A translator [reads one language](../forms/translatable-fields.md#showing-two-languages) while they write the other.
- **Copies with their items.** A copy of a record may take [the items of its repeaters](../actions/built-in-actions.md#copying-the-items-of-a-repeater).
- **Devices and idle users.** A profile lists the [devices](../users/profile.md#devices) that the user is logged in on. A panel may [log out users](../users/login.md#idle-timeout) who do nothing for a while.
- **Company login.** A panel may [leave out the password](../users/login.md#logging-in-without-a-password), and take the [accounts of your company](../users/company-login.md) alone.
- **The assistant in a discussion.** Your team may [ask it about a record](../panels/collaboration.md#assistant), and everyone who can open the record reads the answer.
- **Cards in an AI app.** An app such as Claude may show a table, a figure or a record of your panel [as a card in the chat](../ai-and-api/mcp-server.md#cards).
- **A file for a selection.** An action on several records may [answer with one file](../actions/results-and-undo.md#one-file-for-a-selection).
- **Two more plugins.** [Feature flags](https://halogenhq.dev/plugins/feature-flags) turns the flags of your code on and off. [Maps](https://halogenhq.dev/plugins/maps) puts places on a map.

Follow [Upgrade to 0.9](upgrade/0-9.md) to move from 0.8.

## Halogen 0.8

Version 0.8.0 came out on December 27, 2026. It runs on Laravel 0.7 in Rust and Go, and on Laravel 13.47 or later in PHP:

- **AI sees what you open.** The assistant and the MCP server read no resource until you open it to them. One line may open the whole panel. Read [Resource Access](../ai-and-api/resource-access.md).
- **Earlier conversations.** Users open, rename and delete their [conversations with the assistant](../ai-and-api/assistant.md#returning-to-a-conversation).
- **A form that adds up its items.** A function on a repeater reads the items while someone types, and may set a field such as the [total of an order](../forms/repeater.md#showing-a-total).
- **The largest and the smallest value.** A list may show the [date of a customer's last order](../tables/relationship-columns.md#adding-up-related-values), beside the counts, sums and averages.
- **Amounts in the record's own currency.** :rust[`money_with`]:go[`MoneyFunc`]:php[`moneyUsing`] reads the currency of each [amount](../tables/text-column.md) from its record.
- **Files in related lists.** The form of a [relation manager](../resources/managing-relationships.md) takes uploads, and users may [edit from the View page](../resources/managing-relationships.md#writing-from-the-view-page).
- **Options as cards.** A [radio](../forms/radio.md#drawing-the-options-as-cards) and a [checkbox list](../forms/checkbox-list.md#drawing-the-options-as-cards) may draw each option with its icon and its description.
- **Changes to items.** The [activity log](../resources/activity-log.md#items-and-related-records) shows which item of a list changed, and names the record of each entry.
- **The password in a dialog.** An action that [asks for the password](../users/profile.md#password-confirmation) asks over the page, and keeps what the user typed.
- **A guide on an empty panel.** A panel without a page shows how to add the first resource.
- **Less to write in PHP.** Attributes set a resource's place in the menu, the panel discovers your classes, and a column takes the labels and colors of its enum.
- **Clearer errors.** A panel that can't start names the part to fix and what to write instead.

Follow [Upgrade to 0.8](upgrade/0-8.md) to move from 0.7.

## Halogen 0.7

Version 0.7.0 came out on December 26, 2026. It runs on Laravel 0.5 in Rust and Go, and on Laravel 13.47 or later in PHP:

- **Laravel PHP.** You may build your panel in Laravel PHP, with `composer require halogen/halogen`. It is the same panel as in Rust and Go. Read [Installation](../getting-started/installation.md).
- **Vue and Svelte.** Your panel may use Vue or Svelte instead of React. All three draw the same pages. Read [Choosing a renderer](../getting-started/installation.md#choosing-a-renderer).
- **Files on the View page.** A [file entry](../infolists/file-entry.md) lists the files of a record. Users open an image, a PDF, a sound or a video over the page.
- **Phone numbers.** A [phone input](../forms/phone-input.md) takes a number from any country and saves it in one format.
- **Another look.** The page sits in a frame beside the sidebar, and a list is one card with its tabs, toolbar and rows. The panel uses the token names of shadcn/ui, so a palette made for it fits. Read [Design Tokens](../customization/design-tokens.md).
- **Filters beside the search.** Give a filter that your team uses all day [a button of its own](../tables/filters.md#putting-a-filter-beside-the-search), with :rust[`promoted`]:go[`Promoted`]:php[`promoted`].
- **Boards without a mouse.** Users may move a card [with the keyboard](../tables/board.md#moving-cards), or from the card's menu.
- **Initials beside a name.** A [text column](../tables/text-column.md) or a [text entry](../infolists/text-entry.md) that names a person may show their initials, with :rust[`avatar`]:go[`Avatar`]:php[`avatar`].
- **Changes to an account.** The [activity log](../resources/activity-log.md#changes-to-an-account) also records what happens to a user's account, such as a changed password.
- **The state of a form.** Beside its buttons, a form shows whether your changes are saved and how many fields have an error.

:rust[Follow [Upgrade to 0.7](upgrade/0-7.md) to move from 0.6.]:go[Follow [Upgrade to 0.7](upgrade/0-7.md) to move from 0.6.]

## Halogen 0.6

Version 0.6.0 came out on December 23, 2026, and runs on Laravel 0.5:

- **A board and a calendar.** A list may show its records as cards in columns, on a [board](../tables/board.md), or by date, on a [calendar](../tables/calendar.md). Users drag a record to change it.
- **Deleting an account.** Users may delete their own account from their [profile](../users/profile.md), with :rust[`account_deletion`]:go[`AccountDeletion`]:php[`accountDeletion`].
- **Logging in with a passkey.** :rust[`passkey_login`]:go[`PasskeyLogin`]:php[`passkeyLogin`] adds a button and the browser's own suggestions to the [login page](../users/login.md).
- **Restoring a value.** Users may bring back an earlier value from the [activity log](../resources/activity-log.md) of a record.
- **The next and the previous record.** Users may walk through a list from the Edit and View pages, with `J` and `K`.
- **Peeks.** A [related record](../tables/relationship-columns.md) may show its details in a card, without leaving the list.
- **Progress bars and sparklines.** Show how far a value is from its goal with a [progress column](../tables/progress-column.md), and how it changes over time with a [sparkline](../tables/sparkline-column.md).
- **Ranges on stats.** The user may choose the days that a [stat](../widgets/stats.md) compares.
- **Ready-made choices.** A [select](../forms/select.md) may offer time zones, countries, currencies or languages, and an [icon picker](../forms/icon-picker.md) finds an icon by its name.
- **Laravel's language files.** The texts of your panel are translated in the `lang` directory of your application. Read [Languages](../panels/languages.md).
- **Emails in the reader's language.** The panel writes its own emails in the language that the reader chose.
- **More relationships.** [Relation managers](../resources/managing-relationships.md) work with has-many-through and polymorphic relationships.
- **Cleaning up files.** When a record is deleted for good, its [uploaded files](../forms/file-upload.md) are deleted too. A file that another record still uses stays, and so do the files of a field with :rust[`without_deleting_files_with_record`]:go[`WithoutDeletingFilesWithRecord`]:php[`withoutDeletingFilesWithRecord`].
- **The name of the environment.** :rust[`environment_indicator`]:go[`EnvironmentIndicator`]:php[`environmentIndicator`] shows a word such as "Staging" at the top of the [panel](../panels/appearance.md). By default, production shows nothing.

Three patches came out on December 24, 2026:

- **0.6.1** fixes security problems.
- **0.6.2** fixes two more.
- **0.6.3** fixes small faults in the pages of the panel, and needs no change to your code.

## Halogen 0.5

Version 0.5.0 came out on December 21, 2026, and runs on Laravel 0.4. It is the first release for Laravel Go:

- **An assistant.** Users may ask questions about their data, and approve each change before it is made. Read [Assistant](../ai-and-api/assistant.md) and [Assistant Screens](../ai-and-api/assistant-screens.md).
- **Laravel Go.** The Go module has its first tag, `go/v0.5.0`. The two languages share one design and the same pages.
- **Access for AI clients.** One declaration on a resource decides what the assistant and the [MCP server](../ai-and-api/mcp-server.md) may do. [Resource Access](../ai-and-api/resource-access.md) explains it.
- **Plugins.** A plugin may add fields with their own tables, filters, icon sets and themes. Read [Plugins](../plugins/index.md).
- **Translated content.** A form may hold a text in several languages, with [translatable fields](../forms/translatable-fields.md). The panel itself also comes in Vietnamese.
- **Named permissions.** Each check of a panel has a stable name, which you may store for a role. Read [Authorization](../users/authorization.md).
- **Lenses.** A resource may have [other lists](../resources/lenses.md) of its records, each with its own table and address.
- **Forms over several records.** A form may edit a related record, the values of a join table, or a polymorphic relationship. Read [Relationship select](../forms/relationship-select.md) and [Repeater](../forms/repeater.md).
- **Security.** Many checks are stricter, for example for access tokens, tenants and two saves at once. The changelog describes each one.

## Halogen 0.4

Version 0.4.0 came out on December 17, 2026, and moved to Laravel 0.4:

- **Another look.** The panel uses ink and chlorine as its colors, and has neutral surfaces. You may [choose your own](../panels/appearance.md).
- **Faster pages.** Pages load less data, and the files of the panel are sent with Brotli.
- **Full-text search.** A list on PostgreSQL may [search](../tables/searching.md) a stored index and rank the matches.
- **Hooks that are checked.** In Rust, the hooks of a resource are methods of a trait, so the compiler finds a spelling mistake.
- **Themes with a version.** A theme in a package names the version of the contract that it follows. Read [Themes](../customization/themes.md).

Version 0.4.1 came out on the same day and fixed security problems. Fields and entries that a user can't see are left out of the HTTP API, MCP and exports.

## Halogen 0.3

Version 0.3.0 came out on December 15, 2026, for Laravel Rust 0.3:

- **Plugins that extend resources.** A plugin may add to the resources and [relation managers](../resources/managing-relationships.md) of your application.
- **Summaries and order.** A table may [sum up](../tables/summaries.md) its columns, and users may [reorder](../tables/reordering.md) its rows.
- **A stable schema.** What the server sends to the browser follows [version 1 of the schema](../shared/schema.md).

## Halogen 0.2

Version 0.2.0 came out on December 10, 2026, for Laravel Rust 0.3:

- **More kinds of resources.** Resources may be [nested](../resources/nested-resources.md) under others, grouped in clusters, or shown on one page.
- **Quick changes.** Users may [edit cells](../tables/editable-columns.md) in a list, and [undo](../actions/results-and-undo.md) an action.
- **Saved views.** Users may [save](../tables/tabs-and-saved-views.md) the filters and columns of a list.
- **Soft deletes.** Users may [restore](../resources/deleting-records.md) records from the trash.

## Halogen 0.1

Version 0.1.0 came out on December 8, 2026, for Laravel Rust 0.2. It was the first public release, with [resources](../resources/index.md), [forms](../forms/index.md), [tables](../tables/index.md), [notifications](../panels/notifications.md) and the [rich editor](../forms/rich-editor.md).
