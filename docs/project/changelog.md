---
title: Changelog
description: The repository changelog, with entries for the crates, npm packages, and panel behaviour.
type: reference
related:
  - project/upgrade/index
  - project/versions
  - project/contributing
---

The repository’s [CHANGELOG.md](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md) records the crates and npm packages together; use the [upgrade guides](upgrade/index.md) for application migration steps.

| Entry | Meaning |
|---|---|
| [Unreleased] | Repository work outside the `v0.1.0` milestone |
| [0.1.0] | Milestone M1, dated 2026-12-08 |

A repository tag does not establish publication. [GitHub releases](https://github.com/halogenhq/halogen/releases) identifies published artifacts. The entries below group the changelog by area; its linked source holds the individual items.

## [Unreleased]

### Resource and page structure

| Area | APIs and behavior |
|---|---|
| Record navigation | `record_sub_navigation`, record pages, relation pages and nested-resource lists, filtered by access |
| Record pages | `#[halogen::page(resource = ..., record)]`, typed mount and submit, record version checks and submit authorization |
| Nested resources | Parent-scoped URLs, authorization and breadcrumbs; another parent’s record answers `404` |
| Simple resources | Create and edit modals driven by `?create=1` and `?edit=...`, with validation and stale-save checks |
| Clusters | A navigation item, URL prefix, breadcrumb and sub-navigation shared by grouped resources and pages |
| Schema pages | Submit authorization, dynamic titles, widgets and embedded resource or source tables |
| Custom pages | Typed query parameters, partial props, validated handlers, header actions and module-load errors inside the panel layout |
| Navigation | Typed resource and page items, parent items, active icons, per-user navigation, top navigation and shell opt-outs |

### Tables and actions

Editable cells use `ToggleColumn`, `CheckboxColumn`, `SelectColumn` or `TextInputColumn`. Their writes check update authorization, validation and the record’s version. Optimistic cells roll back a refused or conflicting write.

Search modes cover contains, PostgreSQL trigram, full-text and model search engines. `count_limit` caps counting and shows a lower-bound total with previous and next navigation. Numbered pagination carries `total` in the URL. Relationship searches match through related keys; terms decodable as a column’s type can match its value exactly.

`ActionDefinition::optimistic` describes a row patch before a record action completes. `undoable` offers restoration of changed values subject to update authorization and intervening writes. `ActionResult::undo` offers another record action through a persistent toast.

Soft-deleting resources provide trash filtering, restore and force-delete actions and matching policy requirements. Their deletes offer restoration through a toast. Relation managers follow the related resource’s deletion behavior.

### Layout and appearance

| Area | APIs and defaults |
|---|---|
| Responsive layout | `ContainerSize`, `Responsive<T>`, `Columns` and `column_order`; `ScreenSize` for sidebar window breakpoints |
| Column counts | A bare count follows the 14 rem column rule; explicit responsive values set the steps |
| Phone cards | `card_title`, `card_description`, `card_badge` and `card_meta`, with automatic placement when none is explicit |
| List controls | One toolbar row with search, actions, Filters and View; a selection bar holds bulk actions |
| Page actions | One filled primary action; outlined secondary actions and a More menu |
| Modal presentation | Schema-defined widths, action icons and bottom sheets below the window’s `sm` breakpoint |
| Shell | Comfortable density, a top-bar user menu and command-palette search; compact density and sidebar user-menu placement are configurable |
| Form presentation | Cards for sections and intervening fields, section tracking and distinct read-only and disabled controls |
| Styles | shadcn token names, type roles, layout sizes, layers, elevation and density variables |
| Frontend patterns | Exported page, toolbar, action, filter, selection, empty-state, banner, description-list and dialog components; `useIsBelow` for screen queries |

### Accounts, tenants and live data

| Area | APIs and behavior |
|---|---|
| Realtime | Authorized resource broadcasts, list refresh notices, live edit forms, presence and notification delivery |
| Authentication | Authenticator apps, recovery codes, email codes and passkeys; required factors and profile management |
| Sensitive actions | Password confirmation with throttling, security events and a configurable confirmation lifetime |
| Registration | Typed registration pages, login and email-verification handoff |
| Email changes | Verified address changes, revert links and security events |
| Social login | Framework social providers with panel access and second-factor checks |
| Impersonation | Policy-controlled impersonation, a stop banner and security events |
| Guests | Read-only list and View pages through policies accepting an optional user |
| Several panels | Typed `PanelId`, per-panel routes and domains, typed cross-panel URLs, page options, actions and test requests |
| Tenant routing | Tenant paths or domains, membership checks, default-tenant landing, registration and profile pages |
| Tenant ownership | Declared resource ownership, scoped reads and writes, tenant-local uniqueness, saved views and widget caches |
| Tenant background work | Panel and tenant context carried into jobs, access checked again, scoped downloads and notification delivery |
| Tenant billing | Application billing providers, subscription middleware, route exemptions and policy-specific requirements |

Discussions provide record and page threads, replies, mentions and delivery-time authorization for notifications and email. Collaborative rich text uses shared drafts and carets; saving goes through the record’s write path. Draft cleanup belongs to `halogen:prune`.

Queued actions report progress, support cancellation and summarize completion in database notifications. Durable imports resume failed runs, and queued exports freeze record keys at dispatch. The activity log records writes, actions and security events with record timelines and a panel activity page.

### Extensions, formatting and AI access

Render hooks cover the shell, authentication, navigation, headers, widgets, lists and relation managers. Plugins support boot callbacks, routes and stylesheets. Replaceable writes keep authorization, validation, hooks, transactions and logging around application write code. Record stores describe external records, capabilities and stale-save outcomes.

Formatting has a locale separate from catalog language, with panel resolvers and per-value overrides. Number and money fields read that locale’s separators. Catalog direction controls right-to-left layout and mirrored navigation.

AI access includes scoped personal tokens, the MCP authorization boundary, OAuth consent with PKCE and rotating refresh tokens, identity-provider grants, profile management and security events. These entries describe access infrastructure; they do not establish a resource-tool implementation.

### Framework and verification

The dependency requirement is Laravel for Rust 0.3. Migrations use `Transaction`; typed JSON uses `laravel::db::Json`, and arbitrary JSON uses `serde_json::Value`. The application supplies the database driver.

CSRF mismatch is `403` with `X-CSRF-Error: token-mismatch`. Inertia visits retain their page through the expired-session toast; policy denials retain their own handling. The framework’s debug page uses the request nonce under the panel’s CSP.

Read APIs accept optional users for guest access. Browser storage includes the tenant through `userStorageKey(name, owner, path)`. The test kit covers editable cells, nested resources, record pages, undo, tenant isolation and account flows.

The documentation lives in top-level `docs/`, with Shop doctests, site Markdown and `llms.txt`. `halogen:install --agents` points to that shared documentation.

The changelog’s corrective entries cover pinned-column offsets, empty client-side results, settled initial form values, locked wizards, aligned fields, date ranges, autosave timing, deleted-record broadcasts, presence avatars, impersonation request ordering, menu alignment, toast placement and request-locale action labels.

## [0.1.0] - 2026-12-08

Milestone M1 records the panel, resource and renderer foundations:

| Area | Coverage |
|---|---|
| Panels | Dedicated session, CSRF and Inertia stack; required access policy; login, password reset and configurable authentication pages |
| Resources | Typed model columns, form and table builders, policy-checked reads and writes, model setters and write hooks |
| Forms | Text and choice inputs, dates, relationship options, tree selection, uploads, editors, repeaters, blocks and layout components |
| Validation | Builder rules, trimming, typed defaults, conditional fields, field transformations, Precognition and locked forms |
| Tables | Columns, computed and relationship values, filters, query builders, searches, sort levels, tabs, pagination, selection and saved views |
| Relations | Row and bulk actions, attach and associate pickers, badges, grouped managers and modal forms |
| Data transfer | CSV and XLSX exports, queued files, imports with mapping and limits, policy checks and retained downloads |
| Dashboards | Dashboard filters, stats, charts, trends, partitions, resource table widgets and lazy loading |
| Notifications | Ordered toasts, sanitized Markdown, record-action buttons and database notification controls |
| Schema | Version 1 JSON with generated TypeScript types |
| Renderer | Embedded React bundle, shared core, renderer selection, asset modules, component and icon registries, custom elements and conformance suites |
| Commands | Installation, resource generation, saved-view scaffolding, agent guidance and renderer-aware templates |

The milestone also records UI SDK primitives, command matching and shortcut syntax; typed extra inputs; `default_with`; image sizing methods; and typed action lists for relation managers. Renderer assets use `/vendor/halogen-react/`. Shared types and styles belong to `@halogenhq/core`, and renderer components belong to `@halogenhq/react`.

Authentication throttles return field errors with a wait time. Flash props carry a `toasts` list, and the login page carries `requestPasswordResetUrl`.

[Unreleased]: https://github.com/halogenhq/halogen/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/halogenhq/halogen/releases/tag/v0.1.0
