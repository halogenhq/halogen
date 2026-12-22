---
title: Release Notes
description: See what each release of Halogen added, and where to read about it.
type: reference
related:
  - prologue/upgrade/index
  - prologue/support-policy
  - getting-started/installation
---

## Introduction

This page lists the features of each minor release, with links to the pages that explain them. For every change and fix, read the [changelog](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md).

Before you move to another minor release, follow its [upgrade guide](upgrade/index.md). [Support Policy](support-policy.md) tells you which releases receive fixes.

## In development

These features are on the `main` branch and aren't part of a release yet. They come with Halogen 0.6, which runs on Laravel 0.5:

- **Deleting an account.** Users may delete their own account from their [profile](../users/profile.md), with :rust[`account_deletion`]:go[`AccountDeletion`].
- **Logging in with a passkey.** :rust[`passkey_login`]:go[`PasskeyLogin`] adds a button and the browser's own suggestions to the [login page](../users/login.md).
- **The name of the environment.** :rust[`environment_indicator`]:go[`EnvironmentIndicator`] shows a word such as "Staging" at the top of the [panel](../panels/appearance.md). By default, production shows nothing.
- **Restoring a value.** Users may bring back an earlier value from the [activity log](../resources/activity-log.md) of a record.
- **The next and the previous record.** Users may walk through a list from the Edit and View pages, with `J` and `K`.
- **Progress bars.** Tables, View pages and [stats](../widgets/stats.md) may show how far a value is from its goal. [Progress column](../tables/progress-column.md) explains it for tables.
- **Ranges on stats.** The user may choose the days that a [stat](../widgets/stats.md) compares.
- **Ready-made choices.** A [select](../forms/select.md) may offer time zones, countries, currencies or languages.
- **More relationships.** [Relation managers](../resources/managing-relationships.md) work with has-many-through and polymorphic relationships.
- **Cleaning up files.** When a record is deleted for good, its [uploaded files](../forms/file-upload.md) are deleted too. A file that another record still uses stays, and so do the files of a field with :rust[`without_deleting_files_with_record`]:go[`WithoutDeletingFilesWithRecord`].

Some of these need a change in your code or your database. [Upgrade to 0.5](upgrade/0-5.md) lists them for the builds after 0.5.0.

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

Follow [Upgrade to 0.5](upgrade/0-5.md) to move from 0.4.

## Halogen 0.4

Version 0.4.0 came out on December 17, 2026, and moved to Laravel 0.4:

- **Another look.** The panel uses ink and chlorine as its colors, and has neutral surfaces. You may [choose your own](../panels/appearance.md).
- **Faster pages.** Pages load less data, and the files of the panel are sent with Brotli.
- **Full-text search.** A list on PostgreSQL may [search](../tables/searching.md) a stored index and rank the matches.
- **Hooks that are checked.** In Rust, the hooks of a resource are methods of a trait, so the compiler finds a spelling mistake.
- **Themes with a version.** A theme in a package names the version of the contract that it follows. Read [Themes](../customization/themes.md).

Version 0.4.1 came out on the same day and fixed security problems. Fields and entries that a user can't see are left out of the HTTP API, MCP and exports.

Follow [Upgrade to 0.4](upgrade/0-4.md) to move from 0.3.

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
