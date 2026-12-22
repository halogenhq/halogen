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

Version 0.5.1 came out on December 22, 2026, with security fixes and other corrections. A few of them change what your users or your scripts see:

- A user confirms their password before they allow an app through [OAuth](../ai-and-api/oauth.md).
- The [HTTP API](../ai-and-api/http-api.md) answers a write without the record if the token can't read, and with a `402` if the tenant has no subscription.
- The [readiness route](../production/health-checks.md) answers `503` for a missing table, a missing column or a disk that can't be written to. Advice doesn't change its status.

Read [Moving from 0.5.0 to 0.5.1](upgrade/0-5.md#from-0-5-0) before you update.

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
