---
name: testing-halogen
description: Verify Halogen with unit and compile-fail tests, renderer contracts, generated schema and conformance, Shop doctests and docs preview scenes, typed Forge feature tests across database engines, and browser accessibility and visual checks. Covers tenant and panel scope, asynchronous fakes, generated artifacts, screenshot sizing, selectors and safe local environments. Use for test changes, lane verification and diagnosing failures.
---

# Verifying Halogen

Choose coverage from the behavior and the domain that owns it. Follow `AGENTS.md` for what deserves a test and where it lives. Read the vendored `testing-laravel-rust-apps` skill for the installed framework's test APIs, including `#[laravel::test]`, acting_as, factories, fakes, app.job/app.callback and freeze_time. Read the implementation and `docs/testing/index.md` for Halogen's typed kit.

## Select the test layer

| Layer | Sources and purpose | Command |
|---|---|---|
| Pure logic | Crate `#[cfg(test)]` modules; a module split into a directory keeps its tests in its `tests.rs` | `cargo test -p <crate> --lib <name>` |
| Rejected programs | halogen/halogen-macros trybuild fixtures under tests/ui | `cargo test -p halogen -p halogen-macros --test ui` |
| Macro output | Each resource-macro emitter under `crates/halogen-macros/src/resource/` with unit tests of the tokens it emits | `cargo test -p halogen-macros --lib resource::` |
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
| Static gates | Neutrality, Knip and workspace checks | Root `npm run check` |
| Browser | Demo Playwright, accessibility, delivery and Linux-image visuals | Run from examples/demo/e2e as below |

Run root `npm ci` for the single workspace lock file. Root check begins with neutrality, then workspace formatting/lint, strings, agent/replaced-library absence, registry/value checks and E2E selector lint. Root types:check/test/build invoke workspace scripts; scope with `--workspace <name>` for targeted work.

### Review generated output

Tests rewrite stale generated types, corpus, role snapshots (`examples/demo/tests/snapshots/<slug>.<role>.json`) and docs scenes, then fail that run. Inspect the diff and rerun. Commit generated files with their source. Frozen corpus files can't be rewritten; a changed checksum can mean a released contract broke. Additional frozen-version cases go in separate files with appended checksum entries, preserving existing checksums. Existing v1 additions include chart-widgets, file-upload-handling, filter-forms/layouts, list-items/modes, saved-views, table-pagination/query.

Bless trybuild stderr with `TRYBUILD=overwrite` only on the toolchain pinned by the minimum CI leg in `.github/workflows/tests.yml`, using committed Cargo.lock. Preserve actual compiler/framework wording. Other CI legs set HALOGEN_SKIP_COMPILE_FAIL=1. A snapshot whose only change is a moved source path, after a module becomes a directory, is re-recorded on that toolchain with its message unchanged.

Any core/renderer code change requires the committed `crates/halogen-react/dist` build and demo theme (`npm --prefix examples/demo run build:theme`). CI checks both for drift, and browser/feature tests consume them.

Core tokens.test measures D45 variables in Node across both themes/densities and coarse overrides. It checks 4.5:1 text contrast, 3:1 control boundaries/rings/strong borders/selected fills/chart marks, blending opacity before comparison. Decorative borders have no contrast minimum. It also checks compact sizes decrease consistently, mouse targets reach 24px and coarse targets 44px, page padding 16/24/32px, column minimum 14rem, aside 320px, content 1280px, topbar and layer order. Fix token values rather than relax checks.

## Shop samples and docs previews

Shop (`examples/shop`, library `app`) compiles guide/README samples; The Forge owns feature tests and has no library docs harness. Use `writing-halogen-docs` and its Shop reference for samples, domain values and whole-page rewrites. Application fences are `rust,standalone_crate` with hidden `# use app::*;` and an item-only hidden main. Test fences are `rust,no_run,test_harness` with app imports. Unbuilt APIs require `rust,ignore` backed by unfinished roadmap phases. A sample's model is a plain `#[model]` struct: Halogen's builders take every model's columns, so a sample declares no line beside it.

The structural test checks required/allowed front matter, nonempty pages, navigation, links/anchors, rejected words in prose/title/description/preview alt, fenced languages/attributes, coverage links and Shop attachment. It doesn't compile the samples. Run Shop doctests for that; `-- --list` can confirm that rustdoc still collects a sample at its source line.

