---
name: testing-halogen
description: Verify Halogen with unit and compile-fail tests, renderer contracts, generated schema and conformance, Shop doctests and docs preview scenes, typed Forge feature tests across database engines, and browser accessibility and visual checks. Covers tenant and panel scope, asynchronous fakes, export planning and failures, generated artifacts, screenshot sizing, selectors and safe local environments. Use for test changes, lane verification and diagnosing failures.
---

# Verifying Halogen

Test behavior at the layer that owns it and on the domain record that needs it. Follow `AGENTS.md` for what deserves a test and where it belongs. Read the implementation alongside `docs/testing/index.md` for Halogen's typed kit. Read the vendored `testing-laravel-rust-apps` skill for the installed framework's APIs: `#[laravel::test]`, acting_as, factories, fakes, app.job/app.callback and freeze_time.

## Select the test layer

| Layer | Sources and purpose | Command |
|---|---|---|
| Pure logic | Crate `#[cfg(test)]` modules | `cargo test -p <crate> --lib <name>` |
| Rejected programs | halogen/halogen-macros trybuild fixtures under tests/ui | `cargo test -p halogen -p halogen-macros --test ui` |
| Renderer contract | halogen tests/renderer, custom_page_actions under custom-components, dashboards and support fixture; real bundle in halogen-react | `cargo test -p halogen --test renderer`; `cargo test -p halogen-react --test conforms` |
| Package fixtures | Panel/tenant rules and features with no honest Forge placement, including guest_access, accounts, schema_pages/TableSource and store_resources | `cargo test -p halogen --test <file>` |
| Generated wire types | halogen-schema/src/typescript.rs writes core schema.gen.ts and page props | `cargo test -p halogen-schema` |
| Corpus | Real-builder cases in halogen/tests/corpus.rs, frozen checksums/query rules in schema, rendering through every supported version | `cargo test -p halogen --test corpus`; `npm test --workspace @halogenhq/react -- corpus` |
| Custom elements | Framework-free conformance/elements through runElements | `npm test --workspace @halogenhq/react -- corpus` |
| Docs structure | halogen/tests/docs.rs: navigation, metadata, links, fences/previews, attachment and coverage map | `cargo test -p halogen --test docs` |
| Docs compilation | Shop's library app and src/docs attachments, including READMEs | `cargo test -p halogen-shop --doc`, optionally filtered by `forms::TextInput` |
| Docs scenes | Shop build.rs/test extraction and committed previews; React's src/previews.test.tsx | `cargo test -p halogen-shop --test docs_previews`; `npm test --workspace @halogenhq/react -- previews` |
| Domain features | examples/demo/tests/<area> | `cargo test -p halogen-demo`, or an area with `--test posts` |
| Engine behavior | PostgreSQL/MySQL/MariaDB/SQLite, CI oldest/latest supported releases and E2E smoke | Demo default Postgres, or `--no-default-features --features mysql` / `sqlite` with explicit DATABASE_URL |
| Frontend | Core Node Vitest, renderer jsdom Vitest, workspace tsc including page-map proofs | Root `npm test`; `npm run types:check` |
| Static gates | Neutrality and workspace checks | Root `npm run check` |
| Browser | Demo Playwright, accessibility, delivery and Linux-image visuals | Run from examples/demo/e2e as below |

Install the root workspace with `npm ci`, using its single lock file. Root check runs neutrality before workspace formatting/lint, strings, agent/replaced-library absence, registry/value checks and E2E selector lint. Root types:check/test/build run workspace scripts; select a workspace with `--workspace <name>` for targeted work.

### Review generated output

A stale generated artifact makes its generating test write the result and fail. This applies to wire types, corpus, role snapshots (`examples/demo/tests/snapshots/<slug>.<role>.json`) and docs scenes. Review the diff, rerun and commit the generated files with their sources.

Frozen corpus files retain their released checksums. A changed checksum can indicate a broken released contract; don't rewrite it to pass. Put additional frozen-version cases in separate files and append checksum entries. Existing v1 additions include chart-widgets, file-upload-handling, filter-forms/layouts, list-items/modes, saved-views and table-pagination/query.

