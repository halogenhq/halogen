# Halogen roadmap

Status legend: `todo` · `in progress` · `review` · `done` · `blocked`

**Release gate (D8, D16):**
- Nothing is published to crates.io or npm until every phase below is complete and verified.
- **v1 is complete, not a minimum.** On 2026-12-04 the maintainer decided that v1 ships complete and production ready: every former 1.x phase is in v1, with full Filament 6.x parity (5.x where 6.x changed), what Nova, React-Admin and Refine do better, a design system of Halogen's own, and Postgres, MySQL and SQLite as production targets, in English only. No hacks, workarounds or quick wins. So the gate now follows M5, M6 and M7.
- The repository stays private until launch, and all work lands through pull requests. The local `v0.1.0` tag marks milestone M1 and is not a release.

Three research documents shape the roadmap:
- The parity research against the latest Filament (5.x stable, 6.x in development) and the wider ecosystem is in [`docs/research/filament-parity-2026-12-02.md`](../research/filament-parity-2026-12-02.md). It defined the first must-v1 set, the redo phases (R1–R4), the phases P22–P38, and the scope additions for P6–P21.
- The Rust-first research (D23) is in [`docs/research/rust-first-differentiators-2026-12-02.md`](../research/rust-first-differentiators-2026-12-02.md). It amends the parity set with what Halogen's stack does better: the S5 typed-relations spike, stale-write protection and typed write events (P22), typed actions (P8), typed plugins and a schema corpus (P18), and the phases P39–P42. Decisions D24–D35 record it.
- The v1 audit is in [`docs/research/v1-audit-2026-12-04.md`](../research/v1-audit-2026-12-04.md). Nine audits of parity, UI/UX, DX and production found 428 gaps. Each is a task in the phase that owns it (reopening done phases where needed) or in one of the new phases P44–P52, and its section 8 lists the product decisions still open.

Specs not yet written (P20, P21) must include their additions from section 5 of the parity research, and land their demo usage where P43's coverage map places it. P13 and P14 run before P43, which moves their demo usage there.

## Milestones

| Milestone | Scope | Phases | Status |
|---|---|---|---|
| **M1** | Typed schema, builders, `#[halogen::resource]`, core fields, table, generator, installer, docs | P0–P5 | done (2026-12-02) |
| **M2** | Redo: security defaults, schema contract, Filament 6.x vocabulary, controlled form state, typed-relations spike | R1–R4, S5, plus merging P6/P7/P10 | done (2026-12-02) |
| **M3** | Parity core: resource scoping and View page, fields, layouts, actions, relation managers, table breadth, files, rich text, repeaters, infolists, custom pages, i18n and a11y, navigation | P6–P10, P22–P25, P27–P35 | done (2026-12-03); the v1 audit reopens these phases for its additions in M5 and M6 |
| **M4** | Platform: widgets, notifications, auth pages, the reference demo app, import/export, hardening, plugin API and the schema corpus | P11, P13, P14, P43, P17, P18, P36 | done (2026-12-04); P19 moves to M7 |
| **M5** | Production foundations: the design directions, multiple databases, security and reliability, request efficiency, a shell that holds at every width, type coverage and diagnostics, the benchmark and operability | P44 (T44.1–T44.2), P45, P46, P47, P52, P23 (T23.4–T23.7), P38 (T38.2, T38.4), P41, P43 (T43.9) | todo |
| **M6** | Complete v1: the design system, the reopened parity phases, the former 1.x phases and the new parity phases | P44 (T44.3–T44.6), P6–P11, P12–P17, P18 (T18.4–T18.5), P20, P22, P24–P35, P37, P38 (T38.1, T38.3), P39, P40, P42, P48–P51 | todo |
| **M7** | Release candidate: the demo's full coverage, the docs, the schema v1 re-freeze | P43 (T43.10), P19, P18 (T18.6) | todo |
| **Launch** | Publish after the gate | P21 | todo |