A fence requests one preview through `{preview="<alt>"}`, optionally alongside `title`. Only those keys are accepted, each once in braces after the language. Values can't contain a double quote or backslash, escaped or otherwise: embedded quotes can make rustdoc silently omit a sample. Preview alt must be nonempty; the sample must be compiled `rust,standalone_crate`, never compile_fail, in forms, tables, infolists, actions, dashboards-and-widgets, resources or notifications. Its committed scene must exist. A page-level preview key is outside the front-matter contract.

### Extraction and scene generation

`examples/shop/build.rs` reads pages with pulldown-cmark, counts all fenced code blocks from 1 and names each marked scene `<section>/<page>/<n>`. Thus `forms/text-input/3` corresponds to the third fence, whichever earlier fences have previews. Removing or adding a fence before a marked sample renumbers its scene, so a rewrite keeps the page's fences in place or regenerates its scenes. Hidden rustdoc lines are restored (`# `, lone `#`, escaped `##`), then syn extracts the builder into modules under OUT_DIR included by `examples/shop/tests/docs_previews.rs`. Compiling those modules verifies declarations; scene functions call the sample's own builder.

The section's Kind determines extraction:

- Forms, lists and infolists read the corresponding resource builder (any resource for lists), a free form/table/infolist builder or one component expression in main. Free table/infolist builders and column/entry expressions get a generated resource with the model's Shop policy so relation names resolve. Return type identifies a free builder's model; the first Model::column path identifies an expression's model.
- Forms use the first sample record on Edit after format_states, or empty Create for a locally declared Input struct. Infolists use the first record and repeatable View states. Lists use all records, except explicitly worded empty-state samples use none.
- Actions read the first Action<R>/ResourceAction<R> implementation and open its modal/confirmation through the real runner. Record actions use the last sample record, an open order for Shop; resource actions use the list header.
- Widget free functions return database-free stats overview, stat/array or chart content, including supported Result wrappers. Resources read a resource impl and choose View/Edit/Create/Index from its infolist/header builders or the docs page, with View's first record and Edit's last.
- Notifications extract the first Notification::new chain before send/send_to_database/broadcast. Literal builders work; referenced plain string/integer/bool parameters get defaults. Computed locals, record/user parameters and self have no supplied value. This serializes a toast without delivering it.

Sample implementations supply seed-derived records, path-keyed relationship option labels and loaded options. Repeater/builder paths include names such as items.product_id/page.product.product_id; repeatable entries wrap each item as `{ "values": …, "urls": {} }`.

The scene test applies list_state to scenes containing records. It reflects default sort and following levels, group, default filters and requested tab badge counts; chosen_query supplies a scene's illustrative user sort/group state. Records are filtered/sorted with key tiebreaks and groups/counts supplied as server props. Date groups and scene-specific query-filter/tab predicates have explicit implementations. Extending the cases requires faithful prepared data; no database query or server visit occurs in the frame.

```shell
cargo test -p halogen-shop --test docs_previews
```

The test compares JSON semantically, writes missing/changed scenes under examples/shop/previews, removes obsolete files and fails on drift. It also runs `missing`: walking named fields/columns/entries through layouts and checking record top-level keys. It uses an Edit/View record or the first list record; named containers own nested values, so inner items and later list rows need inspection. Empty lists and empty Create forms skip that check, as do action inputs, widgets and notification toasts, which have no record values to validate. Add absent values to the model's Sample rather than alter the docs builder to hide missing data.

Review written/deleted scenes, fix missing data and rerun until clean. Commit scenes with their page. The generator checks serialization, not model callbacks, server interaction or appearance. Record-dependent state/default_with/icon_using callbacks don't run; Edit defaults don't illustrate Create behavior. Conditions need their referenced form fields. Samples whose option can't appear stay unmarked; changing a page to provide a suitable sample requires a complete rewrite.

### Renderer checks and screenshots

```shell
npm test --workspace @halogenhq/react -- previews
```

