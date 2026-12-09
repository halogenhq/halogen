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
| Renderer contract | halogen/tests/renderer.rs, custom_page_actions.rs under custom-components, dashboards.rs; support/renderer static fixture and support/elements; halogen-react/tests/conforms.rs for the real bundle | `cargo test -p halogen --test renderer`; `cargo test -p halogen-react --test conforms` |
| Crate fixtures | halogen/tests for panel and tenant rules and features without an honest Forge placement, including guest_access, accounts, schema_pages/TableSource and store_resources | `cargo test -p halogen --test <file>` |
| Generated types | halogen-schema/src/typescript.rs writes packages/core/src/schema.gen.ts with the schema, PageComponent and page props | `cargo test -p halogen-schema` |
| Schema corpus (D31) | halogen/tests/corpus.rs generates packages/conformance/corpus/v{VERSION}; halogen-schema/src/corpus.rs checks frozen checksums and queries; every renderer draws every version | `cargo test -p halogen --test corpus`; `npm test --workspace @halogenhq/react -- corpus` |
| Element cases | Framework-free packages/conformance/elements, one custom element per kind, through runElements | `npm test --workspace @halogenhq/react -- corpus` |
| Docs structure | halogen/tests/docs.rs checks docs, navigation, front matter, links, fences and their previews, attachments and the Forge coverage map | `cargo test -p halogen --test docs` |
| Docs compilation | examples/shop/src/docs attaches pages to the library app; READMEs compile there too | `cargo test -p halogen-shop --doc`, optionally filtered with `forms::TextInput` |
| Docs previews | examples/shop/build.rs compiles each previewed sample into the docs_previews test; committed scenes in examples/shop/previews/<section>/<page>/<n>.json; React draws them with SceneView in src/previews.test.tsx | `cargo test -p halogen-shop --test docs_previews`; `npm test --workspace @halogenhq/react -- previews` |
| Features | examples/demo/tests/<area>, on the domain record owning the feature | `cargo test -p halogen-demo`, or `--test posts` |
| Engines | Demo suite on PostgreSQL, MySQL, MariaDB and SQLite; the CI databases job tests the oldest and newest supported releases with an E2E smoke | `cargo test -p halogen-demo --no-default-features --features mysql` or `--features sqlite`, with the engine's DATABASE_URL |
| Frontend | Core Vitest in Node, renderer Vitest, tsc in all workspaces including pages.test-d.ts's missing-map proof | `npm test`; `npm run types:check` |
| Static checks | Root neutrality gate and workspace checks | `npm run check` |
| E2E | examples/demo/e2e headless Chromium, renderer projects and Linux-image screenshot baselines | See Browser E2E below |

### Workspace commands