Use `TRYBUILD=overwrite` to bless stderr only with committed Cargo.lock and the toolchain pinned by the minimum CI leg in `.github/workflows/tests.yml`. Retain the compiler's and framework's actual wording. Other CI legs set HALOGEN_SKIP_COMPILE_FAIL=1.

After a core or renderer code change, build and commit `crates/halogen-react/dist` and the demo theme (`npm --prefix examples/demo run build:theme`). Feature and browser tests consume these artifacts; CI detects drift in both.

Core tokens.test measures D45 variables in Node for both themes and densities, including coarse overrides. Text requires 4.5:1 contrast. Control boundaries, rings, strong borders, selected fills and chart marks require 3:1, with opacity blended before comparison. Decorative borders have no minimum. The test also checks consistently smaller compact sizes, 24px mouse targets, 44px coarse targets, 16/24/32px page padding, a 14rem column minimum, 320px aside, 1280px content, topbar and layer order. Correct token values when these checks fail.

## Shop samples and docs previews

Shop (`examples/shop`, library `app`) compiles guide and README samples. The Forge owns feature tests and has no library docs harness. Read `writing-halogen-docs` and its Shop reference for sample authoring, domain values and whole-page rewrites. Application fences use `rust,standalone_crate`, hidden `# use app::*;` and an item-only hidden main. Test fences use `rust,no_run,test_harness` with app imports. An unbuilt API needs `rust,ignore` backed by an unfinished roadmap phase.

The structural test checks required and allowed front matter, nonempty pages, navigation, links and anchors, rejected words in prose/title/description/preview alt, fence languages and attributes, coverage links and Shop attachment. Shop doctests compile the samples. Use `-- --list` to confirm that rustdoc collects a sample at its source line.

Request one preview on a fence with `{preview="<alt>"}`, optionally with `title` in the same braces after the language. Each key is accepted once, and no other key is accepted. Values cannot contain double quotes or backslashes, including escaped ones: embedded quotes can make rustdoc silently omit a sample. A preview needs nonempty alt text, a compiled `rust,standalone_crate` sample and a committed scene. It cannot use compile_fail. Supported sections are forms, tables, infolists, actions, dashboards-and-widgets, resources and notifications. Front matter accepts no page-level preview key.

### Extraction and scene generation

`examples/shop/build.rs` parses pages with pulldown-cmark and counts every fenced code block from 1. Each marked scene is named `<section>/<page>/<n>`. The third fence of the text-input page produces `forms/text-input/3`, regardless of earlier previews. Extraction restores hidden rustdoc lines (`# `, lone `#` and escaped `##`), then syn reads the builder into modules under OUT_DIR. `examples/shop/tests/docs_previews.rs` includes and compiles those modules; scene functions call the sample's own builder.

The section's Kind selects the extraction and record state:

- Forms, lists and infolists accept the corresponding resource builder (any resource for lists), a free form/table/infolist builder or one component expression in main. Free table/infolist builders and column/entry expressions get a generated resource with the model's Shop policy, allowing relations to resolve. A free builder's return type identifies its model; an expression's first Model::column path identifies its model.
- Forms use the first sample record on Edit after format_states, or empty Create for a locally declared Input struct. Infolists use the first record and repeatable View states. Lists use all records, except samples explicitly describing an empty state use none.
- Actions use the first Action<R>/ResourceAction<R> implementation and open its modal or confirmation through the real runner. Record actions use the last sample record, an open Shop order. Resource actions use the list header.
- Widget free functions return database-free stats overview, stat/array or chart content, including supported Result wrappers. Resources read a resource impl and choose View/Edit/Create/Index from its infolist/header builders or the docs page; View uses the first record and Edit the last.
- Notifications use the first Notification::new chain before send/send_to_database/broadcast. Literal builders work. Referenced plain string/integer/bool parameters receive defaults; computed locals, record/user parameters and self receive no value. Extraction serializes a toast without delivering it.

Sample implementations supply seed-derived records, loaded options and relationship labels keyed by path. Repeater and builder paths include items.product_id/page.product.product_id. Repeatable entries wrap each item as `{ "values": …, "urls": {} }`.