`packages/react/src/previews.test.tsx` eagerly loads every committed scene, asserts at least one exists and mounts each through scenePage/SceneView in `preview/scene.tsx`, shared with the frame and conformance. It waits for lazy drawing/nonempty body text and rejects unknown components or console errors. It disables ResizeObserver for widget scenes so Recharts uses its initial jsdom size. A lone icon supplies no waiting text.

Because jsdom lays nothing out, its toast cases stub `scrollHeight`/`offsetHeight` and replace ResizeObserver with one that reports each target as soon as it watches it and again when the test asks, as the browser does when a target changes size. They prove a toast scene's box takes its content's height while the toast still grows in, and follows the parts of the toast's content when they change size after the first measure, as a font that loads or a narrower frame makes them. Its `atRest` cases stub animation frames, fonts, `getAnimations` and the loading count to prove `preview/rest.ts` waits for what loads, for fonts and for animations that end as each starts the next, and ignores an endless spinner. Another mounts a toast scene whose `toast()` a `vi.mock` of `@/lib/toast` holds back, as a late icon or actions chunk does, and proves the scene doesn't rest before its toast shows. `src/components/suspense.test.tsx` proves the count those cases read: a boundary from `@/components/suspense` counts as loading while its fallback shows, until its content shows. These assertions don't establish real browser geometry or correct alt text.

Build the separate frame with `npm run build:preview --workspace @halogenhq/react -- --outDir <folder>` and inspect its `?scene=<section>/<page>/<n>` in both appearances at the site's three measured docs columns: 286px (below `md`), 433px (`md` to `xl`) and 661px (from `xl`). The site reserves each preview's height and takes its PNG posters at those widths; the widest column is 898px. Capture after the frame posts `{ halogenPreview: { ready: true } }`: loaded on its own, the frame's parent is its own window, so a `message` listener there receives it once the first render has committed and a drawn frame shows nothing loading (no Suspense fallback, icon placeholder or toast still waiting for its code), no font loading and no running animation that ends, such as a toast's entry. Size screenshot height to the document height the frame posts from its ResizeObserver, and measure again after each width change. Avoid an arbitrary tall viewport: dialogs and toasts are fixed to its edges, and a viewport-height crop misrepresents their preview. Action and notification scenes reserve measured overlay/stack height; the frame removes the shell's full-window minimum.

A height that changes after `ready` with no input is a scene defect, because the site has already reserved and shown the resting height. To look for one in a real browser, serve the built frame with `vite preview --config vite.preview.config.ts --outDir <folder>` on a free port, delay a scene's chunks and fonts with Playwright's `page.route`, such as `notification-actions-*.js` and `*.woff2` for a toast scene, and record the frame's messages: `ready` must arrive with the scene drawn, and no height may follow it.

Check real labels, values, icons, colours, disabled states, density and nesting against alt text. Toasts stay persistent at rest and default bottom-end; timeout behavior can't be inferred from them. An option that needs a 48rem/56rem container or the `md` viewport shows at best in the widest columns, never at the 286/433/661px widths of the posters and reserved heights, and gets no preview marker. See the docs skill for authoring and the frontend skill for the protocol.

## Renderer contracts and conformance

The static renderer fixture under halogen/tests/support/renderer is for tests only. It proves neutral panel root/import-map/vendor delivery, rejection without a renderer or with incompatible schema/missing files, custom-page header actions and non-dashboard home behavior. Change it with the contract. The real renderer separately passes assert_renderer_conforms.

Framework-free runCorpus/runElements accept a renderer mount binding. React's corpus.test.tsx uses scenePage/SceneView to draw actual forms, infolists, lists/relation tables, widgets, render hooks and custom-page actions. Suites use Testing Library DOM events and reject console errors and WCAG 2.2 A/AA axe violations.

Use roles/labels/text. A data-halogen hook is allowed with whole-text assertions only when the hook itself is under test, as chart labels are; schema corpus checks reject other query kinds. runCorpus keeps every supported version/N-1 behavior and checks lucide equals LUCIDE_VERSION. runElements verifies naming/properties/change/blur/live field state, column/entry values, widget/hook props and page layout/header actions. Shell/tenant/navigation shared props need renderer and browser tests outside the content corpus.

Await lazy controls/layouts/actions/entries/table parts before synchronous queries, in both cold and warm runs. Renderer-specific behavior uses Vitest. The neutral crates/packages can't name react/tsx/jsx/vue/svelte, even in tests/messages/manifests, or depend on their adapters. Choose neutral fixture names and preserve root neutrality checks.

