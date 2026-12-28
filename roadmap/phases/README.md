# Phases

Every phase with its spec. [The roadmap](../README.md) says what comes next, and the milestones and waves are in the [history](../history.md).

| ID | Phase | Milestone | Depends on | Status |
|---|---|---|---|---|
| [P0](p0-foundation.md) | Foundation: demo app, CI, S4 typed-write spike, decisions | M1 | none | done |
| [P1](p1-schema-builders.md) | Schema crate, TS generation, builder core | M1 | P0 | done |
| [P2](p2-resource-macro.md) | `#[halogen::resource]` and builder validation | M1 | P1 | done |
| [P3](p3-core-fields.md) | Core field types | M1 | P2 | done |
| [P4](p4-table.md) | Table: columns, filters, bulk delete, pagination, code splitting | M1 | P2 | done |
| [P5](p5-release.md) | Generator, installer, docs, release preparation | M1 | P3, P4 | done |
| [R1](r1-security-defaults.md) | Security defaults: payload projection, authorized options, per-record abilities, history encryption, fail-closed install | M2 | R0 | done |
| [R2](r2-schema-contract.md) | Schema contract: navigation, typed icons, 6.x action keys, notifications, `once` schema props, reserved keys, cache tags, typed row projection | M2 | R5 | done |
| [R3](r3-table-and-testing-vocabulary.md) | `TextColumn::badge`/dates, `IconColumn::boolean`, Filament test assertion names | M2 | R2 | done |
| [R4](r4-form-state-and-vocabulary.md) | Controlled form store, `TextInput` on numeric columns, `TextEntry`, page defaults | M2 | R2 | done |
| [R5](r5-clean-tree-sweep.md) | Clean-tree sweep: dead, redundant, incorrect or superseded code, deps and docs (D36) | M2 | R1 | done |
| [S5](s5-typed-relations-spike.md) | Typed relations spike: decides the relationship form (D21) | M2 | R2 | done |
| [P6](p6-more-fields.md) | Remaining fields and layout | M3, M6 | P5, R4 | done |
| [P7](p7-reactivity.md) | Field conditions, dependent options | M3, M6 | P5, R4 (T7.3) | in progress: T7.8 |
| [P8](p8-actions.md) | Typed actions, modals, bulk actions, built-in actions | M3, M6 | P7, R2, P22 | done |
| [P9](p9-relation-managers.md) | Relation managers, attach/detach | M3, M6 | P8, P22 | done |
| [P10](p10-test-helpers.md) | Test helpers | M3, M6 | P5, R3 | done |
| [P22](p22-resource-scoping-and-view-page.md) | Query scope, View page, transactions and hooks, table defaults, stale-write protection, write events | M3, M6 | R1, R2, R4 | done |
| [P23](p23-navigation-and-panel-shell.md) | Navigation groups and badges, branding, shell behaviour | M3, M5, M6 | R2, R4 | done |
| [P24](p24-table-columns-and-search.md) | Table columns and search | M3, M6 | R3, P22, S5 | done |
| [P25](p25-table-filters-and-pagination.md) | Table filters, pagination and list states | M3, M6 | R3 | done |
| [P27](p27-field-behaviour-and-authorization.md) | Field behaviour, field authorization and validation | M3, M6 | R4 | done |
| [P28](p28-relationship-and-choice-inputs.md) | Relationship and choice inputs | M3, M6 | R4, P22 | done |
| [P29](p29-tabs-wizard-and-groups.md) | Tabs, Wizard over Precognition, Fieldset, Group | M3, M6 | R4, P27 | done |
| [P30](p30-file-upload.md) | FileUpload | M3, M6 | R4, P22 | done |
| [P31](p31-rich-and-markdown-editors.md) | RichEditor and MarkdownEditor | M3, M6 | R4 | done |
| [P32](p32-repeater-and-builder.md) | Repeater and Builder | M3, M6 | R4, P22, S5 | done |
| [P33](p33-infolists.md) | Infolists and View entries | M3, M6 | P22, R4 | done |
| [P34](p34-custom-pages-and-extensions.md) | Custom pages and host React extensions | M3, M6 | R2, R4 | done |
| [P35](p35-localization-and-accessibility.md) | Localization and accessibility, locale formatting, right-to-left layouts; on Laravel's own localization with Laravel 0.5 (T35.12–T35.15) | M3, M6 | R2; P48 (T35.6) | done |
| [P11](p11-dashboard-widgets.md) | Dashboard widgets with typed aggregates | M4, M6 | M3 | done |
| [P13](p13-database-notifications.md) | Database notifications | M4, M6 | M3 | done |
| [P14](p14-auth-pages.md) | Auth pages: password reset, email verification, profile | M4, M6 | M3 | blocked: T14.8, on a choice since U14 was closed |
| [P43](p43-reference-demo-app.md) | Reference demo app: one coherent domain that uses every feature, squashed migrations, a deterministic seed for E2E, tests by domain area | M4, M5, M7 | M3, P11, P13, P14 | done |
| [P17](p17-import-export.md) | Import/export: streamed CSV export by default; queued XLSX export and import over batches | M4, M6 | P22, P24 (T17.1); P13, P30 (T17.2–T17.3) | done |
| [P36](p36-release-hardening.md) | Release hardening: docs, CI gates, frontend tests, generators, strict CSP, boot validation; CI coverage and security reviews in Y2 and Y8, and accessibility per renderer | M4; T36.8–T36.9 in M6 (Y2), T36.10–T36.12 in M7 (Y8) | M3; Y4–Y7 for T36.10–T36.12 | in progress: T36.10, T36.11 |
| [P18](p18-plugin-api-and-schema-freeze.md) | Typed plugin API, schema corpus and v1 freeze | M4, M6, M7 | P34, P35, P36 | in progress |
| [P12](p12-global-search.md) | Global search: typed searchable columns, policy-checked results, in the command palette | M6 | P22, P24, P8, P42 | done |
| [P15](p15-multi-factor-authentication.md) | Multi-factor authentication: TOTP, recovery codes, email codes, a challenge for every session | M6 | P14, P34, P27, P35 | done |
| [P16](p16-multiple-panels-and-tenancy.md) | Multiple panels as types; tenancy with fail-closed ownership; billing hooks | M6 | P22, P23, P34, P27, P11, P14; after P12, P15 and P51 | done |
| [P26](p26-inline-editing-and-reordering.md) | Inline-editable columns, reordering, summaries | M6 | P24, P8, P22 | done |
| [P37](p37-soft-deletes.md) | Soft deletes, restore toasts and undo through inverse patches | M6 | P22 | done |
| [P38](p38-realtime-and-performance.md) | Realtime, collaboration and performance evidence | M5, M6 | P25, P13, P22 | done |
| [P39](p39-durable-background-work.md) | Durable background work: queued actions, workflow imports | M6 | P8, P13, P17 | done |
| [P40](p40-large-table-search-and-counts.md) | Large-table search and counts | M6 | P24, P25, P22, P49 | done |
| [P41](p41-operability-and-developer-kit.md) | Operability and developer kit: doctor, spans, snapshots, smoke tests | M5 | P36, P18 | done |
| [P42](p42-spa-speed-and-power-user-ux.md) | SPA speed and power-user UX: drafts, instant create, key bindings, command palette, column manager | M6 | R4, P22, P23, P8, P24, P35 | done |
| [P44](p44-design-system.md) | Design system: three directions for the maintainer to choose, then tokens, components and host theming | M5, M6 | the maintainer's choice (T44.2, D45: Precision); P23 and P35 for the build | done |
| [P45](p45-multiple-databases.md) | Multiple databases: MySQL, MariaDB and SQLite as first-class targets, the full suite and E2E on every engine | M5 | P43, P36, P22 | done, but T45.7, which waits for the Laravel release with U31 |
| [P46](p46-production-security-and-reliability.md) | Production security and reliability: input caps, edge throttles and authorization, private files, security events, versioned assets, strict CSP | M5, M6 | P17, P30, P14, P36, P18 | done |
| [P47](p47-request-efficiency.md) | Request efficiency: lazy props, lean queries, keyset exports, a static icon set | M5 | P22, P25, P11, P13 | done |
| [P48](p48-table-layouts-and-presentation.md) | Table layouts and presentation: sticky chrome, pinned columns, cards on phones, Split and Stack, column options, a board and a calendar | M6 | P23, P24, P44, P8 | done |
| [P49](p49-table-query-power-and-custom-data.md) | Table query power and custom data: grouping, query builder, custom and deferred filters, per-column search, multi-sort, `TableSource`, lenses, saved views | M6 | P25, P48, P8, P42 | done |
| [P50](p50-resource-structure-and-navigation.md) | Resource structure and navigation: sub-navigation, relation pages, clusters, nested, simple and configurable resources, record pages | M6 | P8, P9, P22, P23, P34 | done |
| [P51](p51-accounts.md) | Accounts: registration, email change verification, step-up confirmation, social login, impersonation, guest panels | M6 | P14, P15, P34, P27 | done, but the invitation page (T51.6) |
| [P52](p52-type-coverage-and-diagnostics.md) | Type coverage, diagnostics and API ergonomics: every column type, typed rules and relations, boot checks, diagnostics | M5 | P2, P22, P10 | done |
| [P53](p53-activity-log.md) | Activity log: who did what to which record, a timeline with diffs on View pages, a filterable panel page | M6 | P22, P8, P33, P49, P46 | done |
| [P58](p58-ui-sdk-base.md) | The renderer on shadcn's UI SDK base: every primitive regenerated on `ui-sdk-nova` in the Precision design, Base UI, cmdk and tinykeys removed | M6 | P8, P22, P42 (wave J merged), P44, P46, P35 | done |
| [P63](p63-renderer-neutral-core.md) | A renderer-neutral core: `@halogenhq/core` typed from the contract, the `Renderer` trait with `halogen-react` as its first renderer, plugins and generators by renderer, framework-free components on Custom Elements, the renderer conformance suite, a neutrality gate | M6 | P58 (wave J2 merged), P18 (T18.1–T18.3), P34, P41 (T41.3), P44 (T44.5), P46 | done |
| [P64](p64-design-system-and-responsive-layout.md) | The design system and container-first layout: shadcn's primitives unedited, tokens, patterns, the shell and page templates, columns by container size, cards on phones, filters in a popover, a selection bar, layout checks at six widths and screenshot baselines at 390 and 1440 px | M6 | wave O merged, P58, P63, P44 | done; D96 holds the look |
| [P67](p67-core-cleanup.md) | Core cleanup after 0.2: no `columns!` bridge, the resource macro in feature emitters, `Resource<U>` split into cohesive traits, oversized modules restructured, the frontend and the repository cleaned up, behaviour and look unchanged | M6 | the 0.2 release; takes P52 T52.6 and P36 T36.7 | done |
| [P68](p68-ui-ux-polish.md) | UI and UX polish: every control, list, form, record page and shell part as shadcn/ui and UI SDK document them, at every width, in both themes and engines, by keyboard and in the panel's language; the audit's 84 issues and UI SDK's conformance findings | M6 | P67's first wave | done |
| [P69](p69-multi-language-foundation.md) | Multi-language foundation: a hand-written JSON Schema contract with TypeScript generated from it and ts-rs removed, the Cargo workspace in `rust/`, neutral assets, the contract, builder-parity and HTTP conformance suites, wire IDs from declared names by contract rules, docs as a Rust and a Go edition with a shared section, one version released together, a Go spike on Laravel for Go, and the Go upstream asks | M6 | P68 | done |
| [P65](p65-plugin-platform.md) | Plugin platform: plugins configured in code, resources and pages generic over the host's user, one install step, settings that plugins add to, a publishable plugin crate and its test harness, Tailwind for plugin crates, themes as crates, frozen CSS hooks and a written stability contract, panel-wide resource hooks, render hooks with their page, plugin widgets, custom filters and layouts, provider contracts, an abilities inventory and a grant hook, `@halogenhq/conformance` on npm, the plugin directory | M6 | P67, P69, P18, P63, P64, P41, P52 (T52.5), P35 (T35.8); before P18 T18.6 | in progress: T65.13 |
| [P54](p54-ai-access.md) | AI access: scopes, personal access tokens, the MCP resource server, OAuth 2.1 with a consent screen, enterprise-managed authorization; stable at 1.0 | M6 (built in wave S, its review waiting for T54.5's conformance job) | P14, P51, P46, P53, P16 | in progress: T54.5 |
| [P55](p55-mcp-server.md) | MCP server on `rmcp` over Streamable HTTP, with resource access, confirmation, tasks, origin and limits. Stable at 1.0 (D68) | M6 (Y5) | P54, P8, P16, P22, P26, P27, P33, P12, P39, P49, P50, P53, P46, P41 | done, but T55.1 in CI |
| [P56](p56-generative-ui-and-assistant.md) | The assistant and its screens, in every language: an in-panel assistant on the host's provider that reads, proposes writes for approval, suggests edits and composes screens to save, share and pin; Rust and Go on Halogen's own AI clients until Laravel's SDKs pass every provider case (P82 T82.4, P70 T70.60), PHP on `laravel/ai` | M6 (Y6) | P55, P54, P53, P11, P49, P42, P38, P64 | in progress: a VoiceOver pass by a person (#883) |
| [P57](p57-dev-time-mcp.md) | Dev-time MCP on `rmcp` over stdio for docs, resource inspection, page schemas and the doctor. Stable at 1.0 (D68) | M6 (Y4) | P41, P19 (T19.2), P18 (T18.1) | done |
| [P59](p59-http-api.md) | HTTP API and API-only panels: opt-in exposure, preconditions, problem details, OpenAPI 3.1; stable at 1.0 | M6 (Y5) | P54, P55, P8, P16, P49, P50, P26, P12, P39, P46 | done |
| [P60](p60-page-discussions.md) | Page discussions: threads on records and pages, mentions and notifications that disclose nothing | M6 | P13, P38, P22, P34, P53, P31 | done |
| [P61](p61-collaborative-rich-text.md) | Collaborative rich text: a shared draft that never publishes, with carets, over a measured transport | M6 | P31, P38, P22, P53 | done |
| [P62](p62-resources-beyond-one-orm.md) | Resources beyond one ORM: replaceable writes and record stores | M6 | P22, P49, P33, P50 | done |
| [P66](p66-official-plugins.md) | Official plugins, all free: Health, Media library, Roles and permissions, Settings, Translatable, Backup, Tags and Operations over Spatie's Rust crates and Go ports, Operations' queues read through the query builder; Maps and Phone input from community authors | M6 (Y4) | P65, P35 (T35.8), P30, P53, P41, P39 | done |
| [P71](p71-vue-and-svelte-renderers.md) | The Vue and Svelte renderers: `@halogenhq/vue` and `@halogenhq/svelte` on UI SDK, ported from React's renderer on the registry's components (D96), with their packages in Rust, Go and PHP, and the conformance and browser suites under each | M6 (Y7) | P63, D96's rewrite of React's renderer | in progress: a green night of the browser suite under each renderer |
| [P72](p72-panel-polish.md) | The panel's detail polish: D45's look kept, its 18 dated details fixed (colour as meaning, one control height per band, no cards in cards, a quiet table header, neutral row actions, square badges, the sidebar's hierarchy, the edit page's navigation, field widths, one tab style, the auth page, the dashboard, overlays and dark mode), and baselines at 390 and 1440 px | M6 | P64, P68, wave Y2 merged | done |
| [P73](p73-code-quality.md) | Code quality across Rust, Go and the frontend, Shop samples, conformance and CI | M6 (Q1 to Q6) | P72 (Y3c), P70 G10 | done |
| [P74](p74-performance.md) | Performance: data, code and icons that a page needs loaded at once, renders limited to what changed, reads that take no session lock, server rendering as an opt-in, searches, sorts and counts that read indexes, and each language's engine compiled once | M6 (E1 to E5) | P73; E5 after P75's L2 | done |
| [P75](p75-laravel-0-4.md) | Laravel 0.4 in both editions: what it changes, what it lets Halogen delete, and what it lets Halogen do better, with the newest release of every tool; released as 0.4.0 | M6 (L0 to L3) | P74 E1 to E4; Laravel 0.4.0 for the release alone | done |
| [P76](p76-engine-and-surface.md) | One engine under the pages, the programs and the record stores of each edition, writes as values, one public door to a resource in Rust, Go's exported names before its first tag, and the list's and the actions' logic in core | M6 (C) | P73; T76.4–T76.6 before 0.5.0 | done |
| [P77](p77-ui-audit-polish.md) | The UI audit before 0.5.0: lists that fit a laptop, a palette that finds what a user types, one locked look with its reason, plain words in both languages, and the assistant's states, in five rounds with before and after shots | M6 (beside Y6) | P72; T77.5 after P56's #762 | done |
| [P79](p79-structure.md) | The repository's structure: the examples' shared half at the top, one list of copies and one word for a language in the tooling, one reusable workflow a language, a file for each changelog entry, the Go engine's own topics in `internal`, and a sweep for duplicated and unused code, in rounds around the open work | M6 | D85; P71 for T79.9 | done |
| [P80](p80-docs.md) | The docs written once and a third as long (D89): one source rendered per language, 13 sections and about 130 pages, then every page again in Laravel's voice with each method explained and shown (D90), signatures left to docs.rs and pkg.go.dev, on `main` and `0.x` | M7 | D89, D90; T80.1 takes P79's T79.5 | done |
| [P19](p19-docs-and-agent-skill.md) | Docs and bundled agent skill | M7 | P18; runs after the last M6 phase | done |
| [P21](p21-launch.md) | Launch: the gate's ledger, the release candidate on CI, security, performance and accessibility audits, the Rust docs complete, 1.0 through the release workflow, the changelog and upgrade guide, the website and the demo at 1.0, the announcements' drafts | Launch | every must-v1 phase (the gate); T21.5, the 0.3.0 release, runs first | in progress |
| [P70](p70-go-parity.md) | Go parity: every v1 phase ported to Go in thirteen waves on the Rust implementation's order (G1–G13), The Forge and Shop in Go on the same domain and seed, the Go docs with Go Shop's samples, every conformance case in Go, and the module's first `go/vX.Y.Z` tag | Go parity | P69; beside P21 | in progress: T70.60 on OpenAI's reasoning items in Laravel Go's AI SDK |
| [P78](p78-php.md) | Halogen for Laravel PHP: every v1 phase in PHP in fifteen waves (PH0–PH14), PH1 to PH12 on Rust's order, declarations checked in analysis, at boot and in tests, The Forge and Shop in PHP, PHP in the docs, every conformance case in PHP, and `php/` split for Packagist | Halogen for Laravel PHP | P69, P70 (G1–G12) | in progress: released in 0.7.0, and the plugins on 2026-12-26; what T78.1, T78.40 and T78.42 name is left |
| [P81](p81-first-hour-and-trust.md) | The first hour and trust: an install that is tested daily as written, a trust page and outside testers | 0.6.0 and on | P80 | in progress |
| [P82](p82-laravel-0-5-and-1-0.md) | Laravel 0.5, 0.7 and 1.0: Halogen 0.6.0, 0.8.0 and the minor after | 0.6.0, 0.8.0 | P75 | in progress: T82.9, T82.11, T82.12 |