**Why the gate moved.** Until 2026-12-04 the gate followed M4, and P12, P15, P16, P20, P26 and P37–P42 were should-v1 work for 1.x minors. The maintainer's decision of 2026-12-04 made v1 complete and production ready, so those phases, the v1 audit's additions to done phases and the new phases P44–P52 all come before the gate. Schema v1 stays open until then: phases after P18 extend the v1 corpus, and T18.6 freezes it again at the gate.

## Order

```
R0  merge P6/P7/P10 with the condition-resolution fixes (done)
R1 security defaults ─▶ R5 clean-tree sweep ─▶ R2 schema contract ─┬─▶ R3 table and testing vocabulary
                                                                   ├─▶ R4 form state and P6 vocabulary
                                                                   └─▶ S5 typed-relations spike (decides D21)
B   P22 resource scoping, View page, stale writes, write events ‖ P35 i18n and a11y ‖ P6 rest
C   P8 typed actions ‖ P24 table columns ‖ P27 field behaviour ‖ P7 T7.3
D   P9 relation managers ‖ P25 filters and pagination ‖ P28 relationship inputs ‖ P29 layouts
E   P30 file upload ‖ P33 infolists ‖ P23 navigation and shell ‖ P10 additions
F   P31 rich text ‖ P32 repeater and builder ‖ P34 custom pages and extensions
M4  P11 widgets ‖ P13 notifications ‖ P14 auth pages ─▶ P43 reference demo app
    ─▶ P17 import/export ‖ P36 hardening
    ─▶ P18 plugin API, schema freeze ─▶ P19 docs and agent skill
    ══ gate ══ ─▶ P21 launch
1.x P38 realtime ‖ P42 SPA UX ─▶ P40 search and counts ‖ P26 inline editing ─▶ P39 durable work ‖ P20 eject
    ─▶ P41 operability ‖ P12 global search ‖ P15 MFA ‖ P37 soft deletes ─▶ P16 panels and tenancy
```

Phases in one row own disjoint files and run together in one workflow call.

**Scheduling notes:**
- `crates/halogen-macros/src/resource.rs` is shared by P22, P24, P25 and P28, so those run in different rows. In 1.x, P38, P39, P40 and P41 also touch it, each from a different row; P26 shares P40's row, and P12 and P37 share P41's, so give that file to one lane in those runs.
- In P41's row, P12 and P15 both add to `crates/halogen/src/panel.rs` (options and reserved slugs), `crates/halogen/src/routes.rs` (a route group each), `handle_inertia_requests.rs`, `en.json` and `packages/react/package.json`; give each of those files to one lane.
- P16 runs alone after that row: T16.1 makes every handler and middleware generic over the panel type, and T16.2 moves the logged-in routes, P12's and P15's included, under the tenant. T16.1 lands before the other P16 tasks.
- S5 runs alongside R3 and R4, because it touches only `docs/spike/**`. It must finish before wave C, where P24 is the first relation-typed consumer.
- P22 is the longest phase on the critical path (11.5 d). If wave B is too large for one run, run T22.1–T22.3 in one call and T22.4–T22.5 in a second, still before wave C.
- In M4, P13 and P14 both add to `crates/halogen/src/panel.rs` (a builder each), `crates/halogen/src/routes.rs` (a route group each), `crates/halogen/resources/lang/en.json` (`notifications.*` and `auth.*`) and the demo's `src/admin/mod.rs`. Their specs scope each file to its part; give each of those files to one lane in that run.
- P17's streamed export (T17.1) doesn't need P13 or P30, so it can move up to wave E if lanes are free. The queued path keeps its M4 slot.
- P43 rewrites `examples/demo/**`, so it runs alone in its row: after P11, P13 and P14, whose demo usage it moves into its domain, and before every phase that lands a feature in the demo.
- **Contract freeze:** P18 can't start until stale-write protection (T22.4), write events (T22.5), typed actions (P8), S5 with the relation-typed overloads, typed row projection (R2.4) and the reserved schema keys (R2.1) are merged, because they fix wire keys or API shapes.