## Package fixtures for panels and tenancy

Fixture users implement Authenticatable and a UserProvider returning nobody, since requests use acting_as. Constant FORGE/ANVIL tenants implement RouteModel/RouteParam/HasKey/Tenant. Store resources use in-memory container stores with the resource macro. `halogen` names no database driver: its tests build with the driver feature that its dev-dependencies enable, as a host's driver feature completes it.

| Fixture | Rule |
|---|---|
| panels | Distinct PanelId types with one user type, handlers, url_in and page registration; second panel via panel::<Write>() |
| actions_in_panels | Action placement per panel, 404 outside registration, both runs in one typed-kit test |
| tenancy | 404 for missing/nonmember, default redirect and waiting-member registration/403 |
| tenant_domain | Explicit tenant hosts, absolute redirects and panel-owned APP_URL pages |
| billing | Subscribed Forge versus unsubscribed Anvil |
| discussions_in_panels/activity_log_tenants | Tenant-keyed storage/delivery/access and activity context |
| tenant_isolation | Isolation/ownership helpers on scoped stores and should_panic for omitted tenancy::key |

StoredRecords reads what is stored past every scope. Halogen implements it, with HasKey, for every `laravel::model::Model`, reading the model's table on its connection; the fixtures' constant tenants and store rows, which are no models, implement both by hand. Select tenant through app.halogen().tenant(&FORGE) or explicit URL. Inertia visits send x-inertia and page().version to avoid 409. Page-returning writes use submitted_from; JSON requests accept application/json. Redirect-flashed toast checks follow with cookies into a Halogen page before assert_notified.

## Domain tests in The Forge

Put behavior on the magazine record that needs it under examples/demo/tests/<area>. Its README defines personas/logins/layout, coverage and each typed helper's first use; keep those maps aligned. Use halogen-components for feature placement. Test-local resources represent misuse, hostile configuration, races or security opt-outs. Features without an honest placement use crate fixtures; TableSource pure logic also has source.rs unit tests.

Areas are posts, comments, taxonomy, events, audience, media, staff, activity, pages, panel, tenancy and portal, each a test crate with main/topic files/support. Useful placements:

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

Smoke runs assert_resource_smoke for allowed roles and checks denied roles. Install tests run generators against fixtures, including renderer/theme/panel. Redirects plugin tests use assert_plugin_conforms with a custom-element notice across renderers. Record each added resource/helper in smoke and the README maps.

Include `#[path = "../support/mod.rs"] mod support;` in each area. Shared helpers provide forge/anvil; verified MFA staff and Masthead role matrices; ActingAsStaff on requests/form actions/state; challenge constants/execution; draft/pending_comment/new_post defaults; query listening and failing notification storage.

### Context and deterministic records

Staff requests select tenant(&forge) at /admin/forge. Attach nonadmin members to Anvil; admins reach all titles. Login/challenge/confirmation/end impersonation stay at /admin. Create owned records with explicit publication or recycled forge factories so nested factories share it. An isolated factory otherwise creates another title and produces empty-list surprises.

Outside requests enter `app.halogen::<User>().tenant(&forge).scope(async || ..)` for resource methods, resource/page/action URLs and QueuedImport::store. export_rows/export_rows_with/import_row enter their TestPanel context already. Origin restores panel/tenant for queued jobs/callbacks/workflow steps; app.job/app.callback/run_import_workflow/deliver_discussion_notification need no extra scope. Host jobs inherit hidden context. Admin smoke uses the default tenant and requires recycled records; no default panics.

Owned resources get assert_tenant_isolation with a foreign row and assert_tenant_owns with forged owner/foreign related IDs. Ownership checks clear filters and cover a tab so default-hidden rows count. Shared without_tenant_scope resources (staff, meetups, venues, agenda items, redirects) omit these helpers with a coverage-map explanation. Portal tests use panel::<Write>().tenant(&forge), Vietnamese, acting_as without MFA. Run shared actions in both panels and assert registration denial elsewhere. Saved views/widget caches stay tenant-specific.