For scenes with records, list_state applies default sort and following levels, group, default filters and requested tab badge counts. chosen_query supplies an illustrative user sort or group. Prepared records are filtered and sorted with key tiebreaks, with groups and counts supplied as server props. Date groups and scene-specific query-filter/tab predicates have explicit implementations. Keep those implementations faithful when extending cases; the frame makes no database query or server visit.

```shell
cargo test -p halogen-shop --test docs_previews
```

The test compares JSON semantically, writes missing or changed scenes under examples/shop/previews, removes obsolete files and fails on drift. Its `missing` check walks named fields, columns and entries through layouts against record top-level keys. It checks an Edit/View record or the first list record. Named containers own nested values, so inspect their items and later list rows yourself. Empty lists, empty Create forms, action inputs, widgets and notification toasts skip the record-value check. Supply absent values in the model's Sample rather than changing the docs builder to conceal them.

Review generated and deleted scenes, fix missing data and rerun until clean. Commit scenes with their pages. Generation proves serialization, not appearance, callbacks or server interaction. Record-dependent state/default_with/icon_using callbacks don't run; an Edit default doesn't illustrate Create behavior. Conditions need the referenced fields in the form. Leave a sample unmarked if its option cannot appear. Providing another sample requires rewriting the complete page.

### Renderer checks and screenshots

```shell
npm test --workspace @halogenhq/react -- previews
```

`packages/react/src/previews.test.tsx` eagerly loads all committed scenes, requires at least one and mounts each through scenePage/SceneView in `preview/scene.tsx`. The frame and conformance share that binding. The test waits for lazy drawing and nonempty body text and rejects unknown components and console errors. Widget scenes disable ResizeObserver so Recharts uses its initial jsdom size. A lone icon provides no text to wait for.

Toast cases compensate for jsdom's absent layout by stubbing `scrollHeight`/`offsetHeight` and using a ResizeObserver that reports each target when observation starts and when the test requests it. They check that the scene box takes the toast's content height during entry and follows later changes to its parts, such as a font loading or a frame narrowing.

The `atRest` cases stub animation frames, fonts, `getAnimations` and the loading count. They check that `preview/rest.ts` waits for loading, fonts and successive finite animations, while ignoring an endless spinner. A mounted toast scene also delays `toast()` through a `vi.mock` of `@/lib/toast`, representing a late icon or actions chunk, to check that rest waits for the toast. `src/components/suspense.test.tsx` verifies the loading count: a boundary from `@/components/suspense` counts while its fallback shows, until its content appears. These checks don't establish browser geometry or correct alt text.

Build the frame with `npm run build:preview --workspace @halogenhq/react -- --outDir <folder>`. Inspect `?scene=<section>/<page>/<n>` in both appearances at the site's measured docs columns: 286px below `md`, 433px from `md` to `xl` and 661px from `xl`. Posters and reserved heights use these widths; the widest docs column is 898px.

Capture after the frame posts `{ halogenPreview: { ready: true } }`. Loaded alone, its parent is its own window, so a `message` listener there receives the post. Readiness requires the first render committed and a drawn frame with no loading content, font loading or running finite animation. Loading includes Suspense fallbacks, icon placeholders and toasts waiting for code; a toast's entry is a finite animation. Use the document height posted by ResizeObserver for the screenshot and measure again after each width change. A tall arbitrary viewport misrepresents dialogs and toasts fixed to its edges. Action and notification scenes reserve measured overlay/stack height, and the frame removes the shell's full-window minimum.

A height change after `ready` without input is a scene defect: the site has already shown its reserved resting height. Serve the built frame with `vite preview --config vite.preview.config.ts --outDir <folder>` on a free port to investigate. Delay chunks and fonts with Playwright's `page.route`, for example `notification-actions-*.js` and `*.woff2` in a toast scene, and record messages. The scene must be drawn when `ready` arrives, with no later height message.

Compare labels, values, icons, colours, disabled states, density and nesting with the alt text. Toast previews persist at rest at the default bottom-end position; they cannot demonstrate expiry. An option requiring a 48rem/56rem container or the `md` viewport appears at best in the widest docs columns and never in the 286/433/661px posters, so it gets no preview marker. The docs skill governs authoring; the frontend skill governs the frame protocol.

