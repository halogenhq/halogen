# The Forge, Halogen's reference app

The Forge is an independent software magazine, together with the community around it, and it is run from a Halogen panel. Its editors commission, review and publish the articles, its moderators look after the comments, the meetups and the newsletter's readers, and its admins pay the writers. Every feature test, browser scenario and benchmark of Halogen runs against The Forge, and each of Halogen's builders, options, pages, widgets and test helpers appears where the magazine needs it. The [coverage map](#coverage-map) shows where each feature is used and why it belongs there.

The app is built on [Laravel for Rust](https://laravel.com/rust), and mounts a `halogen::Panel` at `/admin`, which the React renderer of the `halogen-react` crate draws. It began as the Laravel for Rust skeleton (MIT, see `LICENSE.md`) minus the skeleton's Vite frontend, so it serves without Node: its own React components are plain ES modules in `public/build/`, committed there with the compiled theme that styles them.

## The domain

Each member of staff is a user with a `role`, and each role stands for one of the magazine's personas. Whenever the panel refuses something, it is because of the user's role or a rule on the record.

| Role | Who | What sets the role apart from an editor |
|---|---|---|
| `Admin` | The editor-in-chief and the publisher | Nothing is closed to them. Admins alone see and set the writers' fees, edit another admin, invite and delete staff, and regenerate a member of staff's API token. |
| `Editor` | Section editors | Every post, the taxonomy, the issues and the settings. Editors publish posts, feature them and choose their reviewers. |
| `Author` | Staff writers | Their own posts and their own staff record, and nothing else. An author can't change a published post, feature a post or choose its reviewer, can't curate tags, and doesn't see the subscribers. |
| `Contributor` | Freelance writers | What an author may do, minus any post's View page, where a licensed cover would show, and the lists of categories and tags. An editor publishes a contributor's posts. |
| `Moderator` | Community managers | Comments, meetups, venues and subscribers. Moderators write no posts and have no staff list; on a meetup, they edit the logistics, while the agenda stays the editors' programme. |
| `Viewer` | Board members and analysts | Everything but the subscribers, read only. |

Some rules apply to every role. Nobody deletes their own account. A published post must be unpublished before anyone can delete it. A confirmed agenda slot can be rescheduled but never removed, so a meetup that holds one can't be deleted. Who may publish a post, and who may choose its reviewer, is decided by the post's model hooks, so the form, the actions and the relation managers all apply one rule.

`APP_NAME` names the panel "The Forge". The panel opens on the dashboard, and its sidebar groups the pages by the magazine's four desks:

- **Newsroom:** Posts, New post, Comments with the count of pending comments, Categories, and the Calendar with the count of this week's meetups. Tags are curated from a post.
- **Events:** Meetups and Venues. A meetup's agenda is written in the meetup's own form.
- **Audience:** Subscribers, and the Issues of the newsletter.
- **Administration**, folded until someone opens it: Staff, Redirects, Settings, Check a link, and the outside Analytics and Search Console, which open in their own tabs. The Redirects plugin provides Redirects, Check a link and Search Console.

## Logins

`migrate:fresh --seed` creates a member of staff for each role, plus an author who was invited and hasn't joined yet. All of them log in with the password `password`.

| Email | Name | Role | Language | Time zone |
|---|---|---|---|---|
| `test@example.com` | Linh Tran | Admin | English | Hanoi, the panel's |
| `editor@example.com` | Minh Nguyen | Editor | Vietnamese | Hanoi, the panel's |
| `author@example.com` | An Pham | Author | English | Hanoi, the panel's |
| `contributor@example.com` | Bao Le | Contributor | Vietnamese | Hanoi, the panel's |
| `moderator@example.com` | Chi Vo | Moderator | Vietnamese | Hanoi, the panel's |
| `viewer@example.com` | Dung Hoang | Viewer | English | `Europe/Berlin` |
| `invited@example.com` | Hai Do | Author, invited, with an unverified email | English | Hanoi, the panel's |

The seed is deterministic: each run writes the same rows, dated at fixed distances from the day of the run. It holds:

- the sections and their subsections: News › Releases and Industry, Tutorials › Databases and Web, and Opinion;
- the editors' beats, and the tags;
- 60 posts by the various writers, half of them published, some with licensed covers and one syndicated;
- 150 comments: 40 pending, 100 approved and 10 spam;
- four venues, and eight meetups with their programmes and speakers, five of them past and three upcoming, one of those online and one paid;
- 500 subscribers, and six issues of the newsletter;
- the publication's settings;
- the old links of three retitled posts, and the website's old feed.

## Serving the app

`.env.example` names the panel in `APP_NAME` and has a preset of `DB_CONNECTION` and `DATABASE_URL` for each database engine. Keep the preset of the driver the app is built with, and pass `cargo run` that driver's feature, as in `cargo run --no-default-features --features sqlite -- serve`.

```sh
cp examples/demo/.env.example examples/demo/.env
cd examples/demo
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8001
```

Then go to `http://127.0.0.1:8001/admin` and log in with any of the [logins](#logins).

## Building the theme

In place of the renderer's own stylesheet, the panel loads The Forge's theme, `public/build/halogen/theme.css`. The theme's entry, `resources/css/halogen/theme.css`, is the one that `make:halogen-theme` writes for the panel's renderer. Its first rule imports the React renderer's stylesheet, `@halogenhq/react/app.css`, which carries `@halogenhq/core`'s Precision tokens and every class of the renderer's components, and which declares UI SDK's `ui-sdk` cascade layer ahead of all others, so that each class of the renderer's and of The Forge's wins over the components' own CSS. The entry's `@source` points at the components in `public/build/halogen/`, and the Tailwind CLI compiles everything in one pass. Whenever `packages/core`, `packages/react` or one of those components changes, rebuild the theme with Node 24 or later and commit the result:

```sh
npm ci                                       # at the repository's root, which installs every workspace
npm --prefix examples/demo run build:theme
```

The demo is a workspace of the root `package.json`, so `@halogenhq/react` and `@halogenhq/core` resolve to this repository's `packages/react` and `packages/core`. The `assets` workflow (`.github/workflows/assets.yml`) rebuilds the theme, and fails when the build differs from the committed file.

## Layout

- `src/models/`: the models, with their enums, factories and policies. `AdminPolicy`, in `src/policies/admin.rs`, decides who enters the panel, who reads Analytics and the style guide, and who sees and changes the settings.
- `src/admin/mod.rs`: the panel, with its parts in the folders beside it:
  - `resources/`: a resource for each model;
  - `relation_managers/`: Staff → Posts and Reviews, Post → Tags, and Venue → Meetups;
  - `actions/`: the record, bulk, resource and form actions, such as `Publish`, `ChangeAuthor`, `AddSpeakers`, `SyncPartnerFeed` and `RegenerateApiToken`, the URL actions `open_original` and `add_comment`, and `ClearMyDrafts` in the user menu;
  - `pages/`: the Settings page and its page actions, and the Calendar, a custom page;
  - `components/`: the map picker, column and entry of a venue's location;
  - `dashboard.rs` and `widgets/`: the dashboard and its filters, and all the widgets, those above and below a resource's pages included;
  - `profile.rs`: the profile page;
  - `navigation.rs`: `Desk`, the desks that group the sidebar;
  - `plugins/redirects/`: the Redirects plugin, with its config section, its resource, page and render hook, the listener that keeps a retitled post's old link, and the module in `dist/` that the plugin embeds and that registers the notice as a custom element.
- `src/listeners.rs` and `src/jobs.rs`: the audit log, which commits with each write, and the `ReindexPost` job.
- `src/http/`: the website's own handlers, such as the link of the newsletter's double opt-in.
- `src/console/mod.rs`: the schedule, which runs `halogen:prune` hourly.
- `src/docs.rs`: the doctests that compile the code samples of Halogen's guide, its READMEs and its agent skill against The Forge, so that every example comes from the magazine's domain.
- `src/testing.rs`: the test setup, which sets `APP_URL` to `http://localhost` whatever URL the `.env` serves the app at, so that the tests compare URLs on a single origin.
- `database/`: the migrations, and one seeder per desk (`staff.rs`, `newsroom.rs`, `events.rs`, `audience.rs`) with its media.
- `public/`: the logos, the staff's portraits, the asset module (`build/halogen-extensions.js`, with its components in `build/halogen/`) and the compiled theme (`build/halogen/theme.css`).
- `resources/css/halogen/theme.css`: the theme's entry (see [Building the theme](#building-the-theme)).
- `resources/js/halogen/`: the components' prop types, which ts-rs generates from their Rust structs.
- `resources/lang/halogen/vi.json`: the panel's messages in Vietnamese.
- `tests/`: the feature tests, a crate for each area of the domain, all of which share `tests/support`:
  - `posts`, `comments`, `taxonomy`, `events`, `audience` and `staff`;
  - `pages`: the dashboard, Settings and the Calendar;
  - `panel`: the login and the auth pages, the shell and its navigation, history, the theme and icons, the time zone, notifications, languages, routes, the Content Security Policy, security events, plugins, and the release checks, which are the boot check and the doctor;
  - `smoke`: every resource, walked through by every role;
  - `snapshots`: the posts' schema as each role sees it;
  - `install.rs`: `halogen:install` and the generators, run on the skeleton in `tests/fixtures`.
- `e2e/`: the browser scenarios, which drive the served app in headless Chromium, once per renderer that the panel runs on.
- `benches/panel/`: the benchmark, which grows The Forge to a chosen scale and measures the requests its staff make most often.

## Running the tests

The Forge runs on PostgreSQL, MySQL, MariaDB and SQLite, and a Cargo feature chooses the driver: `postgres`, which is the default, `mysql`, which also serves MariaDB, or `sqlite`. The environment's `DATABASE_URL` names the database. `refresh_database` gives every test its own database on that server, so the database user must be allowed to create databases.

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

On SQLite, every test gets an in-memory database, since the file copies that `refresh_database` makes lock each other when tests run in parallel (upstream ask U31).

## Running the E2E scenarios

`e2e/` is a [Playwright](https://playwright.dev) package. Every `*.spec.ts` begins with a comment that says what it covers and what it changes, and `support.ts` holds what the scenarios have in common:

- the seeded logins;
- a name of each test's own, under which it creates its records;
- axe-core, which fails a page on any serious or critical WCAG 2.2 AA violation;
- a check that fails a test on a console error, an uncaught exception, or an unexpected request to a Vite dev server.

To hold on every renderer, the scenarios find the page's parts by role, label and text, and the panel's frame by its `data-halogen-*` hooks. `e2e/.oxlintrc.json` rejects any other CSS selector through `eslint-plugin-playwright`'s `no-raw-locators`. Where a text appears more than once on the page, as a toast's text does in a live region, the scenarios look inside the part that shows it: `support.ts`'s `toast` finds a toast among the items of the panel's toast region.

`renderers` in `playwright.config.ts` lists the renderers that the panel runs on, which is `react` alone. Every renderer runs all the scenarios in projects named after it, against its own server. A scenario about one renderer's internals carries that renderer's tag and runs only in its projects, as the cases of `asset-delivery.spec.ts` and `custom-components.spec.ts` that are tagged `@react` do.

All the scenarios run one after another on a single `migrate:fresh --seed`, with no SQL file. Each scenario reads the seed's records, creates whatever it changes under its own names, and counts relative to what it read, so the scenarios pass in any order.

Playwright doesn't build the app, so before a run:

1. Build the app with the engine's feature.
2. Give it an `.env` with an `APP_KEY`, as [Serving the app](#serving-the-app) shows.
3. Point `DATABASE_URL`, in the environment, at a database that the run may empty. Without it, the config won't start the app, so a run never empties the database that `.env` names.
4. Start Docker. `visual.spec.ts` takes its screenshots in the same browser on every machine: the config starts Playwright's Linux image, at the release that `e2e/` installs, as another web server on port `E2E_PORT` + 1000, and the browser of each renderer's `visual.spec.ts` project connects to it. The baselines in `__screenshots__/react/` come from the image's arm64 build, which runs natively on an Apple silicon Mac and on CI's arm64 runner.

The config then runs `migrate:fresh --seed` and serves the app on port 8001, or on `E2E_PORT` if it is set, with each further renderer on the next port. The server runs with `QUEUE_CONNECTION=sync`, with `APP_URL` set to its own address and without Node on its `PATH`, and writes its stderr to `SERVER_LOG`, where the `log` mailer leaves the links that `auth-pages.spec.ts` follows.

```sh
cargo build -p halogen-demo            # or --no-default-features --features mysql or sqlite
npm ci                                 # at the repository's root, which installs every workspace
cd examples/demo/e2e
npx playwright install chromium
export DATABASE_URL=postgres://postgres@127.0.0.1/halogen_e2e
npx playwright test                    # every scenario
npx playwright test reactivity         # one of them
E2E_PORT=8002 npx playwright test      # on another port
npx playwright test --project=react visual --update-snapshots   # the React baselines, after a change of style
```

To run the scenarios against an app that is serving already, set `BASE_URL`. That app must hold a fresh seed and write its stderr to `SERVER_LOG`.

The screenshots hold still from one day to the next although the seed dates its records from the day of the run. They mask every `<time>`, which `e2e/visual.css` holds at a single width, along with the audience's monthly growth and this month's writer fees. A chart's dates along its x-axis aren't masked, because a mask's box would follow their width and so the day of the run; `visual.css` hides them instead, with `visibility: hidden` on Recharts' `.recharts-xAxis-tick-labels` class, which keeps their place.

On each change, CI runs every scenario against PostgreSQL in the `e2e` job of `.github/workflows/tests.yml`, on an `ubuntu-24.04-arm` runner, and keeps the traces of those that fail. The `databases` job of the same workflow runs the feature tests and a smoke of four scenarios (`posts-table`, `relation-managers`, `conflict-merge` and `dashboard`) against the oldest and the newest supported release of each engine.

| Scenario | Covers |
|---|---|
| `posts-table.spec.ts` | The login page's first load, the asset module included, within 169 KB of gzipped JavaScript. Then the posts table: paging, search, sort, filters, selection, a viewer's row, and a bulk delete of a writer's own drafts; and the column layout that an editor arranges and applies in the column manager's modal, which survives a reload and a removed column before it resets. |
| `list-visits.spec.ts` | Partial reloads, prefetching and cache tags on the posts list. The browser remembers the posts search for the sidebar link to return to, remembers no subscribers search, and after a logout shows the next user none of the last user's searches. |
| `table-defaults.spec.ts` | "Create & create another" on the comment form, and its absence on Issues; the Comments queue's default sort and its arrow; the post rows, which link to their edit page and prefetch it on mousedown under the record's cache tags, which a save invalidates; and a prefetch without side effects. |
| `list-states.spec.ts` | The comments queue: its tabs and their badges, the list query that the browser remembers, spam approved from the selection bar, the Post filter, and polling. On a 390 px phone, the selection bar stays at the bottom of the screen while the queue scrolls, and selecting moves no row. |
| `first-paint.spec.ts` | A cold load of the posts list, which paints the panel's frame before the script arrives, and New post, whose empty form paints before the create page's response. |
| `reactivity.spec.ts`, `dependent-options.spec.ts`, `responsive-grid.spec.ts` | The post form's conditions; a meetup's capacity, which the server fills from the venue; a post's subcategory, which follows its category; and the post form's grid on both sides of `md`. |
| `meetup-seats.spec.ts` | The meetup's seats callout, a condition between two fields that the browser decides without a request. |
| `field-behaviour.spec.ts` | A category's slug, which follows its name, and a syndicated post's canonical URL, shown disabled. |
| `rich-editor.spec.ts`, `markdown-editor.spec.ts` | A post's content, and a comment's body. |
| `passwords.spec.ts`, `conflict-merge.spec.ts` | The Staff form's password, and two sessions saving the same member of staff. |
| `tabs-and-wizard.spec.ts` | The Staff form's vertical tabs, and the Issue wizard, validated over Precognition. |
| `autosave.spec.ts` | The post form's action bar, which stays in view at the top of the page and says "Unsaved changes"; the autosave, which says "Saved" without a toast and holds across a reload; and saving with ⌘S or Ctrl+S. |
| `drafts-and-network.spec.ts` | A post's unsaved draft, which Back restores from another page of the panel and from another site, and which Discard drops; and the Staff form's draft, which keeps no password. Offline: the banner, the Retry toast after a click in the sidebar, and a post's save that reports it wasn't saved and goes through once the browser is online again. |
| `action-modals.spec.ts` | Publish and Change author on a post: Change author opening on the current author, the alert before a half-filled modal closes, Publish's "Schedule instead" stacked on top of it, and where the focus lands after each modal. |
| `form-actions.spec.ts` | An admin regenerating a member of staff's API token beside its field on the Staff form: the field shows the token without a reload, Copy puts it on the clipboard, and the save writes it. |
| `relation-managers.spec.ts` | Staff → Posts and Reviews, and Post → Tags. |
| `keyboard.spec.ts` | A moderator's command palette on ⌘K or Ctrl+K, which offers the pages they may list and the records they opened last, until a logout; `A` on the comments queue's focused row, then Enter, to approve; ↑ and ↓ along the queue's rows, with Space and `x` to select; and the shortcut sheet on `?`, which lists the rows' keys and holds the switch that turns single-key shortcuts off. |
| `import-export.spec.ts` | A partner's feed imported into Posts through the list's dialog, and the subscribers' workbook, queued and linked from its notification. |
| `dashboard.spec.ts` | The dashboard's widgets and filters, which role sees which widget, and the posts' weekly chart. |
| `database-notifications.spec.ts` | The bell and its drawer, for a contributor whose drafts an editor publishes. |
| `notifications-on-a-phone.spec.ts` | The drawer on a 390 px phone, at the screen's full width, for a contributor told of a post whose title is a long URL, which breaks rather than overflowing. |
| `column-details.spec.ts` | Each post row's one link in the accessibility tree, named by the post's title, which a click on another cell follows; the meetups' Agenda as a check or a cross; and the Staff list's Fees tooltip opened by a tap on a touch screen. |
| `auth-pages.spec.ts` | Password reset, email verification and the profile, for a member of staff who has just joined. |
| `custom-components.spec.ts` | On every renderer: the Redirects plugin's render hook, whose notice is a custom element of the plugin's module, checked with axe; the anvil on the dashboard's navigation item, an icon node; and the `data-halogen-*` hooks. On React: the Calendar page inside the persistent layout, drawn with the card and badge that the panel exports and styled by utilities that only the theme compiles; and the venue's map picker, column and entry. |
| `locale.spec.ts` | A browser set to Vietnamese, and the editor's own language. |
| `time-zones.spec.ts` | A browser in New York that reads the meetups, and picks a post's publication time, in Hanoi time, and the board member who reads the same moments in Berlin time. |
| `panel-shell.spec.ts` | The theme of the first paint, leaving a form with unsaved changes, and an expired CSRF token. |
| `shell-navigation.spec.ts` | A collapsed sidebar and folded groups that survive a reload, the collapsed sidebar's menus, and a viewer's 403 inside the layout, with axe checking `region`. |
| `reflow.spec.ts` | Every list, form and page fitting the window at 1280, 1024, 834 and 390 px; the sidebar opening over the page below 1024 px; and on a phone, the sticky top bar, "Back to Posts", and the Settings' tools folded into one menu. |
| `focus-and-announcements.spec.ts` | The Publish, Change author and Delete modals and the Invite staff slide-over, which keep the focus inside them and make the page behind them inert; the posts search's result summary, announced once; and the Staff form's tab, named with its error count after a failed save. |
| `accessibility.spec.ts` | axe, in light and dark mode, on the login page, the posts' list, create, edit and View pages, the comments queue, the venue and subscriber View pages, Settings, the Calendar and every step of the Issue wizard; the focus after visits, saves, dialogs and deletes; boundaries and focus rings at 3:1 (WCAG 1.4.11, which axe doesn't check) on the dashboard, the posts list, a row's menu, the Publish dialog, the post form, the Staff form and its Role options, and Settings; targets of 24 px, and 44 px on a phone; and popups that neither slide nor zoom under reduced motion. |
| `visual.spec.ts` | Precision's screenshot baselines, in light and dark mode, at 390 and 834 px with touch and at 1440 px: the login and forgot-password pages, the dashboard, the posts and subscribers lists, the post form, post 1's View page, the Publish modal and the delete confirmation, with the dates masked or hidden as described above. |
| `csp.spec.ts` | The panel's strict CSP and its nonce on scripts and style elements, across every kind of page: the auth pages, the dashboard, the lists, the View page, the rich and Markdown editors, the Calendar, the map, the Redirects plugin's pages and its notice's custom element, the Issue wizard, Settings, a 404 and a viewer's 403, the bell, a modal, the import dialog and the collapsed sidebar. |
| `asset-delivery.spec.ts` | The renderer's bundle, from `/vendor/halogen-react/`, on the posts list and the post form: every script and the stylesheet compressed and `immutable`, each icon a chunk named by its hash, and a reload that revalidates nothing. On the Calendar: `app.js` and the import map's modules loaded once, at their hashes, and imported by no chunk, and the asset module given the panel's own registry, and on React the panel's own React and Inertia router. |

## Running the benchmark

`benches/panel` grows the subscribers, posts and comments to each scale in `BENCH_ROWS` in turn. At every scale, it measures the requests that the staff make most often, through the app's whole stack, built in the release profile and called without a socket: each request's p50 and p99 latency, its queries, its payload and its heap, and the initial JavaScript of each of the bundle's pages. Because it empties the database in `DATABASE_URL` with `migrate:fresh --seed`, it refuses a database whose name doesn't contain `bench`:

```sh
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 cargo bench -p halogen-demo --bench panel
```

Build it with the engine's feature, as for the tests. `benches/panel/main.rs` lists the other variables: the samples per case, the report's path, and a baseline report to fail against. The `bench` workflow (`.github/workflows/bench.yml`) runs the benchmark on every engine at 10,000 and 1,000,000 rows, and fails a pull request that regresses against main's latest report. [Positioning](../../crates/halogen/docs/positioning.md#benchmark) publishes the numbers.

## Coverage map

For each feature, a row names its place in the domain, why it belongs there, and the page of [Halogen's docs](../../crates/halogen/docs/README.md) that documents it. Any change that adds, moves or removes a feature updates its row in the same commit. Three lists close the map: [Test helpers](#test-helpers) gives the area whose tests use each `halogen::testing` helper, [Planned phases](#planned-phases) the places that the roadmap's features take once they are built, and [Not placed](#not-placed) the features with no honest place in a magazine, each with what covers it instead.

**Runs on:** PostgreSQL 15 to 19, MySQL 8.4 and 9.7, MariaDB 10.11 to 12.3, and SQLite. [Running the tests](#running-the-tests) gives each engine's command, `.env.example` holds its preset, and CI runs the whole feature suite and an E2E smoke on the oldest and the newest release of each (`databases` in `.github/workflows/tests.yml`). On SQLite, the smoke leaves out `conflict-merge`, whose merged save sometimes loses its toast under database sessions until U19 lands.

### The panel and its shell (`src/admin/mod.rs`)

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `Panel::new(AdminPolicy::view_panel)`, `email_verification()` | The panel | Staff get in only with a verified email, so the seeded invitee stops at the prompt. | [Panel](../../crates/halogen/docs/panel.md#authentication-pages) |
| `renderer::<React>()`, the renderer of the `halogen-react` crate, whose bundle the panel serves at `/vendor/halogen-react/` | The panel; `tests/panel/routes.rs` | The newsroom's own components, the map picker, the next meetup and the Calendar, are React components, so the panel draws with the React renderer, whose bundle the crate embeds and serves without Node. | [Renderers](../../crates/halogen/docs/renderers.md) |
| `dashboard`, `resource`, `page`, `custom_page`, `profile`, `database_notifications`, `asset_module` | The panel | They register the pages of the sections below, and the React asset module `/build/halogen-extensions.js`. | [Panel](../../crates/halogen/docs/panel.md#reference) |
| The brand name from `APP_NAME`, `brand_logo`, `dark_mode_brand_logo`, `brand_logo_height`, `favicon` | The panel, named in `.env` | The magazine's wordmark shows in both themes, and the name, which each deployment sets, titles every page and is the logo's text alternative. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| `brand_logo_collapsed` | The panel, `/logo-mark.svg` | A collapsed sidebar has room for the anvil but not for the wordmark. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| `colors`, from any opaque CSS color | The panel, `Colors::new().primary("#1447e6")` | The accent is the blue of the logo's anvil, and its shades pass 4.5:1 in either theme. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| `theme`: `make:halogen-theme`'s entry, which imports the renderer's stylesheet, `@halogenhq/react/app.css`, as its first rule, below UI SDK's `ui-sdk` layer, and adds an `@source`; loaded in place of the renderer's stylesheet at its content hash, which joins the Inertia version | The panel, `/build/halogen/theme.css`, compiled from `resources/css/halogen/theme.css`; `tests/panel/theme.rs` | The Calendar and the next meetup need utilities that no Halogen component uses, such as the month grid's fixed layout and its days' height, and the theme compiles them in the same pass as the renderer's classes, on `@halogenhq/core`'s Precision tokens. | [Panel](../../crates/halogen/docs/panel.md#custom-theme) |
| `icons`, `IconAlias::DashboardNavigationItem`, `Icon::custom` drawn from the lucide icon node that the asset module registers with `registerHalogenIcon` | The dashboard's navigation item, `Icon::custom("forge-anvil")`; `tests/panel/theme.rs` | The way home in the sidebar wears the anvil of the magazine's logo. | [Panel](../../crates/halogen/docs/panel.md#icons) |
| `touch_icon`, `manifest`, `theme_color` | The panel, `/apple-touch-icon.png` | Staff pin the panel to their phones' home screens, where it opens like an app, in the page's colors. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| The system theme on the first paint without a client hint | A login from Safari or Firefox under a dark system theme | The next page keeps the color scheme that the bundle detected, instead of flashing light. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| Precision's components on shadcn's ui-sdk base and UI SDK (`@ui-sdk/react` and `@ui-sdk/core`, pinned to one beta): popups that open in the browser's top layer, modals that make the page behind them inert, and controls of at least 24 px under a mouse and 44 px under a coarse pointer, the phone's sidebar included | Every page at 390, 834 and 1440 px; `e2e/accessibility.spec.ts`, `e2e/focus-and-announcements.spec.ts` | A writer's thumb on a phone and an editor's mouse at a desk both hit every control, and a row's menu opened in the wide posts table is never clipped by it. | [Panel](../../crates/halogen/docs/panel.md#ui-primitives) |
| Precision's look, held by screenshot baselines | The login and forgot-password pages, the dashboard, the posts and subscribers lists, the post form, post 1's View page, the Publish modal and the delete confirmation, light and dark, at 390 and 834 px with touch and at 1440 px; `e2e/visual.spec.ts` | The desks open these pages every day on phones, tablets and desktops, so any change of style shows before it ships. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| Boundaries and focus rings at 3:1 (WCAG 1.4.11) | The dashboard, the posts list, a row's menu, the Publish dialog, the post form, the Staff form and its Role options, and Settings, in both themes; `e2e/accessibility.spec.ts` | Keyboard users follow the focus through the busiest pages, and each field's edge stays visible against the page in either theme. | [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) |
| The layout's frame, painted from the server's props before the script runs | A cold load of the posts list; the login page's card | On a slow connection the sidebar and the page's outline show at once. | [Panel](../../crates/halogen/docs/panel.md#first-paint-and-visits) |
| The content width, 1280 px by default, and `max_content_width = Width::Full` on `#[halogen::resource]` and `CustomPage::MAX_CONTENT_WIDTH` | Every page at 1280 px; the Posts and Meetups pages and the Calendar fill the window | Posts and Meetups have the widest lists and a month grid wants room, while the forms and the other lists read better narrow. | [Panel](../../crates/halogen/docs/panel.md#layout) |
| The layout at every width: tables that scroll in their own box, the sidebar off-canvas below `lg`, the sticky top bar, headings that wrap, crumbs that truncate, "Back to {resource}", and header actions folded into a menu below `sm` | Every page at 1280, 1024, 834 and 390 px; "Back to Posts" on a post; the Settings' three tools on a phone | Editors work through the queue on a tablet, and writers fix a typo on their phones. | [Panel](../../crates/halogen/docs/panel.md#layout) |
| `navigation_groups`, typed groups (`Desk`, `src/admin/navigation.rs`), `NavigationGroup::icon`, `collapsible`, `collapsed` | Newsroom, Events, Audience, and Administration, which starts folded | The groups are the magazine's four desks. A role works at one or two of them and folds the rest, and most of the staff work at the first ones. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| `navigation_item`, `NavigationItem::url`, `open_url_in_new_tab`, `icon`, `group`, `visible` | "Analytics" in Administration, `visible(AdminPolicy::view_analytics)` | Editors and admins read the traffic in an outside tool, beside the panel. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| `NavigationItem::url_using` with a typed target, `sort` | "New post" in the Newsroom, `PostResource::url(ResourcePage::Create)`, `visible(PostPolicy::create)` | A writer starts a post from any page. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| The sidebar collapsed to its icons and its groups' folded state, kept across visits | Every page | An editor gives the whole screen to the posts list, and the sidebar stays that way. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| `user_menu_items`, `MenuItem::visible`, `open_url_in_new_tab` | "Style guide", `visible(AdminPolicy::view_style_guide)` | The writers (authors, contributors and editors) keep the house style open beside the panel. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| A second `user_menu_items` group, `MenuItem::action`, a `UserMenuAction` with a confirmation and `Color::Danger` | "Clear my drafts", for writers (`src/admin/actions/clear_my_drafts.rs`) | A writer starts their pitches over, and their published posts stay where they are. | [Actions](../../crates/halogen/docs/actions.md#user-menu-actions) |
| `user_name`, `user_avatar` | The panel | Each user shows by name with their role's label, and with the avatar that `User::avatar` holds on the `public` disk. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| The command palette (⌘K or Ctrl+K), on UI SDK's Command: the records opened last, which a logout forgets, Create on a list that allows it, the page's shortcuts, and the sidebar's pages | Every page; a moderator's palette leaves out Staff, which they can't list | The newsroom jumps between posts, comments and meetups all day, and a shared newsroom computer never shows one user's records to the next. | [Panel](../../crates/halogen/docs/panel.md#command-palette) |
| The shortcut sheet (`?`), with the switch that turns single-key shortcuts off (WCAG 2.1.4) | Every page; on the Comments queue it lists `Approve` when a row holds the focus as it opens | A moderator who dictates to the browser turns `A` off, so no spoken word approves a comment. | [Panel](../../crates/halogen/docs/panel.md#keyboard-shortcuts) |
| Drafts: a form's unsaved values kept in the page's encrypted history entry, without passwords and file uploads, restored through the browser's history (Back, Forward, a return from another site) under "Restored unsaved changes · Discard", and forgotten by a save or by a newer version of the record | The post form; the Staff form, whose password is never kept | A writer who leaves a half-written post to check a comment comes back with Back to the paragraph they were writing, and a shared computer's history never holds a colleague's password. | [Panel](../../crates/halogen/docs/panel.md#drafts-and-network-failures) |
| Network failures: the offline banner, a failed visit's Retry toast, and a save that the network fails, which keeps the form, says "Not saved, you're offline" with Retry, and goes once the browser is back online | Every page; the post form | Reporters file from trains and conference halls where the connection drops mid-sentence, and the post's version keeps the late save from overwriting an editor's. | [Panel](../../crates/halogen/docs/panel.md#drafts-and-network-failures) |
| `form_defaults(FormDefaults::new().without_seconds())` | The panel's date-time and time pickers | Meetups, agenda slots and issues are set to the minute. | [Panel](../../crates/halogen/docs/panel.md#form-defaults) |
| `unsaved_changes_alerts()` | The panel | Posts and issues are long forms to lose. | [Panel](../../crates/halogen/docs/panel.md#requests-and-writes) |
| `database_transactions()` | The panel | Every write commits with its audit entry; Subscribers opts out. | [Panel](../../crates/halogen/docs/panel.md#requests-and-writes) |
| `middleware`, `auth_middleware` | `CacheHeaders`: `private, no-cache` on every panel page, `no-store` once logged in | Browsers revalidate the panel's pages and never keep a logged-in user's copy. | [Panel](../../crates/halogen/docs/panel.md#requests-and-writes) |
| Breadcrumbs, with the record's crumb linked to its View page | Every record page; a post's edit page leads to its View page | Editors go back and forth between a post's View and edit pages. | [Panel](../../crates/halogen/docs/panel.md#errors-and-breadcrumbs) |
| The error page inside the layout, with breadcrumbs and Go back | A viewer opening a post's edit URL (`403`); an unknown post key (`404`) | Viewers may read posts but not edit them, and old links outlive deleted posts. | [Panel](../../crates/halogen/docs/panel.md#errors-and-breadcrumbs) |
| `error_notification(StatusCode::PAYLOAD_TOO_LARGE, ..)` | The panel | Writers attach photos straight from their cameras, which can pass the server's 16 MB. | [Panel](../../crates/halogen/docs/panel.md#errors-and-breadcrumbs) |
| `translations("vi", ..)`, `locale_using` | The panel | The newsroom is in Hanoi: the panel speaks the staff member's `locale`, or else the browser's `Accept-Language`. | [Panel](../../crates/halogen/docs/panel.md#languages) |
| `timezone("Asia/Ho_Chi_Minh")`, `timezone_using` | The panel, and the Staff form's "Time zone" (`User::timezone`), which the board member in Berlin has set; `tests/panel/timezone.rs`, `e2e/time-zones.spec.ts` | Columns, entries, pickers, date filters and exports read in Hanoi time from any browser, while a member of staff based elsewhere reads them in their own zone. | [Panel](../../crates/halogen/docs/panel.md#time-zones) |
| `path`, `locale`, `without_login` | P16's second panel, the contributors' portal at `/write`, in Vietnamese only, reached through the host's own login page | One panel can't have a second path, a fixed language and a login of its own at once. | [Panel](../../crates/halogen/docs/panel.md#reference) |

### Security, delivery and tooling

| Feature | Place | Why there | Docs |
|---|---|---|---|
| The boot check, `halogen::testing::assert_panel_boots` | The panel, in `tests/panel/boot_check.rs`, which runs the `panel_boots` test that `halogen:install` writes | `cargo test` checks every resource, page and relationship the magazine adds before a deploy boots it: slugs, labels, the related models' resources, and what each resource's `new` finds. | [Testing](../../crates/halogen/docs/testing.md#the-boot-check) |
| The login, logout, throttles, CSRF and its 419 toast, the `appearance`, `prefers_color_scheme` and `sidebar_state` cookies, history encryption, uploads, the field and filter option endpoints, Precognition | The panel's routes | The sections of this map and `tests/panel` exercise all of them. | [Security](../../crates/halogen/docs/security.md#panel-access) |
| The strict Content Security Policy, with a nonce on each response for scripts and style elements, and `'unsafe-inline'` for `style` attributes alone | Every panel response; `e2e/csp.spec.ts` fails on any violation | Only the panel's own scripts and style elements run. UI SDK reads the nonce from the page's `csp-nonce` meta tag for the CSS its components add, and the chart, the rich editor and the progress bar take it from the panel's script. | [Security](../../crates/halogen/docs/security.md#content-security-policy) |
| `content_security_policy(\|csp\| csp.report_to_panel())`, the throttled `POST /admin/csp-reports` that logs each report | The panel; `tests/panel/csp.rs` | Whatever the policy refuses, such as a style that a plugin's update adds without the nonce, lands in the newsroom's log. | [Security](../../crates/halogen/docs/security.md#violation-reports) |
| The login's second bucket: five failed attempts a minute from one IP address, whatever the login (`login_rate_limit`'s default) | The login page | The whole newsroom logs in from the office's one address, so only failures count, and a password sprayed across the staff's accounts stops at the fifth miss. | [Security](../../crates/halogen/docs/security.md#panel-access) |
| Exports started by a `POST` with a one-time signed link, and per-user throttles on starting exports and imports | The Posts and Subscribers exports, the Posts import | No page on another site can make an editor's browser export the archive or queue a workbook. | [Security](../../crates/halogen/docs/security.md#exports-and-imports) |
| Uploads that need `create`, or `update` of the record they name, the per-user throttle (60 a minute) and `max_pending_upload_bytes` | The post's cover and the images in its content; 64 MB for each writer | Viewers read every post but upload nothing, and abandoned drafts can't fill the newsroom's disk. | [Security](../../crates/halogen/docs/security.md#file-uploads-and-rich-editor-attachments) |
| `files_disk("local")`, a private disk, which the boot checks | The post covers' uploads that wait for a save, and the Subscribers export's workbook | Licensed photos and readers' addresses stay on a private disk, which a deploy points at a private bucket. | [Security](../../crates/halogen/docs/security.md#exports-and-imports) |
| The security events and `assert_security_event` | The login, logout and password reset in `tests/panel/security_events.rs`, a viewer's denied create page, the Posts and Subscribers export downloads, and the Posts import | They are the newsroom's record of who logged in, who was turned away and who took the archive with them, which P53's activity log keeps. | [Security](../../crates/halogen/docs/security.md#security-events) |
| The `halogen.authorize`, `halogen.validate`, `halogen.write` and `halogen.query` spans, with `halogen.resource` and `halogen.action` | Posts: a save, the list, the export, and a bulk delete that skips a published post, in `tests/posts/spans.rs` | Operations times the busiest resource action by action, and no span carries the text of an embargoed draft into the tracing tool. | [Deployment](../../crates/halogen/docs/deployment.md#tracing) |
| The bundle compressed and `immutable`, the pages and visits compressed, and the CSV export streamed as it is | Every page; `tests/panel/routes.rs`, `tests/posts/export.rs`, `e2e/asset-delivery.spec.ts` | Writers on the road file over a phone's connection, and a reload fetches none of the bundle again. | [Deployment](../../crates/halogen/docs/deployment.md#caching-and-compression) |
| Asset modules and the files they import, at their content hashes (`?id=`, through the import map), folded into the Inertia version | `/build/halogen-extensions.js` and the `halogen/*.js` files it imports, hashed from `public`; the Redirects plugin's embedded `redirects.js` and its `redirects-notice.js`; `tests/panel/routes.rs` | When a deploy changes the map picker, the Calendar or the Redirects notice, the editors' open pages reload, so no browser keeps running an old file. | [Plugins](../../crates/halogen/docs/plugins.md#asset-modules) |
| Lazy page props: each prop of the list and record pages is a closure, the sidebar and the user menu are `once` props for each user, a resource's schema is a `once` prop keyed by what the user may see, and the list's relationship filters' options are a prop of their own | The posts list, with the bell, the sidebar's badges and the weekly chart; `tests/posts/query_counts.rs` | The posts list stays open all day while the bell polls, so reloading the bell, the badges or the chart runs only their own queries. Moving between the list and a post sends the sidebar and the schema once, and the Category filter still offers a section filed, renamed or deleted since the last visit. | [Positioning](../../crates/halogen/docs/positioning.md#benchmark) |
| `halogen:doctor`, `--strict`, `readiness_route` at `/admin/ready` | The deploy's check before a release takes traffic; `tests/panel/doctor.rs` drops the index of a writer's posts and the notifications table | A migration that drops the index behind a writer's posts, or the table the bell reads, is caught before the lists slow down or the bell breaks. | [Deployment](../../crates/halogen/docs/deployment.md#checking-a-release) |
| `halogen:prune` in the schedule (`src/console/mod.rs`, hourly) | The post covers' abandoned uploads after a day, and the subscribers' workbooks after a week | Uploads of abandoned drafts leave the disk, and readers' addresses leave old workbooks. | [Deployment](../../crates/halogen/docs/deployment.md#uploads-and-files) |
| The benchmark, `benches/panel`, and its `bench` workflow | The subscribers, posts and comments at 10,000 and 1,000,000 rows: a moderator's subscribers and comments lists, searched, sorted and filtered, a subscriber saved and 50 deleted at once; an admin's posts list, its bell reload, a post's edit page, the CSV export and the dashboard; and each page's initial JavaScript | The audience desk's list will pass a million readers, and a change that costs the newsroom a query, a bigger payload or a slower list fails its pull request. | [Positioning](../../crates/halogen/docs/positioning.md#benchmark) |
| The E2E scenarios in CI | `e2e/`, on P43's seed, in the `e2e` job of `.github/workflows/tests.yml`, which runs on `ubuntu-24.04-arm` for the screenshots' arm64 baselines, and a smoke in its `databases` job | Each pull request runs every scenario against PostgreSQL, with axe, and the smoke on every engine. | [Contributing](../../crates/halogen/docs/contributing.md#the-reference-app) |
| The generators (`halogen:install`, `make:halogen-*`), with `make:halogen-page --custom` and the `--element` of components, custom pages and plugins | `tests/install.rs` on the skeleton fixture: the installed panel with its renderer, and its policy, every generator with the same flags, the custom elements registered in `public/halogen/elements.js`, `make:halogen-widget`'s widgets compiled against The Forge's resources, and `make:halogen-exporter` and `make:halogen-importer` adding to a users resource that compiles against the demo's `User` | A generator writes into a fresh app, never into The Forge. | [Installation](../../crates/halogen/docs/installation.md#installing-the-panel) |
| The renderer conformance suite: `@halogenhq/conformance`'s `runCorpus` and `runElements`, `assert_renderer_conforms::<React>()`, and the E2E scenarios run as a project of each renderer | The React renderer's Vitest (`packages/react/src/corpus.test.tsx`), which renders the schema's corpus and hosts the custom elements' cases; `crates/halogen-react/tests/conforms.rs`; every scenario of `e2e/`, as the `react` project, with the screenshots' baselines in `__screenshots__/react/` | The magazine's own scenarios are what a renderer must pass, by role, label and text, so a second renderer that draws The Forge as React does passes the same suite with baselines of its own. | [Renderers](../../crates/halogen/docs/renderers.md) |
| The agent skill that `halogen:install --agents` writes | Its samples, a posts resource, `Publish` and a test of both, compiled as doctests of `src/docs.rs` against the newsroom's `Post`, `PostResource` and `StaffResource` | The skill teaches a coding agent with the magazine's own resource, action and test, so a sample that falls behind Halogen fails `cargo test`. | [Installation](../../crates/halogen/docs/installation.md#coding-agents) |

### Resources (`#[halogen::resource]`)

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `model`, `policy`, `record_title_attribute` as a typed column, `navigation_icon` | Every resource | | [Resources](../../crates/halogen/docs/resources.md#defining-a-resource) |
| `infolist`, `record_actions`, `toolbar_actions`, `index_header_actions`, `edit_header_actions`, `view_header_actions`, `relation_managers` | The sections below | | [Resources](../../crates/halogen/docs/resources.md#defining-a-resource) |
| `slug`, `model_label`, `plural_model_label`, `navigation_label` | Staff: `slug = "staff"`, "staff member", "staff", "Staff" | The panel's users are the people on the magazine's staff. | [Resources](../../crates/halogen/docs/resources.md#labels-urls-and-navigation) |
| `navigation_group`, `navigation_sort` | The Newsroom's resources | Posts lead, the moderation queue follows, and the taxonomy comes last. | [Resources](../../crates/halogen/docs/resources.md#labels-urls-and-navigation) |
| `navigation = false` | Tags, AgendaItems | Tags are curated from a post, and agenda items are written in the meetup form. | [Resources](../../crates/halogen/docs/resources.md#labels-urls-and-navigation) |
| `navigation_badge` | Comments | The count of pending comments, in `Color::Warning`. | [Resources](../../crates/halogen/docs/resources.md#labels-urls-and-navigation) |
| `query` | Posts, Staff | Authors and contributors reach their own posts and their own staff record, and nothing else. | [Resources](../../crates/halogen/docs/resources.md#scoping-the-records) |
| `rules`, `Rules::field` on a typed column, `Rule::one_of` with the column's values | Staff: `User::role` on one's own record | No one changes their own role, which keeps an admin on the masthead. | [Resources](../../crates/halogen/docs/resources.md#rules-that-need-the-user) |
| `view = true` with an infolist | Posts, Venues, Subscribers | Colleagues read a published post, organisers check a venue's logistics, and support looks a subscriber up. | [Resources](../../crates/halogen/docs/resources.md#the-view-page) |
| `view = true` without an infolist | Staff | A colleague's profile is their form, read only. | [Resources](../../crates/halogen/docs/resources.md#the-view-page) |
| `before_create` | Posts | No writer holds more than 20 drafts. | [Resources](../../crates/halogen/docs/resources.md#hooks) |
| `before_save` | Posts | Authors can't change a post once it is published. | [Resources](../../crates/halogen/docs/resources.md#hooks) |
| `form_locked` | Issues, once sent | A sent issue has reached its readers, so its edit page shows it read-only under the reason, and a save is refused. | [Resources](../../crates/halogen/docs/resources.md#locking-the-form) |
| `after_create`, `after_save` | Posts | The slug that the hook derives must be unique, and every save dispatches `ReindexPost`. | [Resources](../../crates/halogen/docs/resources.md#hooks) |
| `input = SubscriberInput`, `#[derive(halogen::Input)]`, a `Toggle` on the extra input, `after_create` that receives it typed | Subscribers: "Send confirmation email" on the create page, on by default, while the status is pending | A reader who confirmed elsewhere, such as at a meetup's desk, gets no double opt-in mail. | [Resources](../../crates/halogen/docs/resources.md#extra-inputs) |
| `before_delete`, a bulk delete's included | Staff | A writer's posts would go with them, so the hook hands those posts over first. | [Resources](../../crates/halogen/docs/resources.md#hooks) |
| `after_delete` | Posts | A deleted post's licensed cover leaves the private disk. | [Resources](../../crates/halogen/docs/resources.md#hooks) |
| `mutate_before_fill` | Posts | A post with no reading time opens with one estimated from its word count. | [Resources](../../crates/halogen/docs/resources.md#changing-the-forms-data) |
| `mutate_before_create`, `mutate_before_save`, `FormData::{get, set}` | Posts | A post that an editor publishes without a date goes out at once. | [Resources](../../crates/halogen/docs/resources.md#changing-the-forms-data) |
| The sticky form actions with "Unsaved changes", and ⌘S or Ctrl+S | Every create and edit form without a wizard; the post form in `e2e/autosave.spec.ts` | The post form is longer than the window, and its Save stays within reach. | [Resources](../../crates/halogen/docs/resources.md#saving-the-form) |
| `autosave = Duration::from_secs(5)`, its quiet save, its "Saving…", "Saved" and "Not saved", and its conflict dialog | Posts' edit page; `tests/posts/conflicts.rs`, `e2e/autosave.spec.ts` | A closed tab never costs a writer the long post they are drafting, and an editor's save in the meantime still asks before either version is overwritten. | [Resources](../../crates/halogen/docs/resources.md#saving-the-form) |
| The save toasts that name the model and the record, with a View link | Every resource's create and edit pages | The toast says what was saved, and opens it. | [Resources](../../crates/halogen/docs/resources.md#after-a-save) |
| `saved_notification` | Posts | Saving a live post tells the editor that readers see the change at once. | [Resources](../../crates/halogen/docs/resources.md#after-a-save) |
| `create_page_redirect` with a typed `ResourcePage` | Subscribers | The community team adds readers from support requests one after another, so each create returns to the list. | [Resources](../../crates/halogen/docs/resources.md#after-a-save) |
| `version = Post::lock_version` | Posts | Writers and editors edit posts side by side, and a counter tells apart two saves within the same second. | [Resources](../../crates/halogen/docs/resources.md#stale-saves) |
| The `updated_at` version token, the default | Staff and the other resources | The default takes no extra column. | [Resources](../../crates/halogen/docs/resources.md#stale-saves) |
| A write transaction that takes SQLite's write lock before its check | The post form's conflict dialog | On SQLite too, two simultaneous saves end in one save and one conflict. | [Resources](../../crates/halogen/docs/resources.md#stale-saves) |
| `database_transactions = false` | Subscribers | `after_create` sends the double opt-in mail, which mustn't wait on a transaction; its signed link (`ValidateSignature`) confirms the subscription once. | [Resources](../../crates/halogen/docs/resources.md#transactions-and-write-events) |
| `#[filter]` with `QueryFilter` | Posts `mine`; Meetups `upcoming` | Writers look for their own posts, and organisers plan ahead. | [Filters](../../crates/halogen/docs/filters.md#query-filters) |

### Form fields

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `TextInput` text, `max_length`, `autofocus` | Post `title` | A writer types the headline first. | [Fields](../../crates/halogen/docs/fields.md#text) |
| `email`, `unique` | Staff `email`, Subscriber `email`, Comment `author_email`, Settings `contact_email` | | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `password`, `revealable`, `required_on(Operation::Create)`, `min_length`, `confirmed`, `TextInput::new(StaffInput::password_confirmation)` on the resource's extra input | Staff, Security tab | A staff member's password, typed twice, and the confirmation is never stored. | [Fields](../../crates/halogen/docs/fields.md#text) |
| `password` on a `#[serde(skip)]` `String` | Meetup `stream_key` | The RTMP key goes in but never comes back to the browser, and write events mask it. | [Fields](../../crates/halogen/docs/fields.md#text) |
| `tel` | Venue `phone` | | [Fields](../../crates/halogen/docs/fields.md#text) |
| `url`, `rule(Rule::starts_with(["https://"]))`, `validation_attribute("stream address")` | Meetup `stream_url` | A stream is an HTTPS link. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `url`, `prefix_icon(Icon::Globe)` | Venue `website` | | [Fields](../../crates/halogen/docs/fields.md#text) |
| `suffix_icon(Icon::Mail)`, `placeholder` | Subscriber `email` | | [Fields](../../crates/halogen/docs/fields.md#text) |
| `integer` and `length(6)` on a `String` | Venue `postal_code` | A Vietnamese postcode is six digits. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `alpha`, `length(2)`, `one_of(["VN", "SG", "TH"])` | Venue `country_code` | The Forge's meetups happen in three countries. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `alpha_num` | Tag `handle` | A hashtag can't hold a dash. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `alpha_dash`, `prefix("github.com/")` | Speaker `github` | A GitHub user name. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `regex`, `not_one_of(["feed", "search", "admin"])`, `prefix("/categories/")` | Category `slug` | The slug must be safe in a URL and keep clear of the website's reserved paths. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `ip`, `read_only` | Comment `ip_address` | The website records the address, and moderators only read it. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `json` | Settings `structured_data` (a `Textarea`) | The website embeds the publisher's JSON-LD as it is. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `TextInput` on numbers: `min_value`, `max_value`, `suffix` | Post `reading_time` ("min") | | [Fields](../../crates/halogen/docs/fields.md#text) |
| `step`, `multiple_of`, `suffix("₫")`, `min_value` | Meetup `price` | Tickets cost a whole number of thousands of VND. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `lte` | Meetup `reserved_seats`, `lte(Meetup::capacity)` | The seats held for sponsors fit in the room. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `disabled_on(Operation::Edit)` | Issue `number` | An issue's number never changes. | [Fields](../../crates/halogen/docs/fields.md#who-sees-and-changes-a-field) |
| `Textarea`, `rows`, `autosize`, `max_length`, `required_if(Post::stage, Stage::Ready)` | Post `excerpt` | A post can't be ready to publish without its teaser. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `Textarea` | Staff `bio` | | [Fields](../../crates/halogen/docs/fields.md#text) |
| `Select::options`, `multiple`, `searchable`, `min_items`, `max_items`, `default` | Meetup `languages` | A meetup runs in one to three of many languages, and once three are chosen the list offers no fourth. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `option_groups`, `disable_option_when` | Meetup `level` | Masterclasses are by invitation, so they are listed but can't be picked. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `enum_options` | Post `stage` in a writer's Posts manager, Staff `role` | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `boolean` | Meetup `paid` ("Entry") | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `CheckboxList::enum_options`, `columns`, `bulk_toggleable` | Meetup `audiences` | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `CheckboxList::options` | Subscriber `interests` | The editions of the newsletter. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `Radio::enum_options`, `descriptions(Visibility::descriptions())`, `inline`, `default` | Post `visibility` | Three choices, each described by the `#[description]` of its variant. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `Radio::options` | Subscriber `locale` | One of two languages. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `Radio::boolean` | Post `comments_enabled` | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `Toggle`, `on_icon`, `off_icon`, `on_color`, `editable_by` | Post `published` and `published_at`, `editable_by(PostPolicy::publish_posts)` | Contributors see whether and when their post went out, and editors decide it. | [Fields](../../crates/halogen/docs/fields.md#who-sees-and-changes-a-field) |
| `Toggle::inline`, `default` | Meetup `online`, `inline(false)`, `default(false)` | The create page's conditions read its default. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `Checkbox`, `visible_to` | Post `featured`, `visible_to(PostPolicy::feature)` | Featuring a post is the editors' call. | [Fields](../../crates/halogen/docs/fields.md#who-sees-and-changes-a-field) |
| `Checkbox::accepted` | Post `cover_licensed`, `visible_when(field(Post::cover).filled())` | Uploading a cover takes the rights to it. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `ToggleButtons::options`, `colors`, `icons`, `grouped`, `default` | Post `stage`; Meetup `kind` | A post's stage keeps one color and one icon on the form's buttons, the list's badges and the View page, all three taken from its enum. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `ToggleButtons::multiple` | Venue `amenities` | Wi-Fi, step-free access, a projector and parking, each with an icon. | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `ToggleButtons::boolean` | Issue `track_opens` | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `options_from` | Post `subcategory_id`, from `category_id` | The subcategory belongs to the chosen category. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `Select::relationship` on a foreign key typed by the related key, `hidden_on(Operation::Create)`, `read_only` | Post `user_id` ("Author") | The edit page shows whose post it is, and Change author is how it moves to someone else. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `modify_query`, `searchable_columns`, `option_label`, `editable_by` | Post `reviewer_id` | Editors pick a reviewer among the verified staff, by name or email, each shown with their email. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `preload`, `ignore_record` | Category `parent_id` | The categories are few, and no category is its own parent. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `preload`, `option_label` | Meetup `venue_id` | The venues are few, and each is named with its city. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `searchable` on a relationship | Comment `post_id` | The posts run into the thousands. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `Select::belongs_to_many` | Post `tags` | The tags sync in the save's transaction, and the edit page labels the linked ones in a single query. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| A list input's default `max_items_for_processing` (500), with its keys de-duplicated and checked in one query | Post `tags` | A forged save with 100,000 tag keys gets a `422` before a single key is read, so it can't tie up a worker. | [Security](../../crates/halogen/docs/security.md#processing-caps) |
| `CheckboxList::belongs_to_many` | Staff `categories` ("Beats") | Each editor covers a handful of sections. | [Fields](../../crates/halogen/docs/fields.md#relationships) |
| `DateTimePicker`, `min_date` | Post `published_at`, `min_date(FOUNDED_ON)` | A back-dated import can't come before the magazine's founding. | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `timezone`, `prefix_icon` | Meetup `starts_at`, `timezone("Asia/Ho_Chi_Minh")` | Meetups keep Hanoi time, wherever the organiser is. | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `after` | Meetup `ends_at`, `after(Meetup::starts_at)` | | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `before_or_equal` | Meetup `registration_closes_at` | Registration closes no later than the start. | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `DatePicker` | Post `expires_on` | The post's last day on the website. | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `TimePicker` | AgendaItem `starts_at` | A slot's time within the meetup's day. | [Fields](../../crates/halogen/docs/fields.md#dates-and-times) |
| `default_with` | Issue `send_at`, next Monday at 08:00 in Hanoi | The newsletter goes out on Monday mornings, so a new issue starts scheduled for the next one. | [Fields](../../crates/halogen/docs/fields.md#defaults) |
| `Hidden`, `default` | Subscriber `source`, `default("panel")` | An import writes `import`, and the website writes `website`. | [Fields](../../crates/halogen/docs/fields.md#available-fields) |
| `Hidden::fill_on_create` | Post `user_id` | A post belongs to the member of staff who creates it, which the policy can't check, as it sees the post before the write. | [Fields](../../crates/halogen/docs/fields.md#who-sees-and-changes-a-field) |
| `FileUpload::image`, `disk("local")`, `directory`, `accepted_file_types`, `max_size_kb` | Post `cover` | Licensed photos stay private, behind signed previews. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `visibility(FileVisibility::Public)` | Staff `avatar` | The website shows the staff's portraits. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `FileUpload` on a list, `reorderable` | Venue `photos` | The first photo is the one that leads. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `accepted_file_types(["application/pdf"])` | Meetup `slides` | The speakers' decks, posted after the meetup. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `RichEditor` on HTML, `disable_toolbar_buttons([RichEditorTool::H1])`, `file_attachments_disk`, `file_attachments_directory`, `file_attachments_accepted_file_types`, `file_attachments_max_size_kb` | Post `content` | The title is the page's only `h1`, and the post's images stay on the private disk. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `RichEditor` on TipTap JSON, `toolbar_buttons`, `file_attachments_visibility` | Meetup `description` | A short public blurb needs a short toolbar. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `MarkdownEditor`, `toolbar_buttons` | Comment `body` | Readers comment in Markdown, code blocks included. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `MarkdownEditor`, `disable_toolbar_buttons([MarkdownEditorTool::Table])`, `max_length` | Issue `intro` | Email clients break tables. | [Fields](../../crates/halogen/docs/fields.md#files-and-rich-content) |
| `ColorPicker` | Category `color` | The section's accent on the website. | [Fields](../../crates/halogen/docs/fields.md#available-fields) |
| `TagsInput::suggestions` | Meetup `topics` | Organisers tag a meetup from the usual topics or type their own, and a tag still being typed when they press Tab or Save is kept, while Escape drops it. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `TagsInput::separated(",")` | Meetup `keywords` | The meta keywords of the event's page. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `KeyValue`, `key_label`, `value_label`, `key_placeholder`, `value_placeholder` | Venue `details` | The Wi-Fi network, the door code, who to call. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `Repeater`, `item_label`, `add_action_label`, `max_items`, `cloneable`, `collapsible`; a nested `required_when` | Meetup `speakers` | Guest speakers have no account, and a keynote speaker must leave an email. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `Repeater::min_items`, `without_reordering` | The `AddSpeakers` modal | One speaker or more, appended in no particular order. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `Repeater::has_many`, `order_column` | Meetup `agenda_items` | The slots are records of their own, written in order, each under `AgendaItemPolicy`. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `Builder`, `block`, `collapsed`, `max_items`, `cloneable`; `hidden_label` in a block | Issue `sections` | An issue of the newsletter is built from heading, story and sponsor blocks. | [Fields](../../crates/halogen/docs/fields.md#lists-and-blocks) |
| `CustomField` (`MapPicker`) | Venue `location` | Every venue has its spot on the map. | [Plugins](../../crates/halogen/docs/plugins.md#custom-fields-columns-and-entries) |
| `TextEntry` in a form | Post `created_at`, and the word count through `TextEntry::state`, both `hidden_on(Operation::Create)` | | [Entries](../../crates/halogen/docs/entries.md#entries-in-forms) |
| `TextEntry::visible_on(Operation::View)` | Staff `email_verified_at` | Only the profile says when the email was verified. | [Entries](../../crates/halogen/docs/entries.md#entries-in-forms) |

### Field behaviour and layouts

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `label`, `placeholder`, `helper_text`, `column_span_full`, `Form::columns` | Throughout; the Venue form's `columns(2)` | | [Fields](../../crates/halogen/docs/fields.md#options-of-every-field) |
| `hint`, `hint_icon`, `disabled` | Post `canonical_url`, "Set on import" | Only the posts import sets the original's URL. | [Fields](../../crates/halogen/docs/fields.md#who-sees-and-changes-a-field) |
| `visible_when`, `field(..).is_true()` | Post `published_at` | | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `field(..).is_in(..)` | Post `reviewer_id`, while `stage` is `InReview` or `Ready` | | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `and`, `filled()` | Meetup `stream_key`, once the meetup is `online` and `stream_url` is filled | | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `field(..).gte(field(..))`, a comparison between two fields | The Meetup form's "Sponsors hold every seat" `Callout` (`Status::Warning`) | The organiser sees at once when the sponsors' seats leave none for public registration. | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `hidden_when`, `prohibited_if(Meetup::online, true)` | Meetup `venue_id` | An online meetup takes place at no venue. | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `required_when`, `disabled_when`, `prohibited_unless(Meetup::paid, true)` | Meetup `price` | Only a paid entry has a price. | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `after_state_updated`, `FormState::get`, `FormState::set` | Meetup `venue_id`, which fills `capacity` with the venue's | A meetup fills the room it is in, and the organiser can still lower the capacity for a smaller event. | [Fields](../../crates/halogen/docs/fields.md#live-fields) |
| `unique_where`, `validation_message(RuleKind::Unique, ..)` | Category `name`, unique among the top-level categories | Two subsections such as News › Releases and Events › Releases may share a name. | [Fields](../../crates/halogen/docs/fields.md#validation) |
| `derive_from(.., Derive::Slug)` | Category `slug` | | [Fields](../../crates/halogen/docs/fields.md#derived-and-transformed-values) |
| `derive_from(.., Derive::Copy)` | Post `seo_title`, from `title` | Search engines get the headline until someone writes a title for them. | [Fields](../../crates/halogen/docs/fields.md#derived-and-transformed-values) |
| `derive_from(.., Derive::Lowercase)` | Tag `handle`, from `name` | | [Fields](../../crates/halogen/docs/fields.md#derived-and-transformed-values) |
| `trim`, on by default for text, before validation | Post `title`, Subscriber `email` | A pasted headline or address loses its stray spaces, and a title of spaces alone is no title. | [Fields](../../crates/halogen/docs/fields.md#trimming-and-stripping) |
| `dehydrate_state` | Subscriber `email`, lowercased | | [Fields](../../crates/halogen/docs/fields.md#derived-and-transformed-values) |
| `Section`, `description`, `collapsible` | The post's "Publishing" | | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Section::collapsed` | The post's "Search engines" (`seo_title`, `canonical_url`) | Writers seldom open it. | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Section::footer_actions([SaveSectionAction])` | The Staff form's "Password" section, in its Security tab | A changed password saves on its own, and the profile's other changes wait. | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Grid`, `Breakpoints` | Post `stage` and `tags`, in two columns from `md` | | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Tabs`, `Tab::icon`, `vertical` | The Staff form: Profile, Security, Beats | A person's settings read best as a list down the side. | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| A tab's accessible name with its error count | The Staff form's tabs after a failed save, such as "Profile, 1 error" | An admin correcting a profile with a screen reader hears which tab holds the errors. | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Wizard`, `Step::description`, `Step::icon` | The Issue form: Compose, Sections, Schedule | A campaign comes together step by step, and Precognition validates each step. | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Fieldset`, `columns` | The venue's "Address" | | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Fieldset::without_border` | The meetup's "Discovery" (`topics`, `keywords`) | | [Fields](../../crates/halogen/docs/fields.md#layouts) |
| `Group`, `columns`, `visible_when` | The meetup's times, in two columns; its online group | | [Fields](../../crates/halogen/docs/fields.md#conditions) |
| `Callout`, `status`, `description` | The meetup's online group (`Status::Info`, "Online meetups are recorded"); the Issue's Schedule step (`Status::Warning`, sent on Hanoi time) | | [Fields](../../crates/halogen/docs/fields.md#layouts) |

### Tables

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `TextColumn::sortable`, `searchable`, `toggleable` | Every list | | [Columns](../../crates/halogen/docs/columns.md#options-of-every-column) |
| `description(Post::excerpt)` | Post `title` | The teaser sits under the headline. | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `badge`, `labels(Stage::options())`, `colors` | Post `stage`; Comment `status`; Subscriber `status` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `relationship`, sortable and searchable | The post's author; the meetup's venue with `icon(Icon::MapPin)` | | [Columns](../../crates/halogen/docs/columns.md#relationship-columns) |
| `count` | A post's comments; a category's posts; a tag's posts | | [Columns](../../crates/halogen/docs/columns.md#relationship-columns) |
| `IconColumn::exists` | Meetup `agenda_items` ("Agenda"), a check or a cross | Organisers spot at a glance the meetups that still lack a programme. | [Columns](../../crates/halogen/docs/columns.md#relationship-columns) |
| `sum`, `visible_when(PostPolicy::view_fee)`, `header_tooltip`, which a tap opens | Staff: the fees over `posts` | Pay is for admins' eyes only, and the tip says what the sum covers on an admin's phone too. | [Columns](../../crates/halogen/docs/columns.md#relationship-columns) |
| `avg` | Staff: the average reading time over `posts` | | [Columns](../../crates/halogen/docs/columns.md#relationship-columns) |
| `money("VND")` | Post `fee`; Meetup `price` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `numeric`, `suffix`, `visible_from(Breakpoint::Md)`, `toggleable_hidden_by_default` | Post `reading_time` | | [Columns](../../crates/halogen/docs/columns.md#options-of-every-column) |
| `date_time`, `date`, `since`, `time` | Post `published_at`; Post `expires_on`; Comment `created_at`; Meetup `ends_at` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `list`, `limit_list(2)` | Meetup `languages` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `limit` | Issue `subject` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `line_clamp(2)`, `tooltip` | Comment `body` | A moderator reads the opening lines, and the tooltip, shown on hover or on focus of the text, says where to read the rest. | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `copyable`, `prefix("#")` | Tag `handle` | Editors paste hashtags into their social posts. | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `placeholder` | The post's category ("Uncategorized"); Meetup `capacity` ("Unlimited") | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `default` | Post `fee`, `default(0)` | A staff writer's post carries no fee and reads ₫0. | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `color` | Meetup `kind` | | [Columns](../../crates/halogen/docs/columns.md#text-columns) |
| `width`, `alignment` | Comment `status` (`width("8rem")`); Post `published` (`Alignment::Center`) | | [Columns](../../crates/halogen/docs/columns.md#options-of-every-column) |
| `TextColumn::computed`, `sortable_by` | The subscriber's name, `sortable_by([Subscriber::first_name, Subscriber::email])` | The list pages by cursor, so the name sorts on columns that every reader fills in, never on the last name that some leave out. | [Columns](../../crates/halogen/docs/columns.md#sorting) |
| `IconColumn::boolean` | Post `published` | | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `true_icon`, `false_icon`, `true_color`, `false_color` | Meetup `online` (`Icon::Video`, `Icon::MapPin`) | | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `IconColumn::icons`, `colors` | Meetup `kind` | | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `ImageColumn::alt`, `disk`, `size` | Post `cover` | | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `circular`, `decorative`, `default_url` | Staff `avatar` | The name beside the portrait already says who it is. | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `stacked`, `limit(3)`, `visibility` | Venue `photos` | | [Columns](../../crates/halogen/docs/columns.md#icon-and-image-columns) |
| `CustomColumn` (`LocationColumn`) | Venue `location` | The coordinates, linked to the map. | [Plugins](../../crates/halogen/docs/plugins.md#custom-fields-columns-and-entries) |
| `TernaryFilter`, `true_label`, `false_label`, `placeholder` | Post `published`; Post `cover` ("With a cover") | | [Filters](../../crates/halogen/docs/filters.md#ternary-filters) |
| `TernaryFilter::default(true)` | Subscriber `confirmed_at` | Support deals with confirmed readers. | [Filters](../../crates/halogen/docs/filters.md#ternary-filters) |
| `SelectFilter::multiple`, `placeholder` | Post `stage` | | [Filters](../../crates/halogen/docs/filters.md#select-filters) |
| `SelectFilter::relationship`, `preload`, `has_empty_option`, `empty_option_label` | The post's category ("Uncategorized") | | [Filters](../../crates/halogen/docs/filters.md#select-filters) |
| `SelectFilter::relationship` over more related records than the page carries (50), which it searches | The post's author | The masthead is longer than a list: beyond 50 staff the filter searches them on the server, and fetches the chosen writers' names in one query. | [Filters](../../crates/halogen/docs/filters.md#select-filters) |
| `SelectFilter::relationship`, `searchable`, a trigger named by its label and value | The comment's post, "Post: All" | The filter searches the posts on the server, so the queue's page loads none of them, and a screen reader names the trigger with the words on it. | [Filters](../../crates/halogen/docs/filters.md#select-filters) |
| `SelectFilter::default` | Subscriber `status`, `Subscribed` | | [Filters](../../crates/halogen/docs/filters.md#select-filters) |
| `DateFilter` | Comment `created_at`; Subscriber `created_at` | | [Filters](../../crates/halogen/docs/filters.md#date-filters) |
| `QueryFilter::toggle`, `default` | Posts `mine`; Meetups `upcoming`, on by default | | [Filters](../../crates/halogen/docs/filters.md#query-filters) |
| `filters_layout(FiltersLayout::AboveContent)` | Posts | | [Filters](../../crates/halogen/docs/filters.md#layout) |
| `filters_layout(FiltersLayout::Dropdown)` | Subscribers | | [Filters](../../crates/halogen/docs/filters.md#layout) |
| `tabs`, `Tab::icon`, `filter`, `badge_count` | Comments: Pending, Approved, Spam | They make the list a moderation queue. Each badge costs one count and lists no comment. | [Columns](../../crates/halogen/docs/columns.md#tabs) |
| `default_sort` | Comments, newest first; Meetups by `starts_at` | | [Columns](../../crates/halogen/docs/columns.md#sorting) |
| `empty_state_heading`, `empty_state_description`, `empty_state_icon` | Comments | What a cleared queue says. | [Columns](../../crates/halogen/docs/columns.md#empty-states-and-polling) |
| `poll` | Comments, every 30 s | New comments come in while moderators work. | [Columns](../../crates/halogen/docs/columns.md#empty-states-and-polling) |
| `Table::searchable([Post::id, Post::slug])` | Posts | Editors find a post by its ID or by its URL. | [Columns](../../crates/halogen/docs/columns.md#search) |
| `split_search_terms(false)` | Comments | Moderators paste in a spam phrase word for word. | [Columns](../../crates/halogen/docs/columns.md#search) |
| The table's result summary, announced once after each search | The Posts search | A screen reader tells an editor how many posts the search found. | [Columns](../../crates/halogen/docs/columns.md#search) |
| A search that ignores case and accents (D41), with Postgres's `unaccent` from `0001_01_01_000018_create_unaccent_extension` | Posts by title and author; Subscribers by name | Staff type Vietnamese titles and names with or without accents: "pho" finds "Phở", and "huong tran" finds Trần Hương. Until U23, SQLite folds only ASCII case. | [Columns](../../crates/halogen/docs/columns.md#search) |
| `without_search_folding`, `sort_collation(Collation::Binary)` | Redirects: Old link and Leads to | Paths differ by case and accents, so the links are searched and sorted exactly as written, and the columns are `utf8mb4_bin` on MySQL and MariaDB. | [Columns](../../crates/halogen/docs/columns.md#search) |
| NULLs last in both directions, and text sorted with upper and lower case together, on every engine (D41) | Posts by Published at and by Title | A draft has no publication date and comes after the published posts in both directions, and titles sort the same way on SQLite. | [Columns](../../crates/halogen/docs/columns.md#sorting) |
| `sort_nulls(Nulls::First)` | Issues by Sends | Unscheduled issues lead in both directions. | [Columns](../../crates/halogen/docs/columns.md#sorting) |
| Number pages, the default | Posts, Comments and the other lists | Tabs count by number. | [Columns](../../crates/halogen/docs/columns.md#pagination) |
| `cursor_paginate`, and the boot's refusal of a nullable column in its sort | Subscribers; the Reviews relation manager | A large list skips the count, and a cursor couldn't page past a reader with no last name. | [Columns](../../crates/halogen/docs/columns.md#pagination) |
| `select_current_page_only` | Subscribers | A cursor page has no total to select across. | [Columns](../../crates/halogen/docs/columns.md#pagination) |
| `simple_paginate` | The Staff → Posts relation manager | The staff list counts the posts already. | [Columns](../../crates/halogen/docs/columns.md#pagination) |
| `paginated`, `default_pagination_page_option` | Subscribers, `paginated([25, 50, 100])`, 50 | The audience's lists run long. | [Columns](../../crates/halogen/docs/columns.md#pagination) |
| Rows prefetched on mousedown, and the chosen row marked while its page loads | Posts and every linked list | Opening a post from a long page fetches only the row that the editor presses. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| One link per row, in the record's title column, which a click anywhere else on the row follows | Posts, whose rows link from the headline rather than the ID; every linked list | An editor with a screen reader goes through the posts by their headlines, and a mouse still opens a post from any cell. | [Columns](../../crates/halogen/docs/columns.md#opening-a-record) |
| `without_record_url` | Comments | Moderators work in the row's actions, not on a record page. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| The New button's instant visit, with the empty form painted before the response | Posts: New post | The writer types the headline at once. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| `without_create_another` | Issues | Issues take their numbers one at a time. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| Rows as one tab stop: ↑, ↓, Home and End move along them, Enter opens one, Space and `x` select it, and a row's open menu keeps its own keys | The comments queue, and every list | Moderators go through the queue from the keyboard, select a wave of spam, and approve with `A`. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| `max_selectable_records(500)` | Comments | Bulk moderation stops at a cap. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| The selection bar over the table, at the bottom of the screen on a phone or a touch screen, with up to three bulk actions as buttons and the rest under "More actions" | The comments queue: Approve, Mark as spam and Delete | A moderator clears a spam wave from a phone, and ticking a comment never shifts the ones they are reading. | [Actions](../../crates/halogen/docs/actions.md#the-selection-bar) |
| `Table::selectable()` | Posts | "Copy category to selected" works on the selected posts, published ones included, which no bulk action would select. | [Columns](../../crates/halogen/docs/columns.md#rows-and-selection) |
| Row actions in stable slots: one inline, the rest in a trailing menu, and no destructive link on a row | Every list: Publish on a post's row, with its menu; Approve and Mark as spam on a comment's | Every row's action sits where it did on the row above, and no stray click starts a delete. | [Actions](../../crates/halogen/docs/actions.md#in-a-tables-rows) |
| The viewer's layout: columns shown, hidden, pinned, moved and sized, and the rows' density, applied together with Apply and returned to the resource's with Reset, kept per user, panel and resource | Posts | The posts list is the panel's widest: editors pin the title so it stays in view as they scroll sideways, and hide the columns they never read. | [Columns](../../crates/halogen/docs/columns.md#the-viewers-layout) |
| `column_manager_layout(ColumnManagerLayout::Modal)`, `column_manager_columns(2)` | Posts | So many columns are easier to scan in two columns of a modal than down one long dropdown. | [Columns](../../crates/halogen/docs/columns.md#the-viewers-layout) |
| The column manager left out when no column can be toggled | Categories | A section's name, slug and post count always show, so its list has no Columns button. | [Columns](../../crates/halogen/docs/columns.md#the-viewers-layout) |
| `density(TableDensity::Comfortable)` | Comments | Moderators read two lines of each comment and tap its row on a phone, so the queue opens with room to spare, and each moderator can still switch to compact rows. | [Columns](../../crates/halogen/docs/columns.md#the-viewers-layout) |
| The list's query kept per user, and every `halogen:` key of the browser forgotten at logout | Posts, whose sidebar link returns to the last search | On a shared newsroom computer, the next editor sees none of the previous one's searches or layouts. | [Columns](../../crates/halogen/docs/columns.md#introduction) |
| `without_query_persistence()` | Subscribers | Staff search the mailing list by readers' email addresses, which the browser forgets as soon as they leave the list. | [Columns](../../crates/halogen/docs/columns.md#introduction) |
| `fn export`, `ExportAction`, a streamed CSV with the default row cap (50,000) and timeout, read in the list's order by keyset | Posts | Editors plan the week in a spreadsheet and send syndication partners the list as its search, filters and sort leave it, with no worker involved; drafts, and posts of the same day that sort alike, each appear once. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |
| `ExportColumn::new(Post::canonical_url)`, `label` | Posts: "Original URL" | Partners need the original of each syndicated post, a column the list doesn't show. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |
| A queued export over `queue::batch` above the row cap, with the download notification for its initiator alone | Posts, above 50,000 rows | A partner's audit of the whole archive is too large to stream in one request. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |
| `ExportAction::format(ExportFormat::Xlsx)`, always queued | Subscribers | The newsletter's mailing service and the sponsors' reports want a workbook. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |
| `fn import`, `ImportAction`, `ImportColumn::new`, `label`, `required_mapping`, `ImportColumn::relationship`, `resolve_record`, the failed rows' CSV | Posts: the title, "Original URL", the excerpt and the Category by name, resolved by `canonical_url` | Partners' feeds are syndicated, and importing the same feed again updates its posts instead of filing them twice. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |
| `resolve_record` as an upsert, `fill_on_create`, the default `max_rows` (10,000) and `chunk_size` (100) | Subscribers: the email, names, editions and language, resolved by email, with `source = import` | Sign-up sheets from the meetups and partner newsletters' lists come in, and a reader already on the list is updated by their address. | [Resources](../../crates/halogen/docs/resources.md#exports-and-imports) |

### Indexes (`database/migrations`)

The lists sort, filter and count in the database, and each place below has the index that this takes. Every foreign key has an index, which MySQL and MariaDB create along with the constraint while PostgreSQL and SQLite don't, and so does every column that a list sorts or filters on, apart from text that a search matches anywhere inside a value. Each index is named `{table}_{columns}_index`.

| Index | Place | Why there |
|---|---|---|
| `posts`: `user_id, published`; `reviewer_id`; `category_id`; `subcategory_id` | A writer's posts and drafts, a reviewer's posts, the Category filter and the sections' counts | A post's keys, read by the Staff managers, the doughnut chart and the posts of a deleted section. |
| `posts`: `title`, `stage`, `cover`, `published_at`, `created_at`, `published, published_at`; `slug` | The posts list's sorts and filters, the Calendar, the weekly chart and the writers' fees; `after_save`'s check of the slug | Each page of the list and of the dashboard reads them. |
| `post_tag`: `tag_id`; `category_user`: `user_id`; `categories`: `parent_id`, `name` | A tag's posts, a staff member's beats, a section's subsections, and the sort of the Categories list | They cover the other side of each pivot's unique index, and the taxonomy's lists. |
| `comments`: `post_id`; `status, created_at`; `created_at` | The posts list's comment counts and a post's delete; the queue's tabs, and the Received filter and sort | The posts list counts the comments of each page, and moderators work the queue all day. |
| `meetups`: `venue_id`, `title`, `starts_at`; `agenda_items`: `meetup_id, position`; `venues`: `name`, `city`, `capacity` | A venue's meetups, and the Meetups list's sorts and Upcoming filter; a meetup's programme in order; the Venues list's sorts | The lists and managers of the events desk. |
| `subscribers`: `status, created_at`, `created_at`, `first_name`, `last_name`, `confirmed_at`; `issues`: `send_at`, `sent_at` | The subscribers' Status filter with its default sort, and the other sorts and filters of a long list; the Issues list's sorts | The lists of the audience desk. |
| `users`: `name`, `email_verified_at`; `redirects`: `post_id`, `created_at`; `notifications`: `user_id, created_at, id`, `user_id, read_at` | The Staff list's sort and Verified filter; a post's old links and the Redirects list's sort; the bell's pages and unread count | The administration's lists, and the bell in the shell. |

### Entries (View pages)

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `Infolist::columns` | The venue, in two columns | | [Entries](../../crates/halogen/docs/entries.md#the-infolist) |
| `TextEntry::relationship` with `badge`, `prefix("#")`, `limit_list(5)`, `placeholder`, through the related resources' scopes and policies | The post's author, and its tags by `handle` | A moderator, who has no staff list, sees the tags and not the author. | [Entries](../../crates/halogen/docs/entries.md#relationships-and-lists) |
| `limit` | Post `seo_title`, `limit(60)` | As much as search engines show. | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `badge`, `labels`, `colors` | Post `stage`; Subscriber `status` | | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `url`, `open_url_in_new_tab`, `copyable` | Post `canonical_url` | | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `line_clamp` | Post `excerpt` | | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `date_time`, `date`, `since`, `numeric`, `suffix`, `tooltip` | The post's Publishing and Activity sections | | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `list`, `bulleted` | Subscriber `interests` | | [Entries](../../crates/halogen/docs/entries.md#text-entries) |
| `inline_label`, `alignment`, `icon` | Venue `address` and `capacity`; Subscriber `email` (`Icon::Mail`) | | [Entries](../../crates/halogen/docs/entries.md#options-of-every-entry) |
| `Section::lazy`, `collapsible` | The post's Activity | Its comments load only once the section shows. | [Entries](../../crates/halogen/docs/entries.md#sections-and-lazy-loading) |
| `RepeatableEntry::relationship`, `hidden_label` | The post's comments | | [Entries](../../crates/halogen/docs/entries.md#relationships-and-lists) |
| `RepeatableEntry::grid` | The venue's meetups, in two columns, with `money` and `time` | | [Entries](../../crates/halogen/docs/entries.md#relationships-and-lists) |
| `IconEntry::boolean` | Post `published` | | [Entries](../../crates/halogen/docs/entries.md#icons-images-and-maps) |
| `IconEntry::icons`, `colors` | Post `visibility` (`Visibility::icons()`: `Icon::Globe`, `Icon::Users`, `Icon::Lock`) | | [Entries](../../crates/halogen/docs/entries.md#icons-images-and-maps) |
| `ImageEntry::alt`, `disk`, `placeholder` | Post `cover` | | [Entries](../../crates/halogen/docs/entries.md#icons-images-and-maps) |
| `ImageEntry::stacked`, `limit`, `size` | Venue `photos` | | [Entries](../../crates/halogen/docs/entries.md#icons-images-and-maps) |
| `KeyValueEntry`, `key_label`, `value_label` | Venue `details` | | [Entries](../../crates/halogen/docs/entries.md#available-entries) |
| `CustomEntry` (`LocationEntry`) | Venue `location` | A static map of the place. | [Plugins](../../crates/halogen/docs/plugins.md#custom-fields-columns-and-entries) |

### Actions

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `Action` with an `Input` and a modal `schema`, `requires_confirmation`, `visible`, `Notification::body` | `Publish` on posts | An editor publishes at once or at a chosen time. | [Actions](../../crates/halogen/docs/actions.md#record-actions) |
| `modal_heading`, `modal_description`, `modal_submit_action_label`, `modal_icon`, `modal_width`, `rate_limit`, a halt by `abort_with` | `ChangeAuthor` on posts | An editor passes a post to another writer, five times a minute at most; passing it to the writer who already has it halts with a danger toast. | [Actions](../../crates/halogen/docs/actions.md#shaping-the-modal) |
| `fill`, served as the page's `actionModal` prop under the run's authorization, with its relationship select's label | `ChangeAuthor` on posts | The modal shows who writes the post before the editor passes it on. | [Actions](../../crates/halogen/docs/actions.md#opening-on-the-record) |
| `content`, `modal_heading_with`, `modal_icon_color` | `Approve` on comments | Before a comment goes live on the website, the moderator reads all of it, which the queue's row cuts short. | [Actions](../../crates/halogen/docs/actions.md#opening-on-the-record) |
| `modal_description_with` | `Publish` on posts | The modal names the post about to go live. | [Actions](../../crates/halogen/docs/actions.md#opening-on-the-record) |
| An action's `steps`, a wizard over Precognition on the action's endpoint | "Schedule a meetup" (`ScheduleMeetup`) in the venue View's `view_header_actions`: the event, then its time, after which the new meetup's edit page opens | An organiser reading up on a venue plans the next night there, and each step is checked before the next one opens. | [Actions](../../crates/halogen/docs/actions.md#steps) |
| `extra_footer_action`, `FooterAction`, a stacked modal and Precognition on the action's endpoint | `Publish`'s "Schedule instead" (`SchedulePost`) on posts | An editor who decides to put the post on the calendar rather than publish it carries on from the same modal, with the time already entered. | [Actions](../../crates/halogen/docs/actions.md#footer-actions) |
| Unsaved-changes alerts on a modal | `ChangeAuthor` on posts, under the panel's `unsaved_changes_alerts()` | Closing the modal by mistake after picking an author asks before the choice is lost. | [Actions](../../crates/halogen/docs/actions.md#modals-and-input) |
| `slide_over`, `without_closing_by_clicking_away`, a `Repeater` input | `AddSpeakers` on meetups | A long list of speakers would be costly to type again after a stray click. | [Actions](../../crates/halogen/docs/actions.md#shaping-the-modal) |
| A modal that holds the focus and makes the page behind it inert, and a dialog that becomes a bottom sheet below `sm`, sized in `dvh` | `Publish`, `ChangeAuthor` and the delete confirmation on posts; `InviteStaff`'s slide-over on Settings | Editors publish and reassign posts from their phones, and the keyboard never slips out of an open modal into the list behind it. | [Actions](../../crates/halogen/docs/actions.md#modals-and-input) |
| A modal's heading that names the record, a button that names the action, a solid red button for a danger action with the focus on the heading, and the focus on the button of a modal with nothing to fill | The delete confirmation on posts ("Delete post"), `Publish` ("Publish “…”"), and `Approve` on comments, which a moderator confirms with Enter | Every modal says what it affects and what its button does, and Enter can't delete anything the editor hasn't read about. | [Actions](../../crates/halogen/docs/actions.md#shaping-the-modal) |
| `icon_button`, `color`, `tooltip` | `Approve` (`Color::Success`) and `MarkAsSpam` (`Color::Warning`) on comments | The queue's actions fit in a narrow row. Spam is one click away, and its warning color sets it apart from a deletion, which a moderator can't undo. | [Actions](../../crates/halogen/docs/actions.md#triggers) |
| `color` on a row's link | `Publish` (`Color::Success`) on posts | Going live is the next step an editor looks for on each row. | [Actions](../../crates/halogen/docs/actions.md#triggers) |
| `button`, `disabled` | `SendTestIssue` on issues, disabled while the issue has no section | | [Actions](../../crates/halogen/docs/actions.md#triggers) |
| `requires_confirmation` without input | `PurgeCache` on Settings, and `RegenerateApiToken` beside the staff's API token | A website that runs slower for a while, and a token that stops working once the form is saved, both deserve a confirmation. | [Actions](../../crates/halogen/docs/actions.md#triggers) |
| `label_with`, `icon_with`, `color_with` | `Feature` on posts: "Feature" with `Icon::Pin`, or "Unfeature" with `Icon::PinOff` in gray | One action pins a published post to the top of the home page or takes it down again. | [Actions](../../crates/halogen/docs/actions.md#on-each-record) |
| `authorization_tooltip`, the reason of a disabled action shown on hover, focus and tap and linked by `aria-describedby` | `MarkAsSpam` | A viewer learns why the action is disabled, on a phone too. | [Actions](../../crates/halogen/docs/actions.md#when-the-policy-denies) |
| `authorization_notification`, `authorization_message` | `Feature` on posts, for writers, whose policy says `false` | Writers find Feature on their published posts, and its toast tells them that featuring is up to an editor. | [Actions](../../crates/halogen/docs/actions.md#when-the-policy-denies) |
| `rate_limit_with(Limit::per_hour(5))`, `rate_limited_notification` | `SendTestEmail` beside the contact address on Settings | The mail provider never takes the magazine for a spammer, and the warning says when the next test may go. | [Actions](../../crates/halogen/docs/actions.md#rate-limits) |
| `key_bindings` with `KeyBinding` and `Key`, written in UI SDK's syntax and run on the row that has the focus; the boot's refusal of two actions of one page on one binding, and of `,`, `.` or `/` with Alt and `,` or `.` with Shift, which the browser can't match until vercel-labs/ui#1974 is fixed | `Publish` on posts (`alt+shift+p`), `Approve` on comments (`a`); the refusals in `tests/panel/boot_check.rs`, on resources of that test | Editors publish from the list without reaching for the mouse, and moderators clear the queue one key per comment. | [Actions](../../crates/halogen/docs/actions.md#key-bindings) |
| An action's address, `action_url`, opened after the page authorizes it | The reviewer's notification: "Review now" opens `Publish` on the post | A reviewer goes from the notification to the decision in one click, and a user who may not publish is refused instead of shown a modal. | [Actions](../../crates/halogen/docs/actions.md#linking-to-an-action) |
| `ActionGroup`, `EditAction`, `DeleteAction` | The rows of Posts and Meetups | | [Actions](../../crates/halogen/docs/actions.md#built-in-actions) |
| A group's section, `ActionGroup::group` with a `label` | The post rows' menu: "Editorial", with `Feature`, `ChangeAuthor` and `CopyCategoryToSelected`, apart from Open original, Edit and Delete | An editor's decisions about a post stay apart from its links and its deletion. | [Actions](../../crates/halogen/docs/actions.md#groups) |
| `button_group()`, an icon button outlined in its color | Comments: `Approve` and `MarkAsSpam` joined | Each comment calls for one decision, show it or hide it, and the pair reads as one control. | [Actions](../../crates/halogen/docs/actions.md#groups) |
| `ViewAction` with `in_modal` | Categories | There is little to see about a category. | [Actions](../../crates/halogen/docs/actions.md#built-in-actions) |
| `UrlAction`, `open_url_in_new_tab` | `open_original` on posts | It leads to where a syndicated post first ran. | [Actions](../../crates/halogen/docs/actions.md#url-actions) |
| `edit_header_actions`, `view_header_actions`, with the built-in `ViewAction`, `DeleteAction` and `EditAction` beside a resource's own | The post's edit page: `Publish`, `ChangeAuthor`, `open_original`, View and Delete; its View page: the same three, "Add comment" and Edit | An editor reads a post through, then publishes it, passes it on or opens a syndicated post's original, all without going back to the list. | [Actions](../../crates/halogen/docs/actions.md#listing-a-resources-actions) |
| A `UrlAction` to `create_url_with` | "Add comment" (`add_comment`) on the post's View page, which opens the comment form with the post chosen (`?fill[post_id]=..`) | A moderator replies to a reader from the post they are reading. | [Resources](../../crates/halogen/docs/resources.md#linking-to-a-resources-pages) |
| `view_header_actions` with a confirmed `Action` that queues mail, `modal_description_with`, `visible`, `disabled` | `SendIssue` ("Send") on the issue's View page, beside `SendTestIssue`: an editor sends it to every subscribed reader, once | The editor reads the issue on its View page before it goes out, and a sent issue can't go out again. P39 queues the send over the subscribers. | [Actions](../../crates/halogen/docs/actions.md#listing-a-resources-actions) |
| `ResourceAction` (`authorize`, `handle`) on no record, `index_header_actions`, `requires_confirmation`; a `#[derive(Section)]` config section and the HTTP client, faked in its test | `SyncPartnerFeed` ("Sync partner feed") in the Posts list's header, for editors: `PARTNER_FEED_URL`'s JSON feed, whose articles update the post with the same original URL or file a draft | Between their CSV exports, syndication partners publish a feed, and an editor pulls it in with one click instead of a file. | [Actions](../../crates/halogen/docs/actions.md#resource-actions) |
| The built-in import and export placed as actions, `add_import`, `add_export`; a toolbar that mixes a resource action with bulk actions, which wait, disabled with a hint, until rows are selected | Posts: the import in the list's header beside "Sync partner feed", and the export in the table's toolbar beside `PublishSelected` and the bulk delete | The export writes the list as its search, filters and sort leave it, so it belongs with the table; the import files posts, so it belongs with "New post". | [Actions](../../crates/halogen/docs/actions.md#resource-actions) |
| `BulkAction`, `deselect_records_after_completion`, `rate_limit`, `Skip` with its reason grouped in the toast | `PublishSelected` on posts, which skips the posts that their review hasn't made ready: "1 skipped: not ready." | An editor publishes everything that is ready in one go, and the toast counts the posts still waiting on review. | [Actions](../../crates/halogen/docs/actions.md#skipped-and-failed-records) |
| `BulkActionGroup`, `DeleteBulkAction` | Comments: `ApproveSelected`, `MarkSelectedAsSpam` and delete; Staff: delete | | [Actions](../../crates/halogen/docs/actions.md#bulk-actions) |
| `UnsubscribeSelected` (a `BulkAction` with `requires_confirmation`) | Subscribers | | [Actions](../../crates/halogen/docs/actions.md#bulk-actions) |
| `BulkAction` with a `Repeater` input, `atomic`, `Fail`, `failure_notification_title` | `AddSpeakersToSelected`, which fails on a meetup whose lineup the speakers would take past eight | A touring speaker visits several meetups and the tour is announced whole, so one full lineup leaves every meetup untouched. | [Actions](../../crates/halogen/docs/actions.md#all-or-nothing) |
| `BulkCollectionAction`, `add_collection`, an `ActionResult` of its own | "Email the selected subscribers" (`EmailSelectedSubscribers`) on Subscribers | The community team writes to a selection of readers in one email that copies them blind, instead of one email each. | [Actions](../../crates/halogen/docs/actions.md#collection-actions) |
| `access_selected_records` with the posts' typed keys | `CopyCategoryToSelected` ("Copy category to selected") on posts, which writes only the selected posts within the list's scope that the user may edit | The desk moves a series to another section by selecting its posts and copying the category of one of them. | [Actions](../../crates/halogen/docs/actions.md#actions-that-read-the-selection) |
| `downloads`, `ActionResult::download` with `Download::try_stream`, the one-time signed link | "Download fee statement" (`DownloadFeeStatement`) on Staff, for admins | An admin sends a freelancer a statement of what the magazine owes them, a CSV whose rows stream from the posts. | [Actions](../../crates/halogen/docs/actions.md#downloads) |
| `ReplicateAction`, `excluded_attributes`, `mutate_record_data_using` | "Duplicate as next month's meetup" on Meetups | A monthly meetup starts as a copy of the last one, moved a month on and without its slides. | [Actions](../../crates/halogen/docs/actions.md#copying-a-record) |
| `ActionResult::success`, `notify`, `none`; `Notification`, `Status` | `Publish`'s `ActionResult::success(..)` and every other action's toast, the profile's "Profile saved.", the Redirects check's success or info through `notify`, "Locate on map"'s warning when OpenStreetMap finds nothing, and the Settings page's `none()`, which shows "Saved." | | [Actions](../../crates/halogen/docs/actions.md#results-and-notifications) |
| `PageAction` without input | `PurgeCache` on Settings | Readers get fresh pages. | [Actions](../../crates/halogen/docs/actions.md#page-actions) |
| `PageAction` with a `Repeater` input, denied by role | `InviteStaff` on Settings, for admins only | Each invitee's account starts with a password nobody knows, which they set through the panel's password reset. | [Actions](../../crates/halogen/docs/actions.md#page-actions) |
| `FormAction`, `suffix_action`, `ClientAction::copy` with `suffix_client_action`, and the page's `formActions` prop | The Staff `api_token` on the Security tab, for admins only: `RegenerateApiToken` and Copy (`src/admin/actions/regenerate_api_token.rs`) | An admin rotates the token of a writer who is leaving, and hands one to a writer who is joining. The form shows the regenerated token at once, ready to copy, and the save writes it. | [Actions](../../crates/halogen/docs/actions.md#form-actions) |
| `Actions` among a form's components, a form action that calls a service through `laravel::http::client`, `authorize` on the record or none | "Locate on map" (`LocateOnMap`) under the venue's Address fieldset | OpenStreetMap drops a pin for the address on the map below, and the organiser moves it by hand if needed. | [Actions](../../crates/halogen/docs/actions.md#form-actions) |
| `hint_action` on a schema page's form | "Send a test email" (`SendTestEmail`) beside Settings `contact_email`, for editors | An editor makes sure the magazine's mail goes out from an address before saving it. | [Actions](../../crates/halogen/docs/actions.md#form-actions) |
| `hint_client_action`, `ClientAction::set` | "Generate from name" on Category `slug` | A renamed section gets a slug from its name again, after an edit to the slug stopped it following the name. | [Actions](../../crates/halogen/docs/actions.md#client-actions) |

### Relation managers

| Feature | Place | Why there | Docs |
|---|---|---|---|
| A has-many manager, the default `CreateAction`, `EditAction` and `DeleteAction`, `icon` | Staff → Posts | A writer's body of work; a post created here is theirs. | [Resources](../../crates/halogen/docs/resources.md#relation-managers) |
| `foreign_key`, `label`, `AssociateAction`, `DissociateAction` | Staff → Reviews (`reviewed_posts`) | An editor hands out reviews and takes them back. | [Resources](../../crates/halogen/docs/resources.md#relation-managers) |
| A belongs-to-many manager, `CreateAction`, `AttachAction`, `EditAction`, `DetachAction` | Post → Tags | | [Resources](../../crates/halogen/docs/resources.md#relation-managers) |
| `RelationManager::eager` | Venue → Meetups | A venue's page is mostly about the meetups held there. | [Resources](../../crates/halogen/docs/resources.md#relation-managers) |
| Read-only managers on the View page | Staff, Venues | | [Resources](../../crates/halogen/docs/resources.md#relation-managers) |

### Pages, extensions and events

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `#[halogen::page]`: `components`, `mount`, `submit`, `header_actions`, `policy`, `navigation_group` | `SettingsPage` (the `Setting` row) | The publication's settings are a singular resource. | [Panel](../../crates/halogen/docs/panel.md#schema-pages) |
| `CustomPage`, typed `Props` exported with ts-rs | `CalendarPage` ("Calendar"): a month grid, Monday first, of `CalendarDay`s whose `CalendarEvent`s carry a `CalendarEventKind` and a link to the page the reader may open (a post's View page, a contributor's own edit page, a meetup's edit page for its organisers) | The month's published posts, within the Posts resource's scope, and its meetups call for a calendar, which no schema page draws. Its days are the reader's, in the zone from `halogen::i18n::timezone()`. | [Plugins](../../crates/halogen/docs/plugins.md#custom-pages) |
| A custom page's `navigation_badge`, `Badge::tooltip` | The Calendar: the meetups of the next seven days, "Meetups this week" | Organisers and writers plan around the week's meetups. | [Panel](../../crates/halogen/docs/panel.md#navigation) |
| `AssetModule::new::<React>`, and `@halogenhq/core/registry`'s `registerHalogenComponent` and `registerHalogenPage` with loaders and `registerHalogenIcon` with an icon node | `public/build/halogen-extensions.js` | The module registers `MapPicker`, `LocationColumn`, `LocationEntry`, the dashboard's `NextMeetup` and the `Calendar` page, each loaded the first time a page shows it, and the logo's `forge-anvil` icon. | [Plugins](../../crates/halogen/docs/plugins.md#asset-modules) |
| The UI primitives exported from `@halogenhq/react` | The Calendar on a `Card`, with a `Badge` for each event's kind; `NextMeetup`'s `Badge` for how it meets | The host's components match the panel's own in both themes and in its accent, with no copy of shadcn/ui, and run on the panel's one copy of UI SDK. | [Panel](../../crates/halogen/docs/panel.md#ui-primitives) |
| `formatDate` from `@halogenhq/core` and `useTimeZone` from `@halogenhq/react` | `NextMeetup`'s start, and the Calendar's days and times | A host component writes a date as the panel's columns and entries do, in the viewer's language and the panel's time zone. | [Plugins](../../crates/halogen/docs/plugins.md#asset-modules) |
| `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan`, `BulkActionRan`, `#[listener(at_dispatch)]` | `src/listeners.rs` → `AuditEntry` | The magazine's audit log commits with each write. | [Resources](../../crates/halogen/docs/resources.md#transactions-and-write-events) |
| `halogen::events::{ACTOR, PANEL}` in a job | `ReindexPost`, which `after_save` dispatches | The website's search index knows who saved. | [Resources](../../crates/halogen/docs/resources.md#transactions-and-write-events) |
| `HasLabel`, `HasOptions`, `#[label]`, and the `Input`, `Blocks`, `Action` and `halogen::TS` derives | The enums, `Speaker`, `IssueSection`, the actions' inputs and the custom components' props | | [Fields](../../crates/halogen/docs/fields.md#choices) |
| `HasColor`, `HasIcon`, `HasDescription`, `#[color]`, `#[icon]`, `#[description]` | The post's `Stage` and `Visibility`, the meetup's `MeetupKind`, the venue's `Amenity` | Each enum says once how its values look, and every field, badge and entry built on it follows. | [Fields](../../crates/halogen/docs/fields.md#choices) |

### Plugins

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `Plugin<User>` with `ID`, `SCHEMA` and `Config`, `Panel::plugin` | `Redirects` in `src/admin/plugins/redirects/`, added last to the panel | A post's slug follows its headline, so a better headline would break every link to the post, and the plugin keeps the old links working. | [Plugins](../../crates/halogen/docs/plugins.md#writing-a-plugin) |
| A `#[derive(Section)]` config section | `RedirectsConfig`: `REDIRECTS_POST_PATH`, `/posts/` by default | The deploy decides where the website serves a post, and the listener, the page and the notice build their links from that path. | [Plugins](../../crates/halogen/docs/plugins.md#writing-a-plugin) |
| A plugin's resource | `RedirectResource` (`Redirect`) in Administration, under `RedirectPolicy`: editors and admins manage the links, and viewers read them. The old link's `dehydrate_state` turns a pasted link into its path, as Check a link reads one | Editors add the links that no retitling produced, such as the old feed's (`/rss` → `/feed`, 308). | [Plugins](../../crates/halogen/docs/plugins.md#writing-a-plugin) |
| A plugin's page with a `PageAction` | Check a link (`CheckLinkPage`), whose `CheckLink` takes a reader's whole link and says where it leads | Support helps readers whose bookmark stopped working. | [Plugins](../../crates/halogen/docs/plugins.md#writing-a-plugin) |
| A plugin's `navigation_item` with `visible`, `url_using` and `open_url_in_new_tab` | Search Console in Administration, at the property that `REDIRECTS_SEARCH_CONSOLE_PROPERTY` sets, `visible(RedirectPolicy::create)` | It is where editors find the links that readers fail to reach. | [Plugins](../../crates/halogen/docs/plugins.md#writing-a-plugin) |
| `render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, ..)`, a `HookComponent` with typed props exported by ts-rs | The end of the sidebar's navigation, for every member of staff | It tells writers that a better headline breaks no link. Its right place is the post's edit page, where the headline changes, which P18 T18.4's hooks scoped by resource and page make possible. | [Plugins](../../crates/halogen/docs/plugins.md#render-hooks) |
| `AssetModule::embedded::<CustomElements>(..).components([..])`, the manifest that the boot checks, and `registerHalogenElement` | `src/admin/plugins/redirects/dist/redirects.js`, the plugin's own module, which it embeds and which registers `RedirectsNotice` as the `redirects-notice` element of `redirects-notice.js`, a plain ES module that imports no framework | The plugin must ship a renderer for every component it declares, or the panel won't boot. The magazines that install it draw their panels with whichever renderer they choose, so its notice is a standard custom element, which every renderer hosts, and the whole plugin runs on any of them. | [Plugins](../../crates/halogen/docs/plugins.md#asset-modules) |
| `RecordUpdated` and `RecordCreated` in a plugin, `#[listener(at_dispatch)]` | `keep_old_post_links`: a retitled post keeps its old link, earlier links lead straight to its current one, and a link is freed when it was the post's own. It and `reserve_old_links` refuse a headline whose link is another post's old link or an editor's redirect | The link commits or rolls back with the save, and no writer can take over the readers of another post's old link. | [Resources](../../crates/halogen/docs/resources.md#transactions-and-write-events) |
| `assert_plugin_conforms::<User, Redirects, React>()`, and the boot report that names the plugin | `tests/panel/plugins.rs` | `cargo test` holds the plugin to the contract, on the panel's renderer, before a deploy boots it. | [Plugins](../../crates/halogen/docs/plugins.md#what-the-boot-checks) |

### Widgets, notifications and auth pages

| Feature | Place | Why there | Docs |
|---|---|---|---|
| `StatsOverviewWidget`, `.eager()` | The dashboard: the subscribers with their 30-day trend, the pending comments, the upcoming meetups | What the editor-in-chief checks first each morning. | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| `Stat::sum(Post::fee)`, `Stat::money`, `.can_view(..)` | The dashboard's "Writer fees this month": the fees and the highest fee in VND, for admins only | Pay stays private, and a month with no fees yet shows ₫0. | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| A line `ChartWidget`, `Trend::count(..).per(Interval::Day).last(30)`, `.cache(..)` | The dashboard: the subscribers who joined each day | The count is costly and moves slowly, and its days are ranges of `created_at`, which the column's index serves. | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| A doughnut chart | The dashboard: the published posts by section | | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| `TableWidget` (`pending-comments[page]`), `filter`, `default_sort`, `.poll(..)` | The dashboard: the pending comments, newest first, in the moderation queue's table | New comments come in while moderators work. | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| Dashboard filters (a typed `Input`), `after_or_equal` | The dashboard: From and To, within which the subscribers' daily chart counts | A Category filter will join them with relationship selects among the dashboard's filters (P11 T11.5). | [Panel](../../crates/halogen/docs/panel.md#dashboard-filters) |
| `CustomWidget` | The dashboard: the next meetup, with its venue's map | It reuses the map component. | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| `header_widgets` with a bar chart | The Posts list: the posts published each week | | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| `header_widgets` with area and pie charts | The Subscribers list: the audience's growth, and the subscribers by status | | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| `footer_widgets`, aware of the record | The venue's View page: the meetups held there and the seats reserved | | [Panel](../../crates/halogen/docs/panel.md#widgets) |
| A database notification, its action URL, `mark_as_read` | The reviewer chosen for a post, the author whom `ChangeAuthor` hands a post to, and `Publish` of another writer's post, which tells its author: "Open the post" | Editors publish the contributors' posts, and the contributors need to know. | [Panel](../../crates/halogen/docs/panel.md#database-notifications) |
| A `persistent` notification with an action | `Publish`'s toast, with "View post", in UI SDK's toast region like every flashed toast | The editor opens what they just published, or dismisses the toast. | [Actions](../../crates/halogen/docs/actions.md#results-and-notifications) |
| The bell, its drawer, which loads the list each time it opens, mark as read, and the unread count | The shell, for every member of staff | A notification's link leaves the page, and the drawer opened on the next one shows the list as it stands. | [Panel](../../crates/halogen/docs/panel.md#database-notifications) |
| The drawer at full width on a phone, with long words broken | The drawer of a contributor on a 390 px phone, told of a post whose title is a long URL | Writers read their notifications on their phones, and a pasted link never pushes the drawer off the screen. | [Panel](../../crates/halogen/docs/panel.md#database-notifications) |
| A failing store, reported, whose page renders without the bell | The shell, when the notifications table is gone (`tests/panel/bell_failure.rs`) | A release that loses the bell's table still serves every page, and `halogen:doctor` names the table. | [Panel](../../crates/halogen/docs/panel.md#database-notifications) |
| `Panel::password_reset()` | The staff's login | `InviteStaff`'s invitation points to the forgot-password page; a reset link sent by the invitation itself waits on `Passwords` outside a request (P51 T51.6, U20). | [Panel](../../crates/halogen/docs/panel.md#authentication-pages) |
| `Panel::email_verification()` | The staff's login | The seeded invitee hasn't verified their email. | [Panel](../../crates/halogen/docs/panel.md#authentication-pages) |
| `Panel::profile::<ProfilePage>()` with an extended form and a password change | Staff: `bio`, `locale` | A change of email asks for the current password. The `avatar` waits on file uploads on schema pages (P30 T30.4). | [Panel](../../crates/halogen/docs/panel.md#authentication-pages) |

### Test helpers

Each `halogen::testing` helper is used by the feature tests of the area that owns its feature:

| Helpers | Area | Docs |
|---|---|---|
| `index`, `create`, `store`, `edit`, `update`, `autosave`, `show`, `*_url`, `prop`, `query`, `FormData::{set, set_relationship, version}` | `tests/posts` (with the post's quiet autosave under its version), `tests/staff`, and the CRUD of every area | [Testing](../../crates/halogen/docs/testing.md#writing-records) |
| `FormData::set` on an extra input, `store_raw`, `update_raw` | `tests/staff` (the password's confirmation) and `tests/audience` (the confirmation email); `tests/posts`, `tests/comments` and the other areas (malformed and forged payloads) | [Testing](../../crates/halogen/docs/testing.md#form-input) |
| `submit`, `reload` | `submit` in `tests/pages` (Settings) and `tests/panel` (the profile); `reload` in `tests/staff` (a relation manager's table, reloaded alone) | [Testing](../../crates/halogen/docs/testing.md#schema-pages) |
| `assert_notification` | `tests/audience` (a reader added by the team) and `tests/posts` (a live post's save) | [Testing](../../crates/halogen/docs/testing.md#notifications-and-denied-writes) |
| `search`, `sort`, `sort_relationship`, `filter`, `filter_relationship`, `options` | `tests/posts`, `tests/staff`, `tests/audience`, `tests/comments` | [Testing](../../crates/halogen/docs/testing.md#visiting-pages) |
| `filter_named`, `sort_computed` | `tests/posts` and `tests/events` (the "My posts" and "Upcoming" query filters), `tests/staff` (the renamed `verified` filter), `tests/audience` (the subscriber's computed name) | [Testing](../../crates/halogen/docs/testing.md#visiting-pages) |
| `filter_options` | `tests/comments` | [Testing](../../crates/halogen/docs/testing.md#relationship-select-options) |
| `form_state`, `assert_set`, `assert_not_set` | `tests/events` (the meetup's venue, which fills its capacity) | [Testing](../../crates/halogen/docs/testing.md#live-fields) |
| `call_action`, `call_bulk_action`, `call_bulk_action_on_matching`, `call_bulk_collection_action`, `assert_record_action_visible`, `assert_record_action_hidden`, `assert_notified` | `tests/posts`, `tests/comments`, `tests/events`, `tests/staff`, `tests/audience` | [Testing](../../crates/halogen/docs/testing.md#actions) |
| `call_resource_action` | `tests/posts` (Sync partner feed, run by an editor and refused to a writer) | [Testing](../../crates/halogen/docs/testing.md#actions) |
| `assert_record_action_has_url`, `assert_header_action_visible`, `assert_header_action_hidden`, `assert_action_halted` | `tests/posts` (Open original; the headers of the list, the edit page and the View page; Change author to the post's own writer and past its rate limit), `tests/events` (Schedule a meetup on the venue's View page), `tests/audience` (the issue's Send) | [Testing](../../crates/halogen/docs/testing.md#actions) |
| `assert_record_action_disabled`, `assert_record_action_enabled`, `assert_action_has_label`, `assert_action_has_color`, `assert_bulk_action_visible`, `assert_bulk_action_hidden` | `tests/comments` (Mark as spam, disabled with its reason for writers), `tests/posts` (Publish selected, Change author), `tests/events` (Duplicate as next month's meetup) | [Testing](../../crates/halogen/docs/testing.md#actions-on-the-page) |
| `page`, `call_page_action` | `tests/pages` | [Testing](../../crates/halogen/docs/testing.md#schema-pages) |
| `assert_page_action_visible`, `assert_page_action_hidden`, `assert_not_notified` | `tests/pages` (the Settings page's actions by role, and its invalid submit) | [Testing](../../crates/halogen/docs/testing.md#schema-pages) |
| `call_form_action`, `call_page_form_action`, `TestFormAction::record` | `tests/staff` (the API token), `tests/events` (Locate on map, with `client::fake()` standing in for OpenStreetMap), `tests/pages` (Settings' test email) | [Testing](../../crates/halogen/docs/testing.md#form-actions) |
| `assert_widget_visible`, `assert_widget_hidden`, `widget_data` | `tests/posts` (Published per week), `tests/pages` (the dashboard's overview and the writers' fees by role) | [Testing](../../crates/halogen/docs/testing.md#widgets) |
| `assert_infolist_entry_exists`, `assert_infolist_entry_hidden`, `assert_infolist_entry_state` | `tests/posts` (the View page's infolist and the post form's entries) | [Testing](../../crates/halogen/docs/testing.md#entries) |
| `relation_manager` | `tests/staff`, `tests/posts`, `tests/events` | [Testing](../../crates/halogen/docs/testing.md#relation-managers) |
| `link`, `linkable` | `tests/posts`, `tests/staff` | [Testing](../../crates/halogen/docs/testing.md#relation-managers) |
| `resource`, `assert_can_see_table_records`, `assert_can_not_see_table_records`, `assert_count_table_records`, `assert_table_column_exists`, `assert_computed_column_exists`, `assert_table_filter_exists` | `tests/posts`, `tests/audience`, `tests/staff`, `tests/events` | [Testing](../../crates/halogen/docs/testing.md#asserting-on-pages) |
| `form_field` | The form tests of every area | [Testing](../../crates/halogen/docs/testing.md#asserting-on-pages) |
| `assert_form_field_*` | `tests/posts`, `tests/staff`, `tests/comments`, `tests/audience` | [Testing](../../crates/halogen/docs/testing.md#asserting-on-pages) |
| `assert_has_form_errors`, `assert_has_no_form_errors` | `tests/posts` | [Testing](../../crates/halogen/docs/testing.md#asserting-on-pages) |
| `assert_record_allowed`, `assert_record_forbidden` | `tests/posts` (the roles) | [Testing](../../crates/halogen/docs/testing.md#asserting-on-pages) |
| `assert_schema_snapshot` | `tests/posts`, with a snapshot for each role that reaches the posts (admin, editor, author, contributor and moderator) in `tests/snapshots/posts.<role>.json`; the writer's fee appears in `posts.admin.json` alone | [Testing](../../crates/halogen/docs/testing.md#schema-snapshots) |
| `assert_resource_smoke` | `tests/smoke`: each resource that the staff run from its own pages, walked by the `Role` that runs it and refused to the `Role`s that its policy keeps out (except agenda items, which the meetup form writes) | [Testing](../../crates/halogen/docs/testing.md#smoke-tests) |
| `assert_plugin_conforms` | `tests/panel` (the Redirects plugin) | [Testing](../../crates/halogen/docs/testing.md#the-boot-check) |
| `assert_write_event` | `tests/posts` (writes and actions), `tests/staff`, `tests/events` | [Testing](../../crates/halogen/docs/testing.md#write-events) |
| `assert_security_event` | `tests/panel` (logins, logouts, password resets and a viewer's denied create page), `tests/posts` and `tests/audience` (the export downloads and the import) | [Testing](../../crates/halogen/docs/testing.md#security-events) |
| `assert_database_notification_sent` | `tests/posts` (the reviewer chosen, and an import's report), `tests/audience` (the workbook and the import), `tests/panel` (a notification in its reader's language) | [Testing](../../crates/halogen/docs/testing.md#database-notifications) |
| `export`, `import`, `ImportMapping`, `assert_export_queued`, `assert_import_queued` | `tests/posts`, `tests/audience` | [Testing](../../crates/halogen/docs/testing.md#exports-and-imports) |
| `import_row`, `export_rows` | `tests/posts` (a partner's syndicated row, and the export's order and filters), `tests/audience` (a sign-up sheet's row) | [Testing](../../crates/halogen/docs/testing.md#exports-and-imports) |

### Planned phases

Each phase in the table below lands its feature at the place that its row gives, as the phase's spec records. Some features of phases that are under way also wait on a task or an upstream ask, each listed here with the place it will take:

- a save's toast from a write hook: "Confirmation email sent" from the subscribers' `after_create` (P13 T13.6);
- a relationship select among the dashboard's filters: Category (P11 T11.5);
- a reset link sent by a page action: `InviteStaff` (P51 T51.6, U20);
- the charts' axes in Halogen's date format: the subscribers' days and the posts' weeks (P11 T11.6's locale bucket labels);
- the Redirects notice on the post's edit page alone (P18 T18.4's render hooks scoped by resource and page);
- the Calendar's previous and next months (P34 T34.4's route parameters and partial props on custom pages);
- the contributors' portal's own words in Vietnamese, the keys of a `Portal` catalog that it registers with `catalog` (P16 T16.6), among them its drafts' resource labels, navigation and page titles (P52 T52.5's catalog keys for constant labels);
- the profile's `avatar` (P30 T30.4's file uploads on schema pages);
- "Pending" in the Comments list's header, a `badge()` trigger with the queue's count as its `count_badge`, which opens the Pending tab (P8 T8.13's count that a trigger in `index_header_actions` reads on each request; T8.11 waits on it for this place alone);
- "Add comment" on the Post View, shown only to the staff who may create comments, where authors and viewers meet a `403` from the comment form until then (P8 T8.13's `UrlAction` authorization);
- the `halogen::testing` helpers that open a record action's modal and call a footer action, for `ChangeAuthor`'s and `Approve`'s modals and `Publish`'s "Schedule instead", which `tests/posts/actions.rs` and `tests/comments/moderation.rs` build by hand (P8 T8.13);
- "Create post" in the command palette from any page, such as the Comments queue (P42 T42.10's can-create flag per resource);
- the Settings page's refused save, asserted by its fields' typed errors in `tests/pages/settings.rs` (P10 T10.7);
- the post's Author select named by its relation, `Post::user`, rather than by its key (P52 T52.2, U42);
- the Posts and Subscribers searches folded for case and accents on SQLite (P45 T45.3, U23);
- the Issue story block that fills its title, summary and URL from the post it chooses (P32 T32.4's relationship select in a block, and P7 T7.6's live fields in items).

| Phase | Place in the domain |
|---|---|
| P8 action outcomes (T8.14) | `Publish` requires the version of the post its reviewer read, so a post changed since is refused; `PublishSelected` reports each post's outcome: published, refused by its policy, failed, or not attempted. |
| P12 global search | Posts (title, excerpt), Staff (name, email), Subscribers (email, name), Meetups and Venues; a contributor's results never link to a post's View page; agenda items, nested under their meetup (P50 T50.4), found only within meetups the user may see (P12's D55 notes). |
| P15 MFA | Required of admins and editors. Each member of staff sets it up from their profile, with recovery codes, and the Staff form's Security tab shows whether a colleague has it, with a reset for admins. |
| P16 panels and tenancy | The contributors' portal at `/write` (`path`, `locale("vi")`, `without_login`), which a "Contributor portal" item of the user menu links writers to; a `Publication` tenant (The Forge and its sister title, The Anvil) owns the posts, taxonomy, issues and subscribers, and the comments through their post, while the staff and the events are shared; `SubmitForReview`, one action in both panels: a row action on Posts in `/admin` and the draft's primary button in `/write`, and the Calendar registered in both (T16.9). |
| P26 inline editing | `SelectColumn` on Comment `status`, `ToggleColumn` on Post `featured`, `CheckboxColumn` on Post `comments_enabled`, `TextInputColumn` on Post `reading_time`; `reorderable(Category::position)`, on a column that P26 adds, to order the website's menu; a fee summary on the posts table for admins. |
| P35 locale formatting (T35.6) | A staff member whose locale is `vi` reads writers' fees as "2.500.000 ₫" in the posts' fee column and the Writer fees widget, and the post form's fee is a `TextInput::money("VND")` that reads "2.500.000". |
| P37 soft deletes and undo | Comments: moderators delete, editors restore and admins force-delete; a bulk Approve undone from its toast. |
| P38 realtime and performance | A broadcast toast when an editor publishes a contributor's post; the Comments list goes live; presence and the "someone else saved" banner on the post form; the posts list's first load under 150 KB of gzipped JavaScript (T38.6); the post form's untouched fields take a colleague's save while its edited ones keep the user's value, each editor's avatar on the field they are in, and the Comments badge and the pending comments widget live (T38.7). |
| P39 durable work | The issue's `Send` as a queued action over the subscribers; `UnsubscribeSelected` queued; the subscribers import as a workflow. |
| P40 search and counts | Full-text search on the posts, SQLite included; `count_limit(10_000)` on the subscribers. |
| P41 developer kit | The scaffolder's fields for list and JSON columns, tested on `Venue::amenities`, `Meetup::audiences`, `Meetup::description` and `Venue::details` (T41.9). |
| P42 SPA UX | A post's draft restored after a reload of its form, once Inertia can keep remembered state across a reload (T42.1); `Table::lazy_loaded()` on Subscribers, whose records arrive deferred, and the target page type's skeleton after about 300 ms (T42.6); the posts list's chunks preloaded on a cold load from the bundle's Vite manifest (T42.6, U45). |
| P47 request efficiency | The posts list and export read only the columns they show, never `posts.content` or `users.password`, and the Comments' Post filter and the Posts' Author and Category filters read their records' keys and titles alone, once model queries can select columns (U43). |
| P49 saved views | Comments: a moderator's private "My spam sweep"; Posts: "This week's tutorials", which an editor shares with the newsroom. |
| P53 activity log | The post View's Activity: the writer's edits, the reviewer chosen, the editor's Publish; the panel's Activity page for admins, filtered from a staff member's View page; it replaces `AuditEntry` in `src/listeners.rs`. |
| P54 AI access | Staff profiles: an editor's read-only "Claude Code" token, narrowed to Posts and Comments for 30 days, and a viewer's, who can only create read tokens; an admin's OAuth consent for Claude with Read and Write on Posts, then the Actions step-up for `Publish`; a contributor's forgotten token, which an admin revokes from the contributor's Staff View page. |
| P55 MCP server | Posts: an editor triages the review desk through Claude (the posts in review for over a week with no reviewer, assigned to herself, and the ready ones published after she confirms), with the writers' fees kept out (`without_fields`); Comments: a moderator approves the pending queue and deletes spam after confirming; Issues: the queued `Send` followed as a task; Subscribers: `McpAccess::none()`, so readers' personal data stays out of AI clients; agenda items listed with their meetup, an editor of The Forge connected through its tenant URL, "all pending comments except these two" approved in one call, tags attached through the posts' tags manager, and Settings' `PurgeCache` after confirming (T55.8). |
| P56 in-panel agent chat (T56.4, T56.5, T56.7–T56.11) | Posts: an editor shares a post and his unsaved draft and accepts the suggested excerpt while keeping the title he typed; a selection of five posts in review that `Publish` still names after a visit to Categories; Comments: a moderator's pending comments rendered in the sheet, paged and sorted with no further turn, and approved after the modal; Dashboard: an admin's Posts per week chart in the conversation; a post's discussion: the assistant's summary of the reviewers' notes, which a contributor reads without seeing other writers' posts. The assistant is off in `.env.example`, and the tests use the fake provider. After v1 (T56.1–T56.3): an editor's "Review desk" screen, and the Posts table inside Claude as an MCP App. |
| P57 dev-time MCP | The app's own development: before changing a resource, its developers ask the `halogen` dev server to describe `PostResource` and run the doctor on the app's schema. |
| P59 HTTP API | Comments: a moderator's hourly script approves trusted readers' pending comments, all but the ones it flags, with her personal access token; Posts: the newsroom's weekly digest lists the week's published posts grouped by category, without the writers' fees; Issues: the queued `Send` answered `202` and followed at its run URL; Subscribers: no API. |
| P60 page discussions | Posts: the review thread among a contributor, his reviewer and an editor, where a mention notifies only those who may read the post; Issues: the next issue's planning thread among editors. |
| P61 collaborative rich text | Post `content`, which a writer and an editor co-edit during review with each other's carets; nothing reaches the website until one of them saves. |
| P62 resources beyond one ORM | Staff: Create invites the new staff member through the service that Settings' `InviteStaff` uses (T62.1); Media: a library of the rich editor's images on the public disk's `media/` folder, through a `MediaStore` (T62.2). |

### Not placed

The domain has no honest place for any of these features. Each one is settled, with what covers it instead:

- **Siblings of a placed feature, on its code path:** `gt`, `gte` and `lt` (beside `lte`), `before` (beside `after`, `after_or_equal` and `before_or_equal`), `max_date` (beside `min_date`), `ImageEntry::circular` (beside `ImageColumn::circular`), `TextEntry::color` (beside `colors`), `format_state` (beside `dehydrate_state`), `TextColumn::exists` and its Yes or No (beside `IconColumn::exists`), `ActionResult::danger` (beside `success` and `notify`), `success_notification_title` (beside `failure_notification_title`), `created_notification` (beside `saved_notification`), `edit_page_redirect` (beside `create_page_redirect`), and `@halogenhq/core`'s `formatNumber` (beside `formatDate`, and used by the panel's own columns, stats and charts). Crate unit tests and Vitest cover them, and [the docs](../../crates/halogen/docs/README.md) document them.
- **A live field's other timings and changes:** `live_on_blur` and `live_debounced`, beside the venue's change, and `FormState::set_options`, `set_hidden`, `set_required` and `set_disabled`, beside `set`. The only change that the magazine's forms look up on the server is a venue picked from a select, and the room only sets a value, as the Issue story block's post will. Crate unit tests (`form/state.rs`), the schema corpus (`live-fields.json`) and Vitest (`use-live-field.test.tsx`) cover them, and [Fields](../../crates/halogen/docs/fields.md#live-fields) documents them.
- **Conditions beside the seats callout's comparison:** comparisons with values (numbers and dates), `blank`, `contains`, `starts_with`, `count_gt`, and `Select::options_from` over a tuple of parents. No form of The Forge shows or restricts a field on them; crate tests and the v1 schema corpus cover them, and [Fields](../../crates/halogen/docs/fields.md#conditions) and [Choices](../../crates/halogen/docs/fields.md#choices) document them.
- **A default that depends on the user who opens the create page:** the user that `default_with` receives. The only value in The Forge that comes from the user creating a record, a post's author, isn't theirs to change, so `Hidden::fill_on_create` sets it, and an issue's send time is the same for every editor. Crate unit tests cover it, and [Fields](../../crates/halogen/docs/fields.md#defaults) documents it.
- **Form state knobs beside the placed ones:** `strip_characters` and `without_trim` (beside the default trim), `Derive::Uppercase`, `Derive::Trim` and `derive_from_template` (beside the slug, the copy and the lowercase handle), `after_state_hydrated` and `mutate_dehydrated_state` (beside `dehydrate_state`), `dehydrated_when_hidden`, `Form::disabled_when` (beside `form_locked`, which also gives the reason), a picker's `seconds()` and `FormDefaults::without_trim` (beside the panel's `without_seconds`). No value of the magazine is stored in another shape than its field shows, and no hidden field of its forms keeps a value. Crate unit tests (`form/`), the schema corpus (`field-state.json`) and Vitest (`derive.test.ts`, `form-store.test.ts`) cover them, and [Fields](../../crates/halogen/docs/fields.md#derived-and-transformed-values) documents them.
- **Rules that no field of a magazine needs:** `declined`, `same`, `prohibited`, `prohibits`, `hex_color` (the `ColorPicker` validates its own value) and `uuid`. Crate unit tests cover them, and [Fields](../../crates/halogen/docs/fields.md#validation) documents them.
- **Column types outside the magazine's schema:** `Decimal`, with `money()` on it and its sums in stats and trends, unsigned integers, `Uuid` and `Ulid` keys, a `civil::DateTime` in a picker, and an IP address type in a text input. The Forge sells nothing priced in cents, keys its records with `i64`, stores moments as `Timestamp`, and keeps a comment's IP address as text. Crate unit tests cover them, and CI builds the `laravel/rust` skeleton, whose `User` has a `u64` key, with Halogen installed and a generated resource (`skeleton` in `.github/workflows/tests.yml`). [Fields](../../crates/halogen/docs/fields.md#text) documents them.
- **Layout and limit knobs:** `column_span` and `column_start` (the forms span whole rows or follow their grid), a text column's `wrap` (`line_clamp` wraps), a column's unconditional `hidden()`, `Table::record_url`, `Repeater` and `Builder` `without_adding` and `without_deleting`, `max_items_for_processing` and `without_max_items_for_processing` (the default cap of 500 is tested on the meetup's speakers), `TableWidget::per_page` (the moderation queue keeps the comments table's own page size), `ExportAction::max_rows` and `timeout`, `ImportAction::max_rows` and `chunk_size` (the posts and subscribers keep the defaults, which their tests reach), and `ExportAction::queued` (the posts stream below the row cap, and the subscribers' workbook is always queued, over the same batch). Crate tests cover them, and [the docs](../../crates/halogen/docs/README.md) document them.
- **The shell's other knobs:** `Panel::sidebar(..)` (`fully_collapsible`, `without_collapsing`, `width`, `collapsed_width`, `breakpoint`), a schema page's `navigation_badge` (on the Calendar's code path) and `NavigationItem::badge`. The Forge keeps the default sidebar, and no other item counts anything; crate unit tests (`navigation.rs`) cover them, and [Panel](../../crates/halogen/docs/panel.md#navigation) documents them.
- **Width knobs beside the placed ones:** `Panel::max_content_width` and `simple_page_max_content_width`, which The Forge leaves at their defaults, and `#[halogen::page(max_content_width = ..)]`, since the Settings form reads better at the panel's width. Unit tests of the schema and of the page macro cover them, and [Panel](../../crates/halogen/docs/panel.md#layout) documents them.
- **Brand, theme and user menu knobs:** `brand_name` (The Forge's name comes from `APP_NAME`, which every deployment sets), `default_theme_mode`, `without_theme_switcher`, `without_dark_mode`, `force_dark_mode`, `user_menu_position(UserMenuPosition::Topbar)` and `without_user_menu`. The staff choose their own theme, and the menu stays at the sidebar's foot; crate unit tests (`handle_appearance.rs`) and the schema's tests cover them, and [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) documents them.
- **The theme's fonts:** `font`, `mono_font` and `serif_font`. The Forge reads in Precision's Inter and JetBrains Mono, which Halogen serves from its own `fonts.css`, and its one brand token is the accent that `colors` takes from the logo. Crate unit tests (`branding.rs`, `csp.rs`) cover them, and [Panel](../../crates/halogen/docs/panel.md#branding-and-theme) documents them.
- **Registered colors,** which P44 T44.9 adds (DS-02): `Colors::register(name, ..)`, a seventh color beside the six semantic ones. Primary, success, warning, info, danger and gray say everything the magazine's badges, columns and actions need, so a registered color waits until the magazine needs another.
- **The panel's other icon aliases, and its `data-halogen-*` hooks:** the aliases of the group chevron, the bell, the theme choices, the logout, the table's search and filters and the built-in actions share the dashboard item's code path, and The Forge keeps their lucide icons. Its theme styles its own components and leaves the panel's alone, so it targets no hook; `e2e/custom-components.spec.ts` checks that the layout, the page header, the navigation, the table and the form carry theirs. The schema's unit tests (`icon.rs`) and Vitest (`registry.test.tsx`) cover the aliases, and [Panel](../../crates/halogen/docs/panel.md#icons) documents both.
- **The brand monogram:** `BrandMonogram`, the mark of a panel that has no logo. The Forge has its anvil and its wordmark, so the monogram shows on none of its pages.
- **Shell opt-outs:** `without_breadcrumbs` and `without_error_notifications`. The Forge keeps both its breadcrumbs and its toasts; crate unit tests (`errors.rs`) and the schema's tests cover them, and [Panel](../../crates/halogen/docs/panel.md#errors-and-breadcrumbs) documents them.
- **The forms' buttons below the form:** `without_sticky_form_actions`. Every form in The Forge keeps its Save within reach in the bar; the schema's tests and Vitest (`form-actions-bar.test.tsx`) cover the opt-out, and [Resources](../../crates/halogen/docs/resources.md#saving-the-form) documents it.
- **The panel's redirects after a save:** `Panel::resource_create_page_redirect` and `resource_edit_page_redirect`. The Forge's create and edit pages open the saved record, as the default does, and only the Subscribers' create returns to the list, through its resource's hook. A unit test of `http/handlers/resources.rs` covers each page and its fallbacks, and [Resources](../../crates/halogen/docs/resources.md#after-a-save) documents them.
- **Trigger and menu knobs:** `outlined`, `size`, `icon_position`, `labeled_from`, `badge_with`, and a group's `dropdown_placement`, `dropdown_width` and `max_height`. The Forge's triggers keep the size of a table row's controls with the icon before the label, its phone layout folds a header's actions into one menu, its rows count their comments and posts in columns rather than on a trigger, and its menus are short and open below their trigger. Crate unit tests (`action/definition.rs`, `action/mod.rs`) and Vitest (`record-actions.test.tsx`) cover them, and [Actions](../../crates/halogen/docs/actions.md#triggers) documents them.
- **Modal presentation knobs:** `sticky_modal_header`, `sticky_modal_footer`, `modal_alignment` and `slide_over_position`. The Forge's dialogs are short enough to scroll whole, its slide-overs already keep their heading and buttons in view, and its modals read from the top of the page. Crate unit tests (`action/modal.rs`) and the schema's tests cover them, and [Actions](../../crates/halogen/docs/actions.md#shaping-the-modal) documents them.
- **Leaving the panel from an action:** `ActionResult::redirect_external` and `open_in_new_tab`. The Forge's actions end inside the panel, and the outside pages it opens, a post's original and the analytics, are plain links on a `UrlAction` and a navigation item, which run nothing. Crate unit tests (`action/mod.rs`) cover both, and the scheme allow-list that refuses a `javascript:` URL, and [Actions](../../crates/halogen/docs/actions.md#leaving-the-page) documents them.
- **The other render hooks, and a plugin's custom page:** `HeadEnd`, `BodyEnd`, `LoginFormBefore`, `LoginFormAfter`, `SidebarNavStart`, `ContentBefore`, `ContentAfter`, `UserMenuBefore` and `UserMenuAfter` share `SidebarNavEnd`'s code path, and `AssetModule::pages` shares that of `components`. The magazine needs no second notice, and the Calendar is the host's own page. Crate unit tests (`plugin.rs`, `render_hook.rs`) and Vitest (`render-hook.test.tsx`) cover them.
- **A custom page's header actions** (`CustomPage::header_actions`): the Calendar shows the month's posts and meetups and runs nothing of its own, and the actions share the code path of Settings' page actions (`PageActions`, `page_action_runs.rs`). `halogen`'s tests with the fixture renderer and the conformance suite's element page cover them.
- **The boot checks that a plugin can't fail on the domain:** a schema version mismatch, a component that no module of the plugin lists, and an unset config section. The Redirects plugin is built with the app and lists its component, so each check's fixture is a misused plugin among the crate's unit tests (`crates/halogen/src/plugin.rs`). The Redirects plugin added twice, and a slug it takes, fail in `tests/panel/plugins.rs`, as do a dashboard's and a resource's custom widget that no module of the plugin lists, whose fixtures are a plugin and a resource of that test.
- **Limits that The Forge leaves at their defaults:** a `login_rate_limit` of its own, whose limit runs the code path of the default five failed attempts a minute that `tests/panel/login.rs` reaches, and the bell's `database_notifications_polling_interval` and `without_database_notifications_polling`, whose 30 seconds suit the staff and whose prop the schema's tests cover. [Panel](../../crates/halogen/docs/panel.md#reference) documents them.
- **Security opt-outs:** `without_projection`, `without_version_check`, `without_history_encryption`, `any_user` and `ExportColumn::without_formula_injection_protection`. The reference app keeps the secure defaults, so their tests have fixtures of their own, and `halogen:doctor`'s unit tests flag the ones it reports.
- **Separate disks for exports and imports, and a public files disk:** `ExportAction::file_disk`, `ImportAction::file_disk` and `Panel::allow_public_files_disk`. The Forge keeps all its working files on the panel's one private disk. Crate tests in `boot.rs` cover the public disk that fails the boot.
- **Extra sources in the Content Security Policy, and a report-only policy:** `ContentSecurityPolicy::add`, `report_to` and `report_only`. The Forge serves its logos, avatars, map and scripts from its own origin, so its policy needs no other source, and it enforces the policy and keeps the reports in its own log. Crate tests in `csp.rs` cover them.
- **Builds without the default Cargo features:** `xlsx`, `custom-components` and `generators`. The Forge writes workbooks, renders its own components and is generated from the stubs, so it needs all three; CI's `--no-default-features` clippy of the crate covers the build without them, and [Installation](../../crates/halogen/docs/installation.md#cargo-features) documents them.
- **The `APP_DEBUG` detail of a save's server error:** a save in The Forge fails with a server error only in an outage or a race that no seeded scenario provokes. A unit test in `errors.rs` covers the detail, and [Panel](../../crates/halogen/docs/panel.md#errors-and-breadcrumbs) documents it.
- **The version hash fallback:** every model in the app has `updated_at`, as a real app's models do; P22's unit test covers the fallback.
- **The macro's `user` argument, and the relation manager's `model_label`, `plural_model_label`, `version` and `database_transactions`:** the app has a single user model, and its managers inherit their resources' settings. Crate tests cover them, and [Resources](../../crates/halogen/docs/resources.md#defining-a-resource) documents them.
- **Tenant billing hooks,** which P16 T16.8 adds (D44): `Panel::tenant_billing_provider`, `requires_tenant_subscription` and the resource argument of the same name. The Forge and The Anvil belong to one publisher, which doesn't bill itself, so P16 tests the hooks in the crate, with a provider fixture.
- **Right-to-left layouts,** which P35 T35.7 adds: The Forge publishes in English and Vietnamese, both written left to right, so a right-to-left catalog would exist only to show the feature. The renderer's Vitest tests render the shell, a list, a form, a modal and a menu under `dir="rtl"`.
- **API-only and agent-only panels,** which P59 T59.1 adds (`Panel::without_ui`): The Forge's staff work in `/admin` and its contributors in `/write`, and no client of the magazine needs a panel without pages, so the crate's tests cover it.
- **Enterprise-managed authorization,** which P54 T54.7 adds: MCP's extension in which an organization's identity provider grants AI clients access to the panel through an ID-JAG. The Forge is an independent magazine whose staff and freelancers sign in with their own passwords or with GitHub (P51 T51.4), and no workforce identity provider decides which AI clients its newsroom may use, so configuring one would exist only to show the feature. T54.7 tests it with crate unit tests for each rule of the assertion and with `tests/panel/enterprise_authorization.rs`, which turns the grant on for an application of its own, with a fixture identity provider whose keys `laravel::http::client`'s fakes serve, and runs it end to end for the seeded staff.
