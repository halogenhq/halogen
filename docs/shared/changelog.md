---
title: Changelog
description: Release history for Halogen's crates, npm packages and panel behavior, grouped by area.
type: reference
related:
  - upgrade
  - getting-started/compatibility
  - reference/contributing
---

Halogen's release history covers its Rust crates and npm packages together, with entries grouped by area below.

| Release | Release date | Laravel for Rust |
|---|---|---|
| [0.2.0] | 2026-12-10 | `^0.3`, 0.3.0 or later below 0.4 |
| [0.1.0] | 2026-12-08 | `^0.2` |

The published packages are `halogen-schema`, `halogen-macros`, `halogen`, `halogen-react`, `@halogenhq/core` and `@halogenhq/react`. These six packages and the private workspace package `@halogenhq/conformance` share the release version. Read [Version support](../rust/getting-started/compatibility.md) for compatibility and support periods.

The repository's [CHANGELOG.md](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md) records the release entries. Follow the [upgrade guides](../rust/upgrade/index.md) for application migration steps.

## [Unreleased]

## [0.2.0] - 2026-12-10

Halogen 0.2.0, the second preview release, was released on 2026-12-10 and requires Laravel for Rust `^0.3`. Its [upgrade guide](../rust/upgrade/0-2.md) covers dependencies, APIs, layout and deployment.

### Resource and page structure

| Area | APIs and behavior |
|---|---|
| Record navigation | `record_sub_navigation` groups View, edit, record, relation and nested-resource pages under **Pages**, with access filtering and configurable placement |
| Record pages | `#[halogen::page(resource = ..., record)]` provides typed mount and submit, version checks, submit authorization and titles |
| Relation pages | `relation::<M>()` gives a relation manager its own record page with owner and related-resource checks |
| Nested resources | URLs, policies and breadcrumbs are parent-scoped; another parent's record returns `404`; unsupported combinations fail boot |
| Simple resources | URL-driven create and edit modals support Precognition, stale-save checks, create another and `simple_url`; scaffolding uses `make:halogen-resource --simple` |
| Clusters | Resources and schema pages share a navigation item, prefix, breadcrumb and sub-navigation; scaffolding uses `make:halogen-cluster` |
| Schema pages | Submit authorization, dynamic titles and subheadings, header/footer widgets, embedded resource or source tables and transactional writes |
| Custom pages | Required typed `Query`, `props(user, query)`, partial props, validated and authorized `PageHandler`s, grouped header actions and module-load errors within the layout |
| Generators | Form and read-only pages, tests and asset-module setup for custom components |
| Navigation | Typed resource and page items, parent items, active icons, per-user navigation, top navigation and shell opt-outs |

### Tables and actions

The command palette queries `GET {panel}/global-search`. Global search uses each resource's globally searchable columns, query scope and policy to find records.

Editable cells in `ToggleColumn`, `CheckboxColumn`, `SelectColumn` and `TextInputColumn` enforce update authorization, validation and record versions. Refusals, conflicts and invalid input roll back optimistic values. Use `without_optimistic()` to disable that behavior.

Search supports contains, PostgreSQL trigram, full-text on every engine and feature-gated model search engines. Relationship searches match through related keys. A search term that decodes as a column's type can match that value exactly.

Counting stops at `count_limit`, which presents a lower-bound total with previous/next navigation. Numbered pagination includes `total` in the URL.

Record actions can describe a row patch through `ActionDefinition::optimistic`. The `undoable` option restores under update authorization and protects intervening writes. A persistent toast can offer another record action through `ActionResult::undo`. Catalog-key action labels resolve in the request's locale.

Soft-deleting resources declare a deletion column and require restore and force-delete policies. Their controls include `TrashedFilter`, restore and force-delete actions, and bulk forms. A deletion toast offers restoration. Relation managers use the related resource's deletion behavior.

### Layout and appearance