## Renderer contracts and conformance

The static fixture at halogen/tests/support/renderer is test-only. It checks neutral panel root/import-map/vendor delivery, refusal without a renderer or with incompatible schema/missing files, custom-page header actions and non-dashboard home behavior. Keep it aligned with the contract. The real renderer separately passes assert_renderer_conforms.

Framework-free runCorpus/runElements take a renderer mount binding. React's corpus.test.tsx uses scenePage/SceneView to draw actual forms, infolists, lists/relation tables, widgets, render hooks and custom-page actions. Suites use Testing Library DOM events and reject console errors and WCAG 2.2 A/AA axe violations.

Query by role, label and text. A data-halogen hook is allowed with whole-text assertions when the hook itself is under test, as with chart labels; corpus checks reject other query kinds. runCorpus retains every supported version and N-1 behavior and checks lucide against LUCIDE_VERSION. runElements checks naming, properties, change/blur/live field state, column/entry values, widget/hook props and page layout/header actions. Shared shell, tenant and navigation props need renderer and browser tests outside the content corpus.

Wait for lazy controls, layouts, actions, entries and table parts before synchronous queries in cold and warm runs. Put renderer-specific behavior in Vitest. Neutral crates and packages cannot name react/tsx/jsx/vue/svelte, including in tests, messages and manifests, or depend on their adapters. Use neutral fixture names and retain root neutrality gates.

## Package fixtures for panels and tenancy

Fixture users implement Authenticatable and a UserProvider that returns nobody; requests authenticate with acting_as. Constant FORGE/ANVIL tenants implement RouteModel/RouteParam/HasKey/Tenant. Store resources use in-memory container stores and the resource macro, keeping halogen free of database drivers.

| Fixture | Rule |
|---|---|
| panels | Distinct PanelId types with one user type, handlers, url_in and page registration; second panel via panel::<Write>() |
| actions_in_panels | Action placement per panel, 404 outside registration, both runs in one typed-kit test |
| tenancy | 404 for missing/nonmember, default redirect and waiting-member registration/403 |
| tenant_domain | Explicit tenant hosts, absolute redirects and panel-owned APP_URL pages |
| billing | Subscribed Forge versus unsubscribed Anvil |
| discussions_in_panels/activity_log_tenants | Tenant-keyed storage/delivery/access and activity context |
| tenant_isolation | Isolation/ownership helpers on scoped stores and should_panic for omitted tenancy::key |

StoredRecords reads persistence. columns! implements it for models; fixture rows implement it manually. Choose a tenant with app.halogen().tenant(&FORGE) or an explicit URL. Send x-inertia and page().version on Inertia visits to avoid 409. For page-returning writes use submitted_from; JSON requests accept application/json. Follow redirect-flashed toasts with cookies into a Halogen page before calling assert_notified.

## Domain tests in The Forge

Place behavior under examples/demo/tests/<area> on the magazine record that needs it. Its README records personas, logins, layout, coverage and each typed helper's first use; keep those inventories aligned. Consult halogen-components for placement. Test-local resources are fixtures of misuse, hostile configuration, races or security opt-outs. Use crate fixtures for features without an honest magazine placement; TableSource pure logic also has source.rs unit tests.

Each area is a test crate with main/topic files and support: posts, comments, taxonomy, events, audience, media, staff, activity, pages, panel, tenancy and portal.

| Area | Coverage |
|---|---|
| tenancy | Every title-owned resource's isolation, membership, forged ownership/related keys and title-aware background work |
| portal | Magazine login/drafts/signup/waiting state/title switch/SubmitForReview across panels |
| posts/uploads, events/slides | Cover/content images and meetup slides |
| events/speakers, audience/issues | Nested headshots/sponsor logos |
| posts/table | Weekly groups, multi-sort/tabs/custom reading-time/query filters |
| comments/queue | Moderator-zone day groups and cursor scroll |
| audience/subscribers | Column searches/builder segments/paging/matching-record exclusion/queued unsubscribe |
| taxonomy/categories | Client sorting/search |
| posts/comments saved_views | Shared/private/default views scoped by title |
| posts/audience export/import | File and row workflows |
| pages dashboard/calendar | Dashboard and handlers in both panels |
| panel boot_check/doctor | Nullable cursor refusal and index requirements |

