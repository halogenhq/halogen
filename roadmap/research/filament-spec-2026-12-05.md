# Filament's cross-language specification (2026-12-05)

- **Status:** accepted into the roadmap on 2026-12-05: decisions D55 and D56, new tasks in P8, P16, P35, P38, P55 and P56, scope notes on P12, P26, P49 and P50, and the phases P59–P62.
- **Trigger:** on 2026-12-05 Filament's creator, Dan Harrin, committed a draft cross-language Filament specification to the 5.x branch of `filamentphp/filament` ([`specification/`](https://github.com/filamentphp/filament/tree/5.x/specification), commit [`bc124d5`](https://github.com/filamentphp/filament/commit/bc124d549b174beb61d7bea1e3c20b298fbcc7a0), "Add draft cross-language Filament specification", 2026-12-05T13:58:57Z). It describes "the concepts and behavior shared by PHP, Rust, and future implementations", so an official Filament for Rust is coming and will compete with Halogen for the same users. The same day the maintainer made two decisions (section 1).
- **Extends:** D23 and D46 (`roadmap/decisions.md`), `roadmap/research/filament-parity-2026-12-02.md`, `roadmap/research/v1-audit-2026-12-04.md` and `roadmap/research/ai-and-mcp-2026-12-05.md`. A requirement that one of them already plans is reported as `planned`, with its task.
- **Source:** the nine files of the specification at that commit, read whole: [README](https://github.com/filamentphp/filament/blob/bc124d549b174beb61d7bea1e3c20b298fbcc7a0/specification/README.md), [panels-and-resources](https://github.com/filamentphp/filament/blob/bc124d549b174beb61d7bea1e3c20b298fbcc7a0/specification/panels-and-resources.md), [pages-and-navigation](https://github.com/filamentphp/filament/blob/bc124d549b174beb61d7bea1e3c20b298fbcc7a0/specification/pages-and-navigation.md), [schemas-and-components](https://github.com/filamentphp/filament/blob/bc124d549b174beb61d7bea1e3c20b298fbcc7a0/specification/schemas-and-components.md), [reading-data](https://github.com/filamentphp/filament/blob/bc124d549b174beb61d7bea1e3c20b298fbcc7a0/specification/reading-data.md), [actions](https://github.com/filamentphp/filament/blob/bc124d549b174beb61d7bea1e3c20b298fbcc7a0/specification/actions.md), [notifications](https://github.com/filamentphp/filament/blob/bc124d549b174beb61d7bea1e3c20b298fbcc7a0/specification/notifications.md), [collaboration-and-agents](https://github.com/filamentphp/filament/blob/bc124d549b174beb61d7bea1e3c20b298fbcc7a0/specification/collaboration-and-agents.md) and [future-scope](https://github.com/filamentphp/filament/blob/bc124d549b174beb61d7bea1e3c20b298fbcc7a0/specification/future-scope.md). The local copies the review used match the commit byte for byte (checked through the GitHub contents API on 2026-12-05).
- **Method:** each requirement of the specification is one row of section 3, checked against Halogen's code and specs on `main` (`08e61cf`) and on wave J's integration branch `phase/p8-p22-p42` (P8, P22 and P42, not yet merged), read with `git show` and `git ls-tree`. Library versions cited in the new tasks were read from crates.io and npm on 2026-12-05.
- **Path shorthands:** `h/` = `crates/halogen/src`, `hm/` = `crates/halogen-macros/src`, `hs/` = `crates/halogen-schema/src`, `r/` = `packages/react/src`; `J:` marks a path on `phase/p8-p22-p42`.

## 1. The maintainer's decisions

| # | Decision | Recorded as |
|---|---|---|
| 1 | The specification is v1's parity contract. Every requirement it makes of the initial scope is covered or planned before the gate; each gap becomes a task in the phase that owns it, or a new phase. The specification is a capability contract, not an API: Halogen keeps its Rust-first design (D6, D23) and Filament's names where they are shared (D10). | D55 |
| 2 | Core AI comes back into v1 in part, amending D53: P54 (AI access) and P55 (the MCP server), and a minimal in-panel agent chat carved out of P56 as its own tasks. P56's generative UI (MCP App views, the composition schema, generated screens) and P57 (dev-time MCP) stay after v1. | D56 |

## 2. How to read the matrix

- **Status** is Halogen's before this review's changes to the roadmap:
  - `covered`: built on `main` or on wave J's branch;
  - `planned`: a task of an existing phase already owns it;
  - `gap`: nothing owned it. Its decision names the task or phase that owns it now.
- **One row per requirement.** A requirement whose parts differ in status takes the status of its least advanced part, and the evidence says which part is which.
- **The specification's own boundaries hold:** a capability that it calls optional, deferred or implementation-owned is not a requirement here (section 5).

## 3. Parity matrix

### 3.1 README: principles, accessibility and localization

| ID | Requirement (spec § section) | Status | Evidence | Decision |
|---|---|---|---|---|
| S-IX-01 | Every implementation provides schemas, forms, tables, infolists, widgets, resource and custom pages, transient (flash) and stored (database) notifications (README § Core constructs) | covered | `h/form`, `h/table`, `h/entries`, `h/widgets`, `h/page.rs`, `h/custom.rs`, `h/notification.rs`, `h/database_notifications` (P13 T13.1–T13.5 done) | none |
| S-IX-02 | A richer definition supplies defaults for a simpler one: a UI form informs API and agent interfaces (README § Definition reuse and inference) | gap | Agents: P55 T55.3–T55.4 generate JSON Schemas from the typed forms and action inputs. No HTTP API interface exists | P59 T59.5 reuses P55's schemas for the API |
| S-IX-03 | Every interface is independently customizable without changing the definition it inherits from (README § Definition reuse and inference) | gap | `McpAccess` has `description` and `without_fields` (P55 T55.2), but can't replace an inferred input schema | P55 T55.8; P59 T59.2 |
| S-IX-04 | Explicit definitions stay possible without a UI (README § Definition reuse and inference) | covered | Actions: a typed `Input` runs without a page (D26, `call_action`). A resource without a form and a table has no pages, and declares its representation and its input directly | P59 T59.2 |
| S-IX-05 | Inference keeps access restrictions and input validation, transformation and mapping (README § Definition reuse and inference) | planned | P55 T55.4: the write tools run the resource's own `store` and `update` paths; D49 | P59 T59.4 holds the API to the same paths |
| S-IX-06 | Dynamic configuration: values that depend on state or context, beyond form fields (README § Dynamic configuration) | covered | `Expr` conditions and live fields (P7 T7.1–T7.5), per-record `visible` and `disabled` (J: `h/action/definition.rs`), `visible_to` (`h/form/field.rs:889`), `url_using`, `locale_using`, `timezone_using` (`h/panel.rs`) | none |
| S-IX-07 | Interactive components operate by keyboard (README § UI accessibility) | covered | D37 (WCAG 2.2 AA); P35 T35.2, T35.5; axe in E2E (`examples/demo/e2e/accessibility.spec.ts`) | none |
| S-IX-08 | Controls, their state and validation errors reach assistive technology (README § UI accessibility) | covered | R4's `aria-describedby`; P35 T35.3's builder-enforced names; T35.5's tab error counts | none |
| S-IX-09 | Focus stays usable as dialogs open and close and content changes (README § UI accessibility) | covered | P35 T35.3 (focus return), T35.5 (contained focus, announcements) | none |
| S-IX-10 | Meaning is not conveyed by color alone (README § UI accessibility) | covered | D37; badges carry text, enums an icon (`HasIcon`); charts have a data-table alternative (P11 T11.1) | none |
| S-IX-11 | Built-in UI text is translatable, and applications add their own translations (README § Localization) | covered | P35 T35.1 (key contract, `Panel::translations`), T35.4 (host catalogs); Halogen ships English and Vietnamese (D17, D82) | none |
| S-IX-12 | Numbers, money, dates and times have configurable, locale-aware presentation (README § Localization) | gap | Dates follow the panel's time zone (T35.4), but "dates and numbers keep the browser's locale" (P35 T35.1 notes); money's locale is planned for table columns only (P48 T48.3, the v1 audit's TBL-13) | P35 T35.6 |
| S-IX-13 | UI layouts support right-to-left languages (README § Localization) | gap | `<html dir>` follows the catalog's `layout.direction` (T35.1), but D17 excluded RTL support and the components use physical sides | P35 T35.7; D55 amends D17 |

The README's "deliberate choices" (typed action inputs, partial success, per-record bulk outcomes, alternative persistence layers) are rows S-AC-11, S-AC-20, S-AC-21 and S-PR-29 below, where the specification defines them.

### 3.2 Panels and resources

| ID | Requirement (spec § section) | Status | Evidence | Decision |
|---|---|---|---|---|
| S-PR-01 | A panel exposes any chosen combination of UI, API and agent interfaces (§ Panels) | gap | UI today; agents planned (`Panel::mcp`, P55 T55.1); no HTTP API | P59 T59.1 |
| S-PR-02 | API-only and agent-only panels need no page definitions (§ Panels) | gap | A panel always mounts its pages, login and assets (`h/routes.rs`) | P59 T59.1: `Panel::without_ui()` |
| S-PR-03 | Exposure through one interface never implies another; shared rules hold in each (§ Panels) | gap | Agents: per-resource `McpAccess` (D49), and tools run the panel's handlers (D47). API: none | P59 T59.2: opt-in `ApiAccess` |
| S-PR-04 | Panels expose different actions over the same models (§ Panels, example) | planned | P16 T16.1 (panels as types), T16.6 (`DraftResource` over `Post` in `/write`) | none |
| S-PR-05 | Integrates with the host's authentication, with no identity system of its own (§ Authentication and panel access) | covered | D3 (`Resource<U>`), laravel-rust's guards and `Authenticate`, `PanelUser` | none |
| S-PR-06 | Applications decide who may access each panel (§ Authentication and panel access) | covered | `Panel::new(AdminPolicy::view_panel)` (`h/panel.rs`) | none |
| S-PR-07 | Panel access grants no record or action access (§ Authentication and panel access) | covered | Policies per ability and per record (R1), each action's `authorize` (D26) | none |
| S-PR-08 | UI, API and agents may authenticate differently; API and agent access never need the browser UI (§ Authentication and panel access) | planned | Agents: personal access tokens and OAuth 2.1 (P54, D48). The API takes the same credentials | P59 T59.1 |
| S-PR-09 | Sign in and sign out (§ Authentication UI capabilities) | covered | `h/http/handlers/auth.rs`; polish in P14 T14.6 | none |
| S-PR-10 | Registration (§ Authentication UI capabilities) | planned | P51 T51.1 | none |
| S-PR-11 | Password reset (§ Authentication UI capabilities) | covered | P14 T14.1 (`h/http/handlers/password_resets.rs`) | none |
| S-PR-12 | Email verification, including a changed address (§ Authentication UI capabilities) | planned | P14 T14.2 done (`verification.rs`); a changed address is P51 T51.2 | none |
| S-PR-13 | Profile editing (§ Authentication UI capabilities) | covered | P14 T14.3, T14.4 | none |
| S-PR-14 | Multi-factor set-up, management and challenge (§ Authentication UI capabilities) | planned | P15 (TOTP, recovery and email codes, passkeys) | none |
| S-PR-15 | Applications customize or replace the auth UI (§ Authentication UI capabilities) | planned | P14 T14.7 (AUTH-02) | none |
| S-PR-16 | Optional tenancy; applications define tenants and access (§ Tenancy) | planned | P16 T16.2 (`HasTenants`, `IdentifyTenant`) | none |
| S-PR-17 | UI, API and agent interfaces establish the authorized tenant and keep its restrictions (§ Tenancy) | gap | UI: P16 T16.2–T16.5, fail-closed. Agents and API: none | P55 T55.8; P59 T59.3 |
| S-PR-18 | Shared, non-tenant data (§ Tenancy) | planned | P16 T16.3 (`without_tenant_scope`) | none |
| S-PR-19 | Tenant switching, registration and profile (§ Tenant UI capabilities) | planned | P16 T16.4 | none |
| S-PR-20 | No billing, invitations or role system required (§ Tenant UI capabilities) | planned | Optional billing hooks only (D44, P16 T16.8); invitations (P51 T51.6) | none |
| S-PR-21 | Applications choose the resources and values in panel-wide search (§ Panel-wide search) | planned | P12 T12.1 (`globally_searchable_attributes`) | none |
| S-PR-22 | Search results respect record access, field restrictions, tenant scope and parent context (§ Panel-wide search) | gap | Policy-checked results, field rule and tenancy: P12 T12.2 and its notes. Parent context for nested resources: none | P12's D55 note, with P50 T50.4 |
| S-PR-23 | Result titles, details and destinations are configurable (§ Panel-wide search) | planned | P12 T12.1 | none |
| S-PR-24 | API and agent exposure of search is configured independently (§ Panel-wide search) | gap | Agents: `search-records` over the resources a credential reaches (P55 T55.3). API: none | P59 T59.6 |
| S-PR-25 | Brand name, logo, colors and typography (§ Branding and appearance) | covered | `h/branding.rs` (`colors`, `font`, `mono_font`, logos), P23, P44 T44.5 | none |
| S-PR-26 | Light and dark appearance under the application's control (§ Branding and appearance) | covered | `without_dark_mode`, `force_dark_mode` (`h/branding.rs:163`), D30 | none |
| S-PR-27 | Custom styling (§ Branding and appearance) | covered | Host theming (P44 T44.5, `make:halogen-theme`) | none |
| S-PR-28 | Native model integration with no persistence plumbing (§ Resources) | covered | `#[halogen::resource]` and the S4 typed write path | none |
| S-PR-29 | Resources don't depend on one ORM (§ Resources; README § Relationship to Filament PHP) | gap | The macro binds a resource to a laravel-rust `Model`, and `Resource::scope` takes a `ModelQuery` (`h/resource.rs:429`). P49 T49.5's `TableSource` covers read-only tables | P62 |
| S-PR-30 | A model doesn't force every action onto its default persistence (§ Resources) | covered | Each action's own `handle` (D26); J: P22 T22.6's hooks | none |
| S-PR-31 | Panels expose different views and actions over the same models (§ Resources) | planned | P16 T16.6, P50 T50.6 (configured resources: "Archived posts") | none |
| S-PR-32 | Nested resources: lists limited to the parent's records, reads and actions in its context, creation associated with it, the parent granting nothing (§ Nested resources) | planned | P50 T50.4 (`parent = ..`, a record under the wrong parent is a 404) | none |
| S-PR-33 | Parent context holds in every interface; a missing parent never broadens access (§ Nested resources) | gap | UI: P50 T50.4. Agents and API: none | P55 T55.8; P59 T59.3; P50's D55 note |
| S-PR-34 | A relation manager or related page that targets a nested resource reuses its parent-scoped reads and actions (§ Relationship management and nested resources) | gap | Managers (P9) and nested resources (P50 T50.4) are planned apart | P50's D55 note on T50.2 and T50.4 |
| S-PR-35 | Create related, link, unlink, edit and delete are separate actions; unlinking never implies deleting (§ Relationship actions) | covered | P9 T9.1–T9.3: `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction`, each authorized on its own | none |
| S-PR-36 | Relationship-specific values are read and written (§ Relationship-specific data) | planned | P9 T9.5 (pivots, U29) | none |
| S-PR-37 | Relationship capabilities through configured API and agent interfaces (§ Relationship actions, § Relationship-specific data) | gap | No agent tool or API route links, unlinks or writes pivot values | P55 T55.8; P59 T59.4 |

### 3.3 Pages and navigation

| ID | Requirement (spec § section) | Status | Evidence | Decision |
|---|---|---|---|---|
| S-PN-01 | Panel-level custom pages with schema composition and page access (§ Panel-level custom pages) | covered | P34 T34.1 (`#[halogen::page]`, `h/page.rs`); The Forge's Settings and Calendar | none |
| S-PN-02 | Reads and actions on a page keep their own checks (§ Panel-level custom pages) | covered | Page actions authorized per run (J: `h/action/page.rs`); P34 T34.4 adds page tables | none |
| S-PN-03 | List, Create, View and Edit pages with usable defaults (§ Standard resource pages) | covered | P22 T22.2 (View); `h/http/handlers/resources.rs` | none |
| S-PN-04 | A subset of pages, with create, view or edit in dialogs (§ Standard resource pages) | planned | View in a modal (`ViewAction`); simple resources (P50 T50.5) | none |
| S-PN-05 | Schemas compose the header, title, action areas and footer (§ Whole-page composition and behavior) | planned | Header actions (J: P8 T8.7), header and footer widgets on pages (P34 T34.4), titles and headings (P50 T50.6) | none |
| S-PN-06 | Moving a control between areas doesn't reimplement its behavior (§ Whole-page composition and behavior) | covered | Actions are types placed anywhere (D26; J: T8.7, T8.8); sticky form actions (J: P42 T42.8) | none |
| S-PN-07 | Destinations are resource pages, custom pages and custom links; generated navigation is customizable (§ Panel navigation) | covered | `h/navigation.rs` (P23 T23.6); `navigation_using` (P50 T50.7) | none |
| S-PN-08 | Labels, icons, ordering, grouping and badges (§ Panel navigation) | covered | P23 | none |
| S-PN-09 | Items show conditionally; hiding never replaces page authorization (§ Panel navigation) | covered | `NavigationItem::visible`; pages authorize on their own | none |
| S-PN-10 | No required layout; navigation defines no API or agent capability (§ Panel navigation) | covered | Sidebar today, top navigation in P50 T50.7 | none |

### 3.4 Schemas and components

| ID | Requirement (spec § section) | Status | Evidence | Decision |
|---|---|---|---|---|
| S-SC-01 | One schema composes layouts, fields, entries, tables and actions (§ Schemas) | planned | Entries and actions in forms (J: P8 T8.8), page tables (P34 T34.4) | none |
| S-SC-02 | A table keeps its behavior as a schema component; an action's execution never depends on a schema (§ Schemas) | planned | P34 T34.4; D26 | none |
| S-SC-03 | Appearing in a schema doesn't mean contributing input (§ Schemas) | covered | Entries in forms; submission participation (P27 T27.2, T27.5) | none |
| S-SC-04 | Custom fields, layouts, columns, entries and widgets (§ Custom renderable components) | covered | D2; P34 T34.3's registry; `make:halogen-component` stubs (`h/console/stubs/component.*`); custom widgets (P11) | none |
| S-SC-05 | Custom components join the state, validation and interaction contracts (§ Custom renderable components) | covered | Custom fields bind to the form store and the server's rules; boot checks (D32) | none |
| S-SC-06 | Packaging through each language's ecosystem as plugins (§ Plugins) | covered | P18 T18.1: typed plugins as crates, checked at boot (D32) | none |
| S-SC-07 | Structured, not flat, data schemas for API and tool inputs and outputs (§ UI schemas and data schemas) | gap | Agents: JSON Schema 2020-12 from the typed builders (P55 T55.3). API: none | P59 T59.5 |
| S-SC-08 | Shared frontend data is serializable, typed from one source, and a renamed value fails a build or test (§ Shared frontend boundary) | covered | D1 (ts-rs, `schema.gen.ts`), D31 (the corpus and its N-1 gate), P18 T18.2 | none |
| S-SC-09 | State-driven behavior: dependent choices, conditional visibility and requiredness, calculated feedback (§ State-driven behavior) | covered | P7 T7.1–T7.5 (`options_from`, `required_when`, live fields and `after_state_updated`) | none |
| S-SC-10 | Group, Section, Fieldset, Grid or split, Tabs and Wizard (§ Layout component catalogue) | covered | `h/form/layouts/{group,section,fieldset,grid,tabs,wizard}.rs`; Flex in P29 T29.4 | none |
| S-SC-11 | Text, Icon, Image, List and Empty state content (§ Basic schema content catalogue) | planned | P29 T29.5 (the v1 audit's LAY-12 `EmptyState`, LAY-13 `Text`, `Icon`, `Image`, `UnorderedList`) | none |
| S-SC-12 | Callout (§ Basic schema content catalogue) | covered | `h/form/layouts/callout.rs` | none |
| S-SC-13 | Forms, tables and infolists work without a model, resource or panel (§ Forms, tables, and infolists) | planned | Schema pages' forms (P34 T34.1); `TableSource` (P49 T49.5); `FormRenderer` and `DataTable` for host pages (P34 T34.2) | none |
| S-SC-14 | UI validation stays with its components, which map into the action's input; names need not match (§ Forms, tables, and infolists) | covered | Typed `Input` with modal fields bound to it (D26); J: `FormAction<M>` | none |
| S-SC-15 | Initialization, display preparation apart from submission, and submission participation (§ Form initialization and submission) | covered | `default`, `format_state` and `dehydrate_state` (`h/form/field.rs`); virtual fields and `dehydrated_when_hidden` (P27 T27.2, T27.5) | none |
| S-SC-16 | A chosen part of a form saves alone without losing other edits (§ Independently saved form sections) | covered | J: `SaveSectionAction` (`h/action/builtin.rs:90`, P22 T22.7), under the page's policy and version check | none |
| S-SC-17 | Warnings before unsaved input is discarded (§ Unsaved-change warnings) | covered | `Panel::unsaved_changes_alerts()` (`h/panel.rs:590`, P23 T23.3); modals in P8 T8.9 | none |
| S-SC-18 | Relationship-aware forms: select related records, repeat related items, edit related details (§ Relationship-aware forms) | planned | Relationship selects (P28), `h/form/fields/repeater_relationship.rs`; has-one layouts (P32 T32.6) | none |
| S-SC-19 | Text, textarea, numeric, password, email, URL, checkbox, toggle, selects, radio, checkbox list, date, time, date-time (§ Basic form field catalogue) | covered | `h/form/fields/*` | none |
| S-SC-20 | Rich-text, Markdown and code editors (§ Richer form field catalogue) | planned | P31 T31.1–T31.2 done; `CodeEditor` in P6 T6.13 | none |
| S-SC-21 | File and image uploads (§ Richer form field catalogue) | covered | P30 T30.1–T30.3 | none |
| S-SC-22 | Tags, key-value, repeater, builder, color picker, toggle buttons (§ Richer form field catalogue) | covered | `h/form/fields/{tags_input,key_value,repeater,builder,color_picker,toggle_buttons}.rs` | none |
| S-SC-23 | Slider (§ Richer form field catalogue) | planned | P6 T6.13 | none |
| S-SC-24 | Text (numbers, money, dates, badges), icon and image columns (§ Table column catalogue) | covered | `h/table/columns/*` (R3, P24) | none |
| S-SC-25 | Color column (§ Table column catalogue) | planned | P48 T48.3 | none |
| S-SC-26 | Inline-editable columns under validation, authorization and rules (§ Table column catalogue) | planned | P26 T26.1 (version-guarded, `update` checked) | none |
| S-SC-27 | Custom columns (§ Table column catalogue) | covered | D2; `component.column.tsx.stub` | none |
| S-SC-28 | Users show, hide and reorder permitted columns (§ Table UI controls) | planned | Toggleable columns (P24 T24.3); the column manager (P42 T42.5) | none |
| S-SC-29 | Rows and cells open destinations or run actions (§ Table UI controls) | planned | Record URLs (P22 T22.3), row actions (J: P8 T8.12), cell URLs (P26 T26.3), `record_click` (P48 T48.4) | none |
| S-SC-30 | Responsive table presentation (§ Table UI controls) | planned | P48 T48.2 | none |
| S-SC-31 | Record reordering under authorization and scopes, with customizable saving (§ Record reordering) | planned | P26 T26.2 (a `reorder` policy method; hooks in its v1 audit note) | none |
| S-SC-32 | Text (with rich text and Markdown), icon, image, key-value, repeatable and custom entries (§ Infolist entry catalogue) | planned | `h/entries/*`; rendered Markdown and rich text in P33 T33.4 | none |
| S-SC-33 | Color and code entries (§ Infolist entry catalogue) | planned | P33 T33.4 | none |
| S-SC-34 | Stats overview, chart, table and custom widgets (§ Widgets, Types) | covered | `h/widgets/{stats,chart,table}.rs` (P11 T11.1–T11.4); stat extras in T11.7 | none |
| S-SC-35 | Line, bar, pie, doughnut, scatter, bubble, radar and polar area charts (§ Chart type catalogue) | planned | Line, bar, area, pie and doughnut today (`hs/components/widget.rs`); radar, polar area, scatter and bubble in P11 T11.6 (WID-04) | none |
| S-SC-36 | Widgets take supplied data or reuse reads, without a resource (§ Widgets, Shared capabilities) | covered | Typed aggregates over queries (P11 T11.2) | none |
| S-SC-37 | Widget inputs from pages, users or agents, validated on the server (§ Widgets, Shared capabilities) | gap | Pages and dashboards: P11 T11.3's filters. Agents: none in v1 (P56 under D53) | P56 T56.8 |
| S-SC-38 | Headings, formatting, loading, empty and error states, and accessible chart data (§ Widgets, Shared capabilities) | covered | P11 T11.1 (skeletons, failure isolation, a data-table alternative, empty states) | none |
| S-SC-39 | Widget navigation and actions, never granted by rendering (§ Widgets, Shared capabilities) | planned | `Stat::url` and table widget actions (P11 T11.7) | none |
| S-SC-40 | Widgets update live and keep their filters and input (§ Widgets, Shared capabilities) | covered | `.poll(..)` (P11 T11.1); broadcast-driven stats in P38 T38.7 | none |
| S-SC-41 | Tools render explicitly exposed widgets with permitted settings (§ Widgets, Shared capabilities) | gap | P56 after v1 (D53) | P56 T56.8 |

### 3.5 Reading data

| ID | Requirement (spec § section) | Status | Evidence | Decision |
|---|---|---|---|---|
| S-RD-01 | A default read and named reads (§ Introduction) | planned | The table's query and the View projection; list tabs (P25 T25.3); lenses as named reads (P49 T49.5) | none |
| S-RD-02 | A record in a collection may have another representation than alone (§ Introduction) | covered | D11: the table's projection and the View page's | none |
| S-RD-03 | A stale or invalid read identifier is rejected before any effect (§ Read identifiers) | covered | D24, P22 T22.4: a version token re-read under `lock_for_update` | none |
| S-RD-04 | An action may require a read identifier (§ Read identifiers) | gap | Record and bulk actions carry no version | P8 T8.14 |
| S-RD-05 | An agent refetches after a stale rejection instead of retrying with another identifier (§ Read identifiers) | planned | P55 T55.4: a stale `update-record` answers the current values to read again | P55 T55.8 states the rule for actions too |
| S-RD-06 | Every read enforces the resource's baseline access; lists scope at the data source (§ Record access) | covered | P22 T22.1's query hook in the generated scope; per-record checks on single reads (R1) | none |
| S-RD-07 | Every read and interface respects field-level restrictions (§ Field access and representation) | planned | UI: `visible_to` (`h/form/field.rs:889`) and projection (D11). Agents: D49, `without_fields` (P55 T55.2) | P59 T59.3 for the API |
| S-RD-08 | Each list defines its filters, sorting, grouping and pagination (§ List selection capabilities) | covered | Per table and per relation manager; grouping in P49 T49.1 | none |
| S-RD-09 | Interfaces infer or configure how list capabilities are exposed (§ List selection capabilities) | gap | Agents: the table's whitelisted filters and sorts (P55 T55.3). API: none | P59 T59.3 |
| S-RD-10 | Search as filtering, general and targeted (§ Filtering boundaries) | planned | Table search (P24 T24.4); per-column search (P49 T49.3) | none |
| S-RD-11 | Filters compound within the access boundary; a condition builder is a UI (§ Filtering boundaries) | covered | Filters apply over the scoped query (P25); the query builder (P49 T49.2) | none |
| S-RD-12 | A list decides which orderings callers may request, not only columns (§ Sorting and pagination order) | covered | Whitelisted `sort`, computed sorts (`sort_computed`), P49 T49.3 | none |
| S-RD-13 | A default ordering, and a consistent order when sort values tie (§ Sorting and pagination order) | covered | `Sort` appends the key to break ties (`hm/resource.rs:1627`); one NULL order per engine (D41, P45 T45.5) | P49's and P62's D55 notes keep it for `TableSource` and stores |
| S-RD-14 | Grouping is a shared read that UI, API and agents may expose (§ List grouping) | gap | UI: P49 T49.1. Agents and API: none | P49's D55 note; P55 T55.8; P59 T59.3 |
| S-RD-15 | Summaries over the list or per group, with a clear scope, under filters and access (§ List summaries) | gap | UI: P26 T26.3 (page and all-records scopes, group summaries). Agents and API: none | P26's D55 note; P55 T55.8; P59 T59.3 |
| S-RD-16 | Reads stay distinct from actions (§ List summaries) | covered | Reads are the list and record routes; actions run through `Action<R>` | none |

### 3.6 Actions and saving data

| ID | Requirement (spec § section) | Status | Evidence | Decision |
|---|---|---|---|---|
| S-AC-01 | Shared actions directly in a panel, with no resource, invocable from a page, the API or an agent (§ Panel-level shared actions) | gap | Page actions (J: `h/action/page.rs`) and record-less resource actions (J: P8 T8.7). Not exposed to agents or an API | P55 T55.8; P59 T59.6 |
| S-AC-02 | Action definitions and behavior reused between panels, each panel configuring exposure and presentation (§ Reuse between panels) | gap | Actions are types (D26) and panels become types (P16 T16.1), but nothing configures one action per panel | P16 T16.9 |
| S-AC-03 | Actions anywhere in a schema, UI-only ones included (§ Actions in schemas) | covered | `UrlAction` (D26), form actions and `ClientAction` (J: P8 T8.8) | none |
| S-AC-04 | Actions and similar controls share presentation configuration (§ Actions in schemas) | planned | P8 T8.11; `NotificationAction` shares the trigger methods (P13 T13.1) | none |
| S-AC-05 | Placing an action in a schema exposes it to no API or agent (§ Actions in schemas) | planned | D49: actions opt in one by one (`.action::<Publish>()`) | none |
| S-AC-06 | Confirmation (§ Action interaction) | covered | `requires_confirmation()` | none |
| S-AC-07 | Dialogs with input, read-only content or both (§ Action interaction) | planned | Modal forms (P8 T8.4); modal content (P8 T8.9) | none |
| S-AC-08 | Multi-step input (§ Action interaction) | covered | J: `steps([..])` (`h/action/definition.rs:264`) | none |
| S-AC-09 | Cancellation before execution (§ Action interaction) | covered | The modal's Cancel | none |
| S-AC-10 | Grouped controls (§ Action interaction) | covered | `ActionGroup` (`hs/action.rs`) | none |
| S-AC-11 | A typed input object for shared work (§ Shared behavior and interface responsibilities; README) | covered | D26: `type Input: Serialize + DeserializeOwned` | none |
| S-AC-12 | Standard actions need no input type per resource (§ Input objects, validation, and mapping) | covered | Built-in Create, Edit, Delete and Replicate over the form's data | none |
| S-AC-13 | Interfaces use their own names, representations and rules for the same input (§ Input objects, validation, and mapping) | planned | UI: the modal binds to `Input`. Agents: validated "as in its modal" (P55 T55.5) | P55 T55.8 adds per-interface input overrides |
| S-AC-14 | Errors attach to one input, several, a group, or the whole action (§ Errors and input mapping) | covered | A 422 lands on the modal's fields; `Fail(reason)` and danger results are general (J: P8 T8.10) | none |
| S-AC-15 | Caller-supplied changes obey server-side authorization and rules in every interface (§ Write access) | covered | Projection and reach (D11, R1); `fill_on_create` (J: P22 T22.6) | none |
| S-AC-16 | Shared execution returns data and an outcome, not presentation (§ Results and response mapping) | gap | `ActionResult` holds a toast, a redirect or a download (J: `h/action/mod.rs:255`) | P8 T8.14 |
| S-AC-17 | Inclusion selection (§ Bulk-action selection) | covered | `keys` (J: `h/http/handlers/bulk_action_runs.rs`) | none |
| S-AC-18 | Exclusion selection across a large paginated list, without enumerating included IDs (§ Bulk-action selection) | planned | `all: true` over the table's query exists (`bulk_action_runs.rs`); `{ all, except }` is P49 T49.4 (TBL-47); queued runs beyond the request (P39 T39.1) | P55 T55.8; P59 T59.4 for agents and the API |
| S-AC-19 | Selection mode and scope are clear; execution never broadens them (§ Bulk-action selection) | covered | The "select all N matching" banner (P4 T4.3); a selection over the cap runs on none (D12) | none |
| S-AC-20 | Partial success of single-record and multi-step actions (§ Partial success; README) | gap | `ActionResult` is success or danger | P8 T8.14 |
| S-AC-21 | Per-record bulk outcomes: succeeded, rejected, failed, not attempted (§ Partial success; README) | gap | J: `BulkOutcome` counts successes and failures and groups reasons (`h/action/bulk.rs:170`), with no record keys and no "not attempted" | P8 T8.14 |
| S-AC-22 | The action owns continuation and transaction scope, and results reflect what completed or rolled back (§ Execution and transaction policies) | covered | J: a transaction per record, `.atomic()` (`h/action/definition.rs:468`); T8.14 reports rolled-back records as not completed | none |
| S-AC-23 | Ongoing work: accepted versus completed, later status for authorized callers, the framework's queues (§ Ongoing work) | planned | P39 T39.1–T39.2, P17 T17.8 (import history), P55 T55.5 (MCP tasks) | none |
| S-AC-24 | Record duplication with controlled copying and the usual safeguards (§ Record duplication) | covered | J: `ReplicateAction` (`h/action/builtin.rs:49`, P8 T8.10) | none |
| S-AC-25 | Import and export with mapping, validation, access and selection scope (§ Import and export) | covered | P17 T17.1–T17.4; T17.5–T17.8 extend it | none |
| S-AC-26 | UI and agent calls need no HTTP API endpoint (§ Boundaries to preserve) | covered | P55's tools and the assistant call the handlers in the process (D47, D51) | none |
| S-AC-27 | Default, modified and replaced persistence per action: prepare, write, follow-up (§ Saving data) | gap | J: `mutate_before_create`, `mutate_before_save` and the before and after hooks (P22 T22.6). Nothing replaces the write itself | P62 T62.1 |

### 3.7 Notifications

| ID | Requirement (spec § section) | Status | Evidence | Decision |
|---|---|---|---|---|
| S-NT-01 | Shared content: title, body, status, icon, actions (§ Shared content) | covered | `h/notification.rs` (P13 T13.1) | none |
| S-NT-02 | Displaying and storing are separate choices (§ Shared content) | covered | `send()` flashes; the database channel stores (`h/database_notifications`) | none |
| S-NT-03 | Dismissal, display duration, persistence until dismissed (§ Lifecycle and access) | covered | `duration`, `persistent` (`h/notification.rs:71,78`) | none |
| S-NT-04 | A recipient list, unread count, read and unread marks, mark all read (§ Lifecycle and access) | covered | P13 T13.3–T13.4; `mark_as_unread` (`h/notification/action.rs:66`) | none |
| S-NT-05 | Recipient access; links and actions check current permissions (§ Lifecycle and access) | covered | Notification actions are links to authorized destinations (D26) | none |
| S-NT-06 | Flash feedback across a redirect (§ Delivery capabilities) | covered | `inertia::flash("toast", ..)` | none |
| S-NT-07 | Background delivery without a request (§ Delivery capabilities) | covered | Database notifications from jobs (the demo's import report) | none |
| S-NT-08 | Configured live updates of the list and count (§ Delivery capabilities) | covered | Polling (`database_notifications_polling_interval`); broadcasts in P38 T38.1 | none |
| S-NT-09 | Stored notifications survive the recipient's absence (§ Delivery capabilities) | covered | The database store | none |

### 3.8 Collaboration and agents

| ID | Requirement (spec § section) | Status | Evidence | Decision |
|---|---|---|---|---|
| S-CA-01 | Live tables, forms, stats and badges keep filters and unsaved input (§ Included initially, Live data) | gap | Tables: P38 T38.1. Forms: only T38.3's banner. Stats: polling. Badges: none | P38 T38.7 |
| S-CA-02 | Participant presence (§ Presence and field focus) | planned | P38 T38.3 | none |
| S-CA-03 | Field-focus indicators, informational, never sharing unsaved values (§ Presence and field focus) | gap | None | P38 T38.7 |
| S-CA-04 | Concurrent-edit safety: stale saves refused, the draft kept, the conflict shown (§ Included initially) | covered | D24, P22 T22.4's per-field merge; D40's guarded undo | none |
| S-CA-05 | Live updates keep unsaved edits, input typed during a pending refresh included (§ Live-editing guarantees) | gap | Forms don't update live | P38 T38.7 |
| S-CA-06 | Untouched values update safely beside local edits (§ Live-editing guarantees) | gap | None; T38.3 only opens the merge dialog | P38 T38.7 |
| S-CA-07 | Save-time protection holds when change notifications are missed (§ Live-editing guarantees) | covered | D24 checks at the save, apart from any broadcast | none |
| S-CA-08 | Optional collaborative rich text, whose sync never publishes (§ Collaborative rich-text editing) | gap | None | P61 |
| S-CA-09 | Page discussions in an application-defined context: read, post, reply, mention (§ Page discussions) | gap | None (the editor's mentions in P31 T31.4 are content, not conversations) | P60 |
| S-CA-10 | Mentions and notifications grant no access and disclose nothing the recipient can't see (§ Page discussions) | gap | None | P60 T60.3 |
| S-CA-11 | Context-aware agent chat, permitted page interaction, UI in the conversation (§ Included initially, Agent interaction) | gap | P56 T56.4–T56.5 after v1 (D53) | D56; P56 T56.4, T56.5, T56.7, T56.8 |
| S-CA-12 | Conversation storage (§ Included initially, Agent interaction) | planned | P56 T56.4's host-generated conversations | Back in v1 with T56.4 (D56) |
| S-CA-13 | Transient suggestions, previews and confirmation before applying (§ Included initially, Suggested edits) | gap | None | P56 T56.9 |
| S-CA-14 | An agent starts a long-running application action and reports its acceptance and outcome (§ Included initially, Background application actions) | planned | MCP tasks over P39's queued actions (P55 T55.5) | The chat reports them (P56 T56.4) |
| S-CA-15 | MCP with authorized context and explicitly exposed actions (§ Included initially, MCP) | planned | P54, P55 (D47–D49), after v1 under D53 | Back in v1 (D56) |
| S-CA-16 | A built-in, configurable panel agent, not only hooks (§ Built-in panel agent experience) | gap | P56 after v1 (D53) | D56; P56 T56.4, T56.5 |
| S-CA-17 | The task continues across pages without changing its targets or permissions (§ Built-in panel agent experience) | gap | None | P56 T56.7 |
| S-CA-18 | Clear user control over the shared page, record, selection and unsaved input (§ Built-in panel agent experience; § Context and authority) | gap | None | P56 T56.7 |
| S-CA-19 | Applications customize or replace the experience (§ Built-in panel agent experience) | gap | None | P56 T56.5 |
| S-CA-20 | Agents get only permitted context and exposed reads and actions, with no browser control (§ Context and authority) | planned | D49, D51: the tools alone, under the policies and AI access | P56 T56.7 makes the context explicit |
| S-CA-21 | Agents act for the requesting user, never borrowing participants' permissions, authorized at execution (§ Context and authority) | planned | D48 ("AI clients sign in as the user"), D51 (the assistant as the logged-in user) | P56 T56.10 for discussions |
| S-CA-22 | Results posted to a discussion respect its audience's access (§ Context and authority) | gap | None | P56 T56.10 |
| S-CA-23 | Users review, adjust and apply suggestions to a draft; unrelated and newer input is kept; applying is not saving (§ Human–agent handoff) | gap | None | P56 T56.9 |
| S-CA-24 | Applications choose which agent actions need confirmation (§ Human confirmation) | planned | P55 T55.5: deletes, `requires_confirmation()`, `.destructive()` | none |
| S-CA-25 | A confirmation names the action, targets and inputs, and isn't blanket (§ Human confirmation) | planned | P55 T55.5: a message naming the change, and a `requestState` bound to the user, the tool and its arguments | The chat confirms likewise (P56 T56.4) |
| S-CA-26 | A materially changed proposal needs a new confirmation (§ Human confirmation) | planned | P55 T55.5: only a retry with the same arguments runs | none |
| S-CA-27 | Confirmation overrides no permission, rule or stale-context check (§ Human confirmation) | planned | P55 T55.5 re-authorizes at the run; D24 | P55 T55.8 adds the stale-version case |
| S-CA-28 | People mention the agent or pick it with a visible control; the mode is clear before sending; only permitted messages are shared; participation grants no authority (§ Participation in discussions) | gap | None | P56 T56.10 |
| S-CA-29 | A tool renders a configured table with supported filters and sorting, whose data the application fetches (§ UI within conversations) | gap | P56 T56.1, T56.3 after v1 | P56 T56.8 |
| S-CA-30 | A rendering tool shows agent-processed data, with no live link to its source (§ UI within conversations; § Interaction after rendering) | gap | None | P56 T56.8 |
| S-CA-31 | Widgets, such as a chart with filters, render too (§ UI within conversations) | gap | None | P56 T56.8 |
| S-CA-32 | Applications control which views and component types render and what they accept; no arbitrary query or code (§ UI within conversations) | planned | D50's closed catalog | P56 T56.8 brings the part v1 needs |
| S-CA-33 | Applications expose custom components; agent-designed layouts aren't required (§ UI within conversations) | gap | None in v1 | P56 T56.8 |
| S-CA-34 | Rendering stays interface-owned; reads and actions return no UI instructions (§ UI within conversations) | covered | D47, D51: tools return `structuredContent`; the chat renders it | none |
| S-CA-35 | Rendered application-backed views page, sort and filter without another model turn, under access rules (§ Interaction after rendering) | gap | None in v1 | P56 T56.8 |

## 4. Summary

| Status | Rows |
|---|---|
| covered | 83 |
| planned | 56 |
| gap | 49 |
| **total** | **188** |

The gaps fall in eleven areas, each now owned:

| Area | Rows | Owner |
|---|---|---|
| An HTTP API interface and API-only panels | S-IX-02–S-IX-04, S-PR-01–S-PR-03, S-PR-24, S-SC-07, S-RD-09 | P59 (new) |
| Agent and API reach for tenancy, nesting, relationships, grouping, summaries, selection and panel actions | S-PR-17, S-PR-33, S-PR-37, S-RD-14, S-RD-15, S-AC-01 | P55 T55.8, P59 T59.3–T59.6 |
| Action outcomes, partial success and read identifiers | S-RD-04, S-AC-16, S-AC-20, S-AC-21 | P8 T8.14 |
| Reuse between panels | S-AC-02 | P16 T16.9 |
| Locale-aware formatting and right-to-left layouts | S-IX-12, S-IX-13 | P35 T35.6, T35.7 |
| Live forms, stats and badges, and field focus | S-CA-01, S-CA-03, S-CA-05, S-CA-06 | P38 T38.7 |
| Page discussions | S-CA-09, S-CA-10 | P60 (new) |
| Collaborative rich text | S-CA-08 | P61 (new) |
| Resources beyond one ORM, and replacing a write | S-PR-29, S-AC-27 | P62 (new) |
| The in-panel agent: chat, context, views, suggested edits, discussions | S-SC-37, S-SC-41, S-CA-11, S-CA-13, S-CA-16–S-CA-19, S-CA-22, S-CA-23, S-CA-28–S-CA-31, S-CA-33, S-CA-35 | P56 T56.4, T56.5, T56.7–T56.11 (D56) |
| Scope notes on planned tasks | S-PR-22, S-PR-34, S-RD-14, S-RD-15 | P12, P26, P49 and P50's D55 notes |

Three of the maintainer's known gaps were already met: an independently saved form section (`SaveSectionAction` on wave J's branch), a stable default order with the key as tiebreaker (on `main`), and the basic schema content (planned in P29 T29.5, with `Callout` built). Exclusion-mode selection, all eight charts, list grouping and summaries in the UI, and money's locale in columns were planned; the review adds only their agent and API reach, and the panel-wide formatting locale.

## 5. Where Halogen goes further, and what the specification leaves out

**Ahead of the specification's initial scope:**
- **History:** the specification defers "history and safe rollback" to a later version (future-scope § Approved features for later versions). Halogen's activity log (P53) records who did what to which record from the write events (D25), with a timeline and diffs on View pages, in v1; undo through inverse patches (D40, P37) restores through a proposed change, guarded by stale-write protection, as the specification wants of a later rollback.
- **Soft deletes:** the specification lists "soft-delete integration" as an idea under consideration. Halogen ships restore, force-delete and undo in v1 (P37, D19).
- **Typed contract from one source:** the specification asks that a renamed shared value be caught "by a build or test" (§ Shared frontend boundary). Halogen generates the TypeScript types from the Rust schema (D1) and gates every change on a versioned corpus (D31), and its builders take typed columns, relations and actions, so most misuse fails `cargo check` (D7, D21, D26).
- **Stale-write protection on by default:** the specification requires protection against stale saves (S-CA-04). Halogen has it on every edit by default, with a per-field merge (D24), where Filament keeps the last write.
- **Typed actions:** the specification makes typed action inputs a "deliberate choice beyond copying familiar APIs" (README). Halogen's actions are types with a typed `Input` already (D26), named on the wire by their type.
- **Agent access standards:** where the specification leaves authentication implementation-owned, Halogen's planned agent interface follows MCP 2026-07-28, OAuth 2.1 as MCP profiles it and enterprise-managed authorization (D47, D48), with server-side confirmation bound to the exact arguments (P55 T55.5).

**Not requirements here:** resources without persistent records (deferred, § Resources), standalone exposure of a nested resource, long-running agent workflows, collaboration proposals and approval rounds, autonomous agent work, editing locks, advanced conflict resolution, expanded conversations, work management and component contracts (future-scope). Halogen's backlog already holds record locks and approval-gated actions (`roadmap/research/rust-first-differentiators-2026-12-02.md`, its backlog).

## 6. Design positions

The specification is a capability contract, and Halogen meets it the Rust-first way (D6, D23):
- **Interfaces as typed opt-ins.** Exposure to agents (`McpAccess`, D49) and to the API (`ApiAccess`, P59) is declared per resource and per action type, so no capability crosses interfaces by accident (S-PR-03). The MCP default stays read-by-default under the policies (D49); the API is opt-in for reads as well, since a JSON route has no consent screen.
- **One execution path.** The UI, the MCP tools, the assistant and the API run the same handlers, policies, projection, transactions, write events and log; each interface adds only its input mapping and its response (§ Shared behavior and interface responsibilities).
- **HTTP's own read identifiers.** The API carries D24's version token as an `ETag`, and writes take `If-Match`, answering `412 Precondition Failed` when stale: the standard form of § Read identifiers.
- **Draft, not proposal.** Suggested edits apply to the open form's draft and never save (P56 T56.9), and collaborative text syncs a draft that saves through the normal update (P61), so neither needs a stored proposal, as the specification says.

## 7. Open and unverified

- **Collaborative rich text's transport** (P61 T61.1): Yjs 13.6.33 with TipTap's `@tiptap/extension-collaboration` 3.35.1 in the browser, and `yrs` 0.28.2 (the Rust port of Yjs) on the server, are the candidates. Whether updates travel as Reverb client events on the presence channel (Reverb implements the Pusher protocol and its client events, `LR/docs/websockets.md`) or through an HTTP sync route, within the message-size and rate limits of managed Reverb, is unverified, and T61.1 measures before the build.
- **An OpenAPI 3.1 document for the API** (P59 T59.5): utoipa 6.0.0 targets OpenAPI 3.1 and oas3 0.22.0 models it; which one carries the schemars-generated JSON Schemas of P55 T55.3 without a second derive is decided when the task starts.
- **A discussion's audience** (P56 T56.10): what "respect its audience's access" means when the audience is everyone who may read a record's discussion; T56.10 proposes an audience rule on the discussion's context, checked for every read the agent makes there.
- **Agent-only and API-only panels in the demo:** The Forge has no honest place for a panel without pages (P59 T59.1); crate tests cover it.
