# The Forge in Go

The Forge is an independent software magazine and its community, the reference app of Halogen's Go edition. Editors commission, review and publish articles, moderators manage comments, meetups and newsletter readers, and admins pay the writers. The publisher runs two titles, The Forge and The Anvil, and writers pitch and draft in Vietnamese in the contributors' portal at `/write`. The [coverage map](#coverage-map) pairs each feature with its place in the magazine, its Go declaration and its tests.

Built on [Laravel for Go](https://laravel.com/go), The Forge mounts two `halogen.Panel`s, `/admin` for staff and `/write` for contributors, which the React renderer of `halogenhq.dev/halogen/react` draws. It is a nested module (`replace halogenhq.dev/halogen => ../..`) on the same domain and seed as the Rust edition in `rust/examples/demo`, so every HTTP case of `conformance/http` names the same records in both. Its Redirects plugin is a nested Go module of its own in `plugins/redirects`, as the Rust edition's is a crate.

## The domain

A staff member is a user whose `role` names their persona, the `models.Role` that the policies read. Access follows that role and the rules of the record that is read or changed.

| Role | Who | What sets the role apart from an editor |
|---|---|---|
| `admin` | The editor-in-chief and the publisher | Nothing is closed to them. Admins alone see and set the writers' fees, invite and delete staff, reset a colleague's second factor and delete a comment for good. |
| `editor` | Section editors | Every post, the taxonomy, the issues and the settings. Editors publish posts, feature them, choose their reviewers and keep the website's links, and they restore a comment that a moderator deleted. |
| `author` | Staff writers | Their own posts and their own staff record. An author can't feature a post or choose its reviewer, can't curate tags, keeps at most 20 unpublished posts, and doesn't see the subscribers. |
| `contributor` | Freelance writers | What an author may do, minus the lists of categories and tags. An editor publishes a contributor's posts. |
| `moderator` | Community managers | Comments, meetups, venues and subscribers. Moderators write no posts. A comment they delete goes to the trash, which they can't empty or restore from. |
| `viewer` | Board members and analysts | Everything but the subscribers and the venues' door codes, read only, the website's redirects among them, and the activity log, which they read beside the admins. |

These rules hold across roles:

- nobody can delete their own account, and a staff member who still writes posts stays until their posts are handed over;
- a deleted comment goes to the trash, out of the moderation queue and its post's Comments page, until an editor restores it or an admin deletes it for good;
- the hooks of the post model decide who chooses a post's reviewer, and the form and the relation managers go through them, so they enforce one rule;
- a renamed post keeps its old link, which the Redirects plugin keeps, and a title whose link another post's old link holds is refused.

### The panel's pages

`APP_NAME` names the panel, "The Forge". Pages sit under their title, such as `/admin/forge/posts` or `/admin/anvil/posts`, and the title's menu at the sidebar's top switches between the titles a staff member works for. Each title opens on the editor-in-chief's dashboard. The sidebar follows four desks:

- **Newsroom:** Posts, with Categories under it, Archived posts, New post, Comments with a count of the comments that wait for moderation, and Media.
- **Events:** Meetups, Venues, and the Calendar with a count of this week's meetups.
- **Audience:** Overview, the community team's dashboard, then Subscribers and the newsletter's Issues.
- **Administration**, folded until someone opens it: Staff, Website, Analytics, Activity and Search Console. Analytics and Search Console are outside tools, each of which opens in a tab of its own. Website is a cluster: one item that gathers the publication's Settings and the Redirects plugin's Redirects and Check a link under `/admin/forge/website`, with its sub-navigation. The plugin files them there because the magazine gives it the cluster in code, and brings Search Console to the cluster's desk.

Records with several pages have a sub-navigation, which shows each user the pages they may open:

- **A post:** View, Edit, Comments, Tags, and SEO preview, which shows how search engines list the post.
- **A member of staff:** View, Edit, with the Posts and Reviews tabs under the form, Contact details, which the editors keep current apart from the profile, and Access, which lists what their role may do in the panel.
- **A meetup:** View, Edit, and Agenda, which lists the meetup's slots, each a record of its own nested under its meetup.

Categories and Tags are simple resources, created and edited in their list's modal.

### The publisher's titles

The publisher runs The Forge and The Anvil, its sister title about hardware and the code that runs on it. A `models.Publication` holds each title's name, slug, tagline, accent and logo, and its staff. Writers work for one title, while the section editor, the community manager and the board serve both, and admins run every title without a membership row. A freelance writer's sign-up grants no title until an editor adds one.

A title owns its posts and their comments, its sections, tags, issues and readers, so `/admin/anvil` lists none of The Forge's records, and The Anvil may share a section name, a tag, an issue number and a reader's address with The Forge. Staff, meetups, venues, their programmes, the articles' images and the website's redirects serve both titles.

### The contributors' portal

Writers open the portal at `/write`, in Vietnamese unless they choose English. They log in on the magazine's page at `/login`, which links new freelance writers to the sign-up at `/write/register`. A sign-up verifies its address and then waits for an editor to add the writer to a title. The portal opens on the writer's drafts, such as `/write/forge/drafts`, has no dashboard, and shows the staff's Calendar in its top bar as "Gặp mặt". A writer's user menu in `/admin` links to it as Contributor portal.

## Logins

Sign in at `/admin/login` with `password`. Admins and editors also need a code: add the setup key from the [staff seed](database/seeders/staff.go) to an authenticator app. The application key encrypts those keys. Staff manage their factors on their profile, and admins reset a colleague's. Each HTTP persona is the first seeded staff member of its role, past the challenge. The author and the contributor also log in on `/login` to open the portal.

| Name | Email | Role | Titles | Language | Time zone |
|---|---|---|---|---|---|
| Linh Tran | `test@example.com` | admin | every title, without a row | English | Hanoi's |
| Minh Nguyen | `editor@example.com` | editor | The Forge, The Anvil | Vietnamese | Hanoi's |
| An Pham | `author@example.com` | author | The Forge | English | Hanoi's |
| Bao Le | `contributor@example.com` | contributor | The Forge | Vietnamese | Hanoi's |
| Chi Vo | `moderator@example.com` | moderator | The Forge, The Anvil | Vietnamese | Hanoi's |
| Dung Hoang | `viewer@example.com` | viewer | The Forge, The Anvil | English | `Europe/Berlin` |
| Hai Do | `invited@example.com` | author, unverified | The Forge | English | Hanoi's |

GitHub sign-in needs `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` and `GITHUB_REDIRECT_URI`, with `/admin/auth/github/callback` as the callback path. GitHub must verify an existing staff address, and the panel still checks access and the second factor. To invite staff, an admin opens **Settings → Tools → Invite staff** and confirms their identity; each colleague then asks the password reset page for a personal link.

A public deployment sets `DEMO_NOTICE`, which the staff login shows its visitors above the staff's own notice.

## Serving the app

Run the commands in `go/examples/demo`. The link at `public/build` serves the Rust edition's theme and asset module, which CI builds; to build them yourself, run `npm --prefix rust/examples/demo run build:theme` and `npm --prefix rust/examples/demo run build:halogen` at the repository's root. The renderer's bundle and the `en` catalog are CI's copies in `go/react/dist` and `go/lang`.

Use a disposable database: migration recreates the tables and the seed writes files to `storage/app`. Set `DATABASE_URL` in your environment or in `.env` for SQLite, PostgreSQL, MySQL or MariaDB.

```sh
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve --port=8001
```

Open `/` for the magazine's home page, `/admin` for the first title you joined and `/write` for the portal. Use ⌘K or Ctrl+K to search.

Run `laravel queue:work` beside the server for workbook exports, subscriber imports, Unsubscribe, Email the selected subscribers, Send, and the discussions' notifications and mail. Whoever starts a run follows its progress and cancels it under the top bar.

To broadcast changes to other open pages, set `BROADCAST_CONNECTION=reverb` and `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT` and `REVERB_SCHEME` as the [broadcasting guide](https://laravel.com/go/docs/0.x/broadcasting#configuration) describes, and run `laravel reverb:start` beside the server and the worker. Without Reverb, lists, discussions and runs poll for changes.

The Redirects plugin reads `REDIRECTS_POST_PATH`, where the website serves a post before its slug, `/posts/` by default, and `REDIRECTS_SEARCH_CONSOLE_PROPERTY`, the property that Search Console opens, `https://theforge.example/` by default.

Run `laravel halogen:doctor` to check storage, the panels' configuration and the tables. A healthy panel answers `/admin/ready` with a 204.

## Layout

| Path | What it holds |
|---|---|
| `bootstrap/app.go` | The drivers, migrations, seed, renderer, jobs, listeners, notifications, discussions, both panels and Halogen's commands. |
| `models`, `policies` | The records, each title's members, and the abilities of each role. |
| `database/migrations`, `database/seeders` | The tables, among them the workflow tables, `imported_rows`, the discussions' messages and the collaborative drafts, the foreign key from the plugin's `redirects` to the posts, and the seed, the same rows in the same order as the Rust edition's. Dates follow the day of the seed and files go to their disks. |
| `admin` | The admin panel under each title's path: its resources, pages, actions, widgets, accounts, palette, activity log, discussions, drafts and the post indexing job, and the magazine's side of the Redirects plugin (`redirects.go`). |
| `write` | The contributors' portal at `/write`: its drafts, its sign-up and the `Portal` catalog of its own words. |
| `stores` | The newsroom's images on the private disk, as a record store. |
| `routes`, `handlers`, `events` | The magazine's home page, its login page, the throttled email verification link and the website's comment form outside the panels, and the announcement of each comment to its title's queue (`CommentPosted`). |
| `public`, `resources` | The wordmarks, icons, theme and asset module; the views of the home and login pages, the meetup card that posts include and an issue's email; and `lang/halogen/vi.json`, the Vietnamese messages of Halogen's, a copy of the Rust edition's. |
| `plugins/redirects` | The Redirects plugin, a Go module of its own with its migration, its embedded bundle and its tests. |
| `tests`, `bench` | The application's tests and its benchmarks. |

## Running the tests

```sh
go vet ./...
DATABASE_URL='sqlite::memory:' go test ./...
(cd plugins/redirects && go test ./...)
```

The tests set `APP_BASE_PATH` and the encryption key, and use `laraveltest.SeedOnce`, `RefreshDatabase` and fake local and public disks. Give a server engine a test database of its own. A lookup by slug names the title too, since The Forge and The Anvil share section and tag slugs.

- `tests/tests.go` starts The Forge on its seed (`tests.New`) and acts for its staff: `tests.As` is a browser of the first seeded member of a role, `tests.Staff` that member, `tests.AsUser` a browser of any member, `tests.Hire` a new one and `tests.Forge` the first title.
- `tests/conformance` runs every HTTP case outside `smoke/` against the contract, on The Forge's seed. Sign-in cases use guest browsers, recovery and impersonation give the admin a recovery code, and realtime cases sign their grants with Reverb's settings. `known-missing.json` lists the cases that The Forge in Go doesn't pass yet, and fails the run on a listed case that passes.
- `tests/tenancy/smoke_test.go` walks the posts, sections, tags and subscribers through `halogentest.AssertResourceSmoke`, and the events and audience tests walk the meetups, venues and issues.
- The areas follow the magazine's desks: `tests/posts` for the newsroom, `tests/comments` for moderation, the sections and tags, and the photo desk, `tests/events` for meetups, venues and the Calendar, `tests/audience` for readers, issues and transfers, `tests/staff` for the staff, Change author, history and dashboards, `tests/tenancy` for the titles and the portal, and `tests/panel` for sign-in, mail links, navigation, languages, the palette, the home page, permissions and the Redirects plugin.
- `tests/plugins/plugins_test.go`, `tests/comments/fields_test.go`, `tests/console` and the fixture panels of `tests/tenancy` hold fixtures of what the magazine places nowhere, as the [Not placed](#not-placed) list says.
- `plugins/redirects` tests the plugin on its own, with a fixture posts table, on SQLite or on the PostgreSQL, MySQL or MariaDB database that `DATABASE_URL` names.

## Running the benchmark

Use SQLite or a server database with `bench` in its name. The default seed creates 10,000 subscribers and 10,000 posts; to compare two sizes, run

```sh
BENCH_ROWS=10000,1000000 go test -tags bench ./bench -run '^$' -bench . -benchtime 50x
```

The benchmarks measure lists, bulk deletion, bell reloads and post exports, and exports above the streaming limit run the plan, the ranges and the finishing job. The report gives the median and 99th percentile latency, the query counts and the response sizes before and after gzip.

## Coverage map

Paths are relative to this application, and case names refer to `conformance/http`. [Planned phases](#planned-phases) and [Not placed](#not-placed) name what The Forge in Go doesn't place yet.

### The panel and its shell

| Feature | Place | Why there |
|---|---|---|
| Staff login, logout and throttling | `admin/panel.go`, `policies.ViewPanel`; the cases `authentication/login`, `logout`, `throttle` and `csrf-token-mismatch` | Everyone on staff works in the same newsroom. |
| The host's login form with a line of text above its fields (`Login`, `halogen.NewAccountPage`, `Form`, `form.NewText`), and a line before it that a deployment's environment adds | `StaffLogin` in `admin/panel.go`; `tests/panel/account_test.go` | A plain note tells colleagues how to set their password from an invitation, and a public deployment's `DEMO_NOTICE` tells its visitors, as plainly, what sharing it means. |
| The React renderer (`react.New()`) among the application's packages and as each panel's renderer, served at `/vendor/halogen-react/` with the first page's chunks preloaded | `bootstrap/app.go`, `admin/panel.go`, `write/panel.go` | The newsroom's own components, the map picker, the next meetup and the Calendar, are React components. |
| An asset module that lists the components and pages it registers (`AssetModules`, `NewAssetModule`, `Components`, `Pages`), at its content hash, and the boot's refusal of a component that a page renders and no module lists | `/build/halogen-extensions/extensions.js`, versioned by the Vite manifest beside it, which the Calendar needs in both panels; `tests/panel/theme_test.go` | The Calendar is the magazine's own page, and a page whose component no module registers fails the boot rather than a visit. |
| A theme in place of the renderer's stylesheet (`Theme`) | `/build/halogen/theme.css`; `tests/panel/theme_test.go` | The Calendar and the map picker need utilities that no Halogen component uses. |
| The user's name with their role (`UserNameFunc`) and portrait (`UserAvatarFunc`) | `admin/panel.go`, `models.Role`'s `Label`; the case `authentication/login`, `tests/panel/theme_test.go` | A screenshot of the user menu tells a section editor from a writer, by the face the website prints under their articles. |
| The brand's logos for each theme, their height and the collapsed sidebar's mark (`BrandLogo`, `DarkModeBrandLogo`, `BrandLogoHeight`, `BrandLogoCollapsed`) | `public/logo.svg`, `public/logo-dark.svg`, `public/logo-mark.svg` | The staff know the magazine's panel at a glance in either theme. |
| `Favicon`, `TouchIcon`, `Manifest` and `ThemeColor` | `public/favicon.ico`, `public/apple-touch-icon.png`, `/admin/manifest.webmanifest`; `tests/panel/theme_test.go` | Staff pin the panel to their phones' home screens, where it opens as an app in the page's colors. |
| `Colors` from an opaque CSS color, and a panel icon replaced by its alias (`Icons`, `schema.IconAliasDashboardNavigationItem`) | The anvil's blue, and the anvil on the way home; `tests/panel/theme_test.go` | The accent is the logo's, and the dashboard's item carries the logo in the line of the panel's other icons. |
| The application's catalog in English and Vietnamese (`Catalog`, `i18n.NewCatalog`, `Messages`, `Label`) | `admin/lang/newsroom`: the dashboards' day labels and the palette's details; `tests/panel/globalsearch_test.go` | Staff read search details and dashboard filters in their own language. |
| `Translations("vi", ..)` from `resources/lang/halogen/vi.json`, a copy of the Rust edition's that a test compares byte for byte, and `LocaleFunc` | Both panels (`resources/resources.go`); `tests/panel/languages_test.go` | The newsroom is in Hanoi: the panel speaks the staff member's `locale`, or else the first language of a guest's `Accept-Language`, and both Forges speak the same Vietnamese. |
| The request's locale as its formatting locale | The post form's fee, "2.500.000 ₫" for a Vietnamese reader; `tests/panel/languages_test.go` | A fee is typed and read as the staff member's language writes it. |
| `Timezone("Asia/Ho_Chi_Minh")`, `TimezoneFunc` | The admin panel, and Dung Hoang's `Europe/Berlin`; `tests/panel/timezone_test.go` | Dates read in Hanoi time from any browser, while the board member in Berlin reads his own zone. |
| `FormDefaults(halogen.NewFormDefaults().WithoutSeconds())` | The panel's pickers, such as the publication date and Publish's "Publish at"; `tests/posts/snapshots_test.go` | Posts are scheduled to the minute. |
| `DatabaseTransactions()` | Both panels; `tests/posts/saves_test.go` | Every write and every run commits with its hooks, its tags and its events, the plugin's kept links among them, or not at all. |
| `Middleware` and `AuthMiddleware` with `middleware.CacheHeaders`: `private, no-cache` on every page and `private, no-store` once logged in | Both panels (`admin/panel.go`, `write/panel.go`); `tests/panel/routes_test.go` | Browsers revalidate the panel's pages and never keep a logged-in user's copy. |
| `UnsavedChangesAlerts()` | The admin panel; `tests/panel/navigation_test.go` | A writer who leaves a half-edited post is asked first. |
| `UserMenuItems` with a link that a policy's ability shows, and a second group with an `action.NewUserMenuAction` | "Style guide" (`policies.ViewStyleGuide`) and "Clear my drafts" (`admin/user_menu_actions.go`); `tests/panel/navigation_test.go`, `tests/panel/user_menu_test.go` | The style guide is a click away from whoever writes, and a writer starts their pitches over. |
| The application's `verification.verify` route | `routes/web.go`; `tests/panel/account_test.go` | The seeded invitee stops at the verification prompt before entering the newsroom. |
| `ErrorNotification(http.StatusRequestEntityTooLarge, ..)` | The admin panel | Writers attach photos straight from their cameras, which can pass the server's 16 MB. |
| The magazine's home page at `/`, named `home`, outside the panels, where the magazine's login falls back (`auth.RedirectIntendedRoute("home")`) and where `auth.RedirectIfAuthenticated` sends a logged-in visitor of `/login` | `routes/web.go`, `handlers/welcome`, `resources/views/welcome.html`; `tests/panel/routes_test.go` | The website's front door links writers to their login and staff to theirs, and draws no panel. |
| A second panel (`halogen.NewPanel("write", policies.ViewPortal)`, `Path("/write")`, `WithoutLogin`) with `TopNavigation()` and a home that follows the request's title (`HomeURLFunc`) | `write/panel.go`, `bootstrap/app.go`; `tests/tenancy/portal_test.go` | Writers pitch and draft apart from the newsroom's desks, in a portal whose few pages fit in a row of its top bar and which has no dashboard. |
| The magazine's own login page, by the route name `login` that a panel without a login sends its guests to | `routes/web.go`, `handlers/login`, `resources/views/auth/login.html`; `tests/tenancy/portal_test.go` | Writers log in where the website sends them, and a new freelance writer finds the sign-up there. |
| The panel's locales in the user menu (`Locales("vi", "en")`, `OnLocaleChanged`, `i18n.ChosenLocale`) | The portal, which keeps a writer's choice in `portal_locale`; `tests/tenancy/portal_test.go` | A writer reads the portal in the language they choose on any browser. |
| A catalog's labels for a resource, a custom page and a callout (`Words.Label`, `ModelLabel`, `PluralModelLabel`, `NavigationLabel`, `Title`, `form.NewCallout(Words.Label(..))`, `Description`), checked at boot for each locale | The portal's `Portal` catalog (`write/portal.go`, `write/lang/portal`): the drafts, the Calendar, Submit for review and the sign-up's callout; `tests/tenancy/portal_test.go`, `tests/panel/accounts_test.go` | The portal speaks its writer's language everywhere, the sign-up's notice included. |

### The publisher's titles (tenants)

| Feature | Place | Why there |
|---|---|---|
| Tenants (`Tenant[models.Publication]`, `tenancy.HasTenants`, `tenancy.HasDefaultTenant`) | `admin/panel.go`, `models.User`'s `Tenants`, `CanAccessTenant` and `DefaultTenant`; the case `tenancy/tenant-url`, `tests/tenancy/membership_test.go` | A writer for one title never reaches the other, whose pages answer them as a title that doesn't exist would. |
| The title's menu (`tenancy.Tenant`, `tenancy.HasTenantAvatar`, `tenancy.HasCurrentTenantLabel`), its profile (`TenantProfile`) and registration (`TenantRegistration`, `RedirectFunc` to `tenancy.URL`) | `admin/publications.go`, under `policies.CreatePublication` and `UpdatePublication`, and Current publication above the title's name (`models.Publication`); `tests/tenancy/membership_test.go`, `tests/tenancy/profile_test.go` | The section editor who serves both titles switches between them on the page she reads, and the admins launch a title and keep its name, tagline, logo and accent. The label tells The Forge, the title, from The Forge, the brand above it. |
| Records owned by their title (`TenantOwnershipRelationship`), with unique fields unique within the title | The posts, sections, tags, subscribers, issues and the portal's drafts; the cases `protected-state/relationship-scope` and `tenancy/forged-tenant-key`, `tests/tenancy/isolation_test.go`, `tests/tenancy/ownership_test.go` | Each title has its own posts, sections, tags, readers and newsletter. |
| Records owned through their parent | The comments, through their post (`admin/comments.go`); `tests/tenancy/isolation_test.go`, the case `lists/date-filter` | A comment belongs to the title that owns its post. |
| Records shared by every title (`WithoutTenantScope`), and a store that reads no tenant | The staff, meetups, agenda items, venues, the plugin's redirects, and Media (`stores.MediaStore`); `tests/staff`, `tests/events`, `tests/comments/media_library_test.go` | One staff, one events desk, one photo desk and one website serve both titles. |
| The request's title in its code and its jobs (`tenancy.Key`) | The invitations, the subsections' options, the partner feed's sync, Clear my drafts, Remove bounced readers, the discussions' deliveries and `ReindexPost`; `tests/tenancy/ownership_test.go` | The host's own queries keep to the title of the request. |
| A second panel under the same tenant, with a resource of its own over the staff's posts (`Slug("drafts")`, `QueryFunc`) | The portal's drafts (`write/drafts.go`); the case `tenancy/portal-drafts`, `tests/tenancy/portal_test.go` | A writer pitches and drafts for the title they write for, and never reaches another's posts. |
| A member of no title on the `403` page that says they wait for one (`tenancy.waiting`) | A freelance writer who verified their address before an editor added them; `tests/panel/accounts_test.go` | The writer reads that they wait rather than a bare refusal. |

### Navigation

| Feature | Place | Why there |
|---|---|---|
| Groups that fold away, one collapsed at first (`navigation.NewGroup`, `Collapsible`, `Collapsed`) | The desks (`admin/navigation.go`); `tests/panel/navigation_test.go` | Each role works at one or two desks, and most staff never open Administration. |
| A resource's icon, group, sort and parent item, and resources outside the sidebar (`NavigationIcon`, `NavigationGroup`, `NavigationSort`, `NavigationParentItem`, `WithoutNavigation`) | The posts with the sections under them, the desks' resources, and the tags, reached through posts; `tests/panel/navigation_test.go` | The sidebar reads as the magazine's desks. |
| A cluster with its path, landing page, breadcrumbs and sub-navigation, ordered by its members' sorts (`halogen.NewCluster`, `Cluster`, `NavigationSort`) | Website (`admin/navigation.go`): Settings first (`NavigationSort(1)`), then the plugin's Redirects and Check a link; the cases `pages/schema-page-submit` and `pages/plugin-resource-in-cluster`, `tests/panel/website_test.go` | One Administration item opens the website's settings and its links, and Settings lead its sub-navigation. |
| The panel's own items: a URL from a typed target, a link in another tab, each shown by an ability (`navigation.NewItem`, `URLFunc`, `OpenURLInNewTab`, `VisibleFor`) | "New post" (`policies.CreatePost`), "Analytics" (`policies.ViewAnalytics`), and the plugin's "Search Console"; `tests/panel/navigation_test.go`, `tests/panel/plugins_test.go` | Writers start a post from wherever they are, and the editors read the website's analytics and its crawl errors on their own sites. |
| A page's badge that a function counts (`NavigationBadgeFunc`) | The Calendar: the meetups of the week; `tests/events/calendar_test.go` | Organisers and writers plan around the week's meetups. |
| A menu item that leads into another panel (`navigation.NewMenuItem`, `URL`, `VisibleFor`) | "Contributor portal", `/write` (`policies.ViewPortal`); `tests/panel/user_menu_test.go` | A writer goes from the newsroom to the portal in the same session. |

### Security, delivery and tooling

| Feature | Place | Why there |
|---|---|---|
| A strict Content Security Policy with a nonce on each response, the broadcast server's origin in `connect-src`, OpenStreetMap's tiles in `img-src`, and reports to the panel (`ContentSecurityPolicy`, `ContentSecurityPolicyReportToPanel`) | The admin panel; the case `security/content-security-policy`, `tests/panel/csp_test.go` | A script that reaches a post never runs in an editor's browser, and whatever the policy refuses lands in the newsroom's log. |
| Uploads that need the ability of what they serve, the per-user throttle, `FilesDisk("local")` and `MaxPendingUploadBytes` | The covers, the content's images, the venues' photos, the speakers' headshots, the sponsors' logos, the decks, the portrait and the title's logo; the cases `uploads/cover` and `uploads/private-cover`, `tests/posts/uploads_test.go`, `tests/events/slides_test.go` | An upload serves what it was made for alone, and abandoned drafts can't fill the newsroom's disk. |
| An upload that a save takes only from the session that made it, within its day | The post's cover; `tests/posts/uploads_test.go` | A token copied out of one writer's browser fills nobody else's post. |
| A boolean field that refuses a value that isn't a boolean, as the request sent it | The post's published toggle; the case `writes/toggle-value` | A form that submits "on", as an HTML checkbox does, never publishes a post. |
| Encrypted columns under a fixed test key | `models.User`'s second factor, `tests.New` | A seeded copy left by an earlier run still decrypts. |
| PostgreSQL, MySQL, MariaDB and SQLite through the drivers that the application lists (`laravel.Options.Drivers`) | `bootstrap/app.go`; CI's `go-databases` job | The publisher hosts the magazine on whichever database its host offers. |
| `halogen:doctor`, with `--strict` and `--json`, and the readiness route (`console.Commands`, `ReadinessRoute`) | `bootstrap/app.go`, `admin/panel.go`; `tests/panel/doctor_test.go` | A deploy sends traffic to a release once its tables, its queue and its disks pass the checks. |
| A request's stages in spans of their own (`halogen.authorize`, `halogen.validate`, `halogen.write`, `halogen.query`) | Every resource's pages and actions; `tests/posts/trace_test.go` | A slow save shows which stage took the time, and never the post's words. |
| Lazy props for the list's records and a record page's option labels, file URLs, action states and form actions | The posts' list and pages; `tests/posts/query_counts_test.go`, `tests/posts/view_test.go` | The bell, the badges and the weekly chart reload without reading a post. |
| The navigation, the user menu and the creatable resources as once props, keyed by the user, the title, the locale and the catalog | The sidebar, the user menu and the palette; `tests/panel/navigation_test.go`, `tests/panel/palette_test.go` | A staff member moving between pages keeps the sidebar that the browser holds. |
| A deterministic seed with the Rust edition's keys, and the files that its rows name on their disks | `database/seeders`; `tests/conformance` | A case names keys, slugs and counts that hold in both editions, and every seeded file opens. |

### Resources

| Feature | Place | Why there |
|---|---|---|
| Policies by `Role`, each holding every ability its resource's pages need | `policies`; `tests/tenancy/smoke_test.go` | A persona is a role, and no operation is open because its ability was left out. |
| The smoke test of a resource (`halogentest.AssertResourceSmoke`) | The posts, sections, tags and subscribers in `tests/tenancy/smoke_test.go`, the meetups in `tests/events/speakers_test.go`, the venues in `tests/events/venues_test.go`, the issues in `tests/audience/sections_test.go` | Each resource is walked through by the role that runs it, and kept from the roles that its policy keeps out. |
| Simple resources (`Simple`) | `admin/tags.go`, `admin/categories.go`; `tests/tenancy/smoke_test.go` | A tag and a section need no page of their own. |
| A record title attribute (`RecordTitleAttribute`), and a resource's own slug and labels (`Slug`, `ModelLabel`, `PluralModelLabel`, `NavigationLabel`) | Every resource; the staff at `/staff`, each a "staff member", and the agenda's "Agenda"; `tests/staff`, `tests/events/agenda_test.go` | Editors call each record by the name the magazine uses, and speak of staff, never of users. |
| A query scope (`QueryFunc`) | The posts and the staff for a writer, and the portal's drafts; the case `relation-managers/related-scope` | A writer reaches their own posts and record alone. |
| `Clone`, `NavigationIcon`, `WithoutCreatePage` and `PageHeadingFunc` | Archived posts (`admin/post_pages.go`) under the archive icon; `tests/posts/archive_test.go`, `tests/panel/navigation_test.go` | Editors correct posts published more than 90 days ago, and the shelf takes no submissions. Its own icon tells it from Posts in the sidebar. |
| A resource over a record store (`NewStoreResource`, `StoreFinder`, `StoreUpdater`, `StoreDeleter`, `StoreVersioner`) | Newsroom → Media (`admin/media.go`, `stores/media.go`); the case `lists/media`, `tests/comments/media_library_test.go`, `tests/comments/media_store_test.go` | The articles' images are files on a disk, not rows. |
| A create's hook that refuses the write (`BeforeCreate`) with a conflict | The posts' cap of `admin.MaxDrafts`, 20 unpublished posts a writer keeps, which the portal's drafts keep too; `tests/posts/drafts_test.go`, `tests/tenancy/portal_test.go` | A writer finishes or drops a draft before starting another, while the editors' drafts are the magazine's own. |
| Hooks that change what a fill, a create and a save read or write (`MutateBeforeFill`, `MutateBeforeCreate`, `MutateBeforeSave`, `FormData`) | The post's reading time and `publishNow`; `tests/posts/content_test.go`, `tests/posts/runs_test.go` | A post opens with a reading time to keep, and a post published without a date goes out at once. |
| Hooks after a write (`AfterCreate`, `AfterSave`, `AfterDelete`), whose refusal rolls the write back, and a delete that a hook refuses (`BeforeDelete`) | The post's `uniqueSlug` and `deleteCover`, the staff's `handedOver`; `tests/posts/saves_test.go` | Two posts of a title never share an address, and a staff member's posts are handed over first. |
| A model hook that reads the acting user and refuses with the policy's words | `models.Post`'s `Creating` and `Updating`; `tests/staff/relation_managers_test.go` | Only an editor chooses a post's reviewer, through any form or manager. |
| A resource outside the panel's transactions (`WithoutDatabaseTransactions`) | The subscribers; `tests/audience/subscribers_test.go` | The opt-in mail that a create sends mustn't wait on a transaction. |
| Version tokens and the conflict flash (`Version`) | `admin/posts.go`; the case `writes/conflict`, `tests/posts/saves_test.go` | An editor and a writer co-edit a post, and neither overwrites the other. |
| A form locked for a reason (`FormLockedFunc`) | The issues, once sent; `tests/audience/issues_test.go` | A sent issue can't change. |
| A nested resource (`ParentResource`) | The agenda items under their meetup (`admin/agenda_items.go`); the case `nested/bulk-action`, `tests/events/agenda_test.go` | A meetup's programme is planned slot by slot on its own pages. |
| Staff creation through invitations | `policies.InviteStaff`, `admin.InviteStaff` | Each colleague chooses their own password. |

### A resource's pages

| Feature | Place | Why there |
|---|---|---|
| `RecordSubNavigation` with `View`, `Edit`, `Relation`, `Page` and `Resource`, as tabs above the page (`SubNavigationPosition(schema.SubNavigationPositionTop)`) | Posts, staff and meetups in `admin/panel.go`; the case `resources/record-pages`, `tests/staff/contact_details_test.go`, `tests/events/agenda_test.go`, `form-width.spec.ts` | Staff reach each page their role allows. |
| `Abilities` and `Allows` on the current panel | Staff → Access (`admin/access.go`); the case `resources/access` | An admin checks a colleague's grants. |
| `ParentNavigationBadgeFunc` | Meetup → Agenda; the case `resources/parent-badges`, `tests/events/agenda_test.go` | Organisers see how many slots still need their speaker's word. |
| `MaxContentWidth(schema.WidthFull)` with sticky form actions, and `Autosave(5 * time.Second)` | The posts' pages; `tests/posts/snapshots_test.go`, `tests/posts/saves_test.go` | The list's many columns use the window, and a writer's edit is saved as they pause. |
| A create page filled from its URL (`?fill[..]`) | The posts; `tests/posts/form_test.go` | A link from elsewhere starts a post with its headline and tags. |
| A save's own toast with an action (`SavedNotificationFunc`) and the create's redirect to the list (`CreatePageRedirectFunc`) | The posts' live saves; the subscribers; `tests/posts/saves_test.go`, `tests/audience/subscribers_test.go` | Whoever saves a live post knows readers see it, and the team adds one reader after another. |
| Header actions of the list, the edit page and the View page (`IndexHeaderActions`, `EditHeaderActions`, `ViewHeaderActions`) | The posts, the issues and the portal's drafts; the case `actions/resource-action`, `tests/posts/actions_test.go` | An editor syncs the partners' feed from the list and publishes the post they read. |
| A record page with a form (`halogen.NewRecordPage`, `MountFunc`, `SubmitFunc`, `UniqueIn`) | Staff → Contact details (`admin/staff_contact.go`); the case `resources/record-page-unique`, `tests/staff/contact_details_test.go` | Editors keep a colleague's address current apart from the profile. |

### Form fields

| Feature | Place | Why there |
|---|---|---|
| `TextInput`, `MaxLength`, `Autofocus` | Post `title`; `tests/posts/form_test.go` | A writer types the headline first. |
| `Email`, `Unique`, `MutateDehydratedStateFunc(strings.ToLower)` | Staff `email`, Subscriber `email`; `tests/audience/subscribers_test.go` | A reader subscribes to each title once, in any case. |
| `Tel`, `URL`, `Datalist`, `Autocapitalize`, `Autocomplete`, `Integer`, `MinLength`, `OneOf` | The venue's phone, website, city, postcode and country; `tests/events/venues_test.go` | Organisers keep a venue's address as an envelope writes it. |
| `Rules(rule.AlphaNum)`, `Rules(rule.AlphaDash)`, `Rules(rule.Timezone)` | Tag `handle`, Speaker `github`, the title's slug, the contact details' time zone | A hashtag holds no dash, and a time zone is one the panel can show times in. |
| Number inputs with bounds and a suffix, and a money input | Reading time, fee, capacity, a speaker's minutes, an agenda item's minutes | A reading time is between a minute and ten hours, and a fee is never negative. |
| `Textarea`, `Autosize`, `RequiredIf`, `BelowContent(form.NewCharacterCountSlot())` | The post's excerpt; `tests/posts/form_test.go` | A post can't be ready without its teaser. |
| `Select` with `EnumOptions` and `DisabledOn(schema.OperationEdit)` | The staff's role | A role is chosen when a colleague joins. |
| `Relationship`, `Preload`, `OptionLabelFunc`, `CreateOptionForm`, `EditOptionForm` | Meetup `venue_id`, Post `tags`; `tests/events/venues_test.go`, `tests/comments/tags_test.go` | A moderator books a venue while scheduling a meetup, and an editor tags a post without leaving it. |
| A relationship select within its related resource's scope | Post `category_id`; the case `protected-state/relationship-scope` | A post files under a section of its own title. |
| A relationship select narrowed, searched and drawn for the editor (`QueryFunc`, `SearchableColumns`, `OptionLabelFunc`, `OptionImageFunc`, `EditableFor`, `VisibleWhen` with `IsIn`) | Post `reviewer_id`, among the verified staff, while the post is in review or ready (`policies.AssignReviewer`); `tests/posts/reviewers_test.go` | Editors pick a reviewer by name or email, each shown with their email and portrait, and writers see whom an editor chose. |
| A select whose options follow another field (`OptionsFunc`) | Post `subcategory_id` | The subsection belongs to the chosen section. |
| `NewBelongsToManySelect` and `NewTreeSelect` with `IgnoreRecord` | Post `tags`; Category `parent_id`; `tests/posts/form_test.go`, `tests/comments/categories_test.go` | Tags sync in the save, and a section never nests under itself. |
| `ToggleButtons` (`EnumOptions`, `Colors`, `Icons`, `Grouped`, `Multiple`, `Tooltips`, `HiddenButtonLabels`, `Boolean`) | Post `stage`, Venue `amenities`, Issue `track_opens` | A stage keeps one color and icon, and amenities read as their icons. |
| `Radio` with `Descriptions`, `Inline`, `Boolean` and `DisabledOptionsFunc` | Post `visibility` and `comments_enabled`, Issue `status` | Three choices, each with who reads the post, and an issue is sent by Send alone. |
| `CheckboxList` with `Columns`, and its belongs-to-many form (`NewBelongsToManyCheckboxList`, `Searchable`) | Subscriber `interests`; the staff's Beats; `tests/staff/profile_test.go` | A reader picks their editions, and an editor ticks the sections a colleague covers. |
| `Checkbox.Accepted` with `VisibleWhen(form.Field(&p.Cover).Filled())`, and `Toggle` with a helper text | Post `cover_licensed`; Agenda item `confirmed` | A cover needs its rights, and a confirmed slot can move but not go. |
| `ColorPicker`, `Swatches` | Category `color` and the title's accent | A section's accent comes from the theme's palette. |
| Date and time pickers with bounds, zones and steps (`DateTimePicker`, `DatePicker`, `TimePicker`, `DateRangePicker`, `MinDate`, `AfterDate`, `MinutesStep`, `Timezone`, `DefaultFunc`) | The post's publication and expiry, the issue's send time, the meetup's "When", the agenda's start | Meetups keep Hanoi time, and the newsletter goes out on Monday mornings. |
| `Hidden` with `FillOnCreateFunc` or a `Default` | Post `user_id`, Subscriber `source` | A post is its creator's, and a reader added by the team is told apart. |
| `FileUpload` as an image, an avatar and a list, on private and public disks, with its rules | The cover, the portraits, the venue's photos, the title's logo and the meetup's decks; the cases `uploads/cover` and `uploads/private-cover`, `tests/posts/uploads_test.go`, `tests/events/slides_test.go` | Licensed photos stay private, and the decks keep their speakers' names. |
| `RichEditor` on HTML, with custom blocks, mentions and private attachments, and on TipTap JSON with `MergeTags` | Post `content`, Meetup `description`, Issue `intro`; `tests/posts/content_test.go`, `tests/posts/rich_content_test.go`, `tests/audience/queued_test.go` | An article's tables and meetup cards, a short public blurb, and a note that greets each reader by name. |
| `KeyValue` that a policy shows | Venue `details` (`policies.ViewVenueDetails`); `tests/events/venues_test.go` | The door code stays with the community team. |
| `Repeater` and `Builder`, with uploads in their items | Meetup `speakers`, Issue `sections`; `tests/events/speakers_test.go`, `tests/audience/sections_test.go` | Speakers take the stage in order, and an issue pays for itself with one sponsor at most. |
| `CodeEditor` | The settings' "Structured data" | The publisher's JSON-LD is edited as the JSON it is. |

### Field behaviour and layouts

| Feature | Place | Why there |
|---|---|---|
| `NewFlex().From(schema.ContainerSize3XL)`, `WithoutGrow`, `Form.TableOfContents` | The post form; `tests/posts/form_test.go` | A writer writes in a column of a readable measure, with its sections a click away. |
| `Section` with `Description`, `Icon`, `Compact`, `Collapsible`, `Collapsed`, `Aside` and `InlineLabel` | The post's "Publishing" and "Search engines"; the settings' "Publication" | When and to whom readers see the post sit together, and a settings page reads down its headings. |
| `Grid`, `Fieldset` with a `FusedGroup` | The post's stage and tags; the venue's Address; `tests/events/venues_test.go` | A writer sets the stage beside the tags, and a postcode and city read as one line. |
| `Tabs` read down the side (`Vertical`), with a tab's count of its field's items (`Tab.BadgeCount`) | The staff form: Profile, Security, Beats, whose badge counts the ticked beats (`admin/mfa.go`); `tests/staff/profile_test.go` | A person's settings read best as a list down the side. |
| `Wizard`, `SkippableOn(schema.OperationEdit)`, `NewStep` | The issue's Compose, Sections and Schedule; `tests/audience/issues_test.go` | Each step validates before the next opens. |
| `Callout` with a status and an `UnorderedList` | The issue's Schedule step and the portal's sign-up | The send time is Hanoi's, and the sign-up tells a writer that an editor adds them to a title. |
| A field that a policy hides (`VisibleFor`) or locks (`EditableFor`) | The fee, the featured flag, the venue's details; the category, the subcategory, the published flag and its date, the reviewer; the case `protected-state/forged-values`, `tests/posts/form_test.go` | Only an admin sees what a writer earns, and an editor files and publishes a contributor's post. |
| A field that an expression shows or requires (`VisibleWhen`, `RequiredWhen`), never written while hidden | The publication date; the issue's send time; the case `protected-state/hidden-by-expression` | A draft has no publication date. |
| A live field's server hook (`AfterStateUpdated`, `form.State.Get`, `State.Set`) | Meetup `venue_id`, which fills `capacity` with the venue's (`admin/meetups.go`); `tests/events/reactivity_test.go` | A meetup fills the room it is in, and the organiser can still lower the capacity. |
| A disabled field with a Markdown hint, its icon and its tooltip | The canonical URL, "Set on **import**" | Only the posts import sets the original's URL. |
| Unique fields within the title, a unique rule over the rows a callback keeps, and a page's unique rule (`UniqueWhere`, `ValidationMessage`, `UniqueIn`) | The tag's name and handle, the section's slug and name, the issue's number, and Register publication's slug; `tests/comments/categories_test.go`, `tests/tenancy/membership_test.go` | Two tags with one name, or two titles at one address, would confuse the website. |
| `DeriveFrom` and live validation over Precognition (`LiveValidation`) | The tag's handle, the section's slug, the post's SEO title; the case `precognition/validate-only` | A taken slug shows its error as the editor leaves the field. |
| Entries in a form, on edit and on the View page alone (`entries.NewTextEntry`, `NewComputedTextEntry`, `VisibleOn`) | The post's created date and word count; the profile's email verification; `tests/staff/profile_test.go` | A writer sees how long their post is as they edit it. |

### Columns

| Feature | Place | Why there |
|---|---|---|
| Text columns with a weight, a font, a size, an icon from a function and their card places | The posts' headline and slug; `tests/posts/columns_test.go` | A pinned post is told at a glance, and on a phone the card shows its headline, stage, author and date. |
| Badge columns with labels and colors (`Badge`, `Labels`, `Colors`) | The posts' stage, the staff's role, the subscribers' status, the redirects' status | A status reads as the newsroom names it. |
| Searchable, sortable relationship text (`NewRelationshipTextColumn`) | Author on the posts | Editors find stories by the writer's name. |
| Select columns, a searchable relationship select and fixed choices (`NewSelectColumn`, `Relationship`, `SearchableOptions`, `Options`) | Category on posts, Status on comments; `tests/posts/editable_cells_test.go`, the cases `lists/select-column-relationship` and `editable-columns/category` | An editor files a post and a moderator changes a reply's status from the list. |
| A date column with its distance on hover, in a zone of its own (`SinceTooltip`, `Timezone`) | The posts' publication date, the meetups' start, the issues' send time | Editors read when a post went out, and the events keep the city's clock. |
| A money column that a policy shows (`Money`, `Default(0)`, `VisibleFor`) | The posts' fee; `tests/posts/columns_test.go` | Only an admin sees what the magazine pays. |
| Related counts, existence, sums and averages (`NewCountTextColumn`, `NewExistsTextColumn`, `NewSumTextColumn`, `NewAvgTextColumn`) | Posts by tag, section and writer, comments per post, staff fees; `tests/staff/columns_test.go`, `tests/comments/aggregates_test.go`, the case `resources/related-trash` | Staff compare contributions, and a trashed comment leaves the totals. |
| Image columns on private and public disks, circular, stacked and limited | The posts' cover, the staff's portraits, the venues' photos; the case `uploads/private-cover` | A licensed cover shows only to who may view the post. |
| A copyable column with a prefix, a limit, a placeholder and the time since (`Copyable`, `Prefix`, `Limit`, `Placeholder`, `Since`) | The tags' handle, the issues' number and subject, the redirects' old link, post and kept date | Editors copy a hashtag or an old link, and a kept link with no post reads as an editor's. |
| `Toggleable` columns and an icon column (`NewIconColumn`, `Boolean`, `Icons`, `Colors`) | The staff's email and reading time; Published on posts; a venue's meetups' kind | Each editor keeps the columns they read, and a meetup's kind reads as its icon. |
| `ToggleColumn`, `TextInputColumn` and `CheckboxColumn` with version checks, and under a parent | Featured, Reading time and Comments open on posts; Confirmed on the agenda; the cases `nested/cell-write` and `nested/other-parent` | Admins pin stories and writers correct reading times from the list. |
| A custom column in a collapsed panel | `LocationColumn` on venue cards; `tests/events/venue_map_test.go` | Organisers check the map while the list stays compact. |

### Filters

| Feature | Place | Why there |
|---|---|---|
| `NewTrashedFilter` and a date filter with a time | Comments; the cases `resources/soft-deletes` and `lists/date-filter` | Editors look into the trash and narrow the queue by arrival. |
| Ternary, multiple select and relationship filters within the related scope (`NewRelationshipSelectFilter`, `Preload`, `EmptyOption`, `QueryFunc`, `OptionLabelFunc`) | The posts' published, stage, author and section; the case `lists/filters`, `tests/posts/list_test.go` | Editors list a writer's posts, or the posts no section holds. |
| A ternary filter under its own name (`Name("verified")`) | The staff's "Email verified"; `tests/staff/columns_test.go` | An editor finds who never confirmed their address. |
| Query filters with their forms and chips (`NewQueryFilter`, `NewQueryTernaryFilter`, `NewFormQueryFilter`, `ResponsiveColumns` with each field's `ColumnSpan(1)`, `QueryFunc`, `IndicatorsFunc`) | The posts' My posts, Has comments and Reading time, whose From and To sit side by side at every width; the case `lists/query-filters` | A writer finds their posts, and an editor a short read. |
| Filters on a grid in a wide modal (`FiltersLayout`, `FiltersFormWidth`, `NewResponsiveFiltersGrid`) | The posts | Editors combine several filters at once. |
| A query builder beside deferred filters in a collapsible form (`NewQueryBuilder`, `DeferFilters`, `FiltersLayoutBeforeContentCollapsible`) | The subscribers; the case `lists/query-builder` | The audience desk segments the readers for a sponsor's edition. |

### Tabs, sorting and grouping

| Feature | Place | Why there |
|---|---|---|
| Tabs by a filter, a constraint or a query, each with an icon, with counts in a deferred prop (`NewTab`, `Icon`, `Filter`, `Constraint`, `QueryFunc`, `BadgeCount`, `BadgeColor`) | The posts' All, Needs review and Scheduled; the comments' Pending, Approved and Spam; the case `lists/tab-counts` | The editors' queue is the posts in review that nobody took on. |
| A list that follows a host's event on its title's channel, and otherwise polls (`LiveOnChannel`, `Poll`, `PollingToggle`) | The comments' queue on `comments.forge`; `tests/comments/realtime_test.go` | A reader's comment reaches the moderators as they work. |
| Default sorts of one and two levels (`DefaultSort`, `DefaultSortBy`), nulls last, case-insensitive text and a binary collation (`SortCollation(table.CollationBinary)`) | The posts by stage and date, the agenda by position, the images newest first, the redirects' old links; the case `lists/sort-and-pages`, `tests/posts/list_test.go` | A list reads in the workflow's order, and `/Rust` and `/rust` stay two old links. |
| Groups by a column and a relation, and descending date groups (`Groups`, `NewGroup`, `NewRelationshipGroup`, `NewDateGroup`) | The posts by stage or section; the comments by day; the case `lists/group` | The desk plans the front pages by section. |
| `Reorderable` with `Policy.Reorder` | Sections; `tests/comments/reorder_test.go` | Editors set the menu order. |
| Totals over a page, a group and the list (`Summarize`, `NewSum`) | Fees on posts; the case `lists/summaries`, `tests/posts/summaries_test.go` | The budget counts every matching fee. |

### Search

| Feature | Place | Why there |
|---|---|---|
| Global search over field pointers with details and eager loading (`GloballySearchableAttributes`, `GlobalSearchResultDetailsFunc`, `ModifyGlobalSearchQueryFunc`) | Posts, staff, subscribers, meetups, agenda items and venues (`admin/globalsearch.go`); the case `global-search/staff-by-role`, `tests/panel/globalsearch_test.go` | Staff jump to a record from any desk, within their role and title. |
| Searchable columns, through a relation and on hidden columns (`Searchable`), and a phrase in one column (`WithoutSplitSearchTerms`) | Every list; the comments' author and body; the case `lists/search` | Each list finds a record by the words the newsroom remembers. |
| A search that folds case and accents, and one that keeps them (`WithoutSearchFolding`) | The subscribers' names; the redirects' old and new links; `tests/audience/subscribers_test.go` | Readers' names are typed with and without accents, and a path is searched as written. |
| A trigram search and a search of its own on a column (`SearchModeTrigram`, `SearchableIndividually`) | The subscribers; `tests/audience/search_test.go` | Support finds a reader among a million by part of an address. |
| A full-text search (`SearchModeFullText`, `SearchLanguage`) | The posts | Editors find a story by words in its text. |

### Pagination and counts

| Feature | Place | Why there |
|---|---|---|
| Simple pages and cursors (`SimplePaginate`, `CursorPaginate`) | A staff record's Posts and Reviews; the cases `lists/cursor` and `lists/per-page` | An editor pages back through assignments without recounting. |
| Infinite scrolling and partial reloads by route key (`InfiniteScroll`) | Comments; the cases `lists/scroll` and `lists/cell-write-row` | The queue appends pages as a moderator reads. |
| A count that stops at a limit and a list loaded after its frame (`CountLimit`, `LazyLoaded`, `halogentest.LoadTable`) | The subscribers; `tests/audience/search_test.go`, `tests/audience/subscribers_test.go` | The team searches a million readers rather than reading them through. |

### Rows, selection and the list's look

| Feature | Place | Why there |
|---|---|---|
| A row that expands to an infolist, one at a time (`Expand`, `ExpandSingle`) | The comments' queue | A moderator reads a long comment without leaving the queue. |
| A row tinted by its record (`RecordColorFunc`) | Comments, spam in danger (`admin/comments.go`); `tests/comments/scroll_test.go` | A moderator tells spam at a glance. |
| A list read-only for the users an ability allows, enforced on the server (`ReadOnlyFor`) | Posts, for a viewer (`policies.ReadPostsOnly`); `tests/posts/read_only_test.go` | Board members read the list, and nothing on it writes for them. |
| A header action offered in the empty state (`EmptyStateAction[SyncPartnerFeed]`) | Posts; `tests/posts/read_only_test.go` | An empty list offers to pull the syndication partners' feed. |
| A column group, a column manager in a modal and rows that select without a bulk action (`NewColumnGroup`, `ColumnManagerLayout`, `ColumnManagerColumns`, `Selectable`) | The posts' Publishing group | An editor reads what is live and until when. |
| Cards from a container size (`ColumnsLayout`, `NewSplit`, `NewStack`, `ResponsiveContentGrid`) and a list sent whole (`ClientSide`) | The venues and the sections; `tests/events/venues_test.go`, `tests/comments/categories_test.go` | An organiser recognises a venue by its photos, and a handful of sections sorts with no request. |
| Striped rows | The subscribers | A long list of addresses reads row by row. |

### Kept queries and saved views

| Feature | Place | Why there |
|---|---|---|
| Saved views, private or shared, one default per user, per title (`Panel.SavedViews`, `savedviews.New`, `Policy.ShareViews`) | The posts' views and the moderator's "My spam sweep"; the case `lists/saved-view-of-another-owner`, `tests/posts/saved_views_test.go` | A writer keeps their own queue, and the desk shares the week's plan. |
| Saved views across a nested resource's parents | Agenda; the case `nested/saved-views`, `tests/events/agenda_test.go` | Organisers reuse a search from any meetup. |
| A list without its query kept and without saved views (`WithoutQueryPersistence`, `WithoutSavedViews`) | The subscribers | A segment is built for one send. |

### Exports and imports

| Feature | Place | Why there |
|---|---|---|
| An export with columns the list doesn't show (`Export`, `export.New`, `export.NewColumn`, `export.NewRelationshipColumn`) and the user's choice of columns | The posts; `tests/posts/transfers_test.go` | Editors plan the week in a spreadsheet and send the partners theirs. |
| A queued workbook or a CSV file (`Formats(xlsx.Workbook{}, export.CSV{})`) under the policy's export ability, and an export of the selection | The subscribers; the cases `exports/queued` and `exports/forbidden`, `tests/audience/exports_test.go` | The mailing service wants a workbook, and the list leaves the panel only through the community team. |
| An import that files a record by a column with a fallback and a cast (`Import`, `imports.New`, `ResolveRecord`, `imports.NewRelationshipColumn`, `CastFunc`) | The posts' partner feed; `tests/posts/transfers_test.go` | Importing the same feed again updates its articles. |
| An import that updates what it finds, guesses its headers, keeps blank cells and runs as a durable workflow (`FillOnCreate`, `Guess`, `IgnoreBlankState`) | The subscribers' sign-up sheets; the cases `imports/import` and `imports/example`, `tests/audience/imports_test.go` | A sheet of thousands survives a restarted worker. |

### Indexes

| Feature | Place | Why there |
|---|---|---|
| Engine-specific DDL: `unaccent` and `immutable_unaccent`, the posts' full-text index, the subscribers' trigram indexes, `posts_fts` on SQLite, and the collaborative drafts' `longblob` on MySQL and MariaDB | `database/migrations/search.go`, `newsroom.go`, `halogen.go` | The lists' searches read them, as the Rust edition's do. |
| A plugin's table with its own indexes and collation, and the host's foreign key to it (`schema.Alter`, `Foreign`, `References`, `CascadeOnDelete`) | `redirects` (`plugins/redirects/migrations`), with `utf8mb4_bin` paths on MySQL and MariaDB, and `2026_12_12_090000_constrain_redirects_to_posts` (`database/migrations/newsroom.go`), which keeps the key that an older database's table already holds; `tests/panel/plugins_test.go` | A deleted post's kept links go with it, while the editors' redirects stay. |

### Entries (View pages)

| Feature | Place | Why there |
|---|---|---|
| Text entries with a size, a weight, a badge, a line clamp, a limit, a placeholder, a copy button, sanitized HTML, a date and its distance | The post's View page; `tests/posts/view_test.go` | Colleagues read the post as readers meet it. |
| A computed entry as a bulleted list, a badge with labels and colors, an inline label with an icon, and the time since (`NewComputedTextEntry`, `List`, `Bulleted`, `InlineLabel`, `Since`, `DateTimeTooltip`) | The subscriber's View page: their address, status, editions, source and confirmation (`admin/subscribers.go`); `tests/audience/subscribers_test.go` | Support reads a reader whole on their page. |
| A count of related records (`NewCountTextEntry`) | The venue's "Meetups booked" (`models.Venue`'s `MeetupsCount`); `tests/events/venue_meetups_test.go` | The community team sees how busy a venue is at a glance. |
| Relationship entries as limited badges, and repeatable entries over a relation | The post's tags and comments; the venue's meetups; `tests/posts/view_test.go`, `tests/events/venues_test.go` | A post's topics and what a venue has hosted read on its page. |
| Icon entries and image entries on private and public disks | The post's published flag, visibility and cover; the venue's photos; `tests/posts/uploads_test.go` | A licensed cover reaches its readers by a URL that expires. |
| Entries that a policy shows, as money in a locale of its own (`VisibleFor`, `Money("VND")`, `Locale("vi-VN")`) | The post's fee; the venue's details; `tests/posts/view_test.go` | Only the admins who pay the writers see what a post earns. |
| A record action in a section's header (`HeaderActions(entries.HeaderAction[Publish]())`) | Publish in the post View's "Publishing" heading (`admin/post_view.go`); `tests/posts/view_test.go` | An editor publishes from the heading of when the post runs. |
| An entry's suffix action (`SuffixAction[ChangeAuthor]`, `SuffixURLAction`) | The post's Author and canonical URL; `tests/posts/view_test.go` | An editor hands a post over, or checks the original, from the value it changes. |
| A section that loads once it shows (`Lazy`) | The post's "Dates, words and comments" | The thread and the word count load for whoever opens them. |

### Actions

| Feature | Place | Why there |
|---|---|---|
| A record action as a type, with a confirmation, a modal's field, a description over the record and a key binding, shown on the records a function keeps | Publish; the case `actions/record-action`, `tests/posts/actions_test.go` | An editor publishes a writer's post at once, or at the time the modal sets. |
| An action whose trigger follows the record (`LabelFunc`, `IconFunc`, `ColorFunc`), with the action's own words for a refusal (`AuthorizationNotification`, `AuthorizationMessage`), in a group's section (`NewActionGroup`, `Label`) | Feature in the post rows' Editorial section (`admin/feature.go`); `tests/posts/feature_test.go` | One action pins a published post or takes it down, and a writer learns that featuring is an editor's call. |
| An action authorized per record, hidden from a user it denies | Publish and Submit for review; the case `actions/denied-action`, `tests/tenancy/portal_test.go` | A contributor's post waits for an editor. |
| A queued record action with its job, toast and database notification (`Queued`) | Send on the issue's View page; `tests/audience/queued_test.go` | The send reaches thousands of readers. |
| An extra footer action, a run from the version shown, and a precognitive run (`ExtraFooterAction`, `RequiresVersion`) | Schedule instead beside Publish; Publish, Publish selected and Delete; `tests/posts/actions_test.go`, `tests/posts/runs_test.go` | An editor publishes the version they reviewed. |
| A modal that uploads files, and a download (`Downloads`, `action.Download`) | Upload slides; Download fee statement; `tests/events/slides_test.go`, `tests/staff/fee_statement_test.go` | Decks join a meetup after the night, and accounts reconcile an invoice. |
| A resource action, a URL action and groups (`NewResourceAction`, `NewURLAction`, `NewActionGroup`) | Sync partner feed, Open original, the rows' menus and the Settings' Tools; the case `actions/url-action`, `tests/panel/settings_test.go` | The rarer actions stay a click away. |
| The built-in Replicate with the fields it leaves out and the dates it moves (`NewReplicateAction`, `ExcludedAttributes`, `MutateRecordDataFunc`) | "Duplicate as next month's meetup" in the meetups' row menu (`admin/meetups.go`); `tests/events/replicate_test.go` | Most meetups come back monthly, without this month's slides. |
| Icon buttons in a color with a tooltip, joined in one group (`IconButton`, `Color`, `Tooltip`, `ButtonGroup`) | Approve in success and Mark as spam in warning on the comments' rows (`admin/comments.go`) | The queue's actions fit in a narrow row, and the pair reads as one decision, show it or hide it. Spam's warning color sets it apart from a deletion, which puts the comment in the trash. |
| The built-in Edit, View and Delete, and a relationship select in an action | The resources' rows; Change author; `tests/staff/change_author_test.go` | A writer deletes an unpublished post of their own, and an editor reassigns a story. |
| A record action that reads the selection (`AccessSelectedRecords`) and the second factor's reset | Copy category to selected; Reset multi-factor authentication; the case `lists/copy-category`, `tests/staff/mfa_test.go` | Writers file a series under one section, and an admin helps a colleague who lost a device. |

### Bulk actions

| Feature | Place | Why there |
|---|---|---|
| A bulk action that runs on each record in its own transaction, skips with a reason and reports outcomes, ten runs a minute (`NewBulkAction`, `action.Skip`, `RateLimit`) | Publish selected; the case `actions/bulk-action`, `tests/posts/runs_test.go` | An editor publishes the ready posts of a selection. |
| Queued bulk and collection actions with progress, cancellation and notifications (`Queued`, `NewBulkCollectionAction`) | Unsubscribe, Email the selected subscribers; the case `actions/queued-collection`, `tests/audience/queued_test.go`, `tests/audience/selection_test.go` | The team unsubscribes a closed list's readers. |
| The built-in bulk Delete on a nested resource, and `Atomic` with `action.Fail` | The agenda's toolbar; Add speakers to selected meetups; the case `nested/bulk-action`, `tests/events/tour_test.go` | A confirmed slot stays, and a tour needs a place at every stop. |

### Soft deletes, undo and outcomes shown at once

| Feature | Place | Why there |
|---|---|---|
| `SoftDeletes`, `Restore` and `ForceDelete`, on a record and on a selection | Comments (`admin/comments.go`, `policies/comments.go`); the case `resources/soft-deletes`, `tests/comments/trash_test.go` | A moderator removes a comment, an editor restores it, and only an admin erases it. |
| `Undoable` runs with optimistic row patches | Approve and Mark as spam, alone and on a selection; the case `resources/undo`, `tests/comments/trash_test.go` | Moderators work down the list without waiting, and can reverse an approval once. |
| A record action's modal of the record's entries, with a heading over the record and the version the queue showed (`Content`, `ModalHeadingFunc`, `RequiresVersion`) | Approve; `tests/comments/approve_test.go` | A moderator reads the comment whole before it shows on the website. |

### Form actions

| Feature | Place | Why there |
|---|---|---|
| A form action in a section's header that sets fields of the form's state (`action.NewFormAction`, `Section.HeaderActions`, `form.State.Set`) | The publish button beside the post form's Publishing heading; `tests/posts/runs_test.go` | An author or an editor turns Published on and dates it in one click. |
| A form action beside a field of a schema page, throttled, with its own toast over the limit (`HintAction`, `RateLimit(rate.PerHour(5))`, `RateLimitedNotificationFunc`) | Send a test email beside the settings' contact address: "Five test emails an hour", with the minutes to wait; `tests/panel/settings_test.go` | An editor checks the mail goes out before saving the address, and reads when to try again. |

### Relation managers

| Feature | Place | Why there |
|---|---|---|
| `Relation` pages under the post's View policy | Comments and Tags (`admin/post_pages.go`); `tests/posts/relation_managers_test.go` | A moderator manages a thread without editing the article. |
| Managers as tabs that load when they show, with badges and visibility (`NewRelationManager`, `BadgeFunc`, `VisibleFunc`) | The staff's Posts and Reviews; the cases `relation-managers/owner-policy` and `related-scope`, `tests/staff/relation_managers_test.go` | An editor reads a writer's work and reviews from their record. |
| A manager sent with the page (`Eager`) | Venue → Meetups (`admin/venues.go`), which books a meetup at the venue; `tests/events/venue_meetups_test.go` | A venue's page is mostly about the meetups held there. |
| Associate, Dissociate, Attach and Detach, and a create that a function replaces | Reviews; the post's Tags; `tests/staff/relation_managers_test.go`, `tests/posts/relation_managers_test.go` | An editor assigns a draft to a reviewer and retags a post. |
| Hooks on a manager's own writes | Posts: `uniqueSlug`; `tests/staff/relation_managers_test.go` | A post written from a writer's record takes no address another holds. |

### Pages and host components

| Feature | Place | Why there |
|---|---|---|
| A schema page over a singular record, in a cluster, with its submit under its own ability and its header actions (`halogen.NewPage`, `Form`, `MountFunc`, `SubmitFunc`, `SubmitFor`, `HeaderActions`) | Settings (`admin/settings.go`); the case `pages/schema-page-submit`, `tests/panel/settings_test.go` | The publication's settings are one record, which every staff member reads and only editors change. |
| A schema page whose entries show what its mount reads | Check a link, the plugin's page in the Website cluster; the case `pages/plugin-resource-in-cluster`, `plugins/redirects/redirects_test.go` | Support reads where the website serves a post and how many old links it keeps. |
| A schema page's uploads for its file fields, and one that leads elsewhere once it submits (`RedirectFunc`) | The profile and the title's logo; Register publication; `tests/tenancy/membership_test.go` | An upload serves its field, and an admin starts working in a new title at once. |
| A custom page with typed props, its own access and query, its handler and a page in two panels (`halogen.NewCustomPage`, `Handler`, `halogen.HandlerURL`, `CustomPages`) | The Calendar and `MoveMeetup`; the case `pages/custom-page-handler`, `tests/events/calendar_test.go`, `tests/tenancy/portal_test.go` | Organisers and writers plan the month where it is laid out. |
| A host's field, entry and widget with typed props (`form.NewCustomField`, `entries.NewCustomEntry`, `widgets.NewCustom`, `halogentest.AssertCustomProps`) | The venue's `MapPicker` and `LocationEntry`; `NextMeetup`; `tests/events/venue_map_test.go` | Every venue has its spot on the map. |

### Enums and write events

| Feature | Place | Why there |
|---|---|---|
| Enums that label, color and describe themselves | `models.Stage`, `models.Visibility`, `models.Role`, `models.Amenity`, `redirects.Status` | A value reads the same in every form, column and entry. |
| Write and action events (`halogentest.AssertWriteEvent`, `AssertActionEvent`) | Post saves, linked tags and actions; `tests/posts/saves_test.go`, `tests/posts/actions_test.go` | Editors can tell what a write changed. |
| A write event's listener after the commit (`laravel.Listen` over `halogen.RecordCreated` and `RecordUpdated`) | The reviewer whom a post names hears of it (`admin.Listeners`, `bootstrap/app.go`); `tests/posts/reviewers_test.go` | A reviewer learns of a post once it is saved, unless they chose themselves. |
| The activity log, its page, a member's link and retention (`ActivityLog`, `ActivityLogPage`, `ActivityURL`, `ActivityLogRetention`) | `admin/activity.go`, `admin/panel.go`; the case `activity-log/tenant`, `tests/staff/activity_test.go` | The board follows a title's history for a year. |
| The post's reindex after a save, recorded in the log (`AfterSave`, `activitylog.Log.Record`) | `admin/reindex.go`; `tests/staff/activity_test.go` | The timeline connects an edit to the website's index. |

### Plugins

| Feature | Place | Why there |
|---|---|---|
| A plugin module, `halogen.Plugin[U]` with `ID` and `Schema`, generic over the host's user through an interface (`redirects.User`), added with the panel's `Plugins` | The Redirects plugin (`plugins/redirects`), the module `redirects` that The Forge's `go.mod` replaces with its directory, added last to the admin panel as `redirects.New[models.User](posts, postLinks{}).Cluster(Website)`, with `CanKeepLinks` and `CanReadLinks` on `models.User` and the magazine's `postLinks` in `admin/redirects.go` | A post's slug follows its headline, so a better headline would break every link to the post, and the plugin keeps the old links working. It names neither the Forge's user nor its posts. |
| One install step (`PluginInstaller.Install`): settings from the environment (`app.Env()`, `app.Services`, `laravel.ServicesOf`), the plugin's migration (`app.Migrations`) and its listeners (`app.Listeners`, `laravel.ListenAtDispatch`) | `REDIRECTS_POST_PATH` and `REDIRECTS_SEARCH_CONSOLE_PROPERTY`; the `redirects` table; `keepOldPostLink` and `reserveOldLinks` in the save's transaction; `plugins/redirects/redirects_test.go` | A retitled post keeps its old link, earlier links lead straight to its current one, and a title whose link is another post's old link or an editor's redirect is refused with the save rolled back. |
| A plugin's resource, page, item and hooks in the host's cluster (`Cluster`, its group from `Cluster.GroupLabel`) | Redirects and Check a link at `/admin/forge/website`, Search Console under Administration; the case `pages/plugin-resource-in-cluster`, `tests/panel/plugins_test.go` | Support helps readers whose bookmark stopped working, beside the website's other tools. |
| Render hooks with their page (`NewRenderHook`, `PropsFunc` over `HookPage.RecordKey`, `Resources`, `Pages`, `VisibleFor`) | `RedirectsNotice` under the heading of a post's edit page, with the post's own old links; `BrokenLinksNotice` at the sidebar's end for the editors; `tests/panel/plugins_test.go` | A writer learns that a better headline breaks no link, and the editors fix the links that lead readers to a 404. |
| `AuthenticatedRoutes`, by a route name that the notice links to | `GET /admin/redirects/broken-links`, a CSV of the redirects that lead nowhere; `tests/panel/plugins_test.go` | The notice links an editor to the list to fix. |
| An embedded custom-element module with its stylesheet (`NewEmbeddedAssetModule(halogen.CustomElements{}, ..)`, `Components`, `Stylesheets`, `Schema`) | `plugins/redirects/dist`, the Rust crate's bundle byte for byte, served at `/vendor/redirects/`; `tests/panel/plugins_test.go` | One bundle, built once, runs on any renderer, and the host builds nothing. |
| `PluginBooter.Boot` over `PanelInfo` | A post path under the panel's own path stops the startup; `plugins/redirects/redirects_test.go` | Every rename's old link would otherwise lead into the panel. |
| `halogentest.AssertPluginConforms`, and `halogen.PluginOf` | `tests/panel/plugins_test.go`, `plugins/redirects/redirects_test.go` | The plugin's resource, hooks and props hold to the contract before a deploy boots it. |
| Misuse that names the plugin at boot: the plugin added twice, a slug that the plugin takes | `tests/panel/plugins_test.go` | A misconfigured panel fails to start rather than serve a page that its plugin shadows. |

### Widgets and dashboards

| Feature | Place | Why there |
|---|---|---|
| The home dashboard with typed filters that the browser keeps (`halogen.NewDashboard`, `PersistFilters`) | `/admin/forge`; `tests/staff/dashboard_test.go` | The editor-in-chief looks at the same days and section each morning. |
| A stats overview with comparisons and trends, an icon on each figure, live on the comments (`Eager`, `NewStatAggregate(..).ComparePrevious(..).Count`, `NewTrend(..).Count`, `Icon`, `Live`) | `AudienceOverview`; `tests/staff/dashboard_test.go`, `tests/comments/realtime_test.go` | Whether the audience grows, and what meetups come. |
| A table widget with the resource's row actions, open on one of its tabs (`widgets.NewTableWidget`, `Tab`) | `PendingComments`, on the moderation queue's Pending tab; `tests/comments/approve_test.go` | A moderator approves a comment from the dashboard. |
| A widget behind an ability whose data a denied user never receives (`VisibleFor`, `NewStatAggregate(..).Sum` and `Max`, `Money`) | `WriterFees`; the case `widgets/refused-widget` | Pay stays private. |
| Charts, cached and headed by the filters (`NewLineChart`, `NewDoughnutChart` over `NewPartition(..).Labels(..).Count`, `NewBarChart`, `NewAreaChart`, `NewPieChart`, `Cache`) | The dashboards, the posts' list and the subscribers; `tests/staff/dashboard_test.go`, `tests/posts/widgets_test.go`, `tests/audience/widgets_test.go` | The desks read their rhythm above their lists. |
| A second dashboard with its page action, and footer widgets aware of the record with an empty state | Audience → Overview with Remove bounced readers; the venue's View page; the case `widgets/deferred-reload`, `tests/events/venue_activity_test.go` | The community team clears bounced readers from their desk, and a venue that hosted nothing invites a meetup. |

### Notifications and auth pages

| Feature | Place | Why there |
|---|---|---|
| A challenge for each session with an authenticator app, recovery codes or email codes | Staff sign-in, required for admins and editors; the cases `authentication/challenge` and `authentication/recovery-code`, `tests/staff/mfa_test.go` | A password alone can't open the desks that publish. |
| `Registration` with `accounts.NewRegistration`, `EmailVerification`, `SocialLogin` over `models.User`'s `FindForSocialLogin` (`accounts.HasSocialLogin`), `EmailChangeVerification`, `RequiresPasswordConfirmation` and `Impersonation` | The portal's sign-up, GitHub sign-in, the profile, Change role and Invite staff, and Impersonate (`admin/accounts.go`, `admin/profile.go`, `admin/staff.go`, `models/user.go`); the cases `accounts/registration`, `accounts/confirmation` and `accounts/impersonation`, `tests/panel/accounts_test.go` | A freelance writer opens an account that works for no title yet, and an admin confirms who they are before granting access. |
| Guest reads that a panel with tenants keeps to its members | The case `accounts/guest-list`, `tests/panel/guests_test.go` | A public list admits only the guests its policy allows. |
| Database notifications, the bell and its count (`DatabaseNotifications`, `SendToDatabase`), broadcast as toasts (`Broadcast`), and persistent toasts with actions | Publish tells a post's author, Change author its new writer, and the reviewer whom a post names hears of it with "Review now", which opens Publish on the post (`ActionURL[Publish]`); the case `notifications/mark-read`, `tests/posts/notifications_test.go`, `tests/posts/reviewers_test.go` | Contributors learn their post is out, and a reviewer goes from the bell to the post's review. |
| Realtime lists, the channels' authorization and presence (`Broadcasting`) | Every list, the post form; the cases `realtime/record-channel-allowed` and `realtime/record-channel-refused`, `tests/posts/realtime_test.go` | Editors and moderators work the same lists at once. |
| Discussions with mentions, mail and live messages, and collaborative drafts (`Discussions`, `DiscussionMail`, `RichEditor.Collaborative`, `CollaborationDrafts`) | A post's review thread and the next issue's planning thread; Post `content`; the cases `discussions/mention-of-a-non-reader` and `discussions/collaborative-draft-sync`, `tests/posts/discussions_test.go`, `tests/posts/collaboration_test.go` | A writer and his editor settle a cut beside the post and write the article together. |
| `PasswordReset()` and the profile's password change | The staff's login and profile; the cases `authentication/password-reset-throttle` and `authentication/password-update`, `tests/panel/account_test.go` | Staff reset a forgotten password themselves, and a change closes their other sessions. |

### Test helpers

| Helper | Tests |
|---|---|
| `halogentest.ActAsFirst`, `ReadHTTPCases`, `ReadKnownMissing` | `tests.As`, with `tests.Staff`, `tests.AsUser` and `tests.Hire`, in every persona's test, and `tests/conformance` |
| `halogentest.AssertResourceSmoke` | `tests/tenancy/smoke_test.go`, `tests/events/speakers_test.go`, `tests/events/venues_test.go`, `tests/audience/sections_test.go` |
| `halogentest.AssertPluginConforms`, `AssertRenderHookProps` | `tests/panel/plugins_test.go`, `tests/plugins/plugins_test.go`, `plugins/redirects/redirects_test.go` |
| `halogentest.ResourceAt` with `FormState`, `Autosave` | `tests/events/reactivity_test.go`, `tests/posts/runs_test.go`, `tests/posts/saves_test.go` |
| `halogentest.ReadFormPage`, `ReadInfolist`, `AssertSchemaSnapshot`, `AssertCustomProps`, `Validate` | `tests/posts`, `tests/events`, `tests/panel/settings_test.go` |
| `halogentest.CallAction`, `CallActionAsShown`, `CallBulkAction`, `CallResourceAction`, `CallFooterAction` and the action assertions | `tests/posts`, `tests/events`, `tests/staff`, `tests/audience`, `tests/panel/settings_test.go` |
| `halogentest.AssertNotified`, `Toasts`, `AssertDatabaseNotificationSent`, `AssertDatabaseNotificationNotSent`, `AssertNotificationBroadcast` | `tests/posts/notifications_test.go`, `tests/posts/reviewers_test.go`, `tests/audience` |
| `halogentest.ReadList`, its records, columns, filters, cells, abilities and actions | `tests/posts`, `tests/audience`, `tests/comments`, `tests/events`, `tests/staff` |
| `halogentest.NewRelationManager`, `ReadRelationManager` | `tests/staff/relation_managers_test.go`, `tests/posts/relation_managers_test.go`, `tests/events/venue_meetups_test.go` |
| The global search, activity, tenancy, store, discussion, collaboration, widget, transfer, queue and account helpers | The area of each, as the tests' package docs name them |

### Planned phases

The places below wait for work that the Go edition hasn't done yet:

- **Preview post** on the post's pages: a URL action to `urls.TemporarySignedRoute` and `/posts/{post}/preview` behind `middleware.ValidateSignature`, which shows the article with its meetup cards and private images. `richcontent.Renderer` has no way to give a private disk's attachments signed URLs, as Rust's `file_attachments_disk` does, so the preview would drop them.
- **Staff "Time zone"** on the profile and Contact details: a select that searches the time zone database as an editor types. Go's standard library lists no zones, and Halogen's Go edition offers none to `SearchResultsFunc`.
- **Passkeys**, beside the other second factors, and **the login fields' defaults** with the shared account's opt-out of the challenge: T70.41 and T70.18.
- **The meetup form whole**: Add speakers on a meetup's row, Cancel meetup, the online meetup's stream fields with Test stream, the languages and audiences, the agenda written in the form, Schedule meetup as a wizard on a venue and Locate on map from the venue's address: T70.42.
- **Add comment** on the post's View page, which opens the comment form with the post chosen, Send test issue on an issue, and the API token's section with Regenerate API token on the Security tab: T70.42, the last with P54 and P55.
- **The magazine's other pages outside the panels**: the subscription confirmation link, the public post at `/{publication}/posts/{slug}` and the 404 fallback: T70.42.
- **The Redirects list's Post column** by its post's title rather than its key: P65 T65.25, as in the Rust edition.
- **The Redirects plugin's settings checked for every panel that adds it**: `PluginBooter.Boot` receives `PanelInfo` alone, so only the value that installed holds the settings, and a second panel's post path goes unchecked: T70.41.
- **AI tables and Bao Le's forgotten access token**: P54 and P55.

### Not placed

These features have no honest place in the magazine, and fixtures cover them instead:

- **Titles:** tenant domains, records owned through a join table, billing and a route prefix. The publisher keeps its titles under one host and doesn't bill itself, so the fixture panels of `tests/tenancy` cover them, as the Rust edition's crate tests do, and `tests/tenancy/panel_domain_test.go` covers a panel on a host of its own (`Panel.Domain`).
- **A public programme:** both panels require a title, and a public programme of meetups needs a panel without tenants for `GuestAccess` (P51).
- **A plugin's additions to every resource, a grant hook ahead of a policy and a plugin's second factor:** the magazine installs no such plugin, so the `pins` fixture of `tests/plugins/plugins_test.go` covers them.
- **The hooks around a reorder, a count entry over another resource's scope, a list's own search and sort functions, a relationship filter's query, a record store's isolation and the generators' outputs:** fixtures of `tests/comments/fields_test.go`, `tests/tenancy/store_isolation_test.go` and `tests/console`.
- **Settings:** sending each invitee a personal reset link straight from the action (LG4).

The magazine uses the standard login checks, session locking and navigation. The module's tests cover custom authentication, custom colors, lazy computed columns, record-dependent rules, a page action's uploads, a relation manager's imports, a page's discussion in two panels, a record store's uploads and `AutoRefresh`; `tests/posts/projection_test.go` covers the opt-outs of projection and history encryption.