Use explicit DATABASE_URL for test PostgreSQL, mysql:// or mariadb:// with mysql feature, or sqlite::memory: with sqlite. refresh_database creates suffixed databases, leaving the named database intact; SQLite uses independent in-memory databases (U31). Assert portable ordering/search: NULL last, MySQL/MariaDB accent/case folding, SQLite ASCII case folding (D41). Cover SQL date buckets/grouping, cursor and views on every engine. Set searched emails explicitly to eliminate factory matches.

Freeze time before windowed throttles; sixty-per-minute upload coverage sends 61 within the same frozen minute. Set viewer/panel zones rather than trust the machine: Forge defaults to Asia/Ho_Chi_Minh and date groups cover Hanoi/Berlin.

### Requests and assertions

Use the typed kit, for example tenant(&forge).index::<PostResource>(), FormData::new().set(Post::title, ..), or call_page_action::<SettingsPage, PurgeCache>(()). Framework assert_inertia().component searches host resources/js/pages and is unsuitable for panel pages.

Prefer typed columns/relations for sort/filter/filter_relationship. Use filter_named for renamed/query filters and sort_computed for computed columns. Multi-sort/group/tab/column search/cursor use query pairs. Custom form/query-builder filters use nested JSON keys with constraint/operator/value and .inverse; encode Or positions as keyed objects so arrays don't collapse to []. Read cursor scroll/merge metadata; client props keep all records. Matching bulk helpers accept all-match or except keys.

save_view accepts SavedViewChoice name/default/shared/layout; update_view takes SavedViewChanges, delete_view an id. Writes redirect back from lists, and another owner's views return 404. Partial default-view tests need full X-Inertia/version/component/data headers. Request form/filter/page options with their respective helpers and verify tenant scope. Live state helpers set typed fields and assert_set/assert_not_set with record context for Edit.

Upload through multipart /admin/forge/uploads with staff/JSON, resource+field and optional record/action or page, fake images and faked local/public storage. Carry cookies and save returned tokens, including nested paths; pending files use halogen-tmp. Export helpers choose columns/format/keys; import accepts text/bytes/workbooks plus mapping. Row helpers test transformations without queues/files. submitted_from yields redirect error bags, otherwise errors are 422 JSON. Derive denial from roles/membership/records, never emails.

assert_halogen reads known PageComponent props into Rust types with unknown fields denied; custom payloads stay unchecked. Its assertions live in `crates/halogen/src/testing/page/`, a file for each part of a page they read: tables, forms, entries, actions, toasts and widgets, with the shared ones in its `mod.rs`. Prefer resource-typed assertions, action visibility/disabled/label/halt helpers, widget visibility/data and saved_views/saved_view/missing helpers. Fall back to equals/has_count/missing only for unsupported custom/shared/query/group/filter/scroll props. Role schema snapshots pin forms and tables. Inspect status/message/component/URL before props when debugging; 404 often means nonmembership or a foreign-title row.

### Asynchronous work

Every async feature ships fake-based assertions (D35): write/security events; database/broadcast notifications; record broadcasts; queued actions/bulk batches; queued exports; workflow-started imports or stepwise execution; discussion notification/mail; panel-scoped activity presence/absence.

Use queued_export/queued_run to retrieve jobs/callbacks and execute one at a time with app.job/app.callback so records/access can change between steps. Check global_search with its typed assertion and role-specific results. acting_as bypasses the MFA challenge; staff helpers or with_multi_factor_challenge_passed satisfy it. Test actual challenges with frozen time and app_authentication_code or the mail fake's email_authentication_code.

## Browser scenarios

Run Playwright in examples/demo/e2e using its README's setup/build commands. Supply APP_KEY (missing keys return 400), explicit DATABASE_URL created for this run, and a free E2E_PORT from 8001 upward. Build the selected engine's binary. Config refuses missing DATABASE_URL rather than empty .env's database. It runs migrate:fresh --seed --force, serves with sync queue and no Node on PATH, and logs mail links to SERVER_LOG. BASE_URL targets an existing seeded server with matching log. Changes reach it after rebuilding assets/theme and the demo binary.