**Must-v1 set:** every phase in the table below except P21, the launch itself. Under the 2026-12-04 decision nothing slips to a later release: the earlier list of differentiators that could move to should-v1 is withdrawn, and a gap found later becomes a task in the phase that owns it.

## Phases

| ID | Phase | Milestone | Depends on | Status |
|---|---|---|---|---|
| [P0](phases/p0-foundation.md) | Foundation: demo app, CI, S4 typed-write spike, decisions | M1 | none | done |
| [P1](phases/p1-schema-builders.md) | Schema crate, TS generation, builder core | M1 | P0 | done |
| [P2](phases/p2-resource-macro.md) | `#[halogen::resource]` and builder validation | M1 | P1 | done |
| [P3](phases/p3-core-fields.md) | Core field types | M1 | P2 | done |
| [P4](phases/p4-table.md) | Table: columns, filters, bulk delete, pagination, code splitting | M1 | P2 | done |
| [P5](phases/p5-release.md) | Generator, installer, docs, release preparation | M1 | P3, P4 | done |
| [R1](phases/r1-security-defaults.md) | Security defaults: payload projection, authorized options, per-record abilities, history encryption, fail-closed install | M2 | R0 | done |
| [R2](phases/r2-schema-contract.md) | Schema contract: navigation, typed icons, 6.x action keys, notifications, `once` schema props, reserved keys, cache tags, typed row projection | M2 | R5 | done |
| [R3](phases/r3-table-and-testing-vocabulary.md) | `TextColumn::badge`/dates, `IconColumn::boolean`, Filament test assertion names | M2 | R2 | done |
| [R4](phases/r4-form-state-and-vocabulary.md) | Controlled form store, `TextInput` on numeric columns, `TextEntry`, page defaults | M2 | R2 | done |
| [R5](phases/r5-clean-tree-sweep.md) | Clean-tree sweep: dead, redundant, incorrect or superseded code, deps and docs (D36) | M2 | R1 | done |
| [S5](phases/s5-typed-relations-spike.md) | Typed relations spike: decides the relationship form (D21) | M2 | R2 | done |
| [P6](phases/p6-more-fields.md) | Remaining fields and layout | M3, M6 | P5, R4 | todo |
| [P7](phases/p7-reactivity.md) | Field conditions, dependent options | M3, M6 | P5, R4 (T7.3) | todo |
| [P8](phases/p8-actions.md) | Typed actions, modals, bulk actions, built-in actions | M3, M6 | P7, R2, P22 | todo |
| [P9](phases/p9-relation-managers.md) | Relation managers, attach/detach | M3, M6 | P8, P22 | todo |
| [P10](phases/p10-test-helpers.md) | Test helpers | M3, M6 | P5, R3 | todo |
| [P22](phases/p22-resource-scoping-and-view-page.md) | Query scope, View page, transactions and hooks, table defaults, stale-write protection, write events | M3, M6 | R1, R2, R4 | todo |
| [P23](phases/p23-navigation-and-panel-shell.md) | Navigation groups and badges, branding, shell behaviour | M3, M5 | R2, R4 | todo |
| [P24](phases/p24-table-columns-and-search.md) | Table columns and search | M3, M6 | R3, P22, S5 | todo |
| [P25](phases/p25-table-filters-and-pagination.md) | Table filters, pagination and list states | M3, M6 | R3 | todo |
| [P27](phases/p27-field-behaviour-and-authorization.md) | Field behaviour, field authorization and validation | M3, M6 | R4 | todo |
| [P28](phases/p28-relationship-and-choice-inputs.md) | Relationship and choice inputs | M3, M6 | R4, P22 | todo |
| [P29](phases/p29-tabs-wizard-and-groups.md) | Tabs, Wizard over Precognition, Fieldset, Group | M3, M6 | R4, P27 | todo |
| [P30](phases/p30-file-upload.md) | FileUpload | M3, M6 | R4, P22 | todo |
| [P31](phases/p31-rich-and-markdown-editors.md) | RichEditor and MarkdownEditor | M3, M6 | R4 | todo |
| [P32](phases/p32-repeater-and-builder.md) | Repeater and Builder | M3, M6 | R4, P22, S5 | todo |
| [P33](phases/p33-infolists.md) | Infolists and View entries | M3, M6 | P22, R4 | todo |
| [P34](phases/p34-custom-pages-and-extensions.md) | Custom pages and host React extensions | M3, M6 | R2, R4 | todo |
| [P35](phases/p35-localization-and-accessibility.md) | Localization and accessibility | M3, M6 | R2 | todo |
| [P11](phases/p11-dashboard-widgets.md) | Dashboard widgets with typed aggregates | M4, M6 | M3 | todo |
| [P13](phases/p13-database-notifications.md) | Database notifications | M4, M6 | M3 | todo |
| [P14](phases/p14-auth-pages.md) | Auth pages: password reset, email verification, profile | M4, M6 | M3 | todo |
| [P43](phases/p43-reference-demo-app.md) | Reference demo app: one coherent domain that uses every feature, squashed migrations, a deterministic seed for E2E, tests by domain area | M4, M5, M7 | M3, P11, P13, P14 | todo |
| [P17](phases/p17-import-export.md) | Import/export: streamed CSV export by default; queued XLSX export and import over batches | M4, M6 | P22, P24 (T17.1); P13, P30 (T17.2–T17.3) | todo |
| [P36](phases/p36-release-hardening.md) | Release hardening: docs, CI gates, frontend tests, generators, strict CSP, boot validation | M4 | M3 | done |
| [P18](phases/p18-plugin-api-and-schema-freeze.md) | Typed plugin API, schema corpus and v1 freeze | M4, M6, M7 | P34, P35, P36 | todo |
| [P12](phases/p12-global-search.md) | Global search: typed searchable columns, policy-checked results, in the command palette | M6 | P22, P24, P8, P42 | todo |
| [P15](phases/p15-multi-factor-authentication.md) | Multi-factor authentication: TOTP, recovery codes, email codes, a challenge for every session | M6 | P14, P34, P27, P35 | todo |
| [P16](phases/p16-multiple-panels-and-tenancy.md) | Multiple panels as types; tenancy with fail-closed ownership | M6 | P22, P23, P34, P27, P11, P14; after P12 and P15 | todo |
| P20 | shadcn eject registry | M6 | P34 | todo |
| [P26](phases/p26-inline-editing-and-reordering.md) | Inline-editable columns, reordering, summaries | M6 | P24, P8, P22 | todo |
| [P37](phases/p37-soft-deletes.md) | Soft deletes | M6 | P22 | todo |
| [P38](phases/p38-realtime-and-performance.md) | Realtime, collaboration and performance evidence | M5, M6 | P25, P13, P22 | todo |
| [P39](phases/p39-durable-background-work.md) | Durable background work: queued actions, workflow imports | M6 | P8, P13, P17 | todo |
| [P40](phases/p40-large-table-search-and-counts.md) | Large-table search and counts | M6 | P24, P25, P22 | todo |
| [P41](phases/p41-operability-and-developer-kit.md) | Operability and developer kit: doctor, spans, snapshots, smoke tests | M5 | P36, P18 | todo |
| [P42](phases/p42-spa-speed-and-power-user-ux.md) | SPA speed and power-user UX: drafts, instant create, key bindings, command palette, column manager | M6 | R4, P22, P23, P8, P24, P35 | todo |
| [P44](phases/p44-design-system.md) | Design system: three directions for the maintainer to choose, then tokens, components and host theming | M5, M6 | P23, P35; the maintainer's choice (T44.2) | todo |
| [P45](phases/p45-multiple-databases.md) | Multiple databases: MySQL and SQLite as first-class targets, the full suite and E2E on every engine | M5 | P43, P36, P22 | todo |
| [P46](phases/p46-production-security-and-reliability.md) | Production security and reliability: input caps, edge throttles and authorization, private files, security events, versioned assets, strict CSP | M5 | P17, P30, P14, P36, P18 | todo |
| [P47](phases/p47-request-efficiency.md) | Request efficiency: lazy props, lean queries, keyset exports, a static icon set | M5 | P22, P25, P11, P13 | todo |
| [P48](phases/p48-table-layouts-and-presentation.md) | Table layouts and presentation: sticky chrome, pinned columns, cards on phones, Split and Stack, column options | M6 | P23, P24, P44, P8 | todo |
| [P49](phases/p49-table-query-power-and-custom-data.md) | Table query power and custom data: grouping, query builder, custom and deferred filters, per-column search, multi-sort, `TableSource`, lenses | M6 | P25, P48, P8 | todo |
| [P50](phases/p50-resource-structure-and-navigation.md) | Resource structure and navigation: sub-navigation, relation pages, clusters, nested, simple and configurable resources, record pages | M6 | P8, P9, P22, P23, P34 | todo |
| [P51](phases/p51-accounts.md) | Accounts: registration, email change verification, step-up confirmation, social login, impersonation, guest panels | M6 | P14, P15, P34, P27 | todo |
| [P52](phases/p52-type-coverage-and-diagnostics.md) | Type coverage, diagnostics and API ergonomics: every column type, typed rules and relations, boot checks, diagnostics | M5 | P2, P22, P10 | todo |
| [P19](phases/p19-docs-and-agent-skill.md) | Docs and bundled agent skill | M7 | P18; runs after the last M6 phase | todo |
| P21 | Launch | Launch | gate | todo |