| Area | APIs and defaults |
|---|---|
| Responsive layout | `ContainerSize`, `Responsive<T>`, `Columns` and `column_order`; the sidebar uses window-based `ScreenSize` |
| Column counts | Bare counts use the 14 rem rule; explicit responsive values define the steps |
| Placement | Bare spans and starts apply at every size; section asides and inline labels measure their containers |
| Phone cards | `card_title`, `card_description`, `card_badge` and `card_meta`, with automatic placement when none is explicit |
| List controls | Search, actions, **Filters** and **View** share one toolbar row; bulk actions appear in a selection bar |
| Page actions | A filled primary action, outlined secondary actions and a **More** menu |
| Modal presentation | Schema widths and danger-action warning icons; bottom sheets below the window's `sm`, except for slide-overs |
| Shell | Comfortable density uses 36 px controls, a top-bar avatar menu and command-palette search; compact density and sidebar placement are configurable |
| Forms and View pages | Section cards, shared cards for intervening fields, section tracking, distinct read-only and disabled controls, and required numeric fields over non-optional columns |
| Styles | shadcn token names, `--input`, the `--radius` scale, Tailwind's 14 px `text-sm`, panel type roles, layout sizes, layers, elevation and density variables |

Unedited shadcn registry files from `ui-sdk-nova` supply the renderer's primitives. Checks verify those files and reject arbitrary values. Page patterns comprise `PageHeader`, `Section`, `Toolbar`, `ActionButton`, `FilterTrigger`, `SelectionBar`, `EmptyState`, `Banner`, `DescriptionList`, `StickyActionBar`, `StatusBadge` and responsive dialogs.

The shared color map and page-card logic are core exports. The renderer uses `useIsBelow` in place of `useIsMobile`. The count-based `filtersLayoutOf` and `MAX_INLINE_FILTERS` exports are removed. Container and responsive types replace `Breakpoint` and `Breakpoints` in Rust, JSON and generated TypeScript.

### Accounts, tenants and live data

| Area | APIs and behavior |
|---|---|
| Realtime | Authorized broadcasts, list refresh notices, optional automatic refresh and polling, live edit forms, presence and notification delivery |
| Authentication | Authenticator apps with recovery codes, email codes, passkeys, required factors and profile management |
| Sensitive actions | Password confirmation, second-factor challenges, throttling, security events and configurable confirmation lifetime |
| Registration | Typed pages, registration throttles, login and email-verification handoff |
| Email changes | Verified address changes, revert links and security events |
| Social login | Framework social providers, account linking, panel access and second-factor checks |
| Guests | Optional-user policies permit read-only lists and View pages; direct read APIs accept optional users |
| Several panels | Typed `PanelId`, routes and domains, cross-panel URLs, page options, actions, generators and tests |
| Tenant routing | Tenant paths or domains, membership checks, default-tenant landing, switcher, registration and profile pages |
| Tenant ownership | Declared ownership, scoped reads and writes, tenant-local uniqueness, saved views and widget caches |
| Tenant background work | Jobs carry the originating panel and tenant, with repeated access checks, scoped downloads and notification delivery |
| Tenant billing | Application billing providers, subscription middleware, route exemptions and resource/page-specific requirements |

Record and page discussions support threads, replies, mentions and live messages. Notification and email delivery repeat access checks. Collaborative rich text shares drafts and carets, with record changes passing through the save path. The `halogen:prune` command cleans up drafts.

Queued actions expose progress and cancellation, then summarize outcomes in database notifications. Durable import workflows resume failed runs and require workflow tables plus `imported_rows`. Import tests use the workflow fake in place of `assert_import_queued`, and `QueuedImport::run_chunk` accepts a `RunId`.

Queued exports freeze record keys at dispatch. The `records_of` and `write_chunk` methods are removed. Export files and failed-row files belong to their user, panel and tenant.

Writes, actions and security events appear in the activity log. It provides record timelines, a panel activity page and retention pruning.

### Extensions, formatting and AI access

Render hooks cover the shell, authentication, navigation, headers, widgets, lists and relation managers. Resource/page scopes, per-visit props and visibility abilities control them. Plugins supply boot callbacks, routes and stylesheets. Plugins are generic over panel IDs, which also travel through panel-bound handlers, middleware and routes.

Application code can replace writes while retaining authorization, validation, hooks, transactions, events and logging. Record stores define external records, capabilities, versioned updates, stale outcomes, boot problems and typed resource pages. Store conformance helpers verify those contracts.

Formatting has its own locale, separate from catalog language, with panel resolvers and per-value overrides. Number and money fields use that locale's separators. The core functions `formatNumber` and `groupTitle` require a final locale argument. Catalog direction determines right-to-left layout and mirrored navigation.