Smoke tests run assert_resource_smoke for allowed roles and check denied roles. Install tests run generators against fixtures, including renderer/theme/panel. Redirects plugin tests use assert_plugin_conforms with a custom-element notice across renderers. Record added resources and helpers in smoke coverage and the README maps.

Include `#[path = "../support/mod.rs"] mod support;` in each area. Shared support supplies forge/anvil, verified MFA staff and Masthead role matrices, ActingAsStaff for requests/form actions/state, challenge constants/execution, draft/pending_comment/new_post defaults, query listening and failing notification storage.

### Context and deterministic records

Staff requests choose tenant(&forge) at /admin/forge. Attach nonadmin members to Anvil; admins reach every title. Login, challenge, confirmation and ending impersonation stay at /admin. Create owned records with an explicit publication or recycled forge factories so nested factories share the title. Otherwise an isolated factory creates another title and can leave the expected list empty.

For direct resource methods, resource/page/action URLs and QueuedImport::store outside a request, enter `app.halogen::<User>().tenant(&forge).scope(async || ..)`. export_rows/export_rows_with/import_row enter their TestPanel context themselves. Origin restores panel and tenant for queued jobs, callbacks and workflow steps, so app.job/app.callback/run_import_workflow/deliver_discussion_notification need no additional scope. Host jobs inherit hidden context. Admin smoke uses the default tenant and recycled records; a missing default panics.

For each owned resource, use assert_tenant_isolation with a foreign row and assert_tenant_owns with a forged owner and foreign related IDs. Ownership checks clear filters and cover a tab so default-hidden rows count. Shared without_tenant_scope resources (staff, meetups, venues, agenda items and redirects) omit those helpers with a coverage-map explanation. Portal tests use panel::<Write>().tenant(&forge), Vietnamese and acting_as without MFA. Exercise shared actions in both panels and denial outside registration. Saved views and widget caches remain tenant-specific.

Set DATABASE_URL explicitly: test PostgreSQL, mysql:// or mariadb:// with mysql, or sqlite::memory: with sqlite. refresh_database creates suffixed databases and leaves the named database intact. SQLite tests use independent in-memory databases (U31). Check portable ordering and search: NULL last, MySQL/MariaDB accent/case folding and SQLite ASCII case folding (D41). Cover SQL date buckets/grouping, cursors and views on each engine. Give searched emails explicit values to avoid factory matches.

Freeze time for windowed throttles. The sixty-per-minute upload test sends 61 requests in one frozen minute. Set viewer and panel zones explicitly; The Forge defaults to Asia/Ho_Chi_Minh, and date-group tests cover Hanoi and Berlin.

### Requests and assertions

Use typed requests such as tenant(&forge).index::<PostResource>(), FormData::new().set(Post::title, ..) and call_page_action::<SettingsPage, PurgeCache>(()). The framework's assert_inertia().component searches host resources/js/pages and does not suit panel pages.

Sort and filter with typed columns and relations: sort, filter, sort_relationship and filter_relationship. Use filter_named for renamed/query filters and sort_computed for computed columns. Multi-sort, groups, tabs, column search and cursors use query pairs. Custom form and query-builder filters use nested JSON constraint/operator/value keys and .inverse. Encode Or positions as keyed objects so arrays don't collapse to []. Check cursor scroll/merge metadata; client props retain all records. Matching bulk helpers accept all-match or except keys.

save_view takes a SavedViewChoice with name/default/shared/layout; update_view takes SavedViewChanges and delete_view an id. Writes redirect back from lists; another owner's view returns 404. Partial default-view tests need full X-Inertia/version/component/data headers. Request form, filter and page options with their helpers and check tenant scope. Live-state helpers set typed fields and check assert_set/assert_not_set, with record context on Edit.

