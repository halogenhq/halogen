---
title: Changelog
description: Release history for Halogen's crates, npm packages and panel behavior, grouped by area.
type: reference
related:
  - project/upgrade/index
  - project/versions
  - project/contributing
---

The repository's [CHANGELOG.md](https://github.com/halogenhq/halogen/blob/main/CHANGELOG.md) records the Rust crates and npm packages together. This page groups that history by area; use the [upgrade guides](upgrade/index.md) for application migration steps.

| Release | Changelog date | Laravel for Rust |
|---|---|---|
| [0.2.0] | 2026-12-10 | `^0.3`, 0.3.0 or later below 0.4 |
| [0.1.0] | 2026-12-08 | `^0.2` |

A changelog date doesn't establish publication; the maintainer publishes each release. The four crates and `@halogenhq/core` and `@halogenhq/react` are published packages. Those six and the private workspace package `@halogenhq/conformance` carry the same release version. [Version support](versions.md) describes compatibility and support windows.

## [Unreleased]

## [0.2.0] - 2026-12-10

The second preview targets Laravel for Rust 0.3. Its [upgrade guide](upgrade/0-2.md) covers dependency, API, layout and deployment changes.

### Resource and page structure

| Area | APIs and behavior |
|---|---|
| Record navigation | `record_sub_navigation` lists View, edit, record, relation and nested-resource pages under **Pages**, filtered by access; placement is configurable |
| Record pages | `#[halogen::page(resource = ..., record)]`, typed mount and submit, version checks, submit authorization and titles |
| Relation pages | `relation::<M>()` places a relation manager on its own record page, retaining owner and related-resource checks |
| Nested resources | Parent-scoped URLs, policies and breadcrumbs; another parent's record answers `404`; unsupported combinations fail boot |
| Simple resources | URL-driven create and edit modals, Precognition, stale-save checks, create another, `simple_url` and `make:halogen-resource --simple` |
| Clusters | A navigation item, prefix, breadcrumb and sub-navigation for resources and schema pages; `make:halogen-cluster` |
| Schema pages | Submit authorization, dynamic titles and subheadings, header/footer widgets, embedded resource or source tables and transactional writes |
| Custom pages | Required typed `Query`, `props(user, query)`, partial props, validated and authorized `PageHandler`s, grouped header actions and module-load errors inside the layout |
| Generators | Form and read-only pages, tests and asset-module setup for custom components |
| Navigation | Typed resource and page items, parent items, active icons, per-user navigation, top navigation and shell opt-outs |

### Tables and actions

Global search finds records through each resource's globally searchable columns, query scope and policy. The command palette sends requests to `GET {panel}/global-search`.

Editable `ToggleColumn`, `CheckboxColumn`, `SelectColumn` and `TextInputColumn` cells enforce update authorization, validation and record versions. Optimistic values roll back on refusals, conflicts and invalid input; `without_optimistic()` disables that behavior.

Search modes include contains, PostgreSQL trigram, full-text on every engine and feature-gated model search engines. `count_limit` caps counting and shows a lower-bound total with previous/next navigation. Numbered pagination carries `total` in the URL. Relationship searches match through related keys; a term decodable as a column's type can match its value exactly.

`ActionDefinition::optimistic` describes a row patch while a record action runs. `undoable` offers restoration under update authorization while protecting intervening writes. `ActionResult::undo` offers another record action through a persistent toast. Action labels supplied as catalog keys resolve in each request's locale.

Soft-deleting resources declare their deletion column and require restore and force-delete policies. They provide `TrashedFilter`, restore and force-delete actions and bulk forms. Deletes offer restoration through a toast; relation managers follow the related resource's deletion behavior.

### Layout and appearance

| Area | APIs and defaults |
|---|---|
| Responsive layout | `ContainerSize`, `Responsive<T>`, `Columns` and `column_order`; window-based `ScreenSize` for the sidebar |
| Column counts | Bare counts follow the 14 rem rule; explicit responsive values set the steps |
| Placement | Bare spans and starts apply at every size; section asides and inline labels measure their containers |
| Phone cards | `card_title`, `card_description`, `card_badge` and `card_meta`, with automatic placement when none is explicit |
| List controls | One toolbar row with search, actions, **Filters** and **View**; a selection bar holds bulk actions |
| Page actions | One filled primary action, outlined secondary actions and a **More** menu |
| Modal presentation | Schema widths, danger-action warning icons and bottom sheets below the window's `sm`, except slide-overs |
| Shell | Comfortable 36 px controls, a top-bar avatar menu and command-palette search; compact density and sidebar placement are configurable |
| Forms and View pages | Section cards, shared cards for intervening fields, section tracking, distinct read-only and disabled controls, and required numeric fields over non-optional columns |
| Styles | shadcn token names, `--input`, the `--radius` scale, Tailwind's 14 px `text-sm`, panel type roles, layout sizes, layers, elevation and density variables |

The renderer's primitives are the unedited shadcn registry files for `ui-sdk-nova`. Checks verify those files and reject arbitrary values. Page patterns include `PageHeader`, `Section`, `Toolbar`, `ActionButton`, `FilterTrigger`, `SelectionBar`, `EmptyState`, `Banner`, `DescriptionList`, `StickyActionBar`, `StatusBadge` and responsive dialogs.

Core exports the shared color map and page-card logic. `useIsBelow` replaces `useIsMobile`; the count-based `filtersLayoutOf` and `MAX_INLINE_FILTERS` exports are removed. `Breakpoint` and `Breakpoints` give way to container and responsive types in Rust, JSON and generated TypeScript.