AI access infrastructure includes scoped personal tokens, the MCP authentication and authorization boundary, and OAuth consent with PKCE. It also covers client metadata, rotating refresh tokens, revocation, identity-provider grants, profile management and security events. Resource-tool execution falls outside these entries.

### Framework and verification

Laravel for Rust `^0.3` provides migration `Transaction` and typed JSON through `laravel::db::Json`. Arbitrary JSON uses `serde_json::Value`. Halogen enables the framework's `database` feature and removes its `sqlx` dependency. The application chooses the database driver.

A CSRF mismatch returns `403` and `X-CSRF-Error: token-mismatch`. Inertia visits keep their page while showing the expired-session toast. Policy denials have separate handling. The framework debug page uses the panel's CSP and request nonce.

Test setup uses `app.halogen()` to discover the registered `Admin` path and `.panel::<P>()` to select another panel. These replace `TestPanel::path`. Helpers cover editable cells, nested resources, record pages, undo, tenant isolation and account flows. Browser storage calls `userStorageKey(name, owner, path)` with shared `auth` and `panel`.

The top-level `docs/` guide supplies Shop doctests, served Markdown and `llms.txt`. The `halogen:install --agents` command links to those pages. The crate omits bundled docs and `docs-path.sh`; catalogs omit expired-page messages, the sidebar description and the selection-more message.

Fixes address pinned-column offsets and shadows, empty client-side results, settled initial form values, locked wizards and control alignment. They cover both ends of date ranges, autosave timing, menu alignment, phone modal footers and toast placement above sticky actions. Touch-tab sizing, narrow-tab scrolling and create navigation during background list reloads are also corrected.

## [0.1.0] - 2026-12-08

Halogen's first public release was published on crates.io and npm on 2026-12-08, with tag `v0.1.0`. It requires Laravel for Rust `^0.2`.

| Area | Coverage |
|---|---|
| Panels | Dedicated session, CSRF and Inertia stack; required access policy; throttled login, password reset and configurable authentication pages |
| Resources | Typed model columns, CRUD builders, policy-checked reads and writes, model setters and write hooks |
| Forms | Text and choice inputs, dates, relationship options, tree selection, uploads, editors, repeaters, blocks and layouts |
| Validation | Builder rules, trimming, typed defaults and extra inputs, conditional fields, transformations, Precognition and locked forms |
| Tables | Columns, computed and relationship values, filters, query builders, searches, sort levels, tabs, pagination, selection and saved views |
| Relations | Row and bulk actions, attach/associate pickers, badges, grouped managers and modal forms |
| Data transfer | CSV/XLSX exports, queued files, imports with mapping and limits, policy checks and retained downloads |
| Dashboards | Filters, stats, charts, trends, partitions, table widgets and lazy loading |
| Notifications | Ordered toasts, sanitized Markdown, record-action buttons and database notification controls |
| Schema | Version 1 JSON and generated TypeScript types |
| Renderer | Embedded React bundle, shared core, renderer selection, typed asset modules, component/icon registries, custom elements and conformance suites |
| Commands | Installation, resource generation, saved-view scaffolding, agent guidance and renderer-aware templates |

UI SDK primitives, fuzzy command matching, shortcut syntax, `default_with`, image sizing methods and typed relation-manager action lists are included. Assets for the renderer use `/vendor/halogen-react/`. The `@halogenhq/core` package owns shared types, styles and registry; `@halogenhq/react` owns renderer components and hooks.

Typed header actions belong to custom pages, selected by `make:halogen-page --custom`. Custom elements work across renderers. Plugin conformance identifies the renderer, while renderer conformance runs the schema corpus and element cases.

Authentication throttles return field errors containing a wait time. Flash props include a `toasts` list, and login props include `requestPasswordResetUrl`. The release's **Changed** entries record development before its first publication. Use the 0.2 guide to migrate from published 0.1.

## See also

- How-to: [Upgrading to 0.2 from 0.1](../rust/upgrade/0-2.md)
- Reference: [Version support](../rust/getting-started/compatibility.md)
- How-to: [Contributing](../rust/reference/contributing.md)

[Unreleased]: https://github.com/halogenhq/halogen/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/halogenhq/halogen/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/halogenhq/halogen/releases/tag/v0.1.0