Upload multipart data to /admin/forge/uploads as staff with JSON accepted, naming resource+field and optional record/action or page. Use fake images and faked local/public storage, carry cookies and save returned tokens, including nested paths. Pending files live under halogen-tmp. Export helpers choose columns, format and keys; import helpers accept text, bytes or workbooks plus mapping. Row helpers cover transformations without queues or files. submitted_from produces redirect error bags; otherwise errors are 422 JSON. Derive denials from roles, membership and records, never email addresses.

assert_halogen reads known PageComponent props into Rust types and denies unknown fields; custom payloads remain unchecked. Prefer resource-typed assertions, action visibility/disabled/label/halt checks, widget visibility/data and saved_views/saved_view/missing. Use equals/has_count/missing for unsupported custom/shared/query/group/filter/scroll props. Role schema snapshots pin forms and tables. When diagnosing failures, inspect status, message, component and URL before props. A 404 often indicates nonmembership or a foreign-title row.

### Asynchronous work

Every async feature ships fake-based assertions (D35): write/security events, database/broadcast notifications, record broadcasts, queued actions/bulk batches, queued exports, workflow-started imports or stepwise execution, discussion notification/mail and panel-scoped activity presence/absence.

A queued export request dispatches a planning job. The plan rechecks panel access, tenant membership and the policy's export ability (`view_any`, then `export`) before reading record keys in the list's order. It freezes the keys on the files disk in ranges of at most 10,000 (`halogen::export::RANGE_ROWS`), then queues a batch with one job per range and its callback. Planning has a 30-minute limit (`halogen::export::PLAN_TIMEOUT`). A permanently failed plan, including a denial, timeout or storage error, uses its `failed` hook to send the initiator the "Export failed" database notification and delete the frozen ranges. A failed batch sends the same notification.

With queue::fake, retrieve the request's recorded plan through `queued_export_plan::<R, _>()` and run it with app.job before assert_export_queued or queued_export can find its batch. Use queued_export/queued_run to retrieve jobs and callbacks, then execute them one at a time with app.job/app.callback while records or access change between steps. Without the fake, the tests' sync queue runs the plan, batch jobs and callback during the request; check the resulting file and notification.

`examples/demo/tests/posts/export.rs` and `examples/demo/tests/audience/export.rs` run recorded plans through `queued_export_plan`. The audience tests also move a moderator to the editors' desk before planning: the plan fails, nothing is batched and no key is written. A permanent-failure case checks "Export failed" and deletion of frozen keys.

Check global_search through its typed assertion and role-specific results. acting_as bypasses the MFA challenge; staff helpers or with_multi_factor_challenge_passed satisfy it. Test challenges themselves with frozen time and app_authentication_code or the mail fake's email_authentication_code.

## Browser scenarios

Run Playwright from examples/demo/e2e, following its README's setup and build commands. Supply APP_KEY (its absence returns 400), an explicit DATABASE_URL created for the run and a free E2E_PORT from 8001 upward. Build the binary with the selected engine. The config refuses a missing DATABASE_URL, preventing use of the database in .env. It runs migrate:fresh --seed --force, serves with the sync queue and no Node on PATH, and logs mail links to SERVER_LOG. BASE_URL selects an existing seeded server with a matching log. Rebuild assets, theme and the demo binary for changes to reach it.

Projects enumerate renderers on successive ports. visual.spec.ts uses the matching Playwright Linux Docker image; other scenarios use local Chromium. Start Docker; run-server manages the visual browser 1000 ports above the demo. arm64 baselines match Apple silicon and CI. Images live under __screenshots__/{projectName}. `--project=react` selects both React projects without consuming following file arguments; visual.spec.ts selects visuals. Tag implementation-specific cases @react and exclude foreign renderer tags from the other projects. Untagged behavior, axe, public hooks and custom elements run everywhere. Support supplies the renderer ID for vendor paths.

Use getByRole/getByLabel/getByText. Query data-halogen only for its contract; raw CSS/tag/data-slot/lucide selectors are prohibited. Root/workspace/CI oxlint runs no-raw-locators with a deliberate public-hook allowlist. Extend it only for a warranted contract and never disable the rule per file. Shared semantic helpers are navigation, toast, records, columnHeaders and cards.

### Visual coverage

