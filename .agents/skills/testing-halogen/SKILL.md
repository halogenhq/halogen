---
name: testing-halogen
description: Verify Halogen changes with unit and trybuild tests, renderer contracts, schema generation, conformance, Shop doctests and preview scenes, typed feature tests in The Forge across database engines, and browser scenarios with accessibility and visual checks. Covers tenant and panel scope, fakes and queued work, generated artifacts, npm checks, screenshot baselines, selectors and safe local test environments. Use for test changes, lane verification and diagnosing failures.
---

# Testing Halogen

Choose tests from the behavior and its domain. `AGENTS.md` defines what earns a test and where it belongs; the vendored `testing-laravel-rust-apps` skill supplies the framework API (`#[laravel::test]`, acting_as, factories, fakes, app.job, app.callback and freeze_time); `docs/testing/index.md` describes Halogen's typed testing kit. Use those sources together with the implementation.

## Test map

| Level | Sources | Run |
|---|---|---|
| Unit | `#[cfg(test)]` modules in crates/*/src | `cargo test -p <crate> --lib <name>` |
| Compile-fail | trybuild fixtures in halogen/tests/ui and halogen-macros/tests/ui | `cargo test -p halogen -p halogen-macros --test ui` |
| Renderer contract | halogen/tests/renderer.rs, custom_page_actions.rs under custom-components, dashboards.rs; support/renderer static fixture and support/elements; halogen-react/tests/conforms.rs for real bundle | `cargo test -p halogen --test renderer`; `cargo test -p halogen-react --test conforms` |
| Crate fixtures | halogen/tests for panel/tenant rules and features without an honest Forge placement, including guest_access, accounts, schema_pages/TableSource and store_resources | `cargo test -p halogen --test <file>` |
| Generated types | halogen-schema/src/typescript.rs writes packages/core/src/schema.gen.ts with schema, PageComponent and page props | `cargo test -p halogen-schema` |
| Schema corpus (D31) | halogen/tests/corpus.rs generates packages/conformance/corpus/v{VERSION}; halogen-schema/src/corpus.rs checks frozen checksums/queries; every renderer draws every version | `cargo test -p halogen --test corpus`; `npm test --workspace @halogenhq/react -- corpus` |
| Element cases | Framework-free packages/conformance/elements, one custom element per kind, through runElements | `npm test --workspace @halogenhq/react -- corpus` |
| Docs structure | halogen/tests/docs.rs checks docs, navigation, front matter, links, samples, attachments and Forge coverage map | `cargo test -p halogen --test docs` |
| Docs compilation | examples/shop/src/docs attaches pages to library app; READMEs compile there too | `cargo test -p halogen-shop --doc`, optionally filtered with `forms::TextInput` |
| Docs previews | examples/shop/build.rs compiles samples into the docs_previews test; committed scenes in examples/shop/previews; React SceneView drawing in src/previews.test.tsx | `cargo test -p halogen-shop --test docs_previews`; `npm test --workspace @halogenhq/react -- previews` |
| Features | examples/demo/tests/<area>, on the domain record owning the feature | `cargo test -p halogen-demo`, or `--test posts` |
| Engines | Demo suite on PostgreSQL, MySQL, MariaDB and SQLite; CI databases job tests oldest/newest supported releases with E2E smoke | `cargo test -p halogen-demo --no-default-features --features mysql` or `--features sqlite`, using engine DATABASE_URL |
| Frontend | Core Vitest in Node, renderer Vitest, tsc in all workspaces including pages.test-d.ts's missing-map proof | `npm test`; `npm run types:check` |
| Static checks | Root neutrality gate and workspace checks | `npm run check` |
| E2E | examples/demo/e2e headless Chromium, renderer projects and Linux-image screenshot baselines | See E2E below |

### Workspace commands

Run root `npm ci` for the single lock file covering packages/*, demo and E2E. Root scripts run matching scripts in all workspaces that provide them. `npm run check` first runs neutrality:check, then workspace checks: renderer strings, absence of agent attributes/replaced-library names and registry/value checks, plus E2E selector lint. Root types:check, test and build run tsc, Vitest and builds. Scope with `--workspace <name>`, e.g. `npm test --workspace @halogenhq/core`.

### Generated artifacts

A stale schema.gen.ts, generated corpus or demo tests/snapshots/<slug>.<role>.json is written by its test, which fails that run. Review the diff and rerun; commit generated results. Frozen corpus files never rewrite: failure indicates a released-schema break. Add cases to frozen versions in separate files and append their checksums to v1.sha256. Existing v1 examples include chart-widgets, file-upload-handling, filter-forms, filter-layouts, list-items, list-modes, saved-views, table-pagination and table-query.

Bless trybuild stderr only with TRYBUILD=overwrite on the toolchain pinned by the minimum leg of .github/workflows/tests.yml, using committed Cargo.lock. Keep actual compiler/framework wording. CI compares these snapshots on that leg; others set HALOGEN_SKIP_COMPILE_FAIL=1.

After any packages/core or packages/react change, rebuild committed crates/halogen-react/dist with npm run build and the demo theme with `npm --prefix examples/demo run build:theme`. CI compares both. Feature tests and E2E use these builds.

Core tokens.test reads D45 tokens.css in Node, across :root/.dark and comfortable/compact with coarse-pointer overrides. It verifies:

- culori wcagContrast at 4.5:1 for text on every surface, including sidebar and colour text/fills; 3:1 for input boundaries, focus rings, border-strong, selected fills and chart marks. Blend opacity over surfaces first (inactive tab text, half-opacity focus ring, dark unchecked-switch track). Decorative --border has no contrast minimum.
- Density overrides change the same sizes and nothing else, compact makes each smaller, mouse controls/hits remain at least 24px, and coarse targets grow to 44px.
- Page padding 16/24/32px, 14rem column minimum, 320px aside, 1280px content, topbar height and layer order.

Change a failing token, never relax the test.

## Guide samples and preview scenes

Shop (`examples/shop`, library `app`) compiles every Rust sample from top-level docs and the READMEs. The Forge owns framework feature tests and has no library docs harness. Use writing-halogen-docs for sample/domain rules:

- Application blocks use rust,standalone_crate with hidden `# use app::*;` and a hidden `# fn main() {}` when only declaring items.
- Test blocks use rust,no_run,test_harness and app:: imports.
- Unbuilt phase APIs use rust,ignore with their unfinished phases listed in roadmap. The docs test rejects unbacked ignored samples.

The structural docs test checks navigation, required front matter, links/anchors, fences, rejected words in prose/title/description/preview, coverage links and page attachment. It checks preview markers for nonempty alt text, supported sections and scene files. It does not compile samples. Run Shop doctests for that, filtered by section/item if useful, e.g. `cargo test -p halogen-shop --doc forms::TextInput`.

### The preview scene test

A page's preview front matter requests the first successful standalone sample's component. examples/shop/build.rs uses pulldown-cmark to find the first standalone_crate fence excluding compile_fail, restores rustdoc hidden lines and uses syn to locate a resource impl or free form/infolist function. Generated modules under OUT_DIR are included by examples/shop/tests/docs_previews.rs. Their compilation checks those sample declarations, and their scene functions call the actual sample builder.

forms scenes contain the Edit form, its first sample record after format_states, optionLabels and options. tables scenes contain resource schema and all sample records. infolists scenes contain infolist schema and first record; free infolist functions are wrapped in a resource with model policy and empty form/table so relationship entry names resolve. Lists require a resource. Sample implementations supply Shop seed record values, relationship labels by path, loaded options and repeatable entry states shaped as `{ "values": …, "urls": {} }`.

`cargo test -p halogen-shop --test docs_previews` compares scenes semantically with examples/shop/previews/<section>/<page>.json. It writes missing/changed files and removes files no generated page uses, failing on drift so it can be reviewed. It also walks named fields/columns/entries through layouts and reports top-level names absent from the first record. Named containers own their inner values; this check does not validate every nested item or every list record. Add missing values to the model's Sample, and inspect nested data in the rendered result. Do not change a documentation builder merely to hide a sample-data omission.

Review regenerated/deleted scenes, rerun to pass and commit them with the page. Computed state and icon callbacks requiring model instances are outside this serialization test. It does not prove server interaction or screenshot appearance. React's `npm test --workspace @halogenhq/react -- previews` loads all committed scenes, requires at least one, and draws each using preview/scene.tsx's scenePage/SceneView, waiting for lazy drawing and failing on console errors or the unknown-component message. The separate frame build and website PNGs are described in halogen-frontend; docs authoring limits and alt text belong in writing-halogen-docs.

## Renderer contract and conformance

The fixture renderer under halogen/tests/support/renderer is a static test bundle, never offered to hosts. It proves framework neutrality: panel root/import map and `/vendor/halogen-fixture/` delivery, boot refusal without renderer, incompatible schema versions or missing contract files, custom-page header actions on element/renderer pages, and non-dashboard home in dashboards.rs. Change this fixture only with the contract. Real React additionally passes assert_renderer_conforms in its own crate.

Conformance follows Refine's framework-free ui-tests pattern. Each renderer supplies one mount binding for runCorpus and runElements; React's src/corpus.test.tsx uses scenePage and SceneView from preview/scene.tsx, shared with the docs frame. It draws real forms, infolists, lists, relation tables, widgets, hooks and custom-page layout/actions. The suites use Testing Library DOM fireEvent and reject console errors and axe WCAG 2.2 A/AA violations.

- Queries use roles, labels and text. A contract hook may be queried with data-halogen-* and whole text only when testing that hook itself, e.g. chart category labels in chart-widgets.json. halogen-schema corpus.rs rejects other query kinds.
- runCorpus registers every case in every version, retaining N-1 behavior, and verifies the renderer's lucide version equals LUCIDE_VERSION.
- runElements checks the core elements.ts contract: field label naming, property values, halogen-change, focusout/live state; column/entry values; widget/hook props; and page halogen-layout title plus server header-action modal/run.
- Renderer Vitest covers behavior outside the content corpus, including shell props. Await lazy controls/layouts/entries/actions/table parts with findBy before reading, so tests pass with cold chunks and warm chunks.
- The neutrality gate rejects framework words react/tsx/jsx/vue/svelte in the neutral crates/packages, including tests/views/messages/manifests, and framework dependencies in core/conformance. Their oxlint rules reject adapter imports too. Pick neutral words for test data there.

## Crate fixtures for panels and tenants

Fixtures declare an Authenticatable User, a UserProvider finding nobody because requests use acting_as, and constant tenants such as FORGE/ANVIL implementing RouteModel, RouteParam, HasKey and Tenant. Resource fixtures use `#[halogen::resource(store = ..)]` in-memory stores from the container; halogen names no database driver. Each fixture isolates a rule or covers a feature the magazine cannot honestly use:

- panels.rs: same-user-type panels with distinct PanelId types, handlers, url_in and page registration; app.halogen().panel::<Write>() selects the second.
- actions_in_panels.rs: same action in each panel's chosen location, 404 where unregistered, and one test running both through the typed kit.
- tenancy.rs: missing/nonmember tenant 404, panel-root redirect to default, registration for users without one or 403 when registration is absent.
- tenant_domain.rs: explicit host URLs such as http://anvil.example.com/admin/masthead, absolute redirect comparisons, and panel-owned pages on APP_URL (localhost in tests).
- billing.rs: provider with subscribed Forge and unsubscribed Anvil.
- discussions_in_panels.rs/activity_log_tenants.rs: tenant-keyed discussion, per-panel access/deliveries, tenant/panel activity context.
- tenant_isolation.rs: assert_tenant_isolation/assert_tenant_owns against a correctly tenant-scoped store and should_panic against one forgetting halogen::tenancy::key. StoredRecords reads persisted records; columns! implements it for models and fixture rows implement it manually.

Use app.halogen().tenant(&FORGE) or an explicit tenant URL. For Inertia visits send x-inertia with the version from page().version; otherwise middleware returns 409. Writes returning a page use submitted_from; accept application/json requests expect JSON. Redirect-flashed toast assertions need the following Halogen page with with_cookies_from(&response), then assert_notified.

## Feature tests in The Forge

Place behavior on its magazine record under examples/demo/tests/<area>. The demo README defines domain, seeded logins, layout, coverage and each helper's first consumer. Use halogen-components to choose a feature's place. Add every resource to smoke coverage and record the first use of a halogen::testing helper in the Test helpers table. Resource definitions inside tests serve only hostile/misused configuration, race or security-opt-out fixtures. Other missing domain placements use crate fixtures; TableSource pure logic also belongs in src/table/source.rs unit tests.

### Areas and fixtures

Areas posts, comments, taxonomy, events, audience, media, staff, activity, pages, panel, tenancy and portal are test crates, each with main.rs, topic files and shared support.

| Area/file | Behavior |
|---|---|
| tenancy/isolation.rs | Isolation kit for every title-owned resource |
| tenancy/membership.rs | Forge writers denied Anvil, section editor in both, admins in all titles |
| tenancy/ownership.rs | Forged publication_id, readers per title, foreign section refusal, title-aware reindex |
| portal/login,drafts,sign_up,publications,submit_for_review | Magazine login, own drafts, waiting freelance signup, switching titles, SubmitForReview in both panels |
| posts/uploads, events/slides | Post cover/content images and meetup slides |
| events/speakers, audience/issues | Nested speaker headshots and sponsor logos |
| posts/table | Weekly stage groups, multi-sort, editor tabs, reading-time custom filter, queried has_comments ternary |
| comments/queue | Moderator-zone day groups and cursor infinite scroll |
| audience/subscribers | Column search, builder segments, paging, all bounced except two bulk run, queued unsubscribe jobs |
| taxonomy/categories | All-record client-side sorting/search |
| posts/saved_views, comments/saved_views | Team views isolated by title, private/default moderator views |
| posts and audience export/import | File and row workflows |
| pages/dashboard, pages/calendar | Dashboard; Calendar handlers in both panels |
| panel/boot_check, panel/doctor | Rejected nullable cursor sort/group and required indexes |

`tests/smoke` runs assert_resource_smoke as working roles and checks policy-denied roles. `tests/install.rs` runs install and halogen-react generators, including theme/panel, against tests/fixtures. `tests/panel/plugins.rs` uses assert_plugin_conforms with React on Redirects; its notice is a custom element and works across renderers.

Every area includes `#[path = "../support/mod.rs"] mod support;`. The support module offers:

- forge()/anvil() to find/create The Forge at /admin/forge and sister The Anvil.
- staff(Role::Editor) for verified Forge members with MFA; Masthead::hire() for one per role and members() for role matrices.
- ActingAsStaff::acting_as_staff on TestRequest/TestFormAction/TestFormState, which acts as user and passes MFA. CHALLENGE/pass_challenge exercise login through challenge.
- draft(writer, title), pending_comment(post) and new_post(writer, title) for domain defaults.
- Queries::matching via laravel::db::listen and fail_notifications_store for bell-table failure.

### Panel and tenant context

Staff requests use app.halogen().tenant(&forge) under /admin/forge. Attach nonadmin staff to Anvil with anvil.users().attach(&user); admins access all titles. Login, challenge, confirmation and impersonation end stay on /admin.

Create owned records with publication explicitly or recycle(&forge) on factories/create! so nested factories reuse the title; draft does this too. An isolated factory creates another title, explaining many empty-list failures.

Code outside a request has no tenant. Scope resource methods (run_bulk_action, route_key_of), URL construction (create_url_with, action_url, url_in, custom-page handler url, NotificationAction runs), and QueuedImport::store with `app.halogen::<User>().tenant(&forge).scope(async || ..)`. export_rows/export_rows_with/import_row already enter their TestPanel context.

Queued jobs, callbacks and workflow steps restore request panel/tenant through origin::Origin. app.job, app.callback, app.run_import_workflow and deliver_discussion_notification need no extra scope. Host jobs inherit hidden request context, as ReindexPost's tenancy::key demonstrates. Smoke uses Admin and the user's default tenant, requiring recycled records and panicking for users with none.

Each owned resource gets assert_tenant_isolation with a foreign record and assert_tenant_owns with forged ownership/foreign related IDs in tenancy/isolation.rs. The latter counts with cleared filters and at least one tab so hidden-by-default records count. Shared without_tenant_scope resources (staff, meetups, venues, agenda items, redirects) get neither; explain sharing in coverage.

Portal context is panel::<Write>().tenant(&forge), Vietnamese, with acting_as and no MFA. Run a shared action through both TestPanels in one test and assert both outcomes; unregistered panel runs are 404. Saved views and widget caches must remain tenant-specific.

### Engines, dates and deterministic inputs

Set DATABASE_URL to a test PostgreSQL URL or choose a driver feature. MySQL accepts mysql:// or mariadb://; SQLite uses sqlite::memory:. refresh_database creates <name>_1, <name>_2, etc., leaving the named database untouched and allowing parallel tests. SQLite uses separate in-memory databases to avoid file-copy locking (U31).

Keep ordering/search expectations valid on every engine: NULL last, MySQL/MariaDB accent/case-insensitive collations and SQLite ASCII case folding (D41). Test SQL-specific chart buckets and grouping/cursor/saved-view behavior on all four. Explicitly set searched record emails because factory randomness can match terms.

Freeze windowed time with app.freeze_time before throttles; the sixty-file-per-minute test sends 61 uploads under one frozen minute. Set panel/user zones in date tests, never the machine's. The demo default is Asia/Ho_Chi_Minh; day-group tests cover Hanoi and Berlin viewers.

### Typed requests

Use halogen::testing, e.g. tenant(&forge).index::<PostResource>(), store with FormData::new().set(Post::title, ..), and call_page_action::<SettingsPage, PurgeCache>(()). Do not use the framework's assert_inertia().component on panel pages: it searches host resources/js/pages.

- Name model state with typed helpers: sort(Post::title, Desc), filter(Post::published, true), filter_relationship(Post::category, id). Use filter_named only for query/renamed filters and sort_computed for computed columns.
- Set group, multi-sort, tab, column search and cursor through query pairs: group=-stage, sort=-stage,title, tab=spam, search_columns[email], cursor.
- Custom form filters and query-builder rules use filter_named JSON, encoded into nested keys. Rules contain constraint/operator/value; inverse names end in .inverse. For Or groups key lists by position, e.g. `"or": { "0": { "0": rule } }`, avoiding nested arrays encoded as [].
- Read infinite metadata merge_props and scroll_props["records"] for cursor page name/next cursor. Client-side props contain all records and resource.table.clientSide regardless of search. Matching bulk helpers include call_bulk_action_on_matching and call_bulk_action_on_matching_except(except_keys, input).
- save_view::<R>(SavedViewChoice::new(name).as_default().shared().layout(..)) saves the built query; update_view uses SavedViewChanges, delete_view its id. List-submitted writes redirect back and other users' views return 404. Default-view redirect tests send full X-Inertia, version, partial-component and partial-data headers; partial headers alone are not Inertia.
- options serves form fields; filter_options::<R> serves relationship filters; page_options::<P> serves page/dashboard selects. Verify tenant-scoped choices.
- Live hooks use form_state::<MeetupResource>(data).set(Meetup::venue_id, id), record(key) for Edit, then assert_set/assert_not_set.
- Upload as browser multipart POST /admin/forge/uploads with acting_as_staff, accept JSON, resource/field and optional record/action, or page, plus Attachment::fake_image(name, 640, 360). Nested paths are speakers.headshot and sections.sponsor.logo. Save returned token in its field/item with with_cookies_from. First storage::fake local/public; pending files live under halogen-tmp.
- export::<R> or export_with ExportChoice columns/format/keys starts a file export. import::<R>(file, ImportMapping::new().column(..)) accepts CSV text, encoded bytes or workbook bytes. export_rows/export_rows_with/import_row verify row logic without file/queue.
- submitted_from(page) makes validation redirect with an error bag; without it errors are 422 JSON. Carry in-memory session cookies between requests.
- Derive denial from roles (e.g. Viewer/Contributor), title membership or record rules, never email addresses.

### Assertions and asynchronous work

assert_halogen reads known PageComponent props into Rust types with unknown keys denied; custom page payloads remain unchecked. Prefer typed AssertableHalogenPage helpers over prop-path equals:

- resource::<PostResource> types column and form-error assertions.
- Action types drive assert_record_action_disabled::<MarkAsSpam>(id, message), assert_page_action_visible::<PurgeCache> on schema/custom/dashboard pages, locale-aware assert_action_has_label::<SubmitForReview>, and assert_action_halted.
- Widget types drive visible/hidden and widget_data::<PostsPerWeek>().await wherever placed.
- saved_views/saved_view(name) read typed SavedViews (views/can_share) and SavedView (id/state/shared/is_default/is_own); assert_saved_view_missing tests unavailable views.

Use equals/has_count/missing only where no helper exists, including custom props, panel timezone/locale/path/tenant, list groups/query sort/group/searchColumns, filterIndicators and infiniteScroll/clientSide. assert_schema_snapshot::<PostResource>(&user, role) pins role-specific forms/tables.

Every async feature ships its fake-based helper (D35):

| Behavior | Assertions/execution |
|---|---|
| Events | assert_write_event, assert_security_event |
| Notifications | assert_database_notification_sent; broadcast fake assert_notification_broadcast(user, title) |
| Realtime | Broadcast fake assert_record_broadcast::<R, U>(key) |
| Queued actions | Queue fake assert_action_queued::<A>, assert_bulk_batch(jobs) |
| Exports | assert_export_queued |
| Imports | Workflow fake assert_started::<<R as DurableImport>::Workflow>(), or run_import_workflow stepwise |
| Discussions | assert_discussion_notified, deliver_discussion_notification, assert_discussion_mailed |
| Activity | assert_activity_logged::<R>(key, matches), assert_activity_not_logged under TestPanel's panel |

queued_export and queued_run return jobs/callback for app.job/app.callback one at a time, allowing changes to records/access between steps. global_search plus assert_global_search verifies role-specific groups/results. acting_as skips the challenge, so add with_multi_factor_challenge_passed or use support acting_as_staff. Test actual challenges with frozen clock and app_authentication_code or mail-fake email_authentication_code.

Read failed assertion status/message/component/URL before props. Unexpected 404 usually points to nonmembership or a record under another title.

## Browser E2E

Run Playwright from examples/demo/e2e. The demo README lists scenarios and build/setup commands. Supply APP_KEY or every request returns 400. Use only a database created for this run and a free E2E_PORT from 8001 upward. DATABASE_URL must be explicit: config refuses an absent value so it cannot empty .env's database. Build with the engine feature first.

Config runs migrate:fresh --seed --force, serves with QUEUE_CONNECTION=sync and no Node on PATH, and captures stderr to SERVER_LOG for log-mailer links. BASE_URL instead targets an existing demo requiring fresh seed and the matching SERVER_LOG. Sources reach this server only after npm run build, demo theme rebuild and demo binary rebuild.

### Projects and selectors

playwright.config.ts lists renderers, currently react. Each gets its own server at successive ports from E2E_PORT and two projects: visual.spec.ts in Playwright's Linux Docker image, and other scenarios in local headless Chromium. Docker must run; run-server exposes the visual server 1000 ports higher, managing container lifecycle. arm64 image baselines match Apple silicon and CI arm64. Store baselines under __screenshots__/{projectName}, currently react. `--project=react` selects both renderer projects; the equals sign prevents following file filters being parsed as project names. A visual.spec.ts filter alone selects visuals.

Renderer-specific internals use tag @react and other renderers exclude it via grepInvert. Untagged scenarios, axe, contract hooks and Redirects custom-element notice run everywhere. support's renderer fixture supplies the ID for paths such as /vendor/halogen-${renderer}/.

Find elements by getByRole/getByLabel/getByText. Select a data-halogen hook only to test the hook itself. Never target data-slot, lucide classes, tag names or other CSS. oxlint JS plugins enforce eslint-plugin-playwright/no-raw-locators in root/workspace check and CI; extend its explicit hook allowlist when warranted and never disable the rule in a file. Shared support finders are navigation(page), toast(page, text), records(table), columnHeaders(table) and cards(page, name).

### Screenshot coverage and stability

Visuals run first on untouched seed. Capture light/dark, touch at 390/768px, mouse at 1024/1280/1440/1920px, and compact at 1440px. Coverage includes login/forgot-password, dashboard/topbar, posts cards/list/no-match, subscribers, comment filters/sheet/selection, post Create/Edit with aside/action bar, post 1 View, issue wizard, speakers repeater, writer relation managers, Publish modal/sheet, delete confirmation, palette, toast, error and collapsed sidebar.

Capture full pages with a viewport tall enough to keep sticky topbar/form actions in their positions, plus separate shots of those parts. Compact sets shell data-halogen-density as Panel::density would. settle waits deferred props, scrolls remaining skeletons into view for charts/managers, and returns to top when none remain.

The seed dates records from run day. Keep layout stable through visual.css and masks:

- Mask time elements at fixed width and make date input text transparent while retaining boxes.
- Mask audience monthly growth and current-month writer fees.
- Hide category-axis text via fixed data-halogen-chart-labels with visibility:hidden, preserving layout; masks would inherit changing text width. Daily/weekly marks stay relative to run day.
- Hide comments' date-group title text, retaining rows, through React's data-group-row because no contract group-row hook exists.

Compare overlays alone without backdrop page content. Browser context is UTC, en-US, reduced motion for immediate charts, and bypasses CSP so visual.css can be injected; csp.spec tests policy separately. For intended appearance changes run `npx playwright test visual.spec.ts --update-snapshots`, optionally --project=react. Inspect every changed image before committing. A pure refactor must leave baselines unchanged.

### Scenario discipline and diagnostics

Scenarios share one deterministic seed and run sequentially. Read existing data, create changes with run-unique names, count from observed data, and restore seeded records so order does not matter. Put domain-required scenario data in the seed. Begin each scenario with a comment describing coverage and mutations.

logIn lands staff on /admin/forge; tenancy switches to Anvil via publication menu. contributor-portal logs a writer in at magazine /login and lands on /write/forge/drafts in Vietnamese. Use resources/lang/halogen/vi.json for Vietnamese users and resources/lang/portal for portal labels.

support exports test (errors/run/renderer fixtures), expect, logIn, shared finders and audit. errors rejects console errors, uncaught exceptions and Vite-server requests; allow only deliberate failures through errors.allow(regex). audit runs axe WCAG 2.2 A/AA including target-size, failing serious/critical findings. Because axe opens another page, audit browser.newContext pages rather than browser.newPage pages. Scroll charts/managers/lazy View entries into view before waiting, as dashboard.spec does. accessibility.spec measures non-text contrast absent from axe: 3:1 boundaries/focus and 24px targets, 44px coarse.

Failures leave traces in test-results (`npx playwright show-trace`) and screenshot expected/actual/diff images beside them. Inspect those artifacts with the error fixture output.

## Local safety and lane completion

Stop only processes you started. The maintainer's ~/Workspaces/laravel-rust can run concurrently --kill-others on port 8000; killing a child can stop that entire application. Do not modify or run servers there. Write only to databases you created, such as your halogen_demo or E2E-run database, never laravel.

Before finishing a lane:

1. Cover pure logic with units and introduced type bounds with compile-fail cases.
2. Put behavior/denial/invalid-input feature tests in its demo area under the right title/panel; use crate fixtures for contract or unplaced panel/tenant behavior.
3. Add isolation/ownership and smoke for each owned resource; explain shared-resource opt-outs in coverage.
4. Ship async fake assertions and page features' typed helpers; verify queued work retains panel/tenant.
5. Pass content/element conformance and renderer-specific tests. For docs changes pass structural checks and affected Shop doctests; for preview changes regenerate/review scenes, rerun docs_previews and draw committed scenes in renderer tests.
6. Cover browser-decided behavior with E2E using semantic selectors; regenerate/inspect baselines when appearance changes.
7. Update generated types/corpus/snapshots, committed dist/theme and sample fences. Run cargo fmt --all, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace, then root npm run check, npm run types:check, npm test and npm run build.
8. Rewrite the owning user docs whole under AGENTS.md and keep the demo coverage map aligned with feature placement.