## Backlog

What the demo needs that Halogen can't do yet, and that no phase owns. A gap that an existing phase owns goes into that phase's spec as a task instead. Each row names the place in the demo, so the phase that takes it lands it there. A phase that takes a row moves it into its spec and deletes it here. A gap in laravel-rust also gets an upstream ask below.

| Gap | Place in the demo | Found in |
|---|---|---|
| A `FileUpload` on a schema page, which stores its file through the page rather than a resource: `Page::new` refuses one today (`crates/halogen/src/page.rs`) | The profile's `avatar` (`src/admin/profile.rs`), which staff change themselves; until then an editor sets it on the Staff form | P43 T43.2 |
| A dashboard filter that offers a relationship or `options_from` select: `RegisteredDashboard::new` panics on one today, as its options need a resource's routes to serve them (`crates/halogen/src/dashboard.rs`) | The dashboard's Category filter beside From and To, which the activity chart and the latest posts' table would read (`src/admin/dashboard.rs`) | P43 T43.6 |
| A save's toast that a resource's write hook sets, as Filament's `Notification::make()->send()` in a page hook: the built-in "Created."/"Saved." flash overwrites any flash that `after_create` or `after_save` writes | The subscribers' `after_create`, to say "Confirmation email sent" beside the double opt-in mail it queues (`src/admin/resources/subscribers.rs`) | P43 T43.6 |
| A strict `style-src-elem 'self' 'nonce-…'` in the panel's CSP: sonner 2.0.8 injects its stylesheet with no nonce (`__insertCSS`), so it needs bundling into `app.css`, and shadcn's chart `<style>` and TipTap's `injectNonce` need the nonce. `style-src-attr` keeps `'unsafe-inline'`. The measurement is in P36's T36.3 notes | Every page of the demo's panel: the toasts after each save, the dashboard's and the lists' charts, and the post's rich editor | P36 T36.3 |
| A reset link that a page action sends: `InviteStaff` can't reach `Passwords<U>`, which laravel-rust builds only as a request extractor (U20), so its invitation links to the panel's forgot-password page instead | `InviteStaff` on Settings, whose invitation should open the reset page with the invitee's own token (`src/admin/pages/settings.rs`) | P43 T43.6 |
| The boot's renderer check for the host's own custom components, as a plugin's: the host's `asset_module(url)` keeps an empty manifest, so a custom field, column, entry, widget or page of the host whose module registers no renderer boots and shows an unknown component. Checking it makes a manifest mandatory for every host's module | The demo's `public/build/halogen-extensions.js`, which would list `MapPicker`, `LocationColumn`, `LocationEntry` and `NextMeetup`, and the `Calendar` page (`src/admin/mod.rs`) | P18 T18.1 |
| Dashboard widgets in the schema corpus: the stats overview, the chart and the table widget, which the Dashboard page renders rather than `FormRenderer`, `DataTable` or the entries, need a fourth page kind in `crates/halogen/tests/corpus.rs` and `corpus.test.tsx` | The dashboard's widgets (`src/admin/dashboard.rs`), whose renderers the corpus doesn't guard yet | P18 T18.2 |
| A tab's accessible name with its error count: the count follows the label with no space, as "Search1 error" (`packages/react/src/components/layouts/tabs.tsx`; axe doesn't flag it) | The Staff form's tabs after a failed save (`src/admin/resources/staff.rs`) | P18 T18.2 |