Run visuals on the untouched seed before mutations. Capture both themes at touch widths 390/768, mouse widths 1024/1280/1440/1920 and compact 1440. Cover auth/dashboard/topbar; cards/list/no-match; subscribers/comment filters/sheet/selection; Create/Edit aside/action bar and View; wizard/repeater/relation managers; action modal/sheet/delete; palette/toast/error/collapsed sidebar.

For full-page shots, use enough viewport height to stabilize the sticky topbar and actions, with separate shots for those parts. Compact captures set the density attribute as the panel does. settle waits for deferred props, scrolls remaining skeletons into view and returns to the top. Docs previews use the document-sized frame procedure above, not shell-page dimensions.

Seed dates are relative to the run day. Hide or mask content that follows dates, the calendar or the clock while preserving its geometry:

- The spec's `dated()` masks every `<time>`, the audience's monthly growth chart and this month's writer fees. visual.css holds `<time>` at one width and makes date-input text transparent while retaining its box.
- For a stat with `compare_previous`, visual.css hides the figure and comparison (`dl:has(> dt + dd + dd) > dd`) and holds both to one line. Their window counts back from the moment of the request across the seed's days, so the hour changes both values.
- The posts list's "Published per week" chart buckets into calendar weeks starting on Monday, so the weekday changes its bars. Hide its drawing rather than mask it: the edge also shows behind a phone's bottom sheet. Daily charts count back from the run day and remain visible.
- Hide category-axis text through data-halogen-chart-labels with visibility:hidden. Hide comment date titles through internal data-group-row because there is no public group hook.

Capture overlays without the underlying page. Use UTC/en-US/reduced motion and bypass CSP for visual.css; csp.spec checks the actual policy.

Baselines belong to each renderer project. For an intended visual change, run `npx playwright test --project=react visual --update-snapshots` in examples/demo/e2e. The config captures in its Playwright Linux Docker image and writes React's baselines. Inspect every changed image against its committed version. Refactors retain baselines.

### Isolation and diagnostics

Scenarios share a deterministic seed and run sequentially. Read existing data, use run-unique mutation names, count observed rows and restore seeded records. Required domain data belongs in the seed. Start each scenario with its coverage/mutations comment. Staff logIn lands at /admin/forge; tenancy scenarios switch to Anvil. Portal scenarios log into /login and reach /write/forge/drafts in Vietnamese. Labels come from halogen/vi.json or portal catalogs.

Support exports test/expect/logIn/finders/audit and errors/run/renderer fixtures. errors rejects console exceptions and Vite requests, except explicit regexes for deliberate failures. audit rejects serious/critical WCAG 2.2 A/AA violations, including target size. Create pages through browser.newContext because axe opens another page. Scroll lazy charts, managers and View entries into view before waiting. accessibility.spec measures non-text contrast absent from axe and 24px mouse/44px coarse targets. Inspect retained traces with playwright show-trace and expected/actual/diff images in test-results beside fixture output.

## Finish the authorized lane

Stop only processes you started. Never modify or serve ~/Workspaces/laravel-rust, use port 8000 or write the laravel database. Its --kill-others process group can terminate the maintainer's app when a child dies. Write only test databases belonging to your run.

Match verification to the change: unit tests for pure logic, compile-fail for introduced bounds, Forge behavior/denial/invalid-input coverage under the correct title and panel, and crate fixtures for contracts or unplaced rules. Owned resources need isolation, ownership and smoke checks; shared opt-outs need coverage-map explanations. Async work needs fake assertions and preserved panel/tenant origin. Page features need typed helpers.

Run the applicable conformance/renderer and semantic browser tests, inspecting appearance changes. Docs work requires structural checks and affected Shop doctests. Preview work also requires reviewed scene generation, a clean docs_previews rerun and previews.test.tsx. Keep generated types, corpus, snapshots, scenes and applicable dist/theme/baselines aligned. Rewrite affected user documentation and coverage maps whole under AGENTS.md.

For full lane verification, run cargo fmt --all, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace and root npm run check/types:check/test/build, with budgets and browser checks where relevant. Keep a targeted prose-only task scoped to its documentation checks; it does not require unrelated builds or database work.
