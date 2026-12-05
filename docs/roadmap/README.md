# Halogen roadmap

Status legend: `todo` · `in progress` · `review` · `done` · `blocked`

**Release gate (D8, D16):**
- Nothing is published to crates.io or npm until every phase below is complete and verified.
- **v1 is complete, not a minimum.** On 2026-12-04 the maintainer decided that v1 ships complete and production ready: every former 1.x phase is in v1, with full Filament 6.x parity (5.x where 6.x changed), what Nova, React-Admin and Refine do better, a design system of Halogen's own, and Postgres, MySQL, MariaDB and SQLite as production targets, in English only. No hacks, workarounds or quick wins. So the gate now follows M5, M6 and M7.
- The repository stays private until launch, and all work lands through pull requests. The local `v0.1.0` tag marks milestone M1 and is not a release.

Four research documents shape the roadmap:
- The parity research against the latest Filament (5.x stable, 6.x in development) and the wider ecosystem is in [`docs/research/filament-parity-2026-12-02.md`](../research/filament-parity-2026-12-02.md). It defined the first must-v1 set, the redo phases (R1–R4), the phases P22–P38, and the scope additions for P6–P21.
- The Rust-first research (D23) is in [`docs/research/rust-first-differentiators-2026-12-02.md`](../research/rust-first-differentiators-2026-12-02.md). It amends the parity set with what Halogen's stack does better: the S5 typed-relations spike, stale-write protection and typed write events (P22), typed actions (P8), typed plugins and a schema corpus (P18), and the phases P39–P42. Decisions D24–D35 record it.
- The v1 audit is in [`docs/research/v1-audit-2026-12-04.md`](../research/v1-audit-2026-12-04.md). Nine audits of parity, UI/UX, DX and production found 428 gaps. Each is a task in the phase that owns it (reopening done phases where needed) or in one of the new phases P44–P52, and its section 8 records the product decisions it left open, which the maintainer answered on 2026-12-04 (D38–D44, and amendments to D1, D13, D16, D22, D25 and D34).
- The AI and MCP research is in [`docs/research/ai-and-mcp-2026-12-05.md`](../research/ai-and-mcp-2026-12-05.md). It records the maintainer's decisions of 2026-12-05 after Taylor Otwell's post about a free, AI-forward first-party admin: Halogen stays independent and puts AI in core (D46–D52, and amendments to D16, D25 and D34). It adds the phases P54–P57 and the upstream asks U33–U41, and schedules what the Rust-first research left in its backlog: "the MCP gateway and agent tokens" (P54, P55) and "an AI query bar" (P56's assistant).

P21's spec, not yet written, must include its additions from section 5 of the parity research. P13 and P14 run before P43, which moves their demo usage there.

## Milestones

| Milestone | Scope | Phases | Status |
|---|---|---|---|
| **M1** | Typed schema, builders, `#[halogen::resource]`, core fields, table, generator, installer, docs | P0–P5 | done (2026-12-02) |
| **M2** | Redo: security defaults, schema contract, Filament 6.x vocabulary, controlled form state, typed-relations spike | R1–R4, S5, plus merging P6/P7/P10 | done (2026-12-02) |
| **M3** | Parity core: resource scoping and View page, fields, layouts, actions, relation managers, table breadth, files, rich text, repeaters, infolists, custom pages, i18n and a11y, navigation | P6–P10, P22–P25, P27–P35 | done (2026-12-03); the v1 audit reopens these phases for its additions in M5 and M6 |
| **M4** | Platform: widgets, notifications, auth pages, the reference demo app, import/export, hardening, plugin API and the schema corpus | P11, P13, P14, P43, P17, P18, P36 | done (2026-12-04); P19 moves to M7 |
| **M5** | Production foundations: the design directions, multiple databases, security and reliability, request efficiency, a shell that holds at every width, type coverage and diagnostics, the benchmark and operability | P44 (T44.1–T44.2), P45, P46, P47, P52, P23 (T23.4–T23.7), P38 (T38.2, T38.4–T38.6), P41, P43 (T43.9) | todo |
| **M6** | Complete v1: the design system, the reopened parity phases, the former 1.x phases, the new parity phases, the activity log, and AI: access, the MCP server, generative UI and the assistant, dev-time MCP | P44 (T44.3–T44.6), P6–P11, P12–P17, P18 (T18.4–T18.5), P22, P24–P35, P37, P38 (T38.1, T38.3), P39, P40, P42, P48–P51, P53–P57 | todo |
| **M7** | Release candidate: the demo's full coverage, the docs, the schema v1 re-freeze | P43 (T43.10), P19, P18 (T18.6) | todo |
| **Launch** | Publish after the gate | P21 | todo |

**Why the gate moved.** Until 2026-12-04 the gate followed M4, and P12, P15, P16, P20, P26 and P37–P42 were should-v1 work for 1.x minors. The maintainer's decision of 2026-12-04 made v1 complete and production ready, so those phases (except P20, dropped the same day, D43), the v1 audit's additions to done phases, the new phases P44–P52 and the activity log (P53) all come before the gate. On 2026-12-05 the AI phases (P54–P57) joined them (D46). Schema v1 stays open until then: phases after P18 extend the v1 corpus, and T18.6 freezes it again at the gate.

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
    ─▶ P17 import/export ‖ P36 hardening ─▶ P18 plugin API and schema corpus            (done)
M5  G  P44 T44.1–T44.2 design directions ‖ P45 multiple databases ‖ P46 security and reliability
       ‖ P23 T23.5–T23.7 shell and navigation ‖ P43 T43.9 demo corrections
    H  P52 types and diagnostics ‖ P47 request efficiency ‖ P38 T38.2, T38.4 bench and budgets
       ‖ P41 operability and developer kit ‖ P23 T23.4 layout at every width
M6  I  P44 T44.3–T44.6 design system ‖ P7 server reactivity ‖ P35 time zones, focus, announcements
       ‖ P10 test helpers ‖ P57 T57.1–T57.4 dev-time MCP
    J  P8 actions ‖ P22 write lifecycle ‖ P42 SPA speed and power-user UX
    K  P27 field behaviour ‖ P9 relation managers ‖ P13 notifications ‖ P14 auth pages ‖ P24 columns
    L  P6 fields ‖ P28 choice inputs ‖ P29 layouts ‖ P48 table layouts ‖ P33 infolists
    M  P30 uploads ‖ P31 editors ‖ P17 import/export ‖ P11 widgets ‖ P25 filter UX
    N  P32 repeater and builder ‖ P49 table query power
    O  P50 resource structure ‖ P34 pages and extensions ‖ P26 inline editing ‖ P37 soft deletes and undo
       ‖ P40 search and counts
    P  P38 T38.1, T38.3 realtime ‖ P39 durable work ‖ P12 global search ‖ P15 MFA
       ‖ P18 T18.4–T18.5 extension points ‖ P53 activity log
    Q  P51 accounts
    R  P16 panels and tenancy
    S  P54 AI access
    T  P55 MCP server
    U  P56 generative UI and the assistant
M7  V  P43 T43.10 coverage ─▶ P19 docs and agent skill ─▶ P18 T18.6 schema v1 re-freeze
    ══ gate ══ ─▶ P21 launch
```

Phases in one row own disjoint files and run together in one workflow call.

**Scheduling notes:**
- **Done waves.** R0 to F and M4 are done; their notes are in git history. The waves from G on are the v1 audit's plan (`docs/research/v1-audit-2026-12-04.md`, section 7).
- **The design choice gates P44's build, not the plan.** T44.1 presents three directions in wave G, and the maintainer chooses in T44.2. P44's build (T44.3–T44.6) runs in wave I once the choice is made. If the choice comes later, waves I to K run without it and P8 T8.11's color mapping waits for it, and P44 must still land before wave L, because P48 and P11's palette use its tokens.
- **Layout defaults come with the choice (D39).** T44.2 also fixes the content width, the default form columns and width and the sidebar's breakpoint, so P23 T23.4 runs in wave H, after the choice, and P29 T29.4 in wave L builds on it. If the choice comes after wave H, T23.4 moves to wave I beside P44's build. Until T44.3 lands, the phases' visual fixes change layout and semantics only, on today's tokens.
- **Why this order.** M5 fixes what every later phase stands on: one semantics on every database (P45), the security edges (P46), lean requests (P47), a shell that doesn't overflow (P23) and types that cover the skeleton (P52), with the bench (P38 T38.2) proving it. In M6, P7's live patch comes before P8's form actions (T8.8), P42's column layout before P49's saved views, P8 before every phase that places actions (P9, P11, P13, P29, P33, P48, P50), P30's upload route before P32's item uploads, P27 before P6 (both change `text_input.rs`), P6's picker before P25's date filter, P48 before P49, P49's `TableSource` and `search_using` before P34's page tables, P40's modes and P53's Activity page, P15 before P51's step-up confirmation, and P51 before P16, which moves every logged-in route under the tenant.
- **AI comes after tenancy (D46).** P54–P56 run in waves S to U, after P16, so their routes are built under the tenant from the start and stand on the finished policies, actions (P8), queued work (P39), search (P12), log (P53) and design (P44). P54 comes before P55, whose tools take its credentials and access check, and P55 before P56, whose assistant and views call its tools.
- **Dev-time MCP comes early (D52).** P57 needs only P41's doctor and snapshots (wave H), P19 T19.2's bundled docs and skill and P18 T18.1's plugin registry (both done), so T57.1–T57.4 run in wave I, on rmcp's stdio transport and `halogen:install --agents`. T57.5 moves the server onto the framework's MCP (U33) and the skill into Boost (U39, U40); it waits for those asks, all open on 2026-12-05, and runs in the first wave after each lands. P55 T55.2–T55.3 add the AI access and the JSON Schemas to P57's tools in wave T.
- **Upstream in the AI waves (D38).** No AI work holds the gate on upstream. P54's tokens, resource server and authorization server (U35, U36, U37, whose pull request Halogen writes first, D48), P55's server (U33, U34, U38), P56's provider layer (U41) and P57's local server and skill use the framework's API where it has landed, and the public API or a maintained library otherwise (D38's first case); each task records which case holds in its ask's row when it starts. P57 T57.5 is the one AI task that waits for its asks (U33, U39, U40), since its only work is the move onto them.
- **Shared files.** Phases in one row own disjoint files except these, each given to one lane in its run:
  - `crates/halogen-macros/src/resource.rs`: P45 in G; P52 and P47 in H; P8 and P22 in J; P27 and P9 in K; P17 in M; P49 in N; P50, P26, P37 and P40 in O;
  - `crates/halogen/src/panel.rs` and `crates/halogen/src/routes.rs`: P46 and P23 in G; P52, P41 and P23 (T23.4) in H; P7 and P35 in I; P8 in J; P14 in K; P50 and P34 in O; P15, P18 and P53 in P;
  - `crates/halogen-macros/src/{lib,args}.rs` and `crates/halogen/resources/lang/en.json`: P12, P15 and P53 in P;
  - `packages/react/vite.config.ts`: P47, P38 and P41 in H;
  - `packages/react/src/components/ui/**`: P44 in I, which also takes P35 T35.5's dialog focus changes;
  - `packages/react/src/components/data-table.tsx`: P8 and P42 in J; P24 in K; P48 in L; P49 in N;
  - `crates/halogen/src/page.rs` and `crates/halogen/src/custom.rs`: P50 and P34 in O; P18 in P;
  - `crates/halogen/src/console/mod.rs`: P44 (T44.5's `make:halogen-theme`) and P57 in I;
  - the demo's `src/admin/mod.rs` and `README.md` (the coverage map): every phase that lands a feature edits them, so each row gives them to one lane.
- **Cross-phase hooks.** P22 T22.6 adds `fill_on_create` to P52 T52.2's required-column check. P17 T17.8's and P53 T53.4's retention are pruned by P46 T46.3's `halogen:prune`, and P53 records P46 T46.4's security events. P13 T13.6's typed notification actions carry P37 T37.2's Restore. P42 T42.5's pinning sits on top of P48 T48.1's default pinning, and P49 T49.6's saved views keep P42 T42.5's column layout. P55 T55.6 adds the origin to P22's write events and P53's entries; P56 T56.3's saved screens use P49 T49.6's store, and its assistant opens from P42's command palette; P57 serves P41 T41.1's report and T41.4's snapshots, and P55 T55.2–T55.3 add the AI access and the JSON Schemas to its tools.
- **Schema v1 stays open until the gate.** Every phase from wave G adds to the v1 corpus (D31); P18 T18.6 regenerates and freezes it after wave U. Nothing is published before then, so there are no compatibility aliases (D36).
- **P16 runs alone** in wave R: T16.1 makes every handler and middleware generic over the panel type, and T16.2 moves the logged-in routes, those of P12, P15 and P51 included, under the tenant. T16.1 lands before the other P16 tasks.
- **P43 T43.10 and P19 run last** (wave V), so the coverage map and the docs describe what ships.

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
| [P23](phases/p23-navigation-and-panel-shell.md) | Navigation groups and badges, branding, shell behaviour | M3, M5 | R2, R4 | review |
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
| [P43](phases/p43-reference-demo-app.md) | Reference demo app: one coherent domain that uses every feature, squashed migrations, a deterministic seed for E2E, tests by domain area | M4, M5, M7 | M3, P11, P13, P14 | in progress |
| [P17](phases/p17-import-export.md) | Import/export: streamed CSV export by default; queued XLSX export and import over batches | M4, M6 | P22, P24 (T17.1); P13, P30 (T17.2–T17.3) | todo |
| [P36](phases/p36-release-hardening.md) | Release hardening: docs, CI gates, frontend tests, generators, strict CSP, boot validation | M4 | M3 | done |
| [P18](phases/p18-plugin-api-and-schema-freeze.md) | Typed plugin API, schema corpus and v1 freeze | M4, M6, M7 | P34, P35, P36 | todo |
| [P12](phases/p12-global-search.md) | Global search: typed searchable columns, policy-checked results, in the command palette | M6 | P22, P24, P8, P42 | todo |
| [P15](phases/p15-multi-factor-authentication.md) | Multi-factor authentication: TOTP, recovery codes, email codes, a challenge for every session | M6 | P14, P34, P27, P35 | todo |
| [P16](phases/p16-multiple-panels-and-tenancy.md) | Multiple panels as types; tenancy with fail-closed ownership; billing hooks | M6 | P22, P23, P34, P27, P11, P14; after P12, P15 and P51 | todo |
| [P26](phases/p26-inline-editing-and-reordering.md) | Inline-editable columns, reordering, summaries | M6 | P24, P8, P22 | todo |
| [P37](phases/p37-soft-deletes.md) | Soft deletes, restore toasts and undo through inverse patches | M6 | P22 | todo |
| [P38](phases/p38-realtime-and-performance.md) | Realtime, collaboration and performance evidence | M5, M6 | P25, P13, P22 | in progress |
| [P39](phases/p39-durable-background-work.md) | Durable background work: queued actions, workflow imports | M6 | P8, P13, P17 | todo |
| [P40](phases/p40-large-table-search-and-counts.md) | Large-table search and counts | M6 | P24, P25, P22, P49 | todo |
| [P41](phases/p41-operability-and-developer-kit.md) | Operability and developer kit: doctor, spans, snapshots, smoke tests | M5 | P36, P18 | in progress |
| [P42](phases/p42-spa-speed-and-power-user-ux.md) | SPA speed and power-user UX: drafts, instant create, key bindings, command palette, column manager | M6 | R4, P22, P23, P8, P24, P35 | todo |
| [P44](phases/p44-design-system.md) | Design system: three directions for the maintainer to choose, then tokens, components and host theming | M5, M6 | the maintainer's choice (T44.2, D45: Precision); P23 and P35 for the build | in progress |
| [P45](phases/p45-multiple-databases.md) | Multiple databases: MySQL, MariaDB and SQLite as first-class targets, the full suite and E2E on every engine | M5 | P43, P36, P22 | in progress |
| [P46](phases/p46-production-security-and-reliability.md) | Production security and reliability: input caps, edge throttles and authorization, private files, security events, versioned assets, strict CSP | M5 | P17, P30, P14, P36, P18 | review |
| [P47](phases/p47-request-efficiency.md) | Request efficiency: lazy props, lean queries, keyset exports, a static icon set | M5 | P22, P25, P11, P13 | in progress |
| [P48](phases/p48-table-layouts-and-presentation.md) | Table layouts and presentation: sticky chrome, pinned columns, cards on phones, Split and Stack, column options | M6 | P23, P24, P44, P8 | todo |
| [P49](phases/p49-table-query-power-and-custom-data.md) | Table query power and custom data: grouping, query builder, custom and deferred filters, per-column search, multi-sort, `TableSource`, lenses, saved views | M6 | P25, P48, P8, P42 | todo |
| [P50](phases/p50-resource-structure-and-navigation.md) | Resource structure and navigation: sub-navigation, relation pages, clusters, nested, simple and configurable resources, record pages | M6 | P8, P9, P22, P23, P34 | todo |
| [P51](phases/p51-accounts.md) | Accounts: registration, email change verification, step-up confirmation, social login, impersonation, guest panels | M6 | P14, P15, P34, P27 | todo |
| [P52](phases/p52-type-coverage-and-diagnostics.md) | Type coverage, diagnostics and API ergonomics: every column type, typed rules and relations, boot checks, diagnostics | M5 | P2, P22, P10 | in progress |
| [P53](phases/p53-activity-log.md) | Activity log: who did what to which record, a timeline with diffs on View pages, a filterable panel page | M6 | P22, P8, P33, P49, P46 | todo |
| [P54](phases/p54-ai-access.md) | AI access: scopes, personal access tokens, the MCP resource server, OAuth 2.1 with a consent screen, enterprise-managed authorization | M6 | P14, P51, P46, P53, P16 | todo |
| [P55](phases/p55-mcp-server.md) | MCP server: generic tools over every resource, per-resource AI access, confirmation through elicitation, tasks, origin and limits | M6 | P54, P8, P22, P27, P33, P12, P39, P53, P46, P41 | todo |
| [P56](phases/p56-generative-ui-and-assistant.md) | Generative UI and the assistant: MCP App views, model-composed screens in Halogen's schema, an in-panel assistant on the host's provider | M6 | P55, P44, P11, P49, P42, P18, P34, P47 | todo |
| [P57](phases/p57-dev-time-mcp.md) | Dev-time MCP: docs, resource inspection, page schemas and the doctor for coding agents, through Laravel Boost | M6 | P41, P19 (T19.2), P18 (T18.1); U33, U39, U40 for T57.5 | todo |
| [P19](phases/p19-docs-and-agent-skill.md) | Docs and bundled agent skill | M7 | P18; runs after the last M6 phase | todo |
| P21 | Launch | Launch | gate | todo |

## Backlog

What the demo needs that Halogen can't do yet, and that no phase owns. A gap that an existing phase owns goes into that phase's spec as a task instead. Each row names the place in the demo, so the phase that takes it lands it there. A phase that takes a row moves it into its spec and deletes it here. A gap in laravel-rust also gets an upstream ask below.

None is open: the maintainer's decisions of 2026-12-04 gave each remaining gap a phase. A new gap becomes a row of a table here: the gap, its place in the demo, and where it was found.

## Upstream (laravel-rust)

Issues and pull requests for the framework. Each one lets Halogen use the framework's API instead of its own implementation, or unblocks work that waits for it (D38). Before opening one, check that it doesn't already exist, then follow the repository's templates.

Since the 2026-12-04 decision, some asks gate v1 work: U6 (P37), U14 (P14 T14.8), U15, U19, U20 (P51 T51.6), U22–U32, U43 (P47 T47.2), U44 (P52 T52.1) and, since 2026-12-05, U33–U41 (P54–P57). D38 decides how: every ask is opened upstream first, as an issue and a pull request. Where Halogen can meet the need correctly with laravel-rust's public API, with no internals and no hacks, it ships its own implementation and moves to the framework's API when that lands; where it can't, the work waits for the ask, and so does the gate. The phase that needs an ask records in its row which case holds when its task starts. Package channel registration is already supported (`REG/laravel-rust-http-0.1.4/src/broadcast/channels.rs:77-84`, where `REG` is the local cargo registry `~/.cargo/registry/src/index.crates.io-*`), and no planned work needs a programmatic command runner or pausing queues, so those aren't asked for.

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
| U12 | Precompressed `.br` and `.gz` serving for `embed!` assets | Serving the panel's bundle precompressed, through the framework's asset route | filed upstream: [#681](https://github.com/laravel/rust-framework/issues/681), with the PR [#687](https://github.com/laravel/rust-framework/pull/687). Meanwhile the panel's own asset route compresses on the fly (P41 T41.3, D38's first case) |
| U13 | A typed client config section for Reverb (key, host, port, scheme). Whether one exists today is unverified. | P38 without reading `REVERB_*` env vars | not needed: `config().broadcasting.connections["reverb"]` is a typed `Reverb { app_id, key, secret, endpoint, timeout }` since 0.1.2 (`LR/crates/core/src/config/broadcasting.rs:127-139`) |
| U14 | `EmailVerification::url_for(handler, &user)`: a verification link to a route the caller names, which `verify()` already accepts, without a `MustVerifyEmail` startup check that demands the app's own verify page. Today `url` targets only the page marked `verify_email`, and the link's `{hash}` is private (`REG/laravel-rust-0.1.2/src/auth/verification.rs:144,230`); unchanged on `0.x` on 2026-12-03. | P14: a panel-owned verify route, so a panel-only app needs no verify page of its own | filed upstream: [#677](https://github.com/laravel/rust-framework/issues/677), with the PR [#682](https://github.com/laravel/rust-framework/pull/682) |
| U15 | A timebox for `Passwords::send_reset_link_with`, or a public `Timebox`, so a reset request for an existing account takes as long as one for an unknown email. Laravel's `Timebox` does this, and Filament wraps the request in it (`F6/packages/panels/src/Auth/Pages/PasswordReset/RequestPasswordReset.php:76`); laravel-rust 0.1.2 to 0.1.4 and `0.x` on 2026-12-03 have none. | P14 T14.1: reset requests that are equal in timing as well as content | filed upstream: [#678](https://github.com/laravel/rust-framework/issues/678), with the PR [#683](https://github.com/laravel/rust-framework/pull/683) (`task::timebox`) |
| U16 | First-party two-factor authentication: TOTP, recovery codes and a login that waits for the second factor, as [#269](https://github.com/laravel/rust-framework/pull/269) implemented (`#[derive(TwoFactorAuthenticatable)]`, `TwoFactor<U>`). #269 was closed unmerged on 2026-11-26, and [#505](https://github.com/laravel/rust-framework/issues/505), which asked to revisit it, was closed on 2026-12-02 as covered by it; 0.1.2 to 0.1.4 and `0.x` (v0.1.5) on 2026-12-03 have no TOTP. | P15: its derives and TOTP move to the framework, and Halogen keeps the challenge, the gates and the UI | closed upstream; ask again with P15 as the use case |
| U17 | Model global scopes, so a condition such as a tenant's applies to every query of a model, `#[model]`'s generated finders included. None in `0.x` on 2026-12-03. | P16: host queries outside the panel scoped to the tenant without `halogen::tenancy::key` | tracked upstream: [#451](https://github.com/laravel/rust-framework/issues/451) (open) |
| U18 | `Auth::find(id)`, or a public handle on the guard's `UserProvider`, so a package can load a user by ID through the guard's own provider. `Auth` has no lookup by ID in 0.1.2 or `0.x` on 2026-12-03 (`LR/crates/http/src/auth/guard.rs:379-592`). | P15 without a lookup generated by its derives | todo |
| U19 | Session blocking for concurrent requests, as Laravel's `Route::block()`: `StartSession` writes the whole session back at the end of each request, so an overlapping request loses or repeats a save's flash, or undoes a logout | Toasts across saves and background reloads (Halogen holds its background reloads while a save is in flight, `lib/writes`) | filed upstream: [#676](https://github.com/laravel/rust-framework/issues/676), with the PR [#684](https://github.com/laravel/rust-framework/pull/684) (`Route::block`, `SESSION_BLOCK`); once it lands, the panel's routes block their session and `lib/writes` goes |
| U20 | `Passwords<U>` outside a request extractor, from the container, as Laravel's `Password::broker()`: it implements only `FromRequestParts` in 0.1.2 and on `0.x` (v0.1.5) on 2026-12-03 (`LR/src/auth/passwords.rs:108-127`), so an action, a job or a command can't send a reset link. No upstream issue or PR asks for it (searched 2026-12-03; [#559](https://github.com/laravel/rust-framework/pull/559) adds only `delete_token`, and [#703](https://github.com/laravel/rust-framework/issues/703) is about the token store). | `InviteStaff`'s invitation as a reset link (P51 T51.6) | todo |
| U21 | A `config::Section` trait with `from_env`, which `#[derive(Section)]` implements, so that a package can bound a type by it and discover one type's section generically. In 0.1.2 to 0.1.4 and on `0.x` (v0.1.5) on 2026-12-04, `Section<T>` is a request extractor struct, and the derive generates `Default` and an inherent `from_env` (`LR/crates/core/src/config/section.rs:51`). No upstream issue or PR asks for it (searched 2026-12-04). | P18: D32's `type Config: Section` bound, and a panel that discovers each plugin's section itself, so that a plugin crate needs no service provider of its own for it | filed upstream: [#831](https://github.com/laravel/rust-framework/issues/831), as a `FromEnv` trait that `#[derive(Section)]` implements and `Config::set_from_env::<T>()`. The implementation is on the fork's `config-section-trait` branch; GitHub refused to open its PR from the fork on 2026-12-04 |
| U22 | A public NULLS FIRST/LAST order on the query builder, emulated where an engine lacks it; today only distance ordering emits `nulls last` (`REG/laravel-rust-database-0.2.0/src/db/builder/compile.rs:287-292`). No upstream issue or PR asks for it (searched 2026-12-04). | P45 T45.5: one NULL order on every engine (D41) | filed upstream: [#872](https://github.com/laravel/rust-framework/issues/872). Halogen orders by `column IS NULL` first with the public builder on every engine (D38's first case), and moves to the builder's order once it lands |
| U23 | Case- and accent-insensitive Unicode matching on SQLite: a registered folding of case and accents, since SQLite's `LIKE` folds ASCII case only (`compile.rs:532-566`). The public API can't register a function on SQLite's pooled connections, and SQLx's `SqliteConnectOptions` offers only collations, which `LIKE` ignores. No upstream issue or PR asks for it (searched 2026-12-04). | P45 T45.3: one search semantics (D41), on SQLite | filed upstream: [#873](https://github.com/laravel/rust-framework/issues/873). SQLite's folding waits for it (D38's second case): its search ignores ASCII case only, and the Vietnamese search tests are ignored on SQLite |
| U24 | A transaction behaviour option (`IMMEDIATE`) on SQLite, which drops `FOR UPDATE` (`compile.rs:318-321`) | P45 T45.4 | tracked upstream: [#466](https://github.com/laravel/rust-framework/issues/466), with the PR [#482](https://github.com/laravel/rust-framework/pull/482) (a connection's `transaction_mode`, as Laravel's). Meanwhile each of the panel's write transactions takes the write lock with a write that changes no row (D38's first case); once it lands, the docs ask SQLite hosts for `IMMEDIATE` and that write goes |
| U25 | Authentication events (login, failed login, lockout, logout, password reset), which laravel-rust 0.2 doesn't dispatch | P46 T46.4 reuses them instead of its own: until then it dispatches its own from the panel's handlers (D38) | tracked upstream: [#411](https://github.com/laravel/rust-framework/issues/411) (open, searched 2026-12-04), the session guard's `Attempting`, `Failed`, `Login` and `Logout`; it has no lockout or reset events, which Halogen keeps |
| U26 | Maintenance mode with a bypass secret and `Retry-After`; laravel-rust has only a doc example (`LR/crates/http/src/http/mod.rs:72-94`) | A panel 503 page (v1 audit OPS-04) | todo (search first) |
| U27 | Immutable caching for a package's hashed asset files, not only those requested with the `?id=` that `vendor_asset` gives: `routing().assets()` sends `no-cache` for any other URL (`REG/laravel-rust-http-0.2.0/src/routing/assets.rs:82-91`, the same on `0.x` on 2026-12-03), so the chunks that a bundle imports by their hashed names are revalidated on every load. No upstream issue or PR asks for it (searched 2026-12-05). | P41 T41.6 through `routing().assets()`, without the panel's own asset route | todo. Meanwhile the panel serves its bundle from its own route (P41 T41.3, D38's first case) |
| U28 | A CSP nonce for the debug error page, so it works under a strict `script-src` and `style-src-elem`: the page inlines its `<style>` and `<script>` with none, on 0.2.0 and on `0.x` on 2026-12-04 (`REG/laravel-rust-http-0.2.0/src/errors/page.rs:26-45`, `renderer/page.html:7-8,58`), while `view::csp_nonce()` holds the request's. No upstream issue or PR asks for it (searched 2026-12-04; [#374](https://github.com/laravel/rust-framework/pull/374) nonced only the Vite tags). | P46 T46.6, which exempts the debug page of a server error from the panel's policy meanwhile (D38: Halogen can, with the public API); the page inside Inertia's error dialog takes the document's policy either way | filed upstream: [#871](https://github.com/laravel/rust-framework/issues/871), with a fix on the fork's `error-page-csp-nonce` branch for the maintainer to open as a pull request |
| U29 | Pivot columns on `belongs_to_many`, morph relations and `HasOne`, if laravel-rust lacks them | P9 T9.5, P28 T28.4 (`MorphToSelect`), P32 T32.6 (has-one layouts) | verify first, then ask |
| U30 | Full-text search on SQLite: `db::search` over an FTS5 index with the `unicode61` tokenizer and `remove_diacritics`, and `table.full_text` creating it; `db::search` runs on Postgres, MySQL and MariaDB only (`LR/docs/queries.md:475`) | P40 T40.1: SQLite's large-table search (D41) | todo (search first) |
| U31 | `refresh_database` on a SQLite file: a test frees its slot's lock file when its application drops, before the pool's pinned connection has closed and rolled back, so the next test that takes the slot finds it locked and fails to boot ("database is locked" on `DELETE FROM refreshed_database`) when tests run in parallel (`REG/laravel-rust-database-0.2.0/src/db/migrations/refresh.rs:282-321`, the same on `0.x` on 2026-12-04). Hold the lock until the connection closes. No upstream issue or PR asks for it (searched 2026-12-04). | P45 T45.2: the demo's suite on a SQLite file; CI uses an in-memory database per test until then | tracked upstream: [#407](https://github.com/laravel/rust-framework/pull/407), another contributor's open pull request with the same cause and a fix through `BEGIN IMMEDIATE` |
| U32 | A case-sensitive `contains` on every engine: on SQLite, `like_case_sensitive` becomes a `glob` whose pattern can't hold a literal `%` or `_` (`compile.rs:1524-1545`), and `like_text`'s escaping is crate-private. No upstream issue or PR asks for it (searched 2026-12-04). | P45 T45.3: `without_search_folding()` on SQLite | filed upstream: [#874](https://github.com/laravel/rust-framework/issues/874), with a fix on the fork's `case-sensitive-contains` branch for the maintainer to open as a pull request. Halogen's exact search writes `instr(column, ..)` with a literal that `AnyConnection::escape` escapes on SQLite meanwhile (D38's first case) |
| U33 | MCP servers in the framework: [#321](https://github.com/laravel/rust-framework/pull/321) ("Add MCP servers", the port of laravel/mcp on rmcp; stacked on [#320](https://github.com/laravel/rust-framework/pull/320), with the conformance suite in [#322](https://github.com/laravel/rust-framework/pull/322)) or the alternative [#595](https://github.com/laravel/rust-framework/pull/595). Neither had landed on 2026-12-05. | P55 T55.1 on the framework's MCP and its `app.mcp(..)` test client; P57 T57.5's `servers.local(..)` | tracked upstream (open). Until it lands, P55 mounts rmcp 3.x with the public API, carrying the request's context with `Context::scope` (D38's first case) |
| U34 | A route served by a Tower service, with the request's `Context` in its extensions: [#520](https://github.com/laravel/rust-framework/pull/520) | P55 T55.1 mounting rmcp's `StreamableHttpService` without a forwarding handler, while U33 is open | tracked upstream (open). Without it, a handler forwards the request with `ServiceExt::oneshot` |
| U35 | Request guards for an OAuth resource server: [#340](https://github.com/laravel/rust-framework/pull/340) (a guard shapes its 401 with `WWW-Authenticate` and its 403 `insufficient_scope`, and shares the token's scopes, client and audience), and composable, optional guards ([#463](https://github.com/laravel/rust-framework/issues/463), [#548](https://github.com/laravel/rust-framework/pull/548), [#624](https://github.com/laravel/rust-framework/pull/624)) | P54 T54.4 as a `RequestGuard` behind `Authenticate::via` | tracked upstream (open). Until then the MCP route answers its own challenges with the public API (D38's first case) |
| U36 | Personal access tokens, as Sanctum's: issue with abilities and an expiry, store a hash, revoke, prune, check abilities. Taylor Otwell's [#268](https://github.com/laravel/rust-framework/pull/268) built them and was closed on 2026-11-26 when its base branch `1.x` was deleted, with no comment; `0.x` has only the hand-written guard of its auth guide (`LR/docs/authentication.md:474-527`). #463 composes guards but issues no token. Searched 2026-12-05 (`sanctum`, `api token`, `access token`, `personal access`, `bearer`). | P54 T54.2 on the framework's tokens | todo: draft `personal-access-tokens.body.md`. Halogen ships its own host-generated store meanwhile (D38's first case), in #268's token format |
| U37 | An OAuth 2.1 authorization server, as Passport's, profiled for MCP: authorization code with PKCE, Client ID Metadata Documents with SSRF defences and Dynamic Client Registration as a fallback, RFC 8414 metadata, RFC 8707 resource indicators bound to the audience, the RFC 9207 issuer, rotating refresh tokens, revocation, a consent hook the application renders, and the RFC 7523 JWT bearer grant with the ID-JAG profile of MCP's Enterprise-Managed Authorization extension. Nothing upstream asks for it (searched 2026-12-05: `oauth`, `passport`, `authorization server`, `authorization code`, `pkce`, `jwt`). | P54 T54.5: OAuth for MCP hosts; T54.7: enterprise-managed authorization | todo: draft `oauth-authorization-server.body.md`; Halogen opens the pull request ahead of wave S. If it hasn't merged when P54 T54.5 starts, Halogen builds its own server on the public API and moves to the framework's when it lands (D38's first case, D48) |
| U38 | Input requests and tasks in the framework's MCP: MCP 2026-07-28's multi-round-trip `input_required` results with form and URL elicitation and signed `requestState`, and the `io.modelcontextprotocol/tasks` extension. #321 says "Not included yet: OAuth, elicitation, sampling, and tasks". Searched 2026-12-05 (`elicitation`, `mcp tasks`). | P55 T55.5's confirmation and tasks on the framework's MCP | todo: draft `mcp-input-requests-and-tasks.body.md`, to file once U33 lands. On rmcp, Halogen uses its `elicitation` and `request-state` features meanwhile |
| U39 | Laravel Boost: [#571](https://github.com/laravel/rust-framework/pull/571), a local read-only MCP server for coding agents, stacked on #320–#322 | P57 T57.5 inside the developer's Boost set-up | tracked upstream (open). P57 T57.1–T57.4 run without it in wave I |
| U40 | Package resources for Boost: a crate ships guidelines, skills and tools that `boost:install` discovers, as PHP Boost's "Third-Party Package AI Guidelines" and "Third-Party Package Skills" do ([Boost](https://laravel.com/docs/13.x/boost)). #571 has no such hook. Searched 2026-12-05 (`boost`, `guidelines`, `skills`). | P57 T57.5: Halogen's skill and guideline through Boost | todo: draft `boost-package-resources.body.md`, to file as a comment on #571 or once it lands. `halogen:install --agents` writes the skill meanwhile |
| U41 | An AI package in the framework: providers, tools, streaming in the AI SDK's UI message stream, structured output, with a host-chosen provider and no database driver required. [#799](https://github.com/laravel/rust-framework/issues/799) proposes laravel-ai-rs (not on crates.io, on laravel-rust 0.1, a database feature by default) and had no answer on 2026-12-05. Searched 2026-12-05 (`AI`, `AI SDK`, `llm`, `openai`, `anthropic`). | P56 T56.4's provider layer | tracked upstream (open issue): a comment supporting #799, drafted as `ai-package.comment.md`, is posted after the maintainer's review. P56 uses rig-core until the framework ships its AI package, then switches to it (D38's first case, D51) |
| U42 | A typed link from a `#[belongs_to]` relation to its foreign-key column, such as an associated `Column<Post, i64>` for `Post::user`, so that a package can write a relation's key through the model's setter while its builder takes the relation. The definition's foreign key is internal (`__relation`, `REG/laravel-rust-model-macros-0.2.0/src/relation.rs:1035-1071`), and `Model::META`'s `relations` names are text, read at run time; [#679](https://github.com/laravel/rust-framework/issues/679) describes columns' types and relations at run time, not a typed column (searched 2026-12-04). | P52 T52.2: `Select::relationship(Post::user, User::name)` through the relation, on the post's Author, Category and Reviewer selects | todo. Meanwhile the select keeps its foreign-key column, typed by the related model's key and checked at boot against the model's `#[belongs_to]` relations (D38's first case); an action's input, which has no relations, keeps that form |
| U43 | Model queries that read some of a model's columns: a projection whose unread fields stay unloaded, and eager loads limited to chosen columns, as Laravel's `with('user:id,name')`. Model queries select every column and expose no `select` in 0.2.0 and on `0.x` on 2026-12-05 (`LR/docs/models.md:481`), and an eager load reads whole related rows; [#886](https://github.com/laravel/rust-framework/pull/886) names the model's columns but still reads all of them. No upstream issue or PR asks for it (searched 2026-12-05). | P47 T47.2: the list's select list from its shown columns, and eager loads of key and title, on the posts list and export (no `posts.content`, no `users.password`) and the Comments Post, Posts Author and Category filters | todo |
| U44 | An exact average of a `Decimal` column: `Builder::avg` and `Expr::avg` cast to `double precision` and return `f64` in 0.2.0 (`REG/laravel-rust-database-0.2.0/src/db/builder/execute.rs:421`, `compile.rs:657`), so an average of money rounds past about 15 significant digits. No upstream issue or PR asks for it (searched 2026-12-05). | P52 T52.1: `Stat::avg` and `Trend` averages of a `Decimal` as exact as its sums; the demo has no `Decimal` column, which its coverage map lists under "Not placed" | todo |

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