## Upstream (laravel-rust)

Issues and pull requests for the framework. Each one removes a workaround in Halogen. Before opening one, check that it doesn't already exist, then follow the repository's templates.

None of U9–U15 blocks a must-v1 item. Package channel registration is already supported (`REG/laravel-rust-http-0.1.4/src/broadcast/channels.rs:77-84`, where `REG` is the local cargo registry `~/.cargo/registry/src/index.crates.io-*`), and no planned work needs a programmatic command runner or pausing queues, so those aren't asked for.

| ID | Ask | Unblocks | Status |
|---|---|---|---|
| U1 | Public typed create/fill by column | P2 write path | won't do (S4 uses generated per-field setters) |
| U2 | Rules introspection (laravel/rust-framework#369) | Client-side validation hints | open upstream |
| U3 | Column type and relation metadata in `Model::META` | Generator, schema drift checks | filed upstream: [#679](https://github.com/laravel/rust-framework/issues/679), with the PR [#690](https://github.com/laravel/rust-framework/pull/690) |
| U4 | Public `auth::unauthenticated()`, and a way for packages to query the app's login page | Handlers that reject a guest as `Authenticate` does | optional (P14 doesn't need it); proposed upstream in [#559](https://github.com/laravel/rust-framework/pull/559) |
| U5 | Writable request extensions in middleware | P16 | not needed: `Request::extensions_mut` is public since 0.1.2 (`REG/laravel-rust-http-0.1.2/src/http/request.rs:702`), and P16 stores the tenant there and in the context; panels are types, so no extension names the current panel |
| U6 | Model-level soft deletes | P37 | open upstream: [#387](https://github.com/laravel/rust-framework/pull/387), [#399](https://github.com/laravel/rust-framework/pull/399) |
| U7 | Translation module: catalogs, a per-request locale and validation messages in it. Still absent in 0.1.2 to 0.1.4 (the latest on crates.io) and on `0.x` on 2026-12-02. | P35 (T35.1 ships Halogen's own catalog meanwhile), translated validation messages | tracked upstream: [#485](https://github.com/laravel/rust-framework/issues/485), with the JSON translations prototype [#309](https://github.com/laravel/rust-framework/pull/309) (packages register catalogs with `app.translations(embed!("lang"))`) and validation messages in [#547](https://github.com/laravel/rust-framework/pull/547) |
| U8 | Precognition support | Live validation | optional (Halogen speaks Precognition itself, D29) |
| U9 | Public `workflow::list(Filter)` and `workflow::retry(id)`. Today retry needs the hidden `advance::schedule` (`REG/laravel-rust-workflow-0.1.4/src/workflow/commands.rs:297`). | Retrying P39 T39.2 from the panel; an operations console | open upstream: [#450](https://github.com/laravel/rust-framework/pull/450) (`workflow::list`), [#458](https://github.com/laravel/rust-framework/pull/458) (`workflow::retry`) |
| U10 | A public failed-jobs API (list, retry, forget). `queue::models` is `#[doc(hidden)]` (`REG/laravel-rust-queue-0.1.4/src/queue.rs:23-24`). | An operations console; retrying queued actions | filed upstream: [#680](https://github.com/laravel/rust-framework/issues/680), with U11, and the PR [#689](https://github.com/laravel/rust-framework/pull/689) |
| U11 | List batches, not only `find_batch(id)` | An operations console; P39 progress | filed upstream: [#680](https://github.com/laravel/rust-framework/issues/680), with U10, and the PR [#689](https://github.com/laravel/rust-framework/pull/689) |
| U12 | Precompressed `.br` and `.gz` serving for `embed!` assets | P41 T41.3 without a Halogen asset route | filed upstream: [#681](https://github.com/laravel/rust-framework/issues/681), with the PR [#687](https://github.com/laravel/rust-framework/pull/687) |
| U13 | A typed client config section for Reverb (key, host, port, scheme). Whether one exists today is unverified. | P38 without reading `REVERB_*` env vars | not needed: `config().broadcasting.connections["reverb"]` is a typed `Reverb { app_id, key, secret, endpoint, timeout }` since 0.1.2 (`LR/crates/core/src/config/broadcasting.rs:127-139`) |
| U14 | `EmailVerification::url_for(handler, &user)`: a verification link to a route the caller names, which `verify()` already accepts, without a `MustVerifyEmail` startup check that demands the app's own verify page. Today `url` targets only the page marked `verify_email`, and the link's `{hash}` is private (`REG/laravel-rust-0.1.2/src/auth/verification.rs:144,230`); unchanged on `0.x` on 2026-12-03. | P14: a panel-owned verify route, so a panel-only app needs no verify page of its own | filed upstream: [#677](https://github.com/laravel/rust-framework/issues/677), with the PR [#682](https://github.com/laravel/rust-framework/pull/682) |
| U15 | A timebox for `Passwords::send_reset_link_with`, or a public `Timebox`, so a reset request for an existing account takes as long as one for an unknown email. Laravel's `Timebox` does this, and Filament wraps the request in it (`F6/packages/panels/src/Auth/Pages/PasswordReset/RequestPasswordReset.php:76`); laravel-rust 0.1.2 to 0.1.4 and `0.x` on 2026-12-03 have none. | P14 T14.1: reset requests that are equal in timing as well as content | filed upstream: [#678](https://github.com/laravel/rust-framework/issues/678), with the PR [#683](https://github.com/laravel/rust-framework/pull/683) (`task::timebox`) |
| U16 | First-party two-factor authentication: TOTP, recovery codes and a login that waits for the second factor, as [#269](https://github.com/laravel/rust-framework/pull/269) implemented (`#[derive(TwoFactorAuthenticatable)]`, `TwoFactor<U>`). #269 was closed unmerged on 2026-11-26, and [#505](https://github.com/laravel/rust-framework/issues/505), which asked to revisit it, was closed on 2026-12-02 as covered by it; 0.1.2 to 0.1.4 and `0.x` (v0.1.5) on 2026-12-03 have no TOTP. | P15: its derives and TOTP move to the framework, and Halogen keeps the challenge, the gates and the UI | closed upstream; ask again with P15 as the use case |
| U17 | Model global scopes, so a condition such as a tenant's applies to every query of a model, `#[model]`'s generated finders included. None in `0.x` on 2026-12-03. | P16: host queries outside the panel scoped to the tenant without `halogen::tenancy::key` | tracked upstream: [#451](https://github.com/laravel/rust-framework/issues/451) (open) |
| U18 | `Auth::find(id)`, or a public handle on the guard's `UserProvider`, so a package can load a user by ID through the guard's own provider. `Auth` has no lookup by ID in 0.1.2 or `0.x` on 2026-12-03 (`LR/crates/http/src/auth/guard.rs:379-592`). | P15 without a lookup generated by its derives | todo |
| U19 | Session blocking for concurrent requests, as Laravel's `Route::block()`: `StartSession` writes the whole session back at the end of each request, so an overlapping request loses or repeats a save's flash, or undoes a logout | Toasts across saves and background reloads (Halogen holds its background reloads while a save is in flight, `lib/writes`) | filed upstream: [#676](https://github.com/laravel/rust-framework/issues/676), with the PR [#684](https://github.com/laravel/rust-framework/pull/684) (`Route::block`, `SESSION_BLOCK`); once it lands, the panel's routes block their session and `lib/writes` goes |
| U20 | `Passwords<U>` outside a request extractor, from the container, as Laravel's `Password::broker()`: it implements only `FromRequestParts` in 0.1.2 and on `0.x` (v0.1.5) on 2026-12-03 (`LR/src/auth/passwords.rs:108-127`), so an action, a job or a command can't send a reset link. No upstream issue or PR asks for it (searched 2026-12-03; [#559](https://github.com/laravel/rust-framework/pull/559) adds only `delete_token`, and [#703](https://github.com/laravel/rust-framework/issues/703) is about the token store). | `InviteStaff`'s invitation as a reset link (Backlog) | todo |
| U21 | A `config::Section` trait with `from_env`, which `#[derive(Section)]` implements, so that a package can bound a type by it and discover one type's section generically. In 0.1.2 to 0.1.4 and on `0.x` (v0.1.5) on 2026-12-04, `Section<T>` is a request extractor struct, and the derive generates `Default` and an inherent `from_env` (`LR/crates/core/src/config/section.rs:51`). No upstream issue or PR asks for it (searched 2026-12-04). | P18: D32's `type Config: Section` bound, and a panel that discovers each plugin's section itself, so that a plugin crate needs no service provider of its own for it | filed upstream: [#831](https://github.com/laravel/rust-framework/issues/831), as a `FromEnv` trait that `#[derive(Section)]` implements and `Config::set_from_env::<T>()`. The implementation is on the fork's `config-section-trait` branch; GitHub refused to open its PR from the fork on 2026-12-04 |

## Running a phase

Run the workflow by path: `.claude/workflows/halogen-phase.js` with args `{ "phase": "R1" }`, or with one row of the order above, such as `{ "phase": ["P22", "P35"] }`. The listed phases share one integration branch, `phase/p22-p35`.

1. **Plan:**
   - read the specs and skip tasks already done;
   - order tasks into waves, then pack small related tasks into balanced lanes (3–5 per wave, at most 6);
   - warm the shared build seed `.claude/target-seed`.
2. **Implement:**
   - one agent per lane, each in its own worktree, starting from an APFS copy-on-write clone of the seed;
   - lanes run only the checks that cover their change.
3. **Integrate:** merge the lanes, then run the full checks once. Run E2E only when the UI or HTTP layer changed.
4. **Review:** Codex runs a standard review and an adversarial review, both read-only, through codex-plugin-cc. If either review fails, the run stops.
5. **Fix:** one agent verifies and fixes the findings, closes lane gaps, runs the full checks and records the status.

After the run, the orchestrator verifies the branch with the full checks, pushes it, opens a PR against `main` on `halogenhq/halogen`, merges it straight away and pulls `main`. Lane agents never push, publish or merge.

The commercial roadmap is in `commercial.md`, which is gitignored.