Run root `npm ci` for the single lock file covering packages/*, the demo and E2E. Root scripts run the matching scripts in all workspaces that provide them. `npm run check` first runs neutrality:check, then the workspace checks: renderer strings, the absence of agent attributes and replaced-library names, registry and value checks, and the E2E selector lint. Root types:check, test and build run tsc, Vitest and the builds. Scope with `--workspace <name>`, e.g. `npm test --workspace @halogenhq/core`.

### Generated artifacts

A stale schema.gen.ts, generated corpus, demo tests/snapshots/<slug>.<role>.json or docs preview scene is written by its test, which fails that run. Review the diff and rerun; commit the generated results. Frozen corpus files are never rewritten: a failure there means a released schema broke. Add cases to frozen versions in separate files and append their checksums to v1.sha256. Existing v1 examples include chart-widgets, file-upload-handling, filter-forms, filter-layouts, list-items, list-modes, saved-views, table-pagination and table-query.

Bless trybuild stderr only with TRYBUILD=overwrite on the toolchain pinned by the minimum leg of .github/workflows/tests.yml, using the committed Cargo.lock. Keep the actual compiler and framework wording. CI compares these snapshots on that leg; the others set HALOGEN_SKIP_COMPILE_FAIL=1.

After any packages/core or packages/react change, rebuild the committed crates/halogen-react/dist with npm run build and the demo theme with `npm --prefix examples/demo run build:theme`. CI compares both. Feature tests and E2E use these builds.

Core tokens.test reads D45's tokens.css in Node, across :root/.dark and comfortable/compact with coarse-pointer overrides. It verifies:

- culori wcagContrast at 4.5:1 for text on every surface, including the sidebar and colour text and fills; 3:1 for input boundaries, focus rings, border-strong, selected fills and chart marks. Blend opacity over surfaces first (inactive tab text, the half-opacity focus ring, the dark unchecked-switch track). The decorative --border has no contrast minimum.
- Density overrides change the same sizes and nothing else, compact makes each smaller, mouse controls and hits stay at least 24px, and coarse targets grow to 44px.
- Page padding 16/24/32px, the 14rem column minimum, the 320px aside, 1280px content, the topbar height and layer order.

Change a failing token, never relax the test.

## Guide samples and preview scenes

Shop (`examples/shop`, library `app`) compiles every Rust sample from the top-level docs and the READMEs. The Forge owns framework feature tests and has no library docs harness. Use writing-halogen-docs for the sample and domain rules:

- Application blocks use rust,standalone_crate with a hidden `# use app::*;` and a hidden `# fn main() {}` when they only declare items.
- Test blocks use rust,no_run,test_harness and app:: imports.
- Unbuilt phase APIs use rust,ignore with their unfinished phases listed in roadmap. The docs test rejects unbacked ignored samples.

The structural docs test checks navigation, front matter (the required keys, and no key outside the docs skill's list), links and anchors, fences, rejected words in prose, the title, the description and the previews' alt text, coverage links and page attachment. A fence's attribute block holds only `title` and `preview`, each once, with no quote or backslash in a value: rustdoc silently drops a sample whose attribute value holds a quote, escaped or not. A `preview` needs nonempty alt text, a compiled `rust,standalone_crate` sample (never compile_fail) on a forms, tables or infolists page, and its scene file. The test doesn't compile samples. Run the Shop doctests for that, filtered by section or item if useful, e.g. `cargo test -p halogen-shop --doc forms::TextInput`; `-- --list` shows whether rustdoc still collects a sample at its line.

### The preview scene test

A sample asks for its live preview with `preview="<alt text>"` in its fence's attribute block. examples/shop/build.rs reads every page with pulldown-cmark, counts its fenced code blocks from 1, and names each previewed sample's scene `<section>/<page>/<n>`, n being the sample's block; the docs harness and the website count the same blocks. It restores rustdoc's hidden lines and uses syn to find the component: a `#[halogen::resource]` impl with the section's builder (any resource for a list), a free `form`, `table` or `infolist` function, or one component's expression in `main` (`let _ = X;` or `X;`). The generated modules under OUT_DIR are included by examples/shop/tests/docs_previews.rs. Compiling them checks the sample's declarations, and their scene functions call the sample's own builder.

The page's section picks the scene kind (build.rs's `Kind`). A forms scene holds the form, with a free function or an expression inside `Form::new().components((..,))`, on Edit with the model's first sample record after format_states, its optionLabels and options; a struct the sample declares with `derive(halogen::Input)` gets a records-less `Sample` impl, and its form shows on Create with an empty record. A tables scene holds a resource's schema and all the sample records. An infolists scene holds the infolist's schema and the first record. A free table or infolist function, or a column's or an entry's expression, goes into a generated `Preview` resource of its model with the model's Shop policy and empty other builders, so relationship names resolve; an expression's model is the path before the first `Model::column` it names, and a free function's model is its type argument. The Sample implementations supply Shop's seed record values, relationship labels by path, loaded options and repeatable entries' states shaped as `{ "values": …, "urls": {} }`.

`cargo test -p halogen-shop --test docs_previews` compares the scenes semantically with the committed files. It writes missing and changed files and removes files no previewed sample produces, failing on drift so it can be reviewed. It also walks named fields, columns and entries through layouts and reports top-level names absent from the first record of an Edit or View scene. Named containers own their inner values, so this check doesn't validate every nested item or every list record. Add missing values to the model's Sample, and inspect nested data in the rendered result. Don't change a documentation builder to hide a sample-data omission.

Review the regenerated and deleted scenes, rerun until it passes, and commit them with the page. Computed state and `*_using` callbacks need model instances and are outside this serialization test, so a sample whose option only they show gets no preview. The test doesn't prove server interaction or screenshot appearance. React's `npm test --workspace @halogenhq/react -- previews` loads all committed scenes, requires at least one, and draws each with preview/scene.tsx's scenePage and SceneView, waiting for lazy drawing and some text and failing on console errors or the unknown-component message; a scene that draws only an icon fails it. The separate frame build and the website's PNGs are described in halogen-frontend; docs authoring limits and alt text belong to writing-halogen-docs.

## Renderer contract and conformance

The fixture renderer under halogen/tests/support/renderer is a static test bundle, never offered to hosts. It proves framework neutrality: the panel root and import map and `/vendor/halogen-fixture/` delivery, boot refusal without a renderer, with incompatible schema versions or with missing contract files, custom-page header actions on element and renderer pages, and a non-dashboard home in dashboards.rs. Change this fixture only with the contract. Real React additionally passes assert_renderer_conforms in its own crate.

Conformance follows Refine's framework-free ui-tests pattern. Each renderer supplies one mount binding for runCorpus and runElements; React's src/corpus.test.tsx uses scenePage and SceneView from preview/scene.tsx, shared with the docs frame. It draws real forms, infolists, lists, relation tables, widgets, hooks and custom-page layouts and actions. The suites use Testing Library DOM fireEvent and reject console errors and axe WCAG 2.2 A/AA violations.

- Queries use roles, labels and text. A contract hook may be queried with data-halogen-* and whole text only when testing that hook itself, e.g. the chart category labels in chart-widgets.json. halogen-schema's corpus.rs rejects other query kinds.
- runCorpus registers every case in every version, keeping N-1 behavior, and verifies that the renderer's lucide version equals LUCIDE_VERSION.
- runElements checks core's elements.ts contract: a field's label naming, property values, halogen-change, focusout and live state; column and entry values; widget and hook props; and a page's halogen-layout title and its server header action's modal and run.
- Renderer Vitest covers behavior outside the content corpus, including shell props. Await lazy controls, layouts, entries, actions and table parts with findBy before reading, so tests pass with cold and warm chunks.
- The neutrality gate rejects the framework words react, tsx, jsx, vue and svelte in the neutral crates and packages, including tests, views, messages and manifests, and framework dependencies in core and conformance. Their oxlint rules reject adapter imports too. Pick neutral words for test data there.

## Crate fixtures for panels and tenants

Fixtures declare an Authenticatable User, a UserProvider that finds nobody because requests use acting_as, and constant tenants such as FORGE and ANVIL implementing RouteModel, RouteParam, HasKey and Tenant. Resource fixtures use `#[halogen::resource(store = ..)]` in-memory stores from the container; halogen names no database driver. Each fixture isolates a rule or covers a feature the magazine can't honestly use:

- panels.rs: same-user-type panels with distinct PanelId types, handlers, url_in and page registration; app.halogen().panel::<Write>() selects the second.
- actions_in_panels.rs: the same action in each panel's chosen location, 404 where it isn't registered, and one test running both through the typed kit.
- tenancy.rs: a missing or nonmember tenant is 404, the panel root redirects to the default, and registration serves users without one, or 403 when registration is absent.
- tenant_domain.rs: explicit host URLs such as http://anvil.example.com/admin/masthead, absolute redirect comparisons, and panel-owned pages on APP_URL (localhost in tests).
- billing.rs: a provider with a subscribed Forge and an unsubscribed Anvil.
- discussions_in_panels.rs and activity_log_tenants.rs: tenant-keyed discussions, per-panel access and deliveries, and the tenant and panel activity context.
- tenant_isolation.rs: assert_tenant_isolation and assert_tenant_owns against a correctly tenant-scoped store, and should_panic against one that forgets halogen::tenancy::key. StoredRecords reads persisted records; columns! implements it for models and fixture rows implement it by hand.

Use app.halogen().tenant(&FORGE) or an explicit tenant URL. For Inertia visits send x-inertia with the version from page().version; otherwise the middleware returns 409. Writes that return a page use submitted_from; requests that accept application/json expect JSON. A redirect-flashed toast's assertion needs the following Halogen page with with_cookies_from(&response), then assert_notified.

## Feature tests in The Forge

Place a behavior on its magazine record under examples/demo/tests/<area>. The demo README defines the domain, the seeded logins, the layout, the coverage and each helper's first consumer. Use halogen-components to choose a feature's place. Add every resource to the smoke coverage and record the first use of a halogen::testing helper in the Test helpers table. Resource definitions inside tests serve only hostile or misused configurations, races or security opt-outs. Other features without a domain placement use crate fixtures; TableSource's pure logic also belongs in src/table/source.rs unit tests.

### Areas and fixtures

The areas posts, comments, taxonomy, events, audience, media, staff, activity, pages, panel, tenancy and portal are test crates, each with a main.rs, topic files and the shared support.

| Area/file | Behavior |
|---|---|
| tenancy/isolation.rs | The isolation kit for every title-owned resource |
| tenancy/membership.rs | Forge writers denied Anvil, a section editor in both, admins in all titles |
| tenancy/ownership.rs | A forged publication_id, readers per title, a foreign section's refusal, a title-aware reindex |
| portal/login,drafts,sign_up,publications,submit_for_review | Magazine login, own drafts, a waiting freelance signup, switching titles, SubmitForReview in both panels |
| posts/uploads, events/slides | Post cover and content images and meetup slides |
| events/speakers, audience/issues | Nested speaker headshots and sponsor logos |
| posts/table | Weekly stage groups, multi-sort, editor tabs, the reading-time custom filter, the queried has_comments ternary |
| comments/queue | Moderator-zone day groups and cursor infinite scroll |
| audience/subscribers | Column search, builder segments, paging, a bulk run on all bounced but two, queued unsubscribe jobs |
| taxonomy/categories | Client-side sorting and search over all records |
| posts/saved_views, comments/saved_views | Team views isolated by title, private and default moderator views |
| posts and audience export/import | File and row workflows |
| pages/dashboard, pages/calendar | The dashboard; Calendar handlers in both panels |
| panel/boot_check, panel/doctor | Rejected nullable cursor sorts and groups, and required indexes |

`tests/smoke` runs assert_resource_smoke as the working roles and checks the policy-denied roles. `tests/install.rs` runs the install and halogen-react generators, including theme and panel, against tests/fixtures. `tests/panel/plugins.rs` uses assert_plugin_conforms with React on Redirects; its notice is a custom element and works across renderers.

Every area includes `#[path = "../support/mod.rs"] mod support;`. The support module offers:

- forge() and anvil() to find or create The Forge at /admin/forge and its sister The Anvil.
- staff(Role::Editor) for verified Forge members with MFA; Masthead::hire() for one per role and members() for role matrices.
- ActingAsStaff::acting_as_staff on TestRequest, TestFormAction and TestFormState, which acts as the user and passes MFA. CHALLENGE and pass_challenge exercise login through the challenge.
- draft(writer, title), pending_comment(post) and new_post(writer, title) for domain defaults.
- Queries::matching through laravel::db::listen, and fail_notifications_store for the bell table's failure.

### Panel and tenant context

Staff requests use app.halogen().tenant(&forge) under /admin/forge. Attach nonadmin staff to Anvil with anvil.users().attach(&user); admins reach all titles. Login, the challenge, confirmation and the end of impersonation stay on /admin.

Create owned records with their publication explicitly, or with recycle(&forge) on factories and create! so nested factories reuse the title; draft does this too. An isolated factory creates another title, which explains many empty-list failures.

Code outside a request has no tenant. Scope resource methods (run_bulk_action, route_key_of), URL construction (create_url_with, action_url, url_in, a custom page handler's url, NotificationAction runs) and QueuedImport::store with `app.halogen::<User>().tenant(&forge).scope(async || ..)`. export_rows, export_rows_with and import_row already enter their TestPanel's context.

Queued jobs, callbacks and workflow steps restore the request's panel and tenant through origin::Origin. app.job, app.callback, app.run_import_workflow and deliver_discussion_notification need no extra scope. Host jobs inherit the request's hidden context, as ReindexPost's tenancy::key shows. Smoke uses Admin and the user's default tenant, which needs recycled records and panics for a user with none.

Each owned resource gets assert_tenant_isolation with a foreign record and assert_tenant_owns with forged ownership and foreign related IDs in tenancy/isolation.rs. The latter counts with cleared filters and at least one tab, so records hidden by default count. Shared without_tenant_scope resources (staff, meetups, venues, agenda items, redirects) get neither; the coverage map explains the sharing.

The portal's context is panel::<Write>().tenant(&forge), in Vietnamese, with acting_as and no MFA. Run a shared action through both TestPanels in one test and assert both outcomes; a run in a panel where it isn't registered is 404. Saved views and widget caches stay tenant-specific.

### Engines, dates and deterministic inputs

Set DATABASE_URL to a test PostgreSQL URL or choose a driver feature. MySQL accepts mysql:// or mariadb://; SQLite uses sqlite::memory:. refresh_database creates <name>_1, <name>_2 and so on, leaving the named database untouched and allowing parallel tests. SQLite uses separate in-memory databases to avoid file-copy locking (U31).

Keep ordering and search expectations valid on every engine: NULL last, MySQL and MariaDB's accent- and case-insensitive collations, and SQLite's ASCII case folding (D41). Test SQL-specific chart buckets and grouping, cursor and saved-view behavior on all four. Set searched records' emails explicitly, because factory randomness can match the terms.

Freeze windowed time with app.freeze_time before throttles; the sixty-files-per-minute test sends 61 uploads within one frozen minute. Set panel and user zones in date tests, never the machine's. The demo's default is Asia/Ho_Chi_Minh; the day-group tests cover Hanoi and Berlin viewers.

### Typed requests

Use halogen::testing, e.g. tenant(&forge).index::<PostResource>(), store with FormData::new().set(Post::title, ..), and call_page_action::<SettingsPage, PurgeCache>(()). Don't use the framework's assert_inertia().component on panel pages: it searches the host's resources/js/pages.

- Name model state with typed helpers: sort(Post::title, Desc), filter(Post::published, true), filter_relationship(Post::category, id). Use filter_named only for query and renamed filters and sort_computed for computed columns.
- Set the group, multi-sort, tab, column search and cursor through query pairs: group=-stage, sort=-stage,title, tab=spam, search_columns[email], cursor.
- Custom form filters and query-builder rules use filter_named JSON, encoded into nested keys. Rules hold constraint, operator and value; inverse names end in .inverse. For Or groups, key the lists by position, e.g. `"or": { "0": { "0": rule } }`, so nested arrays aren't encoded as [].
- Read infinite metadata from merge_props and scroll_props["records"] for the cursor's page name and next cursor. Client-side props hold all records and resource.table.clientSide whatever the search. The matching bulk helpers are call_bulk_action_on_matching and call_bulk_action_on_matching_except(except_keys, input).
- save_view::<R>(SavedViewChoice::new(name).as_default().shared().layout(..)) saves the built query; update_view takes SavedViewChanges and delete_view its id. List-submitted writes redirect back, and other users' views return 404. Default-view redirect tests send the full X-Inertia, version, partial-component and partial-data headers; partial headers alone aren't Inertia.
- options serves form fields, filter_options::<R> serves relationship filters, and page_options::<P> serves page and dashboard selects. Verify tenant-scoped choices.
- Live hooks use form_state::<MeetupResource>(data).set(Meetup::venue_id, id), record(key) for Edit, then assert_set and assert_not_set.
- Upload as the browser's multipart POST /admin/forge/uploads with acting_as_staff, accepting JSON, with resource and field and an optional record or action, or a page, plus Attachment::fake_image(name, 640, 360). Nested paths are speakers.headshot and sections.sponsor.logo. Save the returned token in its field or item with with_cookies_from. Call storage::fake on local and public first; pending files live under halogen-tmp.
- export::<R>, or export_with an ExportChoice of columns, format and keys, starts a file export. import::<R>(file, ImportMapping::new().column(..)) accepts CSV text, encoded bytes or workbook bytes. export_rows, export_rows_with and import_row verify the row logic without a file or queue.
- submitted_from(page) makes validation redirect with an error bag; without it, errors are 422 JSON. Carry the in-memory session cookies between requests.
- Derive denial from roles (e.g. Viewer or Contributor), title membership or record rules, never email addresses.

### Assertions and asynchronous work

assert_halogen reads known PageComponent props into Rust types with unknown keys denied; custom page payloads stay unchecked. Prefer the typed AssertableHalogenPage helpers over prop-path equals:

- resource::<PostResource> types column and form-error assertions.
- Action types drive assert_record_action_disabled::<MarkAsSpam>(id, message), assert_page_action_visible::<PurgeCache> on schema, custom and dashboard pages, the locale-aware assert_action_has_label::<SubmitForReview>, and assert_action_halted.
- Widget types drive visible and hidden, and widget_data::<PostsPerWeek>().await wherever the widget is placed.
- saved_views and saved_view(name) read the typed SavedViews (views, can_share) and SavedView (id, state, shared, is_default, is_own); assert_saved_view_missing tests unavailable views.

Use equals, has_count and missing only where no helper exists, including custom props, the panel's timezone, locale, path and tenant, list groups, the query's sort, group and searchColumns, filterIndicators and infiniteScroll or clientSide. assert_schema_snapshot::<PostResource>(&user, role) pins role-specific forms and tables.

Every async feature ships its fake-based helper (D35):

| Behavior | Assertions/execution |
|---|---|
| Events | assert_write_event, assert_security_event |
| Notifications | assert_database_notification_sent; with the broadcast fake, assert_notification_broadcast(user, title) |
| Realtime | With the broadcast fake, assert_record_broadcast::<R, U>(key) |
| Queued actions | With the queue fake, assert_action_queued::<A>, assert_bulk_batch(jobs) |
| Exports | assert_export_queued |
| Imports | With the workflow fake, assert_started::<<R as DurableImport>::Workflow>(), or run_import_workflow step by step |
| Discussions | assert_discussion_notified, deliver_discussion_notification, assert_discussion_mailed |
| Activity | assert_activity_logged::<R>(key, matches), assert_activity_not_logged under the TestPanel's panel |

queued_export and queued_run return the jobs or the callback for app.job and app.callback one at a time, so records and access can change between steps. global_search with assert_global_search verifies role-specific groups and results. acting_as skips the challenge, so add with_multi_factor_challenge_passed or use support's acting_as_staff. Test real challenges with a frozen clock and app_authentication_code, or the mail fake's email_authentication_code.

Read a failed assertion's status, message, component and URL before its props. An unexpected 404 usually points to nonmembership or a record under another title.

## Browser E2E

Run Playwright from examples/demo/e2e. The demo README lists the scenarios and the build and setup commands. Supply APP_KEY, or every request returns 400. Use only a database created for this run and a free E2E_PORT from 8001 upward. DATABASE_URL must be explicit: the config refuses an absent value so it can't empty .env's database. Build with the engine feature first.

The config runs migrate:fresh --seed --force, serves with QUEUE_CONNECTION=sync and no Node on PATH, and captures stderr to SERVER_LOG for the log mailer's links. BASE_URL instead targets an existing demo, which needs a fresh seed and the matching SERVER_LOG. Source changes reach this server only after npm run build, the demo theme's rebuild and the demo binary's rebuild.

### Projects and selectors

playwright.config.ts lists the renderers, currently react. Each gets its own server on successive ports from E2E_PORT and two projects: visual.spec.ts in Playwright's Linux Docker image, and the other scenarios in local headless Chromium. Docker must run; run-server exposes the visual server 1000 ports higher and manages the container's lifecycle. The arm64 image's baselines match Apple silicon and CI's arm64. Baselines live under __screenshots__/{projectName}, currently react. `--project=react` selects both renderer projects; the equals sign keeps following file filters from being parsed as project names. A visual.spec.ts filter alone selects the visuals.

Renderer-specific internals carry the tag @react, and other renderers exclude it through grepInvert. Untagged scenarios, axe, contract hooks and the Redirects custom-element notice run everywhere. support's renderer fixture supplies the ID for paths such as /vendor/halogen-${renderer}/.

Find elements with getByRole, getByLabel and getByText. Select a data-halogen hook only to test the hook itself. Never target data-slot, lucide classes, tag names or other CSS. oxlint JS plugins enforce eslint-plugin-playwright/no-raw-locators in the root and workspace checks and in CI; extend its explicit hook allowlist when warranted and never disable the rule in a file. The shared support finders are navigation(page), toast(page, text), records(table), columnHeaders(table) and cards(page, name).

### Screenshot coverage and stability

Visuals run first, on the untouched seed. Capture light and dark, touch at 390 and 768px, mouse at 1024, 1280, 1440 and 1920px, and compact at 1440px. Coverage includes login and forgot-password, the dashboard and topbar, posts' cards, list and no-match, subscribers, comment filters, sheet and selection, a post's Create and Edit with the aside and action bar, post 1's View, the issue wizard, the speakers repeater, the writer's relation managers, the Publish modal and sheet, the delete confirmation, the palette, a toast, an error and the collapsed sidebar.

Capture full pages with a viewport tall enough to keep the sticky topbar and form actions in their positions, plus separate shots of those parts. Compact sets the shell's data-halogen-density as Panel::density would. settle waits for deferred props, scrolls the remaining skeletons into view for charts and managers, and returns to the top when none remain.

The seed dates records from the run's day. Keep the layout stable through visual.css and masks:

- Mask time elements at a fixed width and make date inputs' text transparent while keeping their boxes.
- Mask the audience's monthly growth and the current month's writer fees.
- Hide category-axis text through a fixed data-halogen-chart-labels with visibility:hidden, which keeps the layout; masks would inherit the changing text's width. Daily and weekly marks stay relative to the run's day.
- Hide the comments' date-group title text, keeping the rows, through React's data-group-row, because the contract has no group-row hook.

Compare overlays alone, without the page behind the backdrop. The browser context is UTC and en-US, with reduced motion for immediate charts, and bypasses CSP so visual.css can be injected; csp.spec tests the policy separately. For intended appearance changes run `npx playwright test visual.spec.ts --update-snapshots`, optionally with --project=react. Inspect every changed image before committing. A pure refactor leaves the baselines unchanged.

### Scenario discipline and diagnostics

Scenarios share one deterministic seed and run in sequence. Read existing data, create changes with run-unique names, count from observed data, and restore seeded records so the order doesn't matter. Put domain-required scenario data in the seed. Begin each scenario with a comment describing its coverage and mutations.

logIn lands staff on /admin/forge; tenancy switches to Anvil through the publication menu. contributor-portal logs a writer in at the magazine's /login and lands on /write/forge/drafts in Vietnamese. Use resources/lang/halogen/vi.json for Vietnamese users and resources/lang/portal for the portal's labels.

support exports test (with the errors, run and renderer fixtures), expect, logIn, the shared finders and audit. errors rejects console errors, uncaught exceptions and Vite-server requests; allow only deliberate failures through errors.allow(regex). audit runs axe WCAG 2.2 A/AA including target-size, failing serious and critical findings. Because axe opens another page, audit pages from browser.newContext rather than browser.newPage. Scroll charts, managers and lazy View entries into view before waiting, as dashboard.spec does. accessibility.spec measures the non-text contrast axe lacks: 3:1 boundaries and focus, and 24px targets, 44px on coarse pointers.

Failures leave traces in test-results (`npx playwright show-trace`) and screenshots' expected, actual and diff images beside them. Inspect those artifacts with the error fixture's output.

## Local safety and lane completion

Stop only processes you started. The maintainer's ~/Workspaces/laravel-rust can run concurrently with --kill-others on port 8000; killing a child can stop that entire application. Don't modify or run servers there. Write only to databases you created, such as your halogen_demo or E2E-run database, never laravel.

Before finishing a lane:

1. Cover pure logic with unit tests and introduced type bounds with compile-fail cases.
2. Put behavior, denial and invalid-input feature tests in the demo area under the right title and panel; use crate fixtures for contract or unplaced panel and tenant behavior.
3. Add isolation, ownership and smoke for each owned resource; explain shared resources' opt-outs in the coverage map.
4. Ship async fake assertions and page features' typed helpers; verify that queued work keeps its panel and tenant.
5. Pass content and element conformance and renderer-specific tests. For docs changes, pass the structural checks and the affected Shop doctests; for preview changes, regenerate and review the scenes, rerun docs_previews and draw the committed scenes in the renderer's tests.
6. Cover browser-decided behavior with E2E using semantic selectors; regenerate and inspect baselines when appearance changes.
7. Update generated types, corpus and snapshots, the committed dist and theme, and sample fences. Run cargo fmt --all, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace, then root npm run check, npm run types:check, npm test and npm run build.
8. Rewrite the owning user docs whole under AGENTS.md and keep the demo coverage map aligned with feature placement.