### Accounts, tenants and live data

| Area | APIs and behavior |
|---|---|
| Realtime | Authorized broadcasts, list refresh notices, optional automatic refresh and polling, live edit forms, presence and notification delivery |
| Authentication | Authenticator apps with recovery codes, email codes, passkeys, required factors and profile management |
| Sensitive actions | Password confirmation, second-factor challenges, throttling, security events and configurable confirmation lifetime |
| Registration | Typed pages, registration throttles, login and email-verification handoff |
| Email changes | Verified address changes, revert links and security events |
| Social login | Framework social providers, account linking, panel access and second-factor checks |
| Guests | Read-only lists and View pages through optional-user policies; direct read APIs accept optional users |
| Several panels | Typed `PanelId`, routes and domains, cross-panel URLs, page options, actions, generators and tests |
| Tenant routing | Tenant paths or domains, membership checks, default-tenant landing, switcher, registration and profile pages |
| Tenant ownership | Declared ownership, scoped reads and writes, tenant-local uniqueness, saved views and widget caches |
| Tenant background work | Originating panel and tenant carried into jobs, repeated access checks, scoped downloads and notification delivery |
| Tenant billing | Application billing providers, subscription middleware, route exemptions and resource/page-specific requirements |

Discussions provide record and page threads, replies, mentions, live messages and delivery-time checks for notifications and email. Collaborative rich text uses shared drafts and carets; record changes pass through the save path. Draft cleanup belongs to `halogen:prune`.

Queued actions report progress, permit cancellation and summarize outcomes in database notifications. Durable import workflows resume failed runs and require workflow tables plus `imported_rows`. Tests use the workflow fake instead of `assert_import_queued`; `QueuedImport::run_chunk` takes a `RunId`. Queued exports freeze record keys at dispatch; `records_of` and `write_chunk` are removed. Export and failed-row files belong to their user, panel and tenant.

The activity log records writes, actions and security events, with record timelines, a panel activity page and retention pruning.

### Extensions, formatting and AI access

Render hooks cover the shell, authentication, navigation, headers, widgets, lists and relation managers. They support resource/page scopes, per-visit props and visibility abilities. Plugins have boot callbacks, routes and stylesheets. Plugins are generic over panel IDs; panel-bound handlers, middleware and routes carry that ID too.

Replaceable writes retain authorization, validation, hooks, transactions, events and logging around application code. Record stores describe external records, capabilities, versioned updates, stale outcomes, boot problems and typed resource pages. Store conformance helpers check those contracts.

Formatting uses a locale separate from catalog language, with panel resolvers and per-value overrides. Number and money fields read that locale's separators. Core's `formatNumber` and `groupTitle` require a final locale argument. Catalog direction controls right-to-left layout and mirrored navigation.

AI access includes scoped personal tokens, the MCP authentication and authorization boundary, OAuth consent with PKCE, client metadata, rotating refresh tokens, revocation, identity-provider grants, profile management and security events. These entries describe access infrastructure rather than resource-tool execution.

### Framework and verification

Laravel for Rust `^0.3` supplies `Transaction` for migrations and `laravel::db::Json` for typed JSON. Arbitrary JSON uses `serde_json::Value`. Halogen removes its `sqlx` dependency and enables the framework's `database` feature; the application selects a driver.

CSRF mismatch is `403` with `X-CSRF-Error: token-mismatch`. Inertia visits retain their page through the expired-session toast; policy denials retain separate handling. The framework's debug page receives the panel's CSP and request nonce.

`app.halogen()` discovers the registered `Admin` path; `.panel::<P>()` selects another panel, replacing `TestPanel::path`. Test helpers cover editable cells, nested resources, record pages, undo, tenant isolation and account flows. Browser storage uses `userStorageKey(name, owner, path)` with shared `auth` and `panel`.

Documentation lives in top-level `docs/`, with Shop doctests, served Markdown and `llms.txt`. `halogen:install --agents` links to those pages; the crate omits bundled docs and `docs-path.sh`. Catalogs remove the expired-page messages, sidebar description and selection-more message.

Corrective entries cover pinned-column offsets and shadows, empty client-side results, settled initial form values, locked wizards and aligned controls. They also cover both ends of date ranges, autosave timing, menu alignment, phone modal footers and toasts above sticky actions. Touch-tab sizing, narrow-tab scrolling and create navigation during background list reloads have fixes too.

## [0.1.0] - 2026-12-08

The first public release was published on crates.io and npm, on Laravel for Rust `^0.2`, with tag `v0.1.0`.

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

The release includes UI SDK primitives, fuzzy command matching and shortcut syntax, `default_with`, image sizing methods and typed relation-manager action lists. Renderer assets use `/vendor/halogen-react/`. Shared types, styles and registry belong to `@halogenhq/core`; renderer components and hooks belong to `@halogenhq/react`.

Custom pages have typed header actions; `make:halogen-page --custom` selects them. Custom elements run across renderers. Plugin conformance names the renderer, and renderer conformance uses the schema corpus and element cases.

Authentication throttles return field errors with a wait time. Flash props carry a `toasts` list, and login props carry `requestPasswordResetUrl`. The release's **Changed** entries describe development before its first publication. Migration from published 0.1 starts with the 0.2 guide.

## See also

- How-to: [Upgrading to 0.2 from 0.1](upgrade/0-2.md)
- Reference: [Version support](versions.md)
- How-to: [Contributing](contributing.md)

[Unreleased]: https://github.com/halogenhq/halogen/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/halogenhq/halogen/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/halogenhq/halogen/releases/tag/v0.1.0
