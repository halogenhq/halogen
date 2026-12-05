# The Forge, Halogen's reference app

The Forge is an independent software magazine with a community around it. Its editors commission, review and publish articles, its moderators look after the comments, the meetups and the newsletter's readers, and its admins pay the writers. Each Halogen builder, option, page, widget and test helper is used where this magazine needs it, and the [coverage map](#coverage-map) gives each one's place and the reason it belongs there.

The app is built on [Laravel for Rust](https://laravel.com/rust) and mounts `halogen::Panel` at `/admin`. Halogen's feature tests, its end-to-end scenarios and its benchmark all run against it. It began as the Laravel for Rust skeleton (MIT, see `LICENSE.md`) with the skeleton's Vite frontend taken out, and serving it takes no Node: its own React components are plain ES modules in `public/build/`, and its theme, which the Tailwind CLI compiles from Halogen's stylesheet and those components, is committed built beside them.

## The domain

The staff are users with a `role`, and each role is one of the magazine's personas. When the panel refuses something, the reason is the user's role or a rule on the record.

| Role | Who | How the role differs from an editor |
|---|---|---|
| `Admin` | Editor-in-chief, publisher | Can do everything. Only admins see and set the writers' fees, edit another admin, invite and delete staff, and regenerate a staff member's API token. |
| `Editor` | Section editors | Every post, the taxonomy, the issues and the settings. Editors publish, feature and choose reviewers. |
| `Author` | Staff writers | Their own posts and their own staff record. They can't change a published post, feature a post or choose its reviewer, curate tags, or see the subscribers. |
| `Contributor` | Freelance writers | An author's rights, without any post's View page (a licensed cover stays private) and without the lists of categories and tags. An editor publishes their posts. |
| `Moderator` | Community managers | Comments, meetups, venues and subscribers. They write no posts and see no staff list. They edit a meetup's logistics but not its agenda, which is the editors' programme. |
| `Viewer` | Board members, analysts | Read everything except the subscribers, and write nothing. |

Some rules hold whatever the role. Nobody deletes their own account. A published post is unpublished before it can be deleted. A confirmed agenda slot is rescheduled rather than removed, so its meetup can't be deleted either. The post's model hooks decide who may publish a post or choose its reviewer, so the form, the actions and the relation managers all apply the same rule.

`APP_NAME` names the panel "The Forge". It opens on the dashboard, and its sidebar holds the magazine's four desks:

- **Newsroom:** Posts, New post, Comments with the number pending, Categories, and the Calendar with the number of this week's meetups. Tags are managed from a post.
- **Events:** Meetups and Venues. The meetup form writes the meetup's agenda items.
- **Audience:** Subscribers and the newsletter's Issues.
- **Administration**, folded until opened: Staff, Redirects, Settings, Check a link, and two external links, Analytics and Search Console, which open in a separate tab. Redirects, Check a link and Search Console come from the Redirects plugin.

## Logins

`migrate:fresh --seed` creates one staff member for each role and one invited author. Every password is `password`.

| Email | Name | Role | Language | Time zone |
|---|---|---|---|---|
| `test@example.com` | Linh Tran | Admin | English | Hanoi, the panel's |
| `editor@example.com` | Minh Nguyen | Editor | Vietnamese | Hanoi, the panel's |
| `author@example.com` | An Pham | Author | English | Hanoi, the panel's |
| `contributor@example.com` | Bao Le | Contributor | Vietnamese | Hanoi, the panel's |
| `moderator@example.com` | Chi Vo | Moderator | Vietnamese | Hanoi, the panel's |
| `viewer@example.com` | Dung Hoang | Viewer | English | `Europe/Berlin` |
| `invited@example.com` | Hai Do | Author, invited, with an unverified email | English | Hanoi, the panel's |

The seed is deterministic: it writes fixed rows, and dates them at fixed offsets from the day it runs. It holds:

- the sections and their subsections: News › Releases and Industry, Tutorials › Databases and Web, and Opinion;
- the editors' beats and the tags;
- 60 posts across the writers, half of them published, some with licensed covers and one syndicated;
- 150 comments: 40 pending, 100 approved and 10 spam;
- four venues, and eight meetups with their programmes and speakers: five past and three upcoming, one online and one paid;
- 500 subscribers and six issues of the newsletter;
- the publication's settings;
- the old links of three retitled posts and of the website's old feed.

## Layout

- `src/models/`: the models with their enums, factories and policies. `src/policies/admin.rs` holds `AdminPolicy`, which decides who enters the panel, who reads Analytics and the style guide, and who sees and changes the settings.
- `src/admin/mod.rs`: the panel, with its parts beside it:
  - `resources/`: one resource for each model;
  - `relation_managers/`: Staff → Posts and Reviews, Post → Tags and Venue → Meetups;
  - `actions/`: the record, bulk, resource and page actions, such as `Publish`, `ChangeAuthor`, `AddSpeakers` and `SyncPartnerFeed`, and the user menu's `ClearMyDrafts`;
  - `pages/`: the Settings page and the Calendar, a custom page;
  - `components/`: the venue's map picker, column and entry;
  - `dashboard.rs` and `widgets/`: the dashboard, its filters and every widget, those above and below a resource's pages included;
  - `profile.rs`: the profile page;
  - `navigation.rs`: `Desk`, the desks that group the sidebar;
  - `plugins/redirects/`: the Redirects plugin, with its config section, resource, page and render hook, the listener that keeps a retitled post's old link, and the built module in `dist/` that it embeds.
- `src/listeners.rs` and `src/jobs.rs`: the audit log that commits with each write, and the `ReindexPost` job.
- `src/http/`: the website's own handlers, such as the newsletter's double opt-in link.
- `src/console/mod.rs`: the schedule, which runs `halogen:prune` every hour.
- `src/docs.rs`: Halogen's guide, READMEs and agent skill, whose code samples compile as doctests of The Forge, so every example comes from its domain.
- `src/testing.rs`: the test setup, which sets `APP_URL` to `http://localhost` whatever URL the `.env` serves the app at, so the tests compare URLs on one origin.
- `database/`: the squashed migrations, and one seeder for each desk (`staff.rs`, `newsroom.rs`, `events.rs`, `audience.rs`) with its media.
- `public/`: the logos, the staff's portraits, the asset module (`build/halogen-extensions.js`, whose components are in `build/halogen/`) and the built theme (`build/halogen/theme.css`).
- `resources/css/halogen/theme.css`: the theme's entry, which [Building the theme](#building-the-theme) compiles.
- `resources/js/halogen/`: the components' prop types, which ts-rs generates from their Rust structs.
- `resources/lang/halogen/vi.json`: the panel's Vietnamese messages.
- `tests/`: the feature tests, one crate for each area of the domain, sharing `tests/support`:
  - `posts`, `comments`, `taxonomy`, `events`, `audience` and `staff`;
  - `pages`: the dashboard, Settings and the Calendar;
  - `panel`: the login, the shell and navigation, the theme and icons, the time zone, notifications, languages, routes, the Content Security Policy, plugins and the release checks;
  - `smoke`: every resource walked by each role;
  - `snapshots`: the posts schema as each role sees it;
  - `install.rs`: `halogen:install` and the generators, run on the skeleton in `tests/fixtures`.
- `e2e/`: the browser scenarios, which drive the served app in headless Chromium.
- `benches/panel/`: the panel's benchmark, which grows The Forge to a given scale and measures its staff's busiest requests.

## Running the tests

The app runs on PostgreSQL, MySQL, MariaDB and SQLite. A Cargo feature picks the driver: `postgres`, the default; `mysql`, which serves MariaDB too; or `sqlite`. `DATABASE_URL` in the environment names the database. `refresh_database` gives each test its own copy of it on the server, so the database user needs permission to create databases.

```sh
# PostgreSQL
DATABASE_URL=postgres://postgres@127.0.0.1/halogen_demo cargo test -p halogen-demo
# MySQL
DATABASE_URL=mysql://root@127.0.0.1/halogen_demo cargo test -p halogen-demo --no-default-features --features mysql
# MariaDB, whose URL scheme makes the query builder write MariaDB's SQL
DATABASE_URL=mariadb://root@127.0.0.1/halogen_demo cargo test -p halogen-demo --no-default-features --features mysql
# SQLite, with an in-memory database for each test
DATABASE_URL=sqlite::memory: cargo test -p halogen-demo --no-default-features --features sqlite
```

On SQLite each test builds its own in-memory database, because the file copies that `refresh_database` makes lock each other when tests run in parallel (upstream ask U31).

## Serving the app

`.env.example` names the panel with `APP_NAME` and has one preset of `DB_CONNECTION` and `DATABASE_URL` for each engine. Keep the preset of the driver that the app is built with, and give `cargo run` the same feature, as in `cargo run --no-default-features --features sqlite -- serve`.

```sh
cp examples/demo/.env.example examples/demo/.env
cd examples/demo
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8001
```

Then log in at `http://127.0.0.1:8001/admin` with one of the [logins](#logins).

## Building the theme

The panel loads The Forge's theme, `public/build/halogen/theme.css`, in place of Halogen's own stylesheet. Its entry, `resources/css/halogen/theme.css`, is the one that `make:halogen-theme` writes, with its `@source` pointed at the components in `public/build/halogen/`: it imports `@halogenhq/react/app.css`, Halogen's whole stylesheet, and the Tailwind CLI compiles it with the components' utilities in one pass. Rebuild it, with Node 24 or later, whenever `packages/react` or one of those components changes, and commit the result:

```sh
cd examples/demo
npm ci
npm run build:theme
```

`package.json` takes `@halogenhq/react` from `packages/react` in the repository. The `assets` workflow (`.github/workflows/assets.yml`) rebuilds the theme and fails when it differs from the committed file.

## Running the E2E scenarios

`e2e/` is a [Playwright](https://playwright.dev) package. Each `*.spec.ts` says at its top what it covers and what it changes. `support.ts` holds what they share:

- the seeded logins;
- a name unique to each test, for the records it creates;
- axe-core, which fails a page on any serious or critical WCAG 2.2 AA violation;
- a check that fails a test on any console error, uncaught exception or request to a Vite dev server that the test doesn't expect.

The scenarios run one at a time on a single `migrate:fresh --seed`, with no SQL file. Each reads the seed's records, creates what it changes under its own names and counts relative to what it read, so they pass in any order.

Playwright builds nothing. Before a run:

1. Build the app with the engine's feature.
2. Give it an `.env` with an `APP_KEY`, as under [Serving the app](#serving-the-app).
3. Set `DATABASE_URL` in the environment to a database that the run may empty. The config refuses to start the app without it, so a run never empties the database that `.env` names.
4. Start Docker. The screenshots of `visual.spec.ts` come from one browser wherever the suite runs: the config starts Playwright's Linux image, of the release that `e2e/` installs, as a second web server on port `E2E_PORT` + 1000, and the `visual` project's browser connects to it. The baselines in `__screenshots__/` are the image's arm64 build's, which an Apple silicon Mac and CI's arm64 runner both run natively.

The config then runs `migrate:fresh --seed` and serves the app on port 8001, or on `E2E_PORT`, with `QUEUE_CONNECTION=sync`, `APP_URL` set to its own URL, no Node on its `PATH`, and its stderr in `SERVER_LOG`, where the `log` mailer writes the links that `auth-pages.spec.ts` follows.

```sh
cargo build -p halogen-demo            # or --no-default-features --features mysql or sqlite
cd examples/demo/e2e
npm ci
npx playwright install chromium
export DATABASE_URL=postgres://postgres@127.0.0.1/halogen_e2e
npx playwright test                    # every scenario
npx playwright test reactivity         # one of them
E2E_PORT=8002 npx playwright test      # on another port
npx playwright test --project=visual --update-snapshots   # the screenshots' baselines, after a change of style
```

`BASE_URL` points the scenarios at an app that is already running instead, which must be freshly seeded and write its stderr to `SERVER_LOG`.

CI runs every scenario against PostgreSQL on each change, in the `e2e` job of `.github/workflows/tests.yml` on an `ubuntu-24.04-arm` runner, and keeps the traces of the scenarios that fail. Its `databases` job runs the feature tests and a smoke of four scenarios (`posts-table`, `relation-managers`, `conflict-merge` and `dashboard`) on each engine's oldest and newest supported release.

| Scenario | Covers |
|---|---|
| `posts-table.spec.ts` | The login page's first load under its budget of 150 KB of gzipped JavaScript, the asset module included; then the posts table: pagination, search, sort, filters, selection, a viewer's row and a bulk delete of the writer's own drafts; and the column layout an editor arranges in the column manager's modal and applies, kept across a reload and past a removed column, and reset. |
| `first-paint.spec.ts` | A cold load of the posts list that paints the panel's frame before the script arrives, and New post's empty form painted before the create page's response. |
| `reactivity.spec.ts`, `dependent-options.spec.ts`, `responsive-grid.spec.ts` | The post form's conditions, the meetup's capacity that its venue fills from the server, the post's subcategory that follows its category, and the post form's grid on both sides of `md`. |
| `meetup-seats.spec.ts` | The meetup's seats callout, a condition that compares two fields in the browser, with no request. |
| `field-behaviour.spec.ts` | A category's slug that follows its name, and a syndicated post's disabled canonical URL. |
| `list-visits.spec.ts` | The posts list's partial reloads, prefetch and cache tags; the posts search that the sidebar returns to, the subscribers search that the browser forgets, and a logout after which the next user of the browser sees none of the last one's searches. |
| `action-modals.spec.ts` | Publish and Change author on a post: Change author opening on the current author, the alert before a half-filled modal closes, Publish's "Schedule instead" stacked over it, and the focus after each modal. |
| `form-actions.spec.ts` | The API token that an admin regenerates beside its field on the Staff form, which the field shows without a reload, Copy puts on the clipboard and the save writes. |
| `relation-managers.spec.ts` | Staff → Posts and Reviews, and Post → Tags. |
| `rich-editor.spec.ts`, `markdown-editor.spec.ts` | A post's content and a comment's body. |
| `custom-components.spec.ts` | The Calendar page, drawn by the panel's exported card and badge and styled by utilities that only the theme compiles; the venue's map picker, column and entry; the dashboard item's anvil; the `data-halogen-*` hooks; and the Redirects plugin's render hook. |
| `passwords.spec.ts`, `conflict-merge.spec.ts` | The Staff form's password, and two sessions saving one staff member. |
| `tabs-and-wizard.spec.ts` | The Staff form's vertical tabs, and the Issue wizard over Precognition. |
| `list-states.spec.ts` | The comments queue: tabs and badges, the remembered list query, spam approved from the selection bar, the post filter and the poll; and on a 390 px phone, the selection bar at the bottom of the screen, in view as the queue scrolls, with no row moved by a selection. |
| `table-defaults.spec.ts` | Create another, default sorts, and the posts' rows prefetched on mousedown on Comments, Issues and Posts. |
| `locale.spec.ts` | A Vietnamese browser, and the editor's own language. |
| `time-zones.spec.ts` | A New York browser that reads the meetups and picks a post's publication time in Hanoi time, and the board member who reads the same times in Berlin time. |
| `panel-shell.spec.ts` | The theme of the first paint, leaving a dirty form, and an expired CSRF token. |
| `keyboard.spec.ts` | The command palette on ⌘K or Ctrl+K for a moderator, with the pages they may list and the records they opened last, which a logout forgets; Approve on the focused row of the comments queue by its `a`, then Enter; the queue's rows, which ↑ and ↓ move along and Space and `x` select; and the shortcut sheet on `?`, which lists the rows' keys and whose switch turns single-key shortcuts off. |
| `autosave.spec.ts` | The post form's bar in view at the top of the page, its "Unsaved changes", the autosave that says "Saved" without a toast and holds across a reload, and ⌘S or Ctrl+S. |
| `drafts-and-network.spec.ts` | A post's unsaved draft restored by Back, from the panel and from another site, and discarded; the Staff form's draft without the password; and offline, the banner, a sidebar click's Retry toast, and the post form's save that says it wasn't saved and goes once the browser is back online. |
| `shell-navigation.spec.ts` | The sidebar collapsed and its groups folded across a reload, its menus while collapsed, and a viewer's 403 inside the layout, with axe checking `region`. |
| `reflow.spec.ts` | Every list, form and page within the window at 1280, 1024, 834 and 390 px; the sidebar over the page below 1024 px; and on a phone the sticky top bar, "Back to Posts" and the Settings' tools folded into a menu. |
| `accessibility.spec.ts` | axe in light and dark mode on the login page, the posts' list, create, edit and View pages, the comments queue, the venue and subscriber View pages, Settings, the Calendar and each step of the Issue wizard; the focus after visits, saves, dialogs and deletes; boundaries and focus rings at 3:1 (WCAG 1.4.11, which axe doesn't check) on the dashboard, the posts list, a row's menu, the Publish dialog, the post form, the Staff form and its Role options, and Settings; targets of 24 px, and 44 px on a phone; and popups that neither slide nor zoom under reduced motion. |
| `visual.spec.ts` | Precision's screenshot baselines in light and dark mode, at 390 and 834 px with touch and at 1440 px: the login and forgot-password pages, the dashboard, the posts and subscribers lists, the post form, post 1's View page, the Publish modal and the delete confirmation. |
| `focus-and-announcements.spec.ts` | The Publish, Change author and Delete modals and the Invite staff slide-over, which hold the focus and leave the page behind them inert; the posts search's result summary, announced once; and the Staff form's tab named with its error count after a failed save. |
| `auth-pages.spec.ts` | Password reset, email verification and the profile, for a staff member who just joined. |
| `dashboard.spec.ts` | The dashboard's widgets and filters, who sees which, and the posts' weekly chart. |
| `database-notifications.spec.ts` | The bell and its drawer, for a contributor whose drafts an editor publishes. |
| `import-export.spec.ts` | A partner's feed imported into Posts through the list's dialog, and the subscribers' queued workbook, linked from its notification. |
| `csp.spec.ts` | The panel's strict CSP, with the nonce on scripts and style elements, on every kind of page: the auth pages, the dashboard, the lists, the View page, the rich and Markdown editors, the Calendar, the map, the Redirects plugin, the Issue wizard, Settings, a 404 and a viewer's 403, the bell, a modal, the import dialog and the collapsed sidebar. |
| `asset-delivery.spec.ts` | The bundle on the posts list and the post form: every script and the stylesheet compressed and `immutable`, each icon a chunk named by its hash, and a reload that revalidates nothing; on the Calendar, `app.js` and the import map's modules loaded once at their hashes and imported by no chunk, and the asset module given the panel's own React, Inertia router and registry. |

## Running the benchmark

`benches/panel` grows the subscribers, the posts and the comments to each scale of `BENCH_ROWS` in turn. At each scale it measures the requests that the staff make most, through the app's whole stack in the release profile and without a socket: each request's p50 and p99 latency, its queries, its payload and the heap it takes, and the initial JavaScript of each page of the bundle. It empties the database that `DATABASE_URL` names with `migrate:fresh --seed`, so that database's name must contain `bench`:

```sh
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 cargo bench -p halogen-demo --bench panel
```

Build it with the engine's feature, as for the tests. `benches/panel/main.rs` lists its other variables: the samples per case, the report's path, and a baseline report to fail against. The `bench` workflow (`.github/workflows/bench.yml`) runs it on every engine at 10,000 and 1,000,000 rows and fails a pull request that regresses against main's latest report. [Positioning](../../crates/halogen/docs/positioning.md#benchmark) publishes the numbers.

## Coverage map

Each row names one place in the domain, says why the feature belongs there, and links the page of [Halogen's docs](../../crates/halogen/docs/README.md) that documents it. A change that adds, moves or removes a feature updates its row in the same commit. [Planned phases](#planned-phases) gives the places of the features that the roadmap has yet to build, and [Not placed](#not-placed) lists the features that have no honest place in a magazine, each with what covers it instead.

**Runs on:** PostgreSQL 15 to 19, MySQL 8.4 and 9.7, MariaDB 10.11 to 12.3, and SQLite. Each has one command under [Running the tests](#running-the-tests) and a preset in `.env.example`, and CI runs the whole feature suite and an E2E smoke on each engine's oldest and newest release (`databases` in `.github/workflows/tests.yml`). On SQLite the smoke leaves out `conflict-merge`, whose merged save sometimes loses its toast with database sessions until U19.

### Panel (`src/admin/mod.rs`)

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `Panel::new(AdminPolicy::view_panel)`, `email_verification()` | The panel | Staff enter once their email is verified, and the seeded invitee waits at the prompt. | [Panel](../../crates/halogen/docs/panel.md#authentication-pages) |
| The brand name from `APP_NAME`, `brand_logo`, `dark_mode_brand_logo`, `brand_logo_height`, `favicon` | The panel, named in `.env` | The Forge's wordmark in both themes. The name, which each deployment sets, titles the pages and is the logo's text alternative. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| `brand_logo_collapsed` | The panel, `/logo-mark.svg` | The anvil alone, where the collapsed sidebar has no room for the wordmark. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| `colors`, from any opaque CSS color | The panel, `Colors::new().primary("#1447e6")` | The accent comes from the blue of the logo's anvil, with its shades checked at 4.5:1 in both themes. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| `theme`: `make:halogen-theme`'s entry over `@halogenhq/react/app.css` with an `@source`, loaded in place of Halogen's stylesheet at its content hash, which joins the Inertia version | The panel, `/build/halogen/theme.css`, compiled from `resources/css/halogen/theme.css`; `tests/panel/theme.rs` | The Calendar and the next meetup lay themselves out with utilities that Halogen's components never use, such as the month grid's fixed layout and its days' height. The theme compiles them with Halogen's classes in one pass, against the panel's tokens. | [Panel](../../crates/halogen/docs/panel.md#custom-theme) |
| `icons`, `IconAlias::DashboardNavigationItem`, `Icon::custom` drawn by the asset module's `registerHalogenIcon` | The dashboard's navigation item, `Icon::custom("forge-anvil")`; `tests/panel/theme.rs` | The sidebar leads home under the anvil of the magazine's logo. | [Panel](../../crates/halogen/docs/panel.md#icons) |
| `touch_icon`, `manifest`, `theme_color` | The panel, `/apple-touch-icon.png` | Staff add the panel to their phones' home screens, where it opens as an app in the page's colors. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| The system theme on the first paint without a client hint | A login in Safari or Firefox with a dark system theme | The color scheme that the bundle found keeps the next page from flashing light. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| The layout's frame painted from the server's props before the script runs | A cold load of the posts list; the login page's card | Staff on a slow connection see the sidebar and the page's frame at once. | [Panel](../../crates/halogen/docs/panel.md#layout) |
| `database_transactions()` | The panel | Each write commits with its audit entry. Subscribers opt out. | [Panel](../../crates/halogen/docs/panel.md#requests-and-writes) |
| `navigation_groups`, typed groups (`Desk`, `src/admin/navigation.rs`), `NavigationGroup::icon`, `collapsible`, `collapsed` | Newsroom, Events, Audience and Administration, which starts folded | The magazine's four desks. Each role works at one or two and folds the others away, and most staff work at the first ones. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| `navigation_item`, `NavigationItem::url`, `open_url_in_new_tab`, `icon`, `group`, `visible` | "Analytics" in Administration, `visible(AdminPolicy::view_analytics)` | Editors and admins read the traffic in an external tool, beside the panel. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| `NavigationItem::url_using` with a typed target, `sort` | "New post" in the Newsroom, `PostResource::url(ResourcePage::Create)`, `visible(PostPolicy::create)` | Writers start a post from wherever they are. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| The sidebar collapsed to its icons and its groups' folded state, kept across visits | Every page | Editors give the posts list the screen's whole width. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| The content width, 1280 px by default, and `max_content_width = Width::Full` on `#[halogen::resource]` and `CustomPage::MAX_CONTENT_WIDTH` | Every page at 1280 px; the Posts and Meetups pages and the Calendar fill the window | Posts and Meetups are the widest lists, and a month grid reads better wide; the forms and the other lists read better narrow. | [Panel](../../crates/halogen/docs/panel.md#layout) |
| The layout at every width: tables that scroll in their own box, the sidebar off-canvas below `lg`, the sticky top bar, headings that wrap, crumbs that truncate, "Back to {resource}", and header actions folded into a menu below `sm` | Every page at 1280, 1024, 834 and 390 px; "Back to Posts" on a post; the Settings' three tools on a phone | Editors check the queue on a tablet, and writers fix a typo from their phones. | [Panel](../../crates/halogen/docs/panel.md#layout) |
| Precision's components, with controls of at least 24 px under a mouse and 44 px under a coarse pointer, the phone's sidebar included | Every page at 390, 834 and 1440 px; `e2e/accessibility.spec.ts` | Writers fix a typo with a thumb on their phones, and editors work through the queue with a mouse at their desks. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| Precision's look, held by screenshot baselines | The login and forgot-password pages, the dashboard, the posts and subscribers lists, the post form, post 1's View page, the Publish modal and the delete confirmation, light and dark, at 390 and 834 px with touch and at 1440 px; `e2e/visual.spec.ts` | These are the pages that every desk opens each day, on a phone, a tablet and a desk, so a change of style shows before it ships. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| Boundaries and focus rings at 3:1 (WCAG 1.4.11) | The dashboard, the posts list, a row's menu, the Publish dialog, the post form, the Staff form and its Role options, and Settings, in both themes; `e2e/accessibility.spec.ts` | Staff who work by keyboard follow the focus through the busiest pages, and every field's edge stands out from the page in either theme. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| `user_menu_items`, `MenuItem::visible`, `open_url_in_new_tab` | "Style guide", `visible(AdminPolicy::view_style_guide)` | Writers (authors, contributors and editors) keep the house style open beside the panel. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| A second `user_menu_items` group, `MenuItem::action`, a `UserMenuAction` with a confirmation and `Color::Danger` | "Clear my drafts", for writers (`src/admin/actions/clear_my_drafts.rs`) | Writers start their pitches over while their published posts stay. | [Actions](../../crates/halogen/docs/actions.md#user-menu-actions) |
| `user_name`, `user_avatar` | The panel | The name followed by the role's label, and the avatar from `User::avatar` on the `public` disk. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| `unsaved_changes_alerts()` | The panel | Posts and issues are long forms. | [Panel](../../crates/halogen/docs/panel.md#requests-and-writes) |
| The error page inside the layout, with breadcrumbs and Go back | A viewer opening a post's edit URL (`403`); an unknown post key (`404`) | Viewers read the posts but edit none, and links outlive deleted posts. | [Panel](../../crates/halogen/docs/panel.md#errors-and-breadcrumbs) |
| `error_notification(StatusCode::PAYLOAD_TOO_LARGE, ..)` | The panel | Writers attach photos straight from their cameras, past the server's 16 MB. | [Panel](../../crates/halogen/docs/panel.md#errors-and-breadcrumbs) |
| Breadcrumbs, with the record's crumb linked to its View page | Every record page; a post's edit page leads to its View page | Editors move between a post's View and edit pages. | [Panel](../../crates/halogen/docs/panel.md#errors-and-breadcrumbs) |
| `middleware`, `auth_middleware` | `CacheHeaders`: `private, no-cache` on every panel page, `no-store` once logged in | The browser revalidates panel pages and never stores a logged-in user's. | [Panel](../../crates/halogen/docs/panel.md#requests-and-writes) |
| `translations("vi", ..)`, `locale_using` | The panel | A Hanoi newsroom: the staff member's `locale`, or else the browser's `Accept-Language`. | [Panel](../../crates/halogen/docs/panel.md#languages) |
| `timezone("Asia/Ho_Chi_Minh")`, `timezone_using` | The panel, and the Staff form's "Time zone" (`User::timezone`), which the board member in Berlin has set; `tests/panel/timezone.rs`, `e2e/time-zones.spec.ts` | The Hanoi newsroom reads its columns, entries, pickers, date filters and exports in Hanoi time from any browser, and a staff member away from it reads them in their own zone. | [Panel](../../crates/halogen/docs/panel.md#time-zones) |
| `dashboard`, `resource`, `page`, `custom_page`, `profile`, `database_notifications`, `asset_module` | The panel | Every page below, and the asset module `/build/halogen-extensions.js`. | [Panel](../../crates/halogen/docs/panel.md#reference) |
| The boot check, `halogen::testing::assert_panel_boots` | The panel, in `tests/panel/boot_check.rs`, which runs the `panel_boots` test that `halogen:install` writes | `cargo test` checks each resource, page and relationship that the magazine adds before a deploy boots it: the slugs, the labels, the related models' resources and what each resource's `new` finds. | [Testing](../../crates/halogen/docs/testing.md#the-boot-check) |
| The strict Content Security Policy, with a nonce on each response for scripts and style elements, and `'unsafe-inline'` for `style` attributes alone | Every panel response; `e2e/csp.spec.ts` fails on any violation | The panel runs only its own scripts and style elements. The chart's, the rich editor's, Base UI's (its toasts' included, through the `CSPProvider`) and the progress bar's styles carry the nonce. | [Security](../../crates/halogen/docs/security.md#content-security-policy) |
| `content_security_policy(\|csp\| csp.report_to_panel())`, the throttled `POST /admin/csp-reports` that logs each report | The panel; `tests/panel/csp.rs` | The newsroom's log shows what the strict policy refused, as when a plugin's update adds a style without the nonce. | [Security](../../crates/halogen/docs/security.md#violation-reports) |
| The bundle compressed and `immutable`, the pages and visits compressed, and the CSV export streamed as it is | Every page; `tests/panel/routes.rs`, `tests/posts/export.rs`, `e2e/asset-delivery.spec.ts` | Writers file from the road over a phone's connection, and a reload asks the server for none of the bundle again. | [Deployment](../../crates/halogen/docs/deployment.md#caching-and-compression) |
| The login's second bucket, five failed attempts a minute from one IP address whatever the login (`login_rate_limit`'s default) | The login page | The whole newsroom logs in from the office's one address, so successes don't count, while a password sprayed over the staff's accounts stops after the fifth failure. | [Security](../../crates/halogen/docs/security.md#panel-access) |
| Exports started by a `POST` with a one-time signed link, and per-user throttles on starting exports and imports | The Posts and Subscribers exports, the Posts import | A cross-site page can't make an editor's browser export the archive or queue a workbook. | [Security](../../crates/halogen/docs/security.md#exports-and-imports) |
| Uploads that need `create`, or `update` of the record they name, the per-user throttle (60 a minute) and `max_pending_upload_bytes` | The post's cover and the images in its content; 64 MB for each writer | A viewer reads every post and uploads nothing, and abandoned drafts can't fill the newsroom's disk. | [Security](../../crates/halogen/docs/security.md#file-uploads-and-rich-editor-attachments) |
| The security events and `assert_security_event` | The login, logout and password reset in `tests/panel/security_events.rs`, a viewer's denied create page, the Posts and Subscribers export downloads, and the Posts import | The newsroom's trail of who logged in, who was refused and who took the archive away. P53's activity log records them. | [Security](../../crates/halogen/docs/security.md#security-events) |
| The `halogen.authorize`, `halogen.validate`, `halogen.write` and `halogen.query` spans, with `halogen.resource` and `halogen.action` | Posts: a save, the list, the export, and a bulk delete that skips a published post, in `tests/posts/spans.rs` | The operations team times the newsroom's busiest resource by action, and no span carries an embargoed draft's text into the tracing tool. | [Deployment](../../crates/halogen/docs/deployment.md#tracing) |
| `files_disk("local")`, a private disk, which the boot checks | The post covers' uploads that wait for a save, and the Subscribers export's workbook | Licensed photos and readers' addresses stay on the private disk, which a deploy points at a private bucket. | [Security](../../crates/halogen/docs/security.md#exports-and-imports) |
| `halogen:doctor`, `--strict`, `readiness_route` at `/admin/ready` | The deploy's check before a release takes traffic; `tests/panel/doctor.rs` drops the index of a writer's posts and the notifications table | A migration that loses the index behind a writer's posts, or the table that the bell reads, is caught before the newsroom's lists slow down or its bell fails. | [Deployment](../../crates/halogen/docs/deployment.md#checking-a-release) |
| `halogen:prune` in the schedule (`src/console/mod.rs`, hourly) | The post covers' abandoned uploads after a day, and the subscribers' workbooks after a week | Abandoned drafts don't fill the disk, and readers' addresses don't linger in old workbooks. | [Deployment](../../crates/halogen/docs/deployment.md#uploads-and-files) |
| Asset modules and the files they import, at their content hashes (`?id=`, through the import map), folded into the Inertia version | `/build/halogen-extensions.js` and the `halogen/*.js` files it imports, hashed from `public`; the Redirects plugin's embedded `redirects.js` and its `redirects-notice.js`; `tests/panel/routes.rs` | A deploy that changes the map picker, the Calendar or the Redirects notice reloads the editors' open pages, and their browsers never run a stale file. | [Plugins](../../crates/halogen/docs/plugins.md#asset-modules) |
| `path`, `locale`, `without_login` | P16's second panel, the contributors' portal at `/write`, in Vietnamese only, reached through the host's own login page | One panel can't show a second path, a fixed language and its own login at once. | [Panel](../../crates/halogen/docs/panel.md#reference) |

### Indexes (`database/migrations`)

A list sorts, filters and counts in the database, so each place below has the index it reads. Every foreign key has one, which MySQL and MariaDB add for a constraint but PostgreSQL and SQLite don't, and so does every column that a list sorts or filters on, apart from the text that search matches anywhere in a value. Each index is named `{table}_{columns}_index`.

| Index | Place | Why there |
|---|---|---|
| `posts`: `user_id, published`; `reviewer_id`; `category_id`; `subcategory_id` | A writer's posts and drafts, a reviewer's posts, the Category filter and the sections' counts | The keys of a post, which the Staff managers, the doughnut chart and a deleted section's posts read. |
| `posts`: `title`, `stage`, `cover`, `published_at`, `created_at`, `published, published_at`; `slug` | The posts list's sorts and filters, the Calendar, the weekly chart and the writers' fees; `after_save`'s check of the slug | Every page of the list and the dashboard read them. |
| `post_tag`: `tag_id`; `category_user`: `user_id`; `categories`: `parent_id`, `name` | A tag's posts, a staff member's beats, a section's subsections, and the Categories list's sort | The other side of each pivot's unique index, and the taxonomy's lists. |
| `comments`: `post_id`; `status, created_at`; `created_at` | The posts list's comment counts and a post's delete; the queue's tabs, and the Received filter and sort | The posts list counts each page's comments, and a moderator works the queue all day. |
| `meetups`: `venue_id`, `title`, `starts_at`; `agenda_items`: `meetup_id, position`; `venues`: `name`, `city`, `capacity` | A venue's meetups, and the Meetups list's sorts and Upcoming filter; a meetup's programme in its order; the Venues list's sorts | The events desk's lists and managers. |
| `subscribers`: `status, created_at`, `created_at`, `first_name`, `last_name`, `confirmed_at`; `issues`: `send_at`, `sent_at` | The subscribers' Status filter with its default sort, and the other sorts and filters of a long list; the Issues list's sorts | The audience desk's lists. |
| `users`: `name`, `email_verified_at`; `redirects`: `post_id`, `created_at`; `notifications`: `user_id, created_at, id`, `user_id, read_at` | The Staff list's sort and Verified filter; a post's old links and the Redirects list's sort; the bell's pages and unread count | The administration's lists and the shell's bell. |

### Resources (`#[halogen::resource]`)

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `model`, `policy`, `record_title_attribute` as a typed column, `navigation_icon` | Every resource | | [Resources](../../crates/halogen/docs/resources.md#defining-a-resource) |
| `slug`, `model_label`, `plural_model_label`, `navigation_label` | Staff: `slug = "staff"`, "staff member", "staff", "Staff" | The panel's users are the magazine's staff. | [Resources](../../crates/halogen/docs/resources.md#labels-urls-and-navigation) |
| `navigation_group`, `navigation_sort` | The Newsroom's resources | Posts first, then the moderation queue, then the taxonomy. | [Resources](../../crates/halogen/docs/resources.md#labels-urls-and-navigation) |
| `navigation = false` | Tags, AgendaItems | Tags are curated from a post, and the meetup form writes the agenda items. | [Resources](../../crates/halogen/docs/resources.md#labels-urls-and-navigation) |
| `view = true` with an infolist | Posts, Venues, Subscribers | A published post that colleagues read, a venue's logistics, and a subscriber whom support looks up. | [Resources](../../crates/halogen/docs/resources.md#the-view-page) |
| `view = true` without an infolist | Staff | A colleague's profile is the read-only form. | [Resources](../../crates/halogen/docs/resources.md#the-view-page) |
| `version = Post::lock_version` | Posts | A writer and an editor edit a post together, and a counter tells apart saves made in the same second. | [Resources](../../crates/halogen/docs/resources.md#stale-saves) |
| `autosave = Duration::from_secs(5)`, its quiet save, its "Saving…", "Saved" and "Not saved", and its conflict dialog | Posts' edit page; `tests/posts/conflicts.rs`, `e2e/autosave.spec.ts` | A writer drafting a long post never loses it to a closed tab, and an editor's save in between still asks before either is overwritten. | [Resources](../../crates/halogen/docs/resources.md#saving-the-form) |
| The sticky form actions with "Unsaved changes", and ⌘S or Ctrl+S | Every create and edit form without a wizard; the post form in `e2e/autosave.spec.ts` | The post form runs past the window, so its Save stays in reach. | [Resources](../../crates/halogen/docs/resources.md#saving-the-form) |
| A write transaction that takes SQLite's write lock before its check | The post form's conflict dialog | Two saves at once end in one save and one conflict on SQLite too. | [Resources](../../crates/halogen/docs/resources.md#stale-saves) |
| The `updated_at` version token, the default | Staff and the other resources | The default needs no column of its own. | [Resources](../../crates/halogen/docs/resources.md#stale-saves) |
| `database_transactions = false` | Subscribers | `after_create` sends the double opt-in mail, which must not wait on a transaction. Its signed link (`ValidateSignature`) confirms the subscription once. | [Resources](../../crates/halogen/docs/resources.md#transactions-and-write-events) |
| `query` | Posts, Staff | Authors and contributors reach only their own posts and their own staff record. | [Resources](../../crates/halogen/docs/resources.md#scoping-the-records) |
| `navigation_badge` | Comments | The number of pending comments, in `Color::Warning`. | [Resources](../../crates/halogen/docs/resources.md#labels-urls-and-navigation) |
| `before_create` | Posts | A writer holds at most 20 drafts. | [Resources](../../crates/halogen/docs/resources.md#hooks) |
| `before_save` | Posts | Authors can't change a published post. | [Resources](../../crates/halogen/docs/resources.md#hooks) |
| `after_create`, `after_save` | Posts | The slug that the hook derives must be unique, and each save dispatches `ReindexPost`. | [Resources](../../crates/halogen/docs/resources.md#hooks) |
| `before_delete`, a bulk delete's included | Staff | A writer's posts would go with them, so their posts are handed over first. | [Resources](../../crates/halogen/docs/resources.md#hooks) |
| `after_delete` | Posts | A deleted post's licensed cover leaves the private disk. | [Resources](../../crates/halogen/docs/resources.md#hooks) |
| `mutate_before_create`, `mutate_before_save`, `FormData::{get, set}` | Posts | A post that an editor publishes without a date goes out now. | [Resources](../../crates/halogen/docs/resources.md#changing-the-forms-data) |
| `mutate_before_fill` | Posts | A post without a reading time opens with an estimate from its words. | [Resources](../../crates/halogen/docs/resources.md#changing-the-forms-data) |
| `create_page_redirect` with a typed `ResourcePage` | Subscribers | The community team adds readers one after another from support requests, so a create returns to the list. | [Resources](../../crates/halogen/docs/resources.md#after-a-save) |
| The save toasts that name the model and the record, with a View link | Every resource's create and edit pages | Whoever saves sees what they saved, and opens it from the toast. | [Resources](../../crates/halogen/docs/resources.md#after-a-save) |
| `saved_notification` | Posts | A save of a live post says that readers see it at once. | [Resources](../../crates/halogen/docs/resources.md#after-a-save) |
| `#[filter]` with `QueryFilter` | Posts `mine`; Meetups `upcoming` | A writer's own posts, and organisers who plan ahead. | [Filters](../../crates/halogen/docs/filters.md#query-filters) |
| `rules`, `Rules::field` on a typed column, `Rule::one_of` with the column's values | Staff: `User::role` on one's own record | Nobody changes their own role, so the magazine always keeps an admin. | [Resources](../../crates/halogen/docs/resources.md#rules-that-need-the-user) |
| `infolist`, `record_actions`, `toolbar_actions`, `index_header_actions`, `edit_header_actions`, `view_header_actions`, `relation_managers` | See the sections below | | [Resources](../../crates/halogen/docs/resources.md#defining-a-resource) |

### Form fields

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `TextInput` text, `max_length`, `autofocus` | Post `title` | The first thing a writer types. | [Fields](../../crates/halogen/docs/fields.md#text) |
| `email`, `unique` | Staff `email`, Subscriber `email`, Comment `author_email`, Settings `contact_email` | | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `password`, `revealable`, `required_on(Operation::Create)`, `min_length`, `confirmed`, `TextInput::virtual_field("password_confirmation")` | Staff, Security tab | A staff member's password, typed twice. | [Fields](../../crates/halogen/docs/fields.md#text) |
| `password` on a `#[serde(skip)]` `String` | Meetup `stream_key` | The RTMP key is written but never sent back to the browser, and write events mask it. | [Fields](../../crates/halogen/docs/fields.md#text) |
| `tel` | Venue `phone` | | [Fields](../../crates/halogen/docs/fields.md#text) |
| `url`, `rule(Rule::starts_with(["https://"]))`, `validation_attribute("stream address")` | Meetup `stream_url` | Streams are HTTPS links. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `url`, `prefix_icon(Icon::Globe)` | Venue `website` | | [Fields](../../crates/halogen/docs/fields.md#text) |
| `suffix_icon(Icon::Mail)`, `placeholder` | Subscriber `email` | | [Fields](../../crates/halogen/docs/fields.md#text) |
| `integer` and `length(6)` on a `String` | Venue `postal_code` | Vietnamese postcodes have six digits. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `alpha`, `length(2)`, `one_of(["VN", "SG", "TH"])` | Venue `country_code` | The Forge holds meetups in three countries. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `alpha_num` | Tag `handle` | Hashtags have no dashes. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `alpha_dash`, `prefix("github.com/")` | Speaker `github` | GitHub user names. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `regex`, `not_one_of(["feed", "search", "admin"])`, `prefix("/categories/")` | Category `slug` | Safe in a URL and clear of the website's reserved paths. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `ip`, `read_only` | Comment `ip_address` | The website records it and moderators read it. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `json` | Settings `structured_data` (a `Textarea`) | The website embeds the publisher's JSON-LD. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `TextInput` on numbers: `min_value`, `max_value`, `suffix` | Post `reading_time` ("min") | | [Fields](../../crates/halogen/docs/fields.md#text) |
| `step`, `multiple_of`, `suffix("₫")`, `min_value` | Meetup `price` | Prices in VND, by the thousand. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `lte` | Meetup `reserved_seats`, `lte(Meetup::capacity)` | The sponsors' seats fit in the room. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `disabled_on(Operation::Edit)` | Issue `number` | An issue keeps its number. | [Fields](../../crates/halogen/docs/fields.md#who-sees-and-changes-a-field) |
| `Textarea`, `rows`, `autosize`, `max_length`, `required_if(Post::stage, Stage::Ready)` | Post `excerpt` | A post that is ready to publish needs its teaser. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `Textarea` | Staff `bio` | | [Fields](../../crates/halogen/docs/fields.md#text) |
| `Select::options`, `multiple`, `searchable`, `min_items`, `max_items`, `default` | Meetup `languages` | One to three of many languages. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `option_groups`, `disable_option_when` | Meetup `level` | Masterclasses are by invitation: they show but can't be chosen. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `enum_options` | Post `stage` in a writer's Posts manager, Staff `role` | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `boolean` | Meetup `paid` ("Entry") | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `options_from` | Post `subcategory_id`, from `category_id` | A subcategory is a child of the chosen category. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `Select::relationship` on a foreign key typed by the related key, `hidden_on(Operation::Create)`, `read_only` | Post `user_id` ("Author") | The edit page shows whose post it is, and Change author hands it over. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `modify_query`, `searchable_columns`, `option_label`, `editable_by` | Post `reviewer_id` | Verified staff only, found by name or email and shown with their email; editors choose. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `preload`, `ignore_record` | Category `parent_id` | There are few categories, and none is its own parent. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `preload`, `option_label` | Meetup `venue_id` | There are few venues, each named with its city. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `searchable` on a relationship | Comment `post_id` | There are thousands of posts. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `Select::belongs_to_many` | Post `tags` | Synced in the save's transaction; the edit page labels the linked tags with one query. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| A list input's default `max_items_for_processing` (500), with its keys de-duplicated and checked in one query | Post `tags` | A crafted save of 100,000 tag keys is a `422` before any key is read, so it can't hold a worker. | [Security](../../crates/halogen/docs/security.md#processing-caps) |
| `CheckboxList::enum_options`, `columns`, `bulk_toggleable` | Meetup `audiences` | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `CheckboxList::options` | Subscriber `interests` | The newsletter's editions. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `CheckboxList::belongs_to_many` | Staff `categories` ("Beats") | An editor covers a few sections. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `Radio::enum_options`, `descriptions(Visibility::descriptions())`, `inline`, `default` | Post `visibility` | Three choices, each explained by its variant's `#[description]`. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `Radio::options` | Subscriber `locale` | Two languages. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `Radio::boolean` | Post `comments_enabled` | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `Toggle`, `on_icon`, `off_icon`, `on_color`, `editable_by` | Post `published` and `published_at`, `editable_by(PostPolicy::publish_posts)` | A contributor sees whether and when their post is out, and an editor publishes it. | [Fields](../../crates/halogen/docs/fields.md#who-sees-and-changes-a-field) |
| `Toggle::inline`, `default` | Meetup `online`, `inline(false)`, `default(false)` | Its conditions read the default on the create page. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `Checkbox`, `visible_to` | Post `featured`, `visible_to(PostPolicy::feature)` | Editors feature posts. | [Fields](../../crates/halogen/docs/fields.md#who-sees-and-changes-a-field) |
| `Checkbox::accepted` | Post `cover_licensed`, `visible_when(field(Post::cover).filled())` | Nobody uploads a cover without the rights to it. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `DateTimePicker`, `min_date` | Post `published_at`, `min_date(FOUNDED_ON)` | Back-dated imports can't predate the magazine. | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `timezone`, `without_seconds`, `prefix_icon` | Meetup `starts_at`, `timezone("Asia/Ho_Chi_Minh")` | Meetups run on Hanoi time, whatever the organiser's own zone. | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `after` | Meetup `ends_at`, `after(Meetup::starts_at)` | | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `before_or_equal` | Meetup `registration_closes_at` | Registration closes by the start. | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `DatePicker` | Post `expires_on` | The last day the post shows. | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `TimePicker`, `without_seconds` | AgendaItem `starts_at` | A slot's time on the meetup's day. | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `Hidden`, `default` | Subscriber `source`, `default("panel")` | Imports write `import`, and the website writes `website`. | [Fields](../../crates/halogen/docs/fields.md#available-fields) |
| `Hidden::fill_on_create` | Post `user_id` | A new post's author is the staff member who creates it, which the policy can't check, since it sees the post before the write. | [Fields](../../crates/halogen/docs/fields.md#who-sees-and-changes-a-field) |
| `FileUpload::image`, `disk("local")`, `directory`, `accepted_file_types`, `max_size_kb` | Post `cover` | Licensed photos stay private, and their previews are signed. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `visibility(FileVisibility::Public)` | Staff `avatar` | Avatars show on the website. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `FileUpload` on a list, `reorderable` | Venue `photos` | The first photo leads. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `accepted_file_types(["application/pdf"])` | Meetup `slides` | The speakers' decks, after the meetup. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `RichEditor` on HTML, `disable_toolbar_buttons([RichEditorTool::H1])`, `file_attachments_disk`, `file_attachments_directory`, `file_attachments_accepted_file_types`, `file_attachments_max_size_kb` | Post `content` | The title is the page's `h1`, and images stay on the private disk. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `RichEditor` on TipTap JSON, `toolbar_buttons`, `file_attachments_visibility` | Meetup `description` | A short public blurb with a small toolbar. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `MarkdownEditor`, `toolbar_buttons` | Comment `body` | Readers write Markdown with code blocks. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `MarkdownEditor`, `disable_toolbar_buttons([MarkdownEditorTool::Table])`, `max_length` | Issue `intro` | Email clients mangle tables. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `ColorPicker` | Category `color` | A section's accent on the website. | [Fields](../../crates/halogen/docs/fields.md#available-fields) |
| `TagsInput::suggestions` | Meetup `topics` | | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `TagsInput::separated(",")` | Meetup `keywords` | The event page's meta keywords. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `KeyValue`, `key_label`, `value_label`, `key_placeholder`, `value_placeholder` | Venue `details` | The Wi-Fi network, the door code, the contact. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `ToggleButtons::options`, `colors`, `icons`, `grouped`, `default` | Post `stage`; Meetup `kind` | A post's stage has one color and one icon on the form's buttons, in the list's badges and on the View page, and its enum gives all three. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `ToggleButtons::multiple` | Venue `amenities` | Wi-Fi, step-free access, a projector and parking, each with its icon. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `ToggleButtons::boolean` | Issue `track_opens` | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `Repeater`, `item_label`, `add_action_label`, `max_items`, `cloneable`, `collapsible`; a nested `required_when` | Meetup `speakers` | Guest speakers have no account, and a keynote speaker leaves an email. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `Repeater::min_items`, `without_reordering` | The `AddSpeakers` modal | At least one speaker, appended in any order. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `Repeater::has_many`, `order_column` | Meetup `agenda_items` | The slots are records, written in order, each under `AgendaItemPolicy`. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `Builder`, `block`, `collapsed`, `max_items`, `cloneable`; `hidden_label` in a block | Issue `sections` | A newsletter is composed of heading, story and sponsor blocks. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `CustomField` (`MapPicker`) | Venue `location` | A venue has a place on the map. | [Plugins](../../crates/halogen/docs/plugins.md#custom-fields-columns-and-entries) |
| `TextEntry` in a form | Post `created_at`, and the word count through `TextEntry::state`, both `hidden_on(Operation::Create)` | | [Entries](../../crates/halogen/docs/entries.md#entries-in-forms) |
| `TextEntry::visible_on(Operation::View)` | Staff `email_verified_at` | Only the profile tells when the email was verified. | [Entries](../../crates/halogen/docs/entries.md#entries-in-forms) |

### Field behaviour and layouts

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `label`, `placeholder`, `helper_text`, `column_span_full`, `Form::columns` | Throughout; the Venue form's `columns(2)` | | [Fields](../../crates/halogen/docs/fields.md#options-of-every-field) |
| `hint`, `hint_icon`, `disabled` | Post `canonical_url`, "Set on import" | Only the posts import sets it. | [Fields](../../crates/halogen/docs/fields.md#who-sees-and-changes-a-field) |
| `visible_when`, `field(..).is_true()` | Post `published_at` | | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `field(..).is_in(..)` | Post `reviewer_id`, while `stage` is `InReview` or `Ready` | | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `and`, `filled()` | Meetup `stream_key`, once the meetup is `online` and `stream_url` is filled | | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `field(..).gte(field(..))`, a comparison between two fields | The Meetup form's "Sponsors hold every seat" `Callout` (`Status::Warning`) | The organiser sees at once when the sponsors' reserved seats leave none for public registration. | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `hidden_when`, `prohibited_if(Meetup::online, true)` | Meetup `venue_id` | An online meetup has no venue. | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `required_when`, `disabled_when`, `prohibited_unless(Meetup::paid, true)` | Meetup `price` | Only paid entry has a price. | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `after_state_updated`, `FormState::get`, `FormState::set` | Meetup `venue_id`, which fills `capacity` with the venue's | A meetup fills the room it's held in, and the organiser can still lower the capacity for a smaller event. | [Fields](../../crates/halogen/docs/fields.md#live-fields) |
| `unique_where`, `validation_message(RuleKind::Unique, ..)` | Category `name`, unique among the top-level categories | News › Releases and Events › Releases may share a name. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `derive_from(.., Derive::Slug)` | Category `slug` | | [Fields](../../crates/halogen/docs/fields.md#derived-and-transformed-values) |
| `derive_from(.., Derive::Copy)` | Post `seo_title`, from `title` | Search engines get the title until someone edits it. | [Fields](../../crates/halogen/docs/fields.md#derived-and-transformed-values) |
| `derive_from(.., Derive::Lowercase)` | Tag `handle`, from `name` | | [Fields](../../crates/halogen/docs/fields.md#derived-and-transformed-values) |
| `dehydrate_state` | Subscriber `email`, lowercased | | [Fields](../../crates/halogen/docs/fields.md#derived-and-transformed-values) |
| `Section`, `description`, `collapsible` | The post's "Publishing" | | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Section::collapsed` | The post's "Search engines" (`seo_title`, `canonical_url`) | Rarely opened. | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Section::footer_actions([SaveSectionAction])` | The staff form's "Password" section, in its Security tab | A new password is saved on its own, while the profile's changes wait. | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Grid`, `Breakpoints` | Post `stage` and `tags`, in two columns from `md` | | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Tabs`, `Tab::icon`, `vertical` | The Staff form: Profile, Security, Beats | A person's settings read down a list. | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| A tab's accessible name with its error count | The Staff form's tabs after a failed save, such as "Profile, 1 error" | An admin who fixes a staff member's profile with a screen reader hears which tab holds the errors. | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Wizard`, `Step::description`, `Step::icon` | The Issue form: Compose, Sections, Schedule | A campaign is built step by step, and each step is validated over Precognition. | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Fieldset`, `columns` | The venue's "Address" | | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Fieldset::without_border` | The meetup's "Discovery" (`topics`, `keywords`) | | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Group`, `columns`, `visible_when` | The meetup's times, in two columns; its online group | | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `Callout`, `status`, `description` | The meetup's online group (`Status::Info`, "Online meetups are recorded"); the Issue's Schedule step (`Status::Warning`, sent on Hanoi time) | | [Fields](../../crates/halogen/docs/fields.md#layouts) |

### Tables

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `TextColumn::sortable`, `searchable`, `toggleable` | Every list | | [Columns](../../crates/halogen/docs/columns.md#options-of-every-column) |
| `description(Post::excerpt)` | Post `title` | The teaser under the headline. | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `badge`, `labels(Stage::options())`, `colors` | Post `stage`; Comment `status`; Subscriber `status` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `relationship`, sortable and searchable | The post's author; the meetup's venue with `icon(Icon::MapPin)` | | [Columns](../../crates/halogen/docs/columns.md#relationship-columns) |
| `count` | A post's comments; a category's posts; a tag's posts | | [Columns](../../crates/halogen/docs/columns.md#relationship-columns) |
| `exists` | Meetup `agenda_items` ("Agenda") | Organisers spot the meetups that have no programme yet. | [Columns](../../crates/halogen/docs/columns.md#relationship-columns) |
| `sum`, `visible_when(PostPolicy::view_fee)`, `header_tooltip` | Staff: the fees over `posts` | Only admins see pay. | [Columns](../../crates/halogen/docs/columns.md#relationship-columns) |
| `avg` | Staff: the average reading time over `posts` | | [Columns](../../crates/halogen/docs/columns.md#relationship-columns) |
| `money("VND")` | Post `fee`; Meetup `price` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `numeric`, `suffix`, `visible_from(Breakpoint::Md)`, `toggleable_hidden_by_default` | Post `reading_time` | | [Columns](../../crates/halogen/docs/columns.md#options-of-every-column) |
| `date_time`, `date`, `since`, `time` | Post `published_at`; Post `expires_on`; Comment `created_at`; Meetup `ends_at` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `list`, `limit_list(2)` | Meetup `languages` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `limit` | Issue `subject` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `line_clamp(2)`, `tooltip` | Comment `body` | Moderators read the start, and the tooltip says where the rest is. | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `copyable`, `prefix("#")` | Tag `handle` | Editors paste hashtags into social posts. | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `placeholder` | The post's category ("Uncategorized"); Meetup `capacity` ("Unlimited") | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `default` | Post `fee`, `default(0)` | Staff writers' posts carry no fee and show ₫0. | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `color` | Meetup `kind` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `width`, `alignment` | Comment `status` (`width("8rem")`); Post `published` (`Alignment::Center`) | | [Columns](../../crates/halogen/docs/columns.md#options-of-every-column) |
| `TextColumn::computed`, `sortable_by` | The subscriber's name, `sortable_by([Subscriber::first_name, Subscriber::email])` | The list pages by cursor, so the name sorts by columns that every reader has, never by the last name that some lack. | [Columns](../../crates/halogen/docs/columns.md#sorting) |
| `IconColumn::boolean` | Post `published` | | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `true_icon`, `false_icon`, `true_color`, `false_color` | Meetup `online` (`Icon::Video`, `Icon::MapPin`) | | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `IconColumn::icons`, `colors` | Meetup `kind` | | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `ImageColumn::alt`, `disk`, `size` | Post `cover` | | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `circular`, `decorative`, `default_url` | Staff `avatar` | The name beside the portrait says who it is. | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `stacked`, `limit(3)`, `visibility` | Venue `photos` | | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `CustomColumn` (`LocationColumn`) | Venue `location` | The coordinates as a link to the map. | [Plugins](../../crates/halogen/docs/plugins.md#custom-fields-columns-and-entries) |
| `TernaryFilter`, `true_label`, `false_label`, `placeholder` | Post `published`; Post `cover` ("With a cover") | | [Filters](../../crates/halogen/docs/filters.md#ternary-filters) |
| `TernaryFilter::default(true)` | Subscriber `confirmed_at` | Support works with confirmed readers. | [Filters](../../crates/halogen/docs/filters.md#ternary-filters) |
| `SelectFilter::multiple`, `placeholder` | Post `stage` | | [Filters](../../crates/halogen/docs/filters.md#select-filters) |
| `SelectFilter::relationship`, `preload`, `has_empty_option`, `empty_option_label` | The post's category ("Uncategorized") | | [Filters](../../crates/halogen/docs/filters.md#select-filters) |
| `SelectFilter::relationship` over more related records than the page carries (50), which it searches | The post's author | The masthead outgrows a list: past 50 staff the filter searches them on the server, and the chosen writers' names come in one query. | [Filters](../../crates/halogen/docs/filters.md#select-filters) |
| `SelectFilter::relationship`, `searchable` | The comment's post | It searches the posts on the server, so the queue's page reads none of them. | [Filters](../../crates/halogen/docs/filters.md#select-filters) |
| `SelectFilter::default` | Subscriber `status`, `Subscribed` | | [Filters](../../crates/halogen/docs/filters.md#select-filters) |
| `DateFilter` | Comment `created_at`; Subscriber `created_at` | | [Filters](../../crates/halogen/docs/filters.md#date-filters) |
| `QueryFilter::toggle`, `default` | Posts `mine`; Meetups `upcoming`, on by default | | [Filters](../../crates/halogen/docs/filters.md#query-filters) |
| `filters_layout(FiltersLayout::AboveContent)` | Posts | | [Filters](../../crates/halogen/docs/filters.md#layout) |
| `filters_layout(FiltersLayout::Dropdown)` | Subscribers | | [Filters](../../crates/halogen/docs/filters.md#layout) |
| `tabs`, `Tab::icon`, `filter`, `badge_count` | Comments: Pending, Approved, Spam | The moderation queue. Each badge is one count, which lists no comment. | [Columns](../../crates/halogen/docs/columns.md#tabs) |
| `default_sort` | Comments, newest first; Meetups by `starts_at` | | [Columns](../../crates/halogen/docs/columns.md#sorting) |
| `empty_state_heading`, `empty_state_description`, `empty_state_icon` | Comments | An empty queue. | [Columns](../../crates/halogen/docs/columns.md#empty-states-and-polling) |
| `poll` | Comments, every 30 s | Comments keep arriving while the moderators work. | [Columns](../../crates/halogen/docs/columns.md#empty-states-and-polling) |
| `split_search_terms(false)` | Comments | Moderators paste an exact spam phrase. | [Columns](../../crates/halogen/docs/columns.md#search) |
| `max_selectable_records(500)` | Comments | Bulk moderation has a cap. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| `without_record_url` | Comments | Moderation happens in the row's actions. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| The viewer's layout: columns shown, hidden, pinned, moved and sized, and the rows' density, applied together with Apply and returned to the resource's with Reset, kept per user, panel and resource | Posts | The posts list is the widest: editors keep the title in view as they scroll across it and drop the columns they don't read. | [Columns](../../crates/halogen/docs/columns.md#the-viewers-layout) |
| `column_manager_layout(ColumnManagerLayout::Modal)`, `column_manager_columns(2)` | Posts | The posts list's many columns read in two columns of a modal rather than one long dropdown. | [Columns](../../crates/halogen/docs/columns.md#the-viewers-layout) |
| The column manager left out when no column can be toggled | Categories | A section's name, slug and post count all stay in view, so its list shows no Columns button. | [Columns](../../crates/halogen/docs/columns.md#the-viewers-layout) |
| `density(TableDensity::Comfortable)` | Comments | Moderators read each comment's two lines and tap its row on a phone, so the queue starts with room; each moderator may still choose compact rows. | [Columns](../../crates/halogen/docs/columns.md#the-viewers-layout) |
| The list's query kept per user, and every `halogen:` key of the browser forgotten at logout | Posts, whose sidebar link returns to the last search | A shared newsroom computer shows the next editor none of the last one's searches or layouts. | [Columns](../../crates/halogen/docs/columns.md#introduction) |
| `without_query_persistence()` | Subscribers | Staff search the mailing list by readers' email addresses, which the browser doesn't keep once they leave the list. | [Columns](../../crates/halogen/docs/columns.md#introduction) |
| Rows as one tab stop: ↑, ↓, Home and End move along them, Enter opens one, Space and `x` select it, listed in the shortcut sheet | The comments queue, and every list | A moderator works through the queue by keyboard, selecting a spam wave and approving with `a`. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| Row actions in stable slots: one inline, the rest in a trailing menu, and no destructive link on a row | Every list: Publish on a post's row, with its menu; Approve and Mark as spam on a comment's | Editors find each row's action where they found it on the row above, and a stray click never starts a delete. | [Actions](../../crates/halogen/docs/actions.md#in-a-tables-rows) |
| The selection bar over the table, at the bottom of the screen on a phone or a touch screen, with up to three bulk actions as buttons and the rest under "More actions" | The comments queue: Approve, Mark as spam and Delete | Moderators sweep a spam wave from their phones, and selecting a comment never moves the comments they are reading. | [Actions](../../crates/halogen/docs/actions.md#the-selection-bar) |
| `Table::selectable()` | Posts | "Copy category to selected" reads the selected posts, published ones included, which no bulk action selects. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| Rows prefetched on mousedown, and the chosen row marked while its page loads | Posts and every linked list | An editor opening a post from a long page fetches only the one they press. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| The New button's instant visit, with the empty form painted before the response | Posts: New post | A writer starts typing the headline at once. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| `Table::searchable([Post::id, Post::slug])` | Posts | An editor finds a post by its ID or its URL. | [Columns](../../crates/halogen/docs/columns.md#search) |
| The table's result summary, announced once after each search | The Posts search | An editor with a screen reader hears how many posts a search found. | [Columns](../../crates/halogen/docs/columns.md#search) |
| A search that ignores case and accents (D41), with Postgres's `unaccent` from `0001_01_01_000018_create_unaccent_extension` | Posts by title and author; Subscribers by name | Vietnamese titles and names, typed with or without accents: "pho" finds "Phở", and "huong tran" finds Trần Hương. SQLite folds ASCII case only until U23. | [Columns](../../crates/halogen/docs/columns.md#search) |
| `without_search_folding`, `sort_collation(Collation::Binary)` | Redirects: Old link and Leads to | A path tells case and accents apart, so the links are searched and sorted as written; the columns are `utf8mb4_bin` on MySQL and MariaDB. | [Columns](../../crates/halogen/docs/columns.md#search) |
| NULLs last in both directions, and text sorted with upper and lower case together, on every engine (D41) | Posts by Published at and by Title | Drafts have no publication date and follow the published posts either way, and titles sort alike on SQLite. | [Columns](../../crates/halogen/docs/columns.md#sorting) |
| `sort_nulls(Nulls::First)` | Issues by Sends | The issues that nobody has scheduled yet come first, in either direction. | [Columns](../../crates/halogen/docs/columns.md#sorting) |
| Number pages, the default | Posts, Comments and the other lists | Tabs count by number. | [Columns](../../crates/halogen/docs/columns.md#pagination) |
| `cursor_paginate`, and the boot's refusal of a nullable column in its sort | Subscribers; the Reviews relation manager | A large list skips the count, and a cursor can't page past a reader without a last name. | [Columns](../../crates/halogen/docs/columns.md#pagination) |
| `select_current_page_only` | Subscribers | Cursor pages have no total to select across. | [Columns](../../crates/halogen/docs/columns.md#pagination) |
| `simple_paginate` | The Staff → Posts relation manager | The staff list already counts the posts. | [Columns](../../crates/halogen/docs/columns.md#pagination) |
| `paginated`, `default_pagination_page_option` | Subscribers, `paginated([25, 50, 100])`, 50 | The audience lists are long. | [Columns](../../crates/halogen/docs/columns.md#pagination) |
| `without_create_another` | Issues | Issues are numbered one at a time. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| `fn export`, `ExportAction`, a streamed CSV with the default row cap (50,000) and timeout, read in the list's order by keyset | Posts | Editors plan the week in a spreadsheet and send syndication partners the list, narrowed and ordered by the search, filters and sort, with no worker; drafts and the posts of one day that sort alike are each written once. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |
| `ExportColumn::new(Post::canonical_url)`, `label` | Posts: "Original URL" | Partners need the original of a syndicated post, which the list doesn't show. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |
| A queued export over `queue::batch` above the row cap, with the download notification for its initiator alone | Posts, above 50,000 rows | The whole archive, for a partner's audit, can't stream within one request. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |
| `ExportAction::format(ExportFormat::Xlsx)`, always queued | Subscribers | The newsletter's mailing service and the sponsors' reports take a workbook. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |
| `fn import`, `ImportAction`, `ImportColumn::new`, `label`, `required_mapping`, `ImportColumn::relationship`, `resolve_record`, the failed rows' CSV | Posts: the title, "Original URL", the excerpt and the Category by name, resolved by `canonical_url` | Partners' feeds are syndicated, and importing a feed again updates its posts rather than filing them twice. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |
| `resolve_record` as an upsert, `fill_on_create`, the default `max_rows` (10,000) and `chunk_size` (100) | Subscribers: the email, names, editions and language, resolved by email, with `source = import` | The meetups' sign-up sheets and partner newsletters' lists; a reader already on the list is updated by their address. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |

### Entries (View pages)

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `TextEntry::relationship` with `badge`, `prefix("#")`, `limit_list(5)`, `placeholder`, through the related resources' scopes and policies | The post's author, and its tags by `handle` | Moderators, who have no staff list, see the tags but not the author. | [Entries](../../crates/halogen/docs/entries.md#relationships-and-lists) |
| `limit` | Post `seo_title`, `limit(60)` | What search engines show. | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `badge`, `labels`, `colors` | Post `stage`; Subscriber `status` | | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `url`, `open_url_in_new_tab`, `copyable` | Post `canonical_url` | | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `line_clamp` | Post `excerpt` | | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `date_time`, `date`, `since`, `numeric`, `suffix`, `tooltip` | The post's Publishing and Activity sections | | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `Section::lazy`, `collapsible` | The post's Activity | The comments load once the section shows. | [Entries](../../crates/halogen/docs/entries.md#sections-and-lazy-loading) |
| `RepeatableEntry::relationship`, `hidden_label` | The post's comments | | [Entries](../../crates/halogen/docs/entries.md#relationships-and-lists) |
| `RepeatableEntry::grid` | The venue's meetups, in two columns, with `money` and `time` | | [Entries](../../crates/halogen/docs/entries.md#relationships-and-lists) |
| `IconEntry::boolean` | Post `published` | | [Entries](../../crates/halogen/docs/entries.md#icons-images-and-maps) |
| `IconEntry::icons`, `colors` | Post `visibility` (`Visibility::icons()`: `Icon::Globe`, `Icon::Users`, `Icon::Lock`) | | [Entries](../../crates/halogen/docs/entries.md#icons-images-and-maps) |
| `ImageEntry::alt`, `disk`, `placeholder` | Post `cover` | | [Entries](../../crates/halogen/docs/entries.md#icons-images-and-maps) |
| `ImageEntry::stacked`, `limit`, `size` | Venue `photos` | | [Entries](../../crates/halogen/docs/entries.md#icons-images-and-maps) |
| `KeyValueEntry`, `key_label`, `value_label` | Venue `details` | | [Entries](../../crates/halogen/docs/entries.md#available-entries) |
| `CustomEntry` (`LocationEntry`) | Venue `location` | A static map. | [Plugins](../../crates/halogen/docs/plugins.md#custom-fields-columns-and-entries) |
| `inline_label`, `alignment`, `icon` | Venue `address` and `capacity`; Subscriber `email` (`Icon::Mail`) | | [Entries](../../crates/halogen/docs/entries.md#options-of-every-entry) |
| `list`, `bulleted` | Subscriber `interests` | | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `Infolist::columns` | The venue, in two columns | | [Entries](../../crates/halogen/docs/entries.md#the-infolist) |

### Actions

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `Action` with an `Input` and a modal `schema`, `requires_confirmation`, `visible`, `Notification::body` | `Publish` on posts | An editor publishes at once or at a set time. | [Actions](../../crates/halogen/docs/actions.md#record-actions) |
| `modal_heading`, `modal_description`, `modal_submit_action_label`, `modal_icon`, `modal_width`, `rate_limit`, a halt by `abort_with` | `ChangeAuthor` on posts | An editor hands a post to another writer, at most five times a minute. Handing it to the writer who already has it halts with a danger toast. | [Actions](../../crates/halogen/docs/actions.md#shaping-the-modal) |
| `fill`, served as the page's `actionModal` prop under the run's authorization, with its relationship select's label | `ChangeAuthor` on posts | The editor sees who writes the post before handing it over. | [Actions](../../crates/halogen/docs/actions.md#opening-on-the-record) |
| `content`, `modal_heading_with`, `modal_icon_color` | `Approve` on comments | The moderator reads the comment whole, which the queue's row cuts short, before it shows on the website. | [Actions](../../crates/halogen/docs/actions.md#opening-on-the-record) |
| `modal_description_with` | `Publish` on posts | The modal names the post that goes live. | [Actions](../../crates/halogen/docs/actions.md#opening-on-the-record) |
| An action's `steps`, a wizard over Precognition on the action's endpoint | "Schedule a meetup" (`ScheduleMeetup`) in the venue View's `view_header_actions`: the event, then its time, which opens the new meetup's edit page | An organiser reading about a venue plans the next night there, and each step is checked before the next opens. | [Actions](../../crates/halogen/docs/actions.md#steps) |
| `extra_footer_action`, `FooterAction`, a stacked modal and Precognition on the action's endpoint | `Publish`'s "Schedule instead" (`SchedulePost`) on posts | An editor who means to plan the post into the calendar rather than publish it goes on from the same modal, with the time it holds. | [Actions](../../crates/halogen/docs/actions.md#footer-actions) |
| Unsaved-changes alerts on a modal | `ChangeAuthor` on posts, under the panel's `unsaved_changes_alerts()` | A new author chosen and then closed by mistake asks before it is lost. | [Actions](../../crates/halogen/docs/actions.md#modals-and-input) |
| `slide_over`, `without_closing_by_clicking_away`, a `Repeater` input | `AddSpeakers` on meetups | A long list of speakers, costly to type again after a stray click. | [Actions](../../crates/halogen/docs/actions.md#shaping-the-modal) |
| A modal that holds the focus and leaves the page behind it inert, and a dialog that becomes a bottom drawer below `sm`, sized in `dvh` | `Publish`, `ChangeAuthor` and the delete confirmation on posts; `InviteStaff`'s slide-over on Settings | Editors publish and hand posts over from their phones, and a keyboard never leaves an open modal for the list behind it. | [Actions](../../crates/halogen/docs/actions.md#modals-and-input) |
| `UrlAction`, `open_url_in_new_tab` | `open_original` on posts | Where a syndicated post first ran. | [Actions](../../crates/halogen/docs/actions.md#url-actions) |
| `edit_header_actions`, `view_header_actions`, with the default `ViewAction`, `DeleteAction` and `EditAction` beside a resource's own | The post's edit page: `Publish`, `ChangeAuthor`, `open_original`, View and Delete; its View page: the same three, "Add comment" and Edit | An editor reads a post through before publishing it or handing it over, and opens the original of a syndicated one, without going back to the list. | [Actions](../../crates/halogen/docs/actions.md#listing-a-resources-actions) |
| A `UrlAction` to `create_url_with` | "Add comment" (`add_comment`) on the post's View page, which opens the comment form with the post chosen (`?fill[post_id]=..`) | A moderator answers a reader under the post they are reading. | [Resources](../../crates/halogen/docs/resources.md#linking-to-a-resources-pages) |
| `view_header_actions` with a confirmed `Action` that queues mail, `modal_description_with`, `visible`, `disabled` | `SendIssue` ("Send") on the issue's View page, beside `SendTestIssue`: an editor's send to every subscribed reader, once | The editor reads the issue through on its View page before it goes out, and a sent issue can't go out twice. P39 queues it over the subscribers. | [Actions](../../crates/halogen/docs/actions.md#listing-a-resources-actions) |
| `ResourceAction` (`authorize`, `handle`) on no record, `index_header_actions`, `requires_confirmation`; a `#[derive(Section)]` config section and the HTTP client, faked in its test | `SyncPartnerFeed` ("Sync partner feed") on the Posts list's header, for editors: `PARTNER_FEED_URL`'s JSON feed, whose articles update the post with the same original URL or file a draft | Syndication partners publish a feed between their CSV exports, and an editor pulls it in with one click rather than a file. | [Actions](../../crates/halogen/docs/actions.md#resource-actions) |
| The built-in import and export placed as actions, `add_import`, `add_export`; a toolbar that mixes a resource action with bulk actions, which wait, disabled with a hint, until rows are selected | Posts: the import in the list's header beside "Sync partner feed", and the export in the table's toolbar beside `PublishSelected` and the bulk delete | The export takes the list as its search, filters and sort leave it, so it sits with the table; the import files new posts, so it sits with "New post". | [Actions](../../crates/halogen/docs/actions.md#resource-actions) |
| `ActionGroup`, `EditAction`, `DeleteAction` | The rows of Posts and Meetups | | [Actions](../../crates/halogen/docs/actions.md#built-in-actions) |
| A group's section, `ActionGroup::group` with a `label` | The post rows' menu: "Editorial", `Feature`, `ChangeAuthor` and `CopyCategoryToSelected`, apart from Open original, Edit and Delete | An editor's calls on a post stand apart from its links and its deletion. | [Actions](../../crates/halogen/docs/actions.md#groups) |
| `access_selected_records` with the posts' typed keys | `CopyCategoryToSelected` ("Copy category to selected") on posts, which writes only the selected posts within the list's scope that the user may edit | The desk files a series under another section by selecting its posts and copying the category from one of them. | [Actions](../../crates/halogen/docs/actions.md#actions-that-read-the-selection) |
| A modal's heading that names the record, a button that names the action, a solid red button for a danger action with the focus on the heading, and the focus on the button of a modal with nothing to fill | The delete confirmation on posts ("Delete post"), `Publish` ("Publish “…”"), and `Approve` on comments, which a moderator confirms with Enter | Each modal says what goes and what the click does, and Enter never deletes what the editor hasn't read about. | [Actions](../../crates/halogen/docs/actions.md#shaping-the-modal) |
| `button_group()`, an icon button outlined in its color | Comments: `Approve` and `MarkAsSpam` joined | The queue's one decision on each comment, show it or hide it, reads as one control. | [Actions](../../crates/halogen/docs/actions.md#groups) |
| `ViewAction` with `in_modal` | Categories | A category shows little. | [Actions](../../crates/halogen/docs/actions.md#built-in-actions) |
| `icon_button`, `color`, `tooltip` | `Approve` (`Color::Success`) and `MarkAsSpam` (`Color::Warning`) on comments | The queue's actions take little room in each row; marking a comment as spam takes one click, and a warning tells it apart from a deletion, which a moderator can't take back. | [Actions](../../crates/halogen/docs/actions.md#triggers) |
| `color` on a row's link | `Publish` (`Color::Success`) on posts | Going live is the step forward that an editor looks for in each row. | [Actions](../../crates/halogen/docs/actions.md#triggers) |
| `label_with`, `icon_with`, `color_with` | `Feature` on posts: "Feature" with `Icon::Pin`, or "Unfeature" with `Icon::PinOff` in gray | One action pins a published post to the top of the home page, or takes it down. | [Actions](../../crates/halogen/docs/actions.md#on-each-record) |
| `authorization_tooltip`, the reason of a disabled action shown on hover, focus and tap and linked by `aria-describedby` | `MarkAsSpam` | Viewers see why it is disabled, on a phone too. | [Actions](../../crates/halogen/docs/actions.md#when-the-policy-denies) |
| `authorization_notification`, `authorization_message` | `Feature` on posts, for writers, whose policy says `false` | Writers see Feature on their published posts, and learn from its toast that an editor features posts. | [Actions](../../crates/halogen/docs/actions.md#when-the-policy-denies) |
| `rate_limit_with(Limit::per_hour(5))`, `rate_limited_notification` | `SendTestEmail` beside the contact address on Settings | A mail provider never takes the magazine for a spammer, and the warning says when the next test may go. | [Actions](../../crates/halogen/docs/actions.md#rate-limits) |
| An action's address, `action_url`, opened after the page authorizes it | The reviewer's notification: "Review now" opens `Publish` on the post | A reviewer goes from the notification to the decision in one click, and someone who may not publish gets a refusal rather than a modal. | [Actions](../../crates/halogen/docs/actions.md#linking-to-an-action) |
| `button`, `disabled` | `SendTestIssue` on issues, disabled while the issue has no section | | [Actions](../../crates/halogen/docs/actions.md#triggers) |
| `requires_confirmation` without input | `PurgeCache` on Settings, and `RegenerateApiToken` beside the staff's API token | A slower website for a while, and a token that stops working once saved, are each confirmed first. | [Actions](../../crates/halogen/docs/actions.md#triggers) |
| `BulkAction`, `deselect_records_after_completion`, `rate_limit`, `Skip` with its reason grouped in the toast | `PublishSelected` on posts, which skips the posts that their review hasn't made ready: "1 skipped: not ready." | An editor publishes what is ready in one go, and learns how many posts still wait on their review. | [Actions](../../crates/halogen/docs/actions.md#skipped-and-failed-records) |
| `BulkActionGroup`, `DeleteBulkAction` | Comments: `ApproveSelected`, `MarkSelectedAsSpam` and delete; Staff: delete | | [Actions](../../crates/halogen/docs/actions.md#bulk-actions) |
| `BulkAction` with a `Repeater` input, `atomic`, `Fail`, `failure_notification_title` | `AddSpeakersToSelected`, which fails on a meetup whose lineup the speakers would take past eight | A touring speaker visits several meetups, and a tour is announced whole, so a full lineup leaves every meetup as it was. | [Actions](../../crates/halogen/docs/actions.md#all-or-nothing) |
| `UnsubscribeSelected` (a `BulkAction` with `requires_confirmation`) | Subscribers | | [Actions](../../crates/halogen/docs/actions.md#bulk-actions) |
| `BulkCollectionAction`, `add_collection`, an `ActionResult` of its own | "Email the selected subscribers" (`EmailSelectedSubscribers`) on Subscribers | The community team writes to a selection of readers in one email, whose readers are blind copies, rather than one email each. | [Actions](../../crates/halogen/docs/actions.md#collection-actions) |
| `downloads`, `ActionResult::download` with `Download::try_stream`, the one-time signed link | "Download fee statement" (`DownloadFeeStatement`) on Staff, for admins | An admin sends a freelance writer the statement of what the magazine owes them, as a CSV whose rows stream from the posts. | [Actions](../../crates/halogen/docs/actions.md#downloads) |
| `ReplicateAction`, `excluded_attributes`, `mutate_record_data_using` | "Duplicate as next month's meetup" on Meetups | A monthly meetup is planned from the last one: a month later, without its slides. | [Actions](../../crates/halogen/docs/actions.md#copying-a-record) |
| `PageAction` without input | `PurgeCache` on Settings | Readers get fresh pages. | [Actions](../../crates/halogen/docs/actions.md#page-actions) |
| `PageAction` with a `Repeater` input, denied by role | `InviteStaff` on Settings, for admins only | Each invitee's account opens with an unknown password, which they set through the panel's password reset. | [Actions](../../crates/halogen/docs/actions.md#page-actions) |
| `FormAction`, `suffix_action`, `ClientAction::copy` with `suffix_client_action`, and the page's `formActions` prop | The Staff `api_token` on the Security tab, for admins only: `RegenerateApiToken` and Copy (`src/admin/actions/regenerate_api_token.rs`) | An admin rotates a departing writer's token and hands a new colleague theirs. The form shows the new token at once, to copy, and the save writes it. | [Actions](../../crates/halogen/docs/actions.md#form-actions) |
| `Actions` among a form's components, a form action that calls a service through `laravel::http::client`, `authorize` on the record or none | "Locate on map" (`LocateOnMap`) under the venue's Address fieldset | OpenStreetMap pins the address on the map below, and the organiser adjusts the pin by hand. | [Actions](../../crates/halogen/docs/actions.md#form-actions) |
| `hint_action` on a schema page's form | "Send a test email" (`SendTestEmail`) beside Settings `contact_email`, for editors | An editor checks that the magazine's mail goes out from an address before saving it. | [Actions](../../crates/halogen/docs/actions.md#form-actions) |
| `hint_client_action`, `ClientAction::set` | "Generate from name" on Category `slug` | A renamed section takes the slug of its new name again, which the slug stopped following once edited. | [Actions](../../crates/halogen/docs/actions.md#client-actions) |
| `ActionResult::success`, `notify`, `none`; `Notification`, `Status` | `Publish`'s `ActionResult::success(..)` and every other action's toast, the profile's "Profile saved.", the Redirects check's success or info through `notify`, "Locate on map"'s warning when OpenStreetMap finds nothing, and the Settings page's `none()`, which shows "Saved." | | [Actions](../../crates/halogen/docs/actions.md#results-and-notifications) |
| `key_bindings` with `KeyBinding` and `Key`, run on the row that has the focus, and the boot check of a page's shared bindings | `Publish` on posts (`alt+shift+p`), `Approve` on comments (`a`) | An editor publishes from the list without the mouse, and a moderator works through the queue with one key per comment. | [Actions](../../crates/halogen/docs/actions.md#key-bindings) |

### Relation managers

| Feature | Place | Why there | Docs |
|---|---|---|---|
| A has-many manager, the default `CreateAction`, `EditAction` and `DeleteAction`, `icon` | Staff → Posts | A writer's work, created as theirs. | [Resources](../../crates/halogen/docs/resources.md#relation-managers) |
| `foreign_key`, `label`, `AssociateAction`, `DissociateAction` | Staff → Reviews (`reviewed_posts`) | An editor assigns and releases reviews. | [Resources](../../crates/halogen/docs/resources.md#relation-managers) |
| A belongs-to-many manager, `CreateAction`, `AttachAction`, `EditAction`, `DetachAction` | Post → Tags | | [Resources](../../crates/halogen/docs/resources.md#relation-managers) |
| `RelationManager::eager` | Venue → Meetups | A venue's page is about its meetups. | [Resources](../../crates/halogen/docs/resources.md#relation-managers) |
| Read-only managers on the View page | Staff, Venues | | [Resources](../../crates/halogen/docs/resources.md#relation-managers) |

### Pages, extensions, events and the shell

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `#[halogen::page]`: `components`, `mount`, `submit`, `header_actions`, `policy`, `navigation_group` | `SettingsPage` (the `Setting` row) | A singular resource: the publication's settings. | [Panel](../../crates/halogen/docs/panel.md#schema-pages) |
| `CustomPage`, typed `Props` exported with ts-rs | `CalendarPage` ("Calendar"): a month grid, Monday first, of `CalendarDay`s whose `CalendarEvent`s carry a `CalendarEventKind` and a link to the page the reader may open (a post's View page, a contributor's own edit page, a meetup's edit page for its organisers) | The month's published posts, in the Posts resource's scope, and its meetups need a calendar that no schema page renders. Its days are those of the reader's zone, from `halogen::i18n::timezone()`. | [Plugins](../../crates/halogen/docs/plugins.md#custom-pages) |
| A custom page's `navigation_badge`, `Badge::tooltip` | The Calendar: the meetups of the next seven days, "Meetups this week" | Organisers and writers plan around the week's meetups. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| `asset_module` with `registerHalogenComponent`, `registerHalogenPage` and `registerHalogenIcon` | `public/build/halogen-extensions.js` | It registers `MapPicker`, `LocationColumn`, `LocationEntry`, the dashboard's `NextMeetup`, the `Calendar` page and the logo's `forge-anvil` icon. | [Plugins](../../crates/halogen/docs/plugins.md#asset-modules) |
| The UI primitives exported from `@halogenhq/react` | The Calendar on a `Card`, with a `Badge` for each event's kind; `NextMeetup`'s `Badge` for how it meets | A host component looks like the panel's own, in both themes and the panel's accent, without a copy of shadcn/ui. | [Panel](../../crates/halogen/docs/panel.md#custom-theme) |
| `formatDate` and `useTimeZone` from `@halogenhq/react` | `NextMeetup`'s start, and the Calendar's days and times | A host component shows a date as the panel's columns and entries do, in the viewer's language and the panel's time zone. | [Plugins](../../crates/halogen/docs/plugins.md#asset-modules) |
| `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan`, `BulkActionRan`, `#[listener(at_dispatch)]` | `src/listeners.rs` → `AuditEntry` | The magazine keeps an audit log that commits with each write. | [Resources](../../crates/halogen/docs/resources.md#transactions-and-write-events) |
| `halogen::events::{ACTOR, PANEL}` in a job | `ReindexPost`, which `after_save` dispatches | The site's search index learns who saved. | [Resources](../../crates/halogen/docs/resources.md#transactions-and-write-events) |
| `HasLabel`, `HasOptions`, `#[label]`, and the `Input`, `Blocks`, `Action` and `halogen::TS` derives | The enums, `Speaker`, `IssueSection`, the actions' inputs and the custom components' props | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `HasColor`, `HasIcon`, `HasDescription`, `#[color]`, `#[icon]`, `#[description]` | The post's `Stage` and `Visibility`, the meetup's `MeetupKind`, the venue's `Amenity` | Each enum says once how its values look, and every field, badge and entry of it follows. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| The shortcut sheet (`?`), with the switch that turns single-key shortcuts off (WCAG 2.1.4) | Every page; on the Comments queue it lists `Approve` on the focused row | A moderator who dictates to the browser turns `A` off, so that no word approves a comment. | [Panel](../../crates/halogen/docs/panel.md) |
| Drafts: a form's unsaved values remembered in the page's encrypted history entry, without passwords and file uploads, restored under "Restored unsaved changes · Discard" and forgotten by a save or a newer version of the record | The post form; the Staff form, whose password is never remembered | A writer who checks a comment in the middle of a post and comes back with Back finds the paragraph they were writing, and a shared newsroom computer's history never holds a colleague's new password. | [Panel](../../crates/halogen/docs/panel.md) |
| Network failures: the offline banner, a failed visit's Retry toast, and a save that the network fails, which keeps the form, says "Not saved, you're offline" with Retry, and goes once when the browser is back online | Every page; the post form | Reporters file from trains and conference halls, where the connection drops mid-sentence, and the post's version keeps the late save from overwriting an editor's. | [Panel](../../crates/halogen/docs/panel.md) |
| The command palette (⌘K or Ctrl+K): the sidebar's pages, Create on a list that allows it, the header's bound actions, and the records opened last, which a logout forgets | Every page; a moderator's leaves out Staff, which they can't list | The newsroom moves between posts, comments and meetups all day, and a shared newsroom computer shows no one the last user's records. | [Panel](../../crates/halogen/docs/panel.md) |

### Plugins

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `Plugin<User>` with `ID`, `SCHEMA` and `Config`, `Panel::plugin` | `Redirects` in `src/admin/plugins/redirects/`, added last to the panel | A post's slug follows its headline, so a better headline would break every link to the post; the plugin keeps the old links working. | [Plugins](../../crates/halogen/docs/plugins.md#writing-a-plugin) |
| A `#[derive(Section)]` config section | `RedirectsConfig`: `REDIRECTS_POST_PATH`, `/posts/` by default | Where the website serves a post is the deploy's choice; the listener, the page and the notice build their links from it. | [Plugins](../../crates/halogen/docs/plugins.md#writing-a-plugin) |
| A plugin's resource | `RedirectResource` (`Redirect`) in Administration, under `RedirectPolicy`: editors and admins keep the links, viewers read them. The old link's `dehydrate_state` keeps a pasted link as its path, as Check a link reads one | Editors add the links that no retitling made, such as the old feed's (`/rss` → `/feed`, 308). | [Plugins](../../crates/halogen/docs/plugins.md#writing-a-plugin) |
| A plugin's page with a `PageAction` | Check a link (`CheckLinkPage`), whose `CheckLink` takes a reader's whole link and tells where it leads | Support answers readers whose bookmark stopped working. | [Plugins](../../crates/halogen/docs/plugins.md#writing-a-plugin) |
| A plugin's `navigation_item` with `visible`, `url_using` and `open_url_in_new_tab` | Search Console in Administration, at the property that `REDIRECTS_SEARCH_CONSOLE_PROPERTY` sets, `visible(RedirectPolicy::create)` | Where the editors find the links that readers fail to reach. | [Plugins](../../crates/halogen/docs/plugins.md#writing-a-plugin) |
| `render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, ..)`, a `HookComponent` with typed props exported by ts-rs | The end of the sidebar's navigation, for every staff member | A writer reads that a better headline breaks no link. The notice belongs on the post's edit page, where the writer changes the headline, which P18 T18.4's hooks scoped by resource and page allow. | [Plugins](../../crates/halogen/docs/plugins.md#render-hooks) |
| `AssetModule::embedded(..).components([..])`, the manifest that the boot checks | `src/admin/plugins/redirects/dist/redirects.js`, the plugin's own module, which it embeds and which registers `RedirectsNotice` | The plugin ships the renderer of each component it declares, or the panel doesn't boot. | [Plugins](../../crates/halogen/docs/plugins.md#asset-modules) |
| `RecordUpdated` and `RecordCreated` in a plugin, `#[listener(at_dispatch)]` | `keep_old_post_links`: a retitled post keeps its old link, earlier links lead straight to its current one, and a link is freed when it was the post's own. It and `reserve_old_links` refuse a headline whose link is another post's old link or an editor's redirect | The link commits or rolls back with the save, and a writer can't take over the readers of another post's old link. | [Resources](../../crates/halogen/docs/resources.md#transactions-and-write-events) |
| `assert_plugin_conforms`, and the boot report that names the plugin | `tests/panel/plugins.rs` | `cargo test` checks the plugin against the contract before a deploy boots it. | [Plugins](../../crates/halogen/docs/plugins.md#what-the-boot-checks) |

### The panel's routes and tooling

| Feature | Place | Why there | Docs |
|---|---|---|---|
| The login, logout, throttles, CSRF and its 419 toast, the `appearance`, `prefers_color_scheme` and `sidebar_state` cookies, history encryption, uploads, the field and filter option endpoints, Precognition | The panel's routes | The areas above and `tests/panel` exercise them. | [Security](../../crates/halogen/docs/security.md#panel-access) |
| The E2E scenarios in CI | `e2e/`, on P43's seed, in the `e2e` job of `.github/workflows/tests.yml`, which runs on `ubuntu-24.04-arm` for the screenshots' arm64 baselines, and a smoke in its `databases` job | Every scenario above runs against PostgreSQL with axe on each pull request, and the smoke runs on every engine. | [Contributing](../../crates/halogen/docs/contributing.md#the-reference-app) |
| The generators (`halogen:install`, `make:halogen-*`) | `tests/install.rs` on the skeleton fixture: the installed panel and policy, every generator with the same flags, `make:halogen-widget`'s widgets compiled against The Forge's resources, and `make:halogen-exporter` and `make:halogen-importer` adding to a users resource that compiles against the demo's `User` | Generators write into a fresh app, not into The Forge. | [Installation](../../crates/halogen/docs/installation.md#installing-the-panel) |
| Lazy page props: each prop of the list and record pages is a closure, the sidebar and the user menu are `once` props for each user, a resource's schema is a `once` prop keyed by what the user may see, and the list's relationship filters' options are a prop of their own | The posts list, with the bell, the sidebar's badges and the weekly chart; `tests/posts/query_counts.rs` | The newsroom keeps the posts list open all day while the bell polls, so a reload of the bell, the badges or the chart runs only its own queries. Moving between the list and a post sends the sidebar and the schema once, and the Category filter offers a section filed, renamed or deleted since the last visit. | [Positioning](../../crates/halogen/docs/positioning.md#benchmark) |
| The benchmark, `benches/panel`, and its `bench` workflow | The subscribers, posts and comments at 10,000 and 1,000,000 rows: a moderator's subscribers and comments lists, searched, sorted and filtered, a subscriber saved and 50 deleted at once; an admin's posts list, its bell reload, a post's edit page, the CSV export and the dashboard; and each page's initial JavaScript | The audience desk's list grows past a million readers, and a change that costs the newsroom a query, a larger payload or a slower list fails its pull request. | [Positioning](../../crates/halogen/docs/positioning.md#benchmark) |
| The agent skill that `halogen:install --agents` writes | Its samples, a posts resource, `Publish` and a test of both, compiled as doctests of `src/docs.rs` against the newsroom's `Post`, `PostResource` and `StaffResource` | The skill teaches a coding agent the magazine's own resource, action and test, so a sample that drifts from Halogen fails `cargo test`. | [Installation](../../crates/halogen/docs/installation.md#coding-agents) |

### Widgets, notifications and auth pages

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `StatsOverviewWidget`, `.eager()` | The dashboard: the subscribers with their 30-day trend, the pending comments, the upcoming meetups | The editor-in-chief's morning. | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| `Stat::sum(Post::fee)`, `Stat::money`, `.can_view(..)` | The dashboard's "Writer fees this month": the fees and the highest fee in VND, for admins only | Pay is private, and a month before any fee shows ₫0. | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| A line `ChartWidget`, `Trend::count(..).per(Interval::Day).last(30)`, `.cache(..)` | The dashboard: the subscribers who joined each day | The count is costly and changes slowly; its days are a range of `created_at`, which the column's index reads. | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| A doughnut chart | The dashboard: the published posts by section | | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| `TableWidget` (`pending-comments[page]`), `filter`, `default_sort`, `.poll(..)` | The dashboard: the pending comments, newest first, in the moderation queue's table | Comments keep arriving while the moderators work. | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| Dashboard filters (a typed `Input`), `after_or_equal` | The dashboard: From and To, which the subscribers' daily chart counts within | A Category filter waits on relationship selects among the dashboard's filters (P11 T11.5). | [Panel](../../crates/halogen/docs/panel.md#dashboard-filters) |
| `CustomWidget` | The dashboard: the next meetup, with its venue's map | It reuses the map component. | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| `header_widgets` with a bar chart | The Posts list: the posts published each week | | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| `header_widgets` with area and pie charts | The Subscribers list: the audience's growth, and the subscribers by status | | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| `footer_widgets`, aware of the record | The venue's View page: the meetups held and the seats reserved | | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| A database notification, its action URL, `mark_as_read` | The reviewer chosen for a post, the author whom `ChangeAuthor` hands a post to, and `Publish` of another writer's post, which tells its author: "Open the post" | An editor publishes a contributor's posts. | [Panel](../../crates/halogen/docs/panel.md#database-notifications) |
| A `persistent` notification with an action | `Publish`'s toast, with "View post", a Base UI toast like every flashed one | The editor opens what they published, or closes the toast. | [Actions](../../crates/halogen/docs/actions.md#results-and-notifications) |
| The bell, its list, mark as read, the unread count | The shell, for every staff member | | [Panel](../../crates/halogen/docs/panel.md#database-notifications) |
| `Panel::password_reset()` | The staff's login | `InviteStaff`'s invitation links to the forgot-password page. A reset link of its own waits on `Passwords` outside a request (P51 T51.6, U20). | [Panel](../../crates/halogen/docs/panel.md#authentication-pages) |
| `Panel::email_verification()` | The staff's login | The seeded invitee is unverified. | [Panel](../../crates/halogen/docs/panel.md#authentication-pages) |
| `Panel::profile::<ProfilePage>()` with an extended form and a password change | Staff: `bio`, `locale` | Changing the email needs the current password. The `avatar` waits on file uploads on schema pages (P30 T30.4). | [Panel](../../crates/halogen/docs/panel.md#authentication-pages) |

### Planned phases

Each phase below lands its feature in the place that its row names, as the phase's spec says. Some features of phases already built wait on a task or an upstream ask in the same way, each in the place it will take:

- a save's toast from a write hook: the subscribers' `after_create`, "Confirmation email sent" (P13 T13.6);
- a relationship select among the dashboard's filters: Category (P11 T11.5);
- a reset link that a page action sends: `InviteStaff` (P51 T51.6, U20);
- the charts' axes in Halogen's date format: the subscribers' days and the posts' weeks (P11 T11.6's locale bucket labels);
- the Redirects notice on the post's edit page alone (P18 T18.4's render hooks scoped by resource and page);
- the Calendar's previous and next months (P34 T34.4's route parameters and partial props on custom pages);
- the contributors' portal's own words in Vietnamese, the keys of a `Portal` catalog that it registers with `catalog` (P16 T16.6), its drafts' resource labels, navigation and page titles among them (P52 T52.5's catalog keys for constant labels);
- the profile's `avatar` (P30 T30.4's file uploads on schema pages);
- "Pending" in the Comments list's header, a `badge()` trigger with the queue's count as its `count_badge`, which opens the Pending tab (P8 T8.13's count that a trigger in `index_header_actions` reads per request);
- "Add comment" on the Post View shown only to the staff who may create comments (P8 T8.13's `UrlAction` authorization);
- "Create post" in the command palette from any page, such as the Comments queue (P42 T42.10's can-create flag per resource);
- the Settings page's refused save, asserted by its fields' typed errors in `tests/pages/settings.rs` (P10 T10.7);
- the post's Author select named by its relation, `Post::user`, rather than its key (P52 T52.2, U42);
- the Posts and Subscribers searches folded for case and accents on SQLite (P45 T45.3, U23);
- the Issue story block that fills its title, summary and URL from the post it chooses (P32 T32.4's relationship select in a block, and P7 T7.6's live fields in items).

| Phase | Place in the domain |
|---|---|
| P12 global search | Posts (title, excerpt), Staff (name, email), Subscribers (email, name), Meetups and Venues; a contributor's results never link to a post's View page. |
| P15 MFA | Required for admins and editors. Each staff member sets it up on their profile, with recovery codes, and the Staff form's Security tab shows whether a colleague has it, with an admin's reset. |
| P16 panels and tenancy | The contributors' portal at `/write` (`path`, `locale("vi")`, `without_login`), which a "Contributor portal" item of the user menu links writers to; a `Publication` tenant (The Forge and its sister title, The Anvil) owns the posts, taxonomy, issues and subscribers, and the comments through their post, while the staff and the events are shared. |
| P26 inline editing | `SelectColumn` on Comment `status`, `ToggleColumn` on Post `featured`, `CheckboxColumn` on Post `comments_enabled`, `TextInputColumn` on Post `reading_time`; `reorderable(Category::position)`, on a column that P26 adds, orders the website's menu; a fee summary on the posts table for admins. |
| P37 soft deletes and undo | Comments: moderators delete, editors restore and admins force-delete; a bulk Approve undone from its toast. |
| P38 realtime and performance | A broadcast toast when an editor publishes a contributor's post; the Comments list goes live; presence and the "someone else saved" banner on the post form; the posts list's first load under 150 KB of gzipped JavaScript (T38.6). |
| P39 durable work | The issue's `Send` as a queued action over the subscribers; `UnsubscribeSelected` queued; the subscribers import as a workflow. |
| P40 search and counts | Full-text search on the posts, on SQLite too; `count_limit(10_000)` on the subscribers. |
| P41 developer kit | The scaffolder's fields for list and JSON columns, tested on `Venue::amenities`, `Meetup::audiences`, `Meetup::description` and `Venue::details`. |
| P42 SPA UX | A post's draft restored after a reload of its form, once Inertia can keep remembered state across one (T42.1). |
| P47 request efficiency | The posts list and export read the columns they show, never `posts.content` or `users.password`, and the Comments' Post filter and the Posts' Author and Category filters read their records' keys and titles alone, once model queries can read some columns (U43). |
| P49 saved views | Comments: a moderator's private "My spam sweep"; Posts: "This week's tutorials", which an editor shares with the newsroom. |
| P53 activity log | The post View's Activity: the writer's edits, the reviewer chosen, the editor's Publish; the panel's Activity page for admins, filtered from a staff member's View page; it replaces `AuditEntry` in `src/listeners.rs`. |
| P54 AI access | Staff profiles: an editor's read-only "Claude Code" token, narrowed to Posts and Comments for 30 days, and a viewer's, who can create read tokens only; an admin's OAuth consent for Claude with Read and Write on Posts, then the Actions step-up for `Publish`; a contributor's forgotten token, which an admin revokes from the contributor's Staff View page. |
| P55 MCP server | Posts: an editor triages the review desk through Claude (the posts in review for over a week with no reviewer, assigned to herself, and the ready ones published after she confirms), with the writers' fees kept out (`without_fields`); Comments: a moderator approves the pending queue and deletes spam after confirming; Issues: the queued `Send` followed as a task; Subscribers: `McpAccess::none()`, so readers' personal data stays out of AI clients. |
| P56 generative UI and the assistant | Newsroom: an editor's "Review desk" screen (the posts in review, and the posts in each stage by section), saved, shared with the newsroom and pinned under Newsroom; Comments: a moderator asks the assistant to approve a post's pending comments and confirms in the modal; Posts: the table rendered inside Claude as an MCP App. The assistant is off in `.env.example`, and the tests use the fake provider. |
| P57 dev-time MCP | The app's own development: its developers ask the `halogen` dev server to describe `PostResource` and run the doctor on the app's schema before they change a resource. |

### Test helpers

The feature tests use each `halogen::testing` helper in the area that owns its feature:

| Helpers | Area | Docs |
|---|---|---|
| `index`, `create`, `store`, `edit`, `update`, `show`, `*_url`, `prop`, `query`, `FormData::{set, set_relationship, version}` | `tests/posts`, `tests/staff`, and the CRUD of each area | [Testing](../../crates/halogen/docs/testing.md#writing-records) |
| `submit`, `reload` | `submit` in `tests/pages` (Settings) and `tests/panel` (the profile); `reload` in `tests/staff` (a relation manager's table, reloaded alone) | [Testing](../../crates/halogen/docs/testing.md#schema-pages) |
| `assert_notification` | `tests/audience` (a reader added by the team) and `tests/posts` (a live post's save) | [Testing](../../crates/halogen/docs/testing.md#notifications-and-denied-writes) |
| `FormData::set_virtual`, `store_raw`, `update_raw` | `tests/staff` (the password's confirmation); `tests/posts`, `tests/comments` and the other areas (malformed and forged payloads) | [Testing](../../crates/halogen/docs/testing.md#form-input) |
| `search`, `sort`, `sort_relationship`, `filter`, `filter_relationship`, `options` | `tests/posts`, `tests/staff`, `tests/audience`, `tests/comments` | [Testing](../../crates/halogen/docs/testing.md#visiting-pages) |
| `filter_named`, `sort_computed` | `tests/posts` and `tests/events` (the "My posts" and "Upcoming" query filters), `tests/staff` (the renamed `verified` filter), `tests/audience` (the subscriber's computed name) | [Testing](../../crates/halogen/docs/testing.md#visiting-pages) |
| `filter_options` | `tests/comments` | [Testing](../../crates/halogen/docs/testing.md#relationship-select-options) |
| `form_state`, `assert_set`, `assert_not_set` | `tests/events` (the meetup's venue, which fills its capacity) | [Testing](../../crates/halogen/docs/testing.md#live-fields) |
| `call_action`, `call_bulk_action`, `call_bulk_action_on_matching`, `call_bulk_collection_action`, `assert_record_action_visible`, `assert_record_action_hidden`, `assert_notified` | `tests/posts`, `tests/comments`, `tests/events`, `tests/staff`, `tests/audience` | [Testing](../../crates/halogen/docs/testing.md#actions) |
| `assert_record_action_disabled`, `assert_record_action_enabled`, `assert_action_has_label`, `assert_action_has_color`, `assert_bulk_action_visible`, `assert_bulk_action_hidden` | `tests/comments` (Mark as spam, disabled with its reason for writers), `tests/posts` (Publish selected, Change author) | [Testing](../../crates/halogen/docs/testing.md#actions-on-the-page) |
| `assert_record_action_has_url`, `assert_header_action_visible`, `assert_header_action_hidden`, `assert_action_halted` | `tests/posts` (Open original, the edit and View pages' headers, and Change author to the post's own writer and past its rate limit), `tests/audience` (the issue's Send) | [Testing](../../crates/halogen/docs/testing.md#actions) |
| `call_resource_action` | `tests/posts` (Sync partner feed, run by an editor and refused to a writer) | [Testing](../../crates/halogen/docs/testing.md#actions) |
| `assert_page_action_visible`, `assert_page_action_hidden`, `assert_not_notified` | `tests/pages` (the Settings page's actions by role, and its invalid submit) | [Testing](../../crates/halogen/docs/testing.md#schema-pages) |
| `assert_widget_visible`, `assert_widget_hidden`, `widget_data` | `tests/posts` (Published per week), `tests/pages` (the dashboard's overview and the writers' fees by role) | [Testing](../../crates/halogen/docs/testing.md#widgets) |
| `assert_infolist_entry_exists`, `assert_infolist_entry_hidden`, `assert_infolist_entry_state` | `tests/posts` (the View page's infolist and the post form's entries) | [Testing](../../crates/halogen/docs/testing.md#entries) |
| `page`, `call_page_action` | `tests/pages` | [Testing](../../crates/halogen/docs/testing.md#schema-pages) |
| `call_form_action`, `call_page_form_action`, `TestFormAction::record` | `tests/staff` (the API token), `tests/events` (Locate on map, with `client::fake()` for OpenStreetMap), `tests/pages` (Settings' test email) | [Testing](../../crates/halogen/docs/testing.md#form-actions) |
| `link`, `linkable` | `tests/posts`, `tests/staff` | [Testing](../../crates/halogen/docs/testing.md#relation-managers) |
| `relation_manager` | `tests/staff`, `tests/posts`, `tests/events` | [Testing](../../crates/halogen/docs/testing.md#relation-managers) |
| `assert_plugin_conforms` | `tests/panel` (the Redirects plugin) | [Testing](../../crates/halogen/docs/testing.md#the-boot-check) |
| `resource`, `assert_can_see_table_records`, `assert_can_not_see_table_records`, `assert_count_table_records`, `assert_table_column_exists`, `assert_computed_column_exists`, `assert_table_filter_exists` | `tests/posts`, `tests/audience`, `tests/staff`, `tests/events` | [Testing](../../crates/halogen/docs/testing.md#asserting-on-pages) |
| `assert_form_field_*` | `tests/posts`, `tests/staff`, `tests/comments`, `tests/audience` | [Testing](../../crates/halogen/docs/testing.md#asserting-on-pages) |
| `assert_has_form_errors`, `assert_has_no_form_errors` | `tests/posts` | [Testing](../../crates/halogen/docs/testing.md#asserting-on-pages) |
| `form_field` | The form tests of each area | [Testing](../../crates/halogen/docs/testing.md#asserting-on-pages) |
| `assert_record_allowed`, `assert_record_forbidden` | `tests/posts` (the roles) | [Testing](../../crates/halogen/docs/testing.md#asserting-on-pages) |
| `assert_schema_snapshot` | `tests/posts`, one snapshot for each role that reaches the posts (admin, editor, author, contributor and moderator) in `tests/snapshots/posts.<role>.json`: the writer's fee shows in `posts.admin.json` alone | [Testing](../../crates/halogen/docs/testing.md#schema-snapshots) |
| `assert_resource_smoke` | `tests/smoke`: every resource that the staff run from its own pages, walked by the `Role` that runs it and refused to the `Role`s that its policy keeps out (agenda items aside, which the meetup form writes) | [Testing](../../crates/halogen/docs/testing.md#smoke-tests) |
| `assert_write_event` | `tests/posts` (writes and actions), `tests/staff`, `tests/events` | [Testing](../../crates/halogen/docs/testing.md#write-events) |
| `assert_security_event` | `tests/panel` (logins, logouts, password resets and a viewer's denied create page), `tests/posts` and `tests/audience` (the export downloads and the import) | [Testing](../../crates/halogen/docs/testing.md#security-events) |
| `assert_database_notification_sent` | `tests/posts` (the reviewer chosen, and an import's report), `tests/audience` (the workbook and the import), `tests/panel` (a notification in its reader's language) | [Testing](../../crates/halogen/docs/testing.md#database-notifications) |
| `export`, `import`, `ImportMapping`, `assert_export_queued`, `assert_import_queued` | `tests/posts`, `tests/audience` | [Testing](../../crates/halogen/docs/testing.md#exports-and-imports) |
| `import_row`, `export_rows` | `tests/posts` (a partner's syndicated row, and the export's order and filters), `tests/audience` (a sign-up sheet's row) | [Testing](../../crates/halogen/docs/testing.md#exports-and-imports) |

### Not placed

These features have no honest place in the domain. Each is decided, with what covers it instead:

- **Sibling rules and helpers whose placed sibling shares their code path:** `gt`, `gte` and `lt` (beside `lte`), `before` (beside `after`, `after_or_equal` and `before_or_equal`), `max_date` (beside `min_date`), `ImageEntry::circular` (beside `ImageColumn::circular`), `TextEntry::color` (beside `colors`), `format_state` (beside `dehydrate_state`), `ActionResult::danger` (beside `success` and `notify`), `success_notification_title` (beside `failure_notification_title`), `created_notification` (beside `saved_notification`), `edit_page_redirect` (beside `create_page_redirect`), and `@halogenhq/react`'s `formatNumber` (beside `formatDate`, as the panel's own columns, stats and charts use it). Crate unit tests and Vitest cover them, and [the docs](../../crates/halogen/docs/README.md) document them.
- **A live field's other timings and changes:** `live_on_blur` and `live_debounced`, beside the venue's change, and `FormState::set_options`, `set_hidden`, `set_required` and `set_disabled`, beside `set`. A venue chosen from a select is the only change that the magazine's forms look up on the server, and the room only sets a value, as the Issue story block's post will. Crate unit tests (`form/state.rs`), the schema corpus (`live-fields.json`) and Vitest (`use-live-field.test.tsx`) cover them, and [Fields](../../crates/halogen/docs/fields.md#live-fields) documents them.
- **Conditions beside the seats callout's comparison:** comparisons with values (numbers and dates), `blank`, `contains`, `starts_with`, `count_gt`, and `Select::options_from` over a tuple of parents. No form of The Forge shows or limits a field on them; crate tests and the v1 schema corpus cover them, and [Fields](../../crates/halogen/docs/fields.md#conditions) and [Choices](../../crates/halogen/docs/fields.md#choices) document them.
- **A default for the user who opens the create page:** `Select::default_for`. The one value of The Forge that comes from the user who creates a record, a post's author, isn't theirs to change, so `Hidden::fill_on_create` sets it. Crate unit tests cover it, and [Fields](../../crates/halogen/docs/fields.md#choices) documents it.
- **Rules that no field of a magazine needs:** `declined`, `same`, `prohibited`, `prohibits`, `hex_color` (the `ColorPicker` validates its own value) and `uuid`. Crate unit tests and [Fields](../../crates/halogen/docs/fields.md#validation).
- **Column types that the magazine's schema doesn't use:** `Decimal`, with `money()` on it and its sums in stats and trends, unsigned integers, `Uuid` and `Ulid` keys, a `civil::DateTime` in a picker and an IP address in a text input. The Forge sells nothing in a currency with cents, keys its records with `i64`, stores its moments as `Timestamp` and keeps no IP address. Crate unit tests cover them, and CI builds the `laravel/rust` skeleton, whose `User` has a `u64` key, with Halogen installed and a generated resource (`skeleton` in `.github/workflows/tests.yml`). [Fields](../../crates/halogen/docs/fields.md#text) documents them.
- **Layout and limit knobs:** `column_span` and `column_start` (the forms span whole rows or follow their grid), a text column's `wrap` (`line_clamp` wraps), a column's unconditional `hidden()`, `Table::record_url`, `Repeater` and `Builder` `without_adding` and `without_deleting`, `max_items_for_processing` and `without_max_items_for_processing` (the default cap of 500 is tested on the meetup's speakers), `TableWidget::per_page` (the moderation queue keeps the comments table's own size), `ExportAction::max_rows` and `timeout`, `ImportAction::max_rows` and `chunk_size` (the posts and subscribers keep the defaults, which their tests reach), and `ExportAction::queued` (the posts stream below the row cap, and the subscribers' workbook is always queued, over the same batch). [The docs](../../crates/halogen/docs/README.md) and crate tests.
- **The other render hooks and a plugin's custom page:** `HeadEnd`, `BodyEnd`, `LoginFormBefore`, `LoginFormAfter`, `SidebarNavStart`, `ContentBefore`, `ContentAfter`, `UserMenuBefore` and `UserMenuAfter` share `SidebarNavEnd`'s code path, and `AssetModule::pages` shares that of `components`. The magazine needs no second notice, and the Calendar is the host's own page. Crate unit tests (`plugin.rs`, `render_hook.rs`) and Vitest (`render-hook.test.tsx`) cover them.
- **The boot checks that a plugin can't fail on the domain:** a schema version mismatch, a component that no module of the plugin lists, and an unset config section. The Redirects plugin is built with the app and lists its component, so each check's fixture is a misused plugin in the crate's unit tests (`crates/halogen/src/plugin.rs`). The Redirects plugin added twice and a slug that it takes fail in `tests/panel/plugins.rs`, and so do a dashboard's and a resource's custom widget that no module of the plugin lists, whose fixtures are a plugin and a resource of that test.
- **Shell knobs:** `Panel::sidebar(..)` (`fully_collapsible`, `without_collapsing`, `width`, `collapsed_width`, `breakpoint`), a schema page's `navigation_badge` (beside the Calendar's, on the same code path) and `NavigationItem::badge`. The Forge keeps the default sidebar, and no other item counts anything; crate unit tests (`navigation.rs`) cover them, and [Panel](../../crates/halogen/docs/panel.md#navigation) documents them.
- **Width knobs beside the placed ones:** `Panel::max_content_width` and `simple_page_max_content_width`, which The Forge keeps at their defaults, and `#[halogen::page(max_content_width = ..)]`, since the Settings form reads better at the panel's width. The schema's and the page macro's unit tests cover them, and [Panel](../../crates/halogen/docs/panel.md#layout) documents them.
- **Trigger and menu knobs:** `outlined`, `size`, `icon_position`, `labeled_from`, and a group's `dropdown_placement`, `dropdown_width` and `max_height`. The Forge's triggers keep the size of a table row's controls and their icon before their label, its phone layout folds a header's actions into a menu, and its menus are short and open below their trigger. Crate unit tests (`action/definition.rs`, `action/mod.rs`) and Vitest (`record-actions.test.tsx`) cover them, and [Actions](../../crates/halogen/docs/actions.md#triggers) documents them.
- **Leaving the panel from an action:** `ActionResult::redirect_external` and `open_in_new_tab`. The Forge's actions finish in the panel, and the pages it opens elsewhere, a post's original and the analytics, are links that a `UrlAction` and a navigation item open without running anything. Crate unit tests (`action/mod.rs`) cover both and the scheme allow-list that refuses a `javascript:` URL, and [Actions](../../crates/halogen/docs/actions.md#leaving-the-page) documents them.
- **The forms' buttons below the form:** `without_sticky_form_actions`. Every form of The Forge keeps its Save in reach in the bar; the schema's tests and Vitest (`form-actions-bar.test.tsx`) cover the opt-out, and [Resources](../../crates/halogen/docs/resources.md#saving-the-form) documents it.
- **Modal presentation knobs:** `sticky_modal_header`, `sticky_modal_footer`, `modal_alignment` and `slide_over_position`. The Forge's dialogs are short enough to scroll whole, its slide-overs keep their heading and buttons in view already, and its modals read from the start of the page. Crate unit tests (`action/modal.rs`) and the schema's tests cover them, and [Actions](../../crates/halogen/docs/actions.md#shaping-the-modal) documents them.
- **Brand, theme and user menu knobs:** `brand_name` (The Forge takes its name from `APP_NAME`, which each deployment sets), `default_theme_mode`, `without_theme_switcher`, `without_dark_mode`, `force_dark_mode`, `user_menu_position(UserMenuPosition::Topbar)` and `without_user_menu`. The Forge's staff choose their theme and keep the menu at the sidebar's foot; crate unit tests (`handle_appearance.rs`) and the schema's tests cover them, and [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) documents them.
- **The theme's fonts:** `font`, `mono_font` and `serif_font`. The Forge reads in Precision's Inter and JetBrains Mono, which Halogen serves from its own `fonts.css`, and its only brand token is the accent that `colors` derives from the logo. Crate unit tests (`branding.rs`, `csp.rs`) cover them, and [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) documents them.
- **Registered colors,** which P44 T44.9 adds (DS-02): `Colors::register(name, ..)`, a seventh color beside the six semantic ones. The Forge's badges, columns and actions say all they need in primary, success, warning, info, danger and gray, so a registered color waits until the magazine needs one more.
- **The panel's other icon aliases, and its `data-halogen-*` hooks:** the aliases of the group chevron, the bell, the theme choices, the logout, the table's search and filters and the built-in actions share the dashboard item's code path, and The Forge keeps their lucide icons. Its theme styles its own components and leaves the panel's alone, so it targets no hook; `e2e/custom-components.spec.ts` checks that the layout, the page header, the navigation, the table and the form carry theirs. The schema's unit tests (`icon.rs`) and Vitest (`registry.test.tsx`) cover the aliases, and [Panel](../../crates/halogen/docs/panel.md#icons) documents both.
- **The brand monogram:** `BrandMonogram`, the mark of a panel without a logo. The Forge has its anvil and wordmark, so none of its pages shows the monogram.
- **Shell opt-outs:** `without_breadcrumbs` and `without_error_notifications`. The Forge keeps its breadcrumbs and its toasts; crate unit tests (`errors.rs`) and the schema's tests cover them, and [Panel](../../crates/halogen/docs/panel.md#errors-and-breadcrumbs) documents them.
- **The panel's redirects after a save:** `Panel::resource_create_page_redirect` and `resource_edit_page_redirect`. The Forge's create and edit pages open the saved record, as the default does, and only the Subscribers' create returns to the list, through its resource's hook. A unit test of `http/handlers/resources.rs` covers each page and its fallbacks, and [Resources](../../crates/halogen/docs/resources.md#after-a-save) documents them.
- **Limits that The Forge keeps at their defaults:** a `login_rate_limit` of its own, whose limit takes the code path of the default five failed attempts a minute that `tests/panel/login.rs` reaches, and the bell's `database_notifications_polling_interval` and `without_database_notifications_polling`, whose 30 seconds suit the staff and whose prop the schema's tests cover. [Panel](../../crates/halogen/docs/panel.md#reference) documents them.
- **Security opt-outs:** `without_projection`, `without_version_check`, `without_history_encryption`, `any_user` and `ExportColumn::without_formula_injection_protection`. The reference app keeps the secure defaults, so their tests use fixtures of their own, and `halogen:doctor`'s unit tests flag the ones it reports.
- **Disks of their own for exports and imports, and a public files disk:** `ExportAction::file_disk`, `ImportAction::file_disk` and `Panel::allow_public_files_disk`. The Forge keeps every working file on the panel's one private disk. Crate tests in `boot.rs` cover the public disk that fails the boot.
- **Sources added to the Content Security Policy, and a report-only policy:** `ContentSecurityPolicy::add`, `report_to` and `report_only`. The Forge serves its logos, avatars, map and scripts from its own origin, so its policy needs no other source, and it enforces the policy and keeps the reports in its own log. Crate tests in `csp.rs`.
- **Builds without the default Cargo features:** `xlsx`, `custom-components` and `generators`. The Forge writes workbooks, renders its own components and is generated from the stubs, so it needs all three; CI's `--no-default-features` clippy of the crate covers the build without them, and [Installation](../../crates/halogen/docs/installation.md#cargo-features) documents them.
- **The `APP_DEBUG` detail of a save's server error:** a save in The Forge fails with a server error only in an outage or a race that no seeded scenario provokes. `errors.rs`'s unit test covers the detail, and [Panel](../../crates/halogen/docs/panel.md#errors-and-breadcrumbs) documents it.
- **The version hash fallback:** every model of the app has `updated_at`, as a real app's models do; P22's unit test covers it.
- **The macro's `user` argument, and the relation manager's `model_label`, `plural_model_label`, `version` and `database_transactions`:** the app has one user model, and its managers inherit their resources' settings. Crate tests and [Resources](../../crates/halogen/docs/resources.md#defining-a-resource).
- **Tenant billing hooks,** which P16 T16.8 adds (D44): `Panel::tenant_billing_provider`, `requires_tenant_subscription` and the resource argument of the same name. The Forge and The Anvil belong to one publisher, which doesn't bill itself, so P16 tests the hooks in the crate, with a provider fixture.
- **Enterprise-managed authorization,** which P54 T54.7 adds: MCP's extension in which an organization's identity provider grants AI clients access to the panel through an ID-JAG. The Forge is an independent magazine whose staff and freelancers sign in with their own passwords or with GitHub (P51 T51.4), and no workforce identity provider decides which AI clients its newsroom may use, so a configured one would exist only to show the feature. T54.7 tests it with crate unit tests for each rule of the assertion and with `tests/panel/enterprise_authorization.rs`, which turns the grant on for an application of its own, with a fixture identity provider whose keys `laravel::http::client`'s fakes serve, and runs it end to end for the seeded staff.