Projects enumerate renderers, each on successive ports, with visual.spec.ts in the matching Playwright Linux Docker image and other scenarios in local Chromium. Docker must run; run-server manages the visual browser 1000 ports above the demo. arm64 baselines match Apple silicon/CI. Images live under __screenshots__/{projectName}. `--project=react` selects both React projects without consuming subsequent file arguments; visual.spec.ts selects visuals. Tag implementation-specific cases @react; others exclude foreign renderer tags. Untagged behavior, axe/public hooks/custom elements run everywhere. Support supplies the renderer ID for vendor paths.

Use getByRole/getByLabel/getByText. Query data-halogen only for its own contract; no raw CSS/tag/data-slot/lucide selectors. Root/workspace/CI oxlint runs no-raw-locators with a deliberate public-hook allowlist. Extend that list only for a warranted contract and never disable the rule per file. Shared semantic helpers are navigation, toast, records, columnHeaders and cards.

### Visual coverage

Visuals run before mutations on the seed. Capture both themes, touch widths 390/768, mouse 1024/1280/1440/1920 and compact 1440. Cover auth/dashboard/topbar; cards/list/no-match; subscribers/comment filters/sheet/selection; Create/Edit aside/action bar and View; wizard/repeater/relation managers; action modal/sheet/delete; palette/toast/error/collapsed sidebar.

Full-page shots use enough viewport height to stabilize sticky topbar/actions and separate shots for those parts. Compact sets the density attribute as the panel does. settle waits for deferred props, scrolls remaining skeletons into view, then returns to top. Docs previews use the document-sized frame procedure above rather than these shell-page dimensions.

The seed dates from the run day. visual.css/masks stabilize time elements, transparent date-input text with boxes kept, monthly audience growth/current writer fees and relative chart/date labels. Hide category-axis text through data-halogen-chart-labels with visibility:hidden so geometry stays; hide comment date titles through internal data-group-row because no public group hook exists. Compare overlays without underlying page content.

Use UTC/en-US/reduced motion and bypass CSP for visual.css; csp.spec owns the actual policy. For intended changes run `npx playwright test visual.spec.ts --update-snapshots`, optionally --project=react, and inspect every changed image. Refactors leave baselines intact and pass them with no diff.

### Isolation and diagnostics

Scenarios share one deterministic seed and run sequentially. Read existing data, use run-unique mutation names, count observed rows and restore seeded records. Put required domain data in the seed. Begin each scenario with its coverage/mutations comment. Staff logIn lands /admin/forge, tenancy switches to Anvil; portal logs into /login and reaches /write/forge/drafts in Vietnamese. Labels come from halogen/vi.json or portal catalogs.

Support exports test/expect/logIn/finders/audit and errors/run/renderer fixtures. errors rejects console exceptions and Vite requests, allowing only explicit deliberate regex failures. audit fails serious/critical WCAG 2.2 A/AA including target size; create pages through browser.newContext because axe opens another page. Scroll lazy charts/managers/View entries into view before waiting. accessibility.spec measures missing non-text contrast and 24px mouse/44px coarse targets. Inspect kept traces with playwright show-trace and expected/actual/diff screenshots in test-results beside fixture output.

## Finish the authorized lane

Only stop processes you started. Don't modify or serve ~/Workspaces/laravel-rust, use port 8000 or write the laravel database. Its --kill-others process group can terminate the maintainer's app when a child dies. Write only your own test databases.

Match verification to the change: unit tests for pure logic, compile-fail for introduced type bounds, Forge behavior/denial/invalid input at the correct title/panel, crate fixtures for contracts/unplaced rules. Owned resources need isolation/ownership/smoke; shared opt-outs need their map explanation. Async features need fake assertions and preserved panel/tenant origin; page features need typed helpers.

Run applicable conformance/renderer tests and semantic browser tests, inspecting appearance changes. Docs work needs structural checks and affected Shop doctests; preview work also needs reviewed generation, a clean docs_previews rerun and previews.test.tsx. Keep generated types/corpus/snapshots/scenes and applicable dist/theme/baselines current. Whole-rewrite affected user documentation and coverage maps under AGENTS.md.

For full lane verification run cargo fmt --all, cargo clippy --workspace --all-targets -- -D warnings, cargo test --workspace and root npm run check/types:check/test/build, with budgets and browser checks where relevant. Don't broaden a targeted prose-only task into unrelated builds or database work.
