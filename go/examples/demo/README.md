# The Forge in Go

The Forge is Halogen's reference app, a software magazine and its community, and it uses every feature where the magazine needs it. This is its Go edition, written with Laravel for Go and Halogen's Go module. It runs on the same domain and seed as the Rust edition in `rust/examples/demo`, so every HTTP case of `conformance/http` outside `smoke/` names the same records, keys, slugs and counts in both. Its admin panel holds what Halogen's Go edition declares so far: the newsroom's posts, sections and tags, the meetups with their programme and their venues, the newsletter's readers and issues, the staff with their contact details, the dashboards, the Website cluster with the settings and their tools, each staff member's profile and the Calendar, behind a login page that tells whoever lands on it that the panel is the staff's, in the magazine's colors, icons and theme. Each wave of P70 adds to it until it matches the Rust edition.

It is a nested module that uses the module in this repository (`replace halogenhq.dev/halogen => ../..`), so it never ships in the module's zip.

## What it holds

| Path | Contents |
|---|---|
| `bootstrap/app.go` | The application: PostgreSQL, MySQL, MariaDB or SQLite, the migrations, the seed, the views, the packages, which are the React renderer, the staff's database notifications and the admin panel, in that order, and Halogen's commands, whose `halogen:doctor` checks the panel |
| `models` | The whole domain, as the Rust edition's models and enums: the staff (`User` with its `Role`, the titles each works for, the posts each writes and reviews, and the language and time zone each reads the panel in) and the titles (`Publication`); the newsroom's `Category`, `Tag`, `Post` (whose hooks keep its slug in step with its headline and leave its reviewer to an editor, and whose `Stage` and `Visibility` label, color and describe themselves) and `Comment`; the events desk's `Venue` (whose `Amenity` labels itself and names its icon), `Meetup` with its `Speaker`s, and `AgendaItem`; the audience desk's `Subscriber` and `Issue` with its blocks; the `Setting` row, the website's `Redirect` and the lists' `SavedView`. `Slug` writes a slug the way Laravel's `Str::slug` does |
| `policies` | What each `Role` may do in the panel, as the Rust edition's policies say it: with the posts, their publishing and their fees, the post form's fields, the sections, the tags, the meetups and their agenda, the venues and their door codes, the subscribers and their export, the issues, the staff, the settings, the style guide and the analytics |
| `database/migrations` | Every table of the Rust edition, in its order and with its indexes: the domain's tables, the framework's sessions, cache, queue and workflow tables, Halogen's activity log, notifications, saved views, imported rows, collaborative drafts and discussions, and the search indexes on each engine |
| `database/seeders` | The seed: the Rust edition's rows in its order, with dates at fixed offsets from the day it runs, and the files that its rows name (`media`), which it stores on their disks: the covers on `local`, and the venues' photos, the first meetup's deck and the staff's portraits on `public` |
| `admin` | The admin panel at `/admin`, with each title's pages under its slug, such as `/admin/forge`: its login page with the staff's notice; the posts with their View page, content, files, filters, tabs, actions, export and import, the sections, the tags, the meetups with their speakers, decks and agenda, the venues, the subscribers, the issues and the staff with the posts each writes and reviews and their contact details; the dashboards and their widgets (`admin/widgets`), the Website cluster with the Settings page, its tools and test email, the profile, the Calendar and the notifications' store. Its Vietnamese messages of Halogen's are `admin/lang/halogen/vi.json`, the same file as the Rust edition's, and the newsroom's own messages are `admin/lang/newsroom` |
| `routes`, `handlers` | The application's own route beside the panel's: the page that a verification link opens (`verification.verify`), throttled so that no one guesses links, which sends the staff member on to the panel's prompt and the page they asked for |
| `public` | The magazine's logos (its wordmark for each theme and the anvil alone), its favicon and its touch icon, and `build`, a link to the Rust edition's `public/build`: the asset module that registers the newsroom's own components and the Calendar, and the theme that Tailwind compiles with their utilities, which CI builds and commits there |
| `resources/views` | The views that the admin panel renders on the server, embedded: the meetup card that a post's content inserts (`blocks/meetup-card.html`) |
| `tests` | The test client on the seed, with the fixed application key that the seed's encrypted columns decrypt under; the HTTP cases' runner in `tests/conformance`; the smoke tests of the newsroom's resources in `tests/smoke`; and the feature tests by area, in `tests/panel`, `tests/security`, `tests/pages`, `tests/posts`, `tests/taxonomy`, `tests/staff`, `tests/events` and `tests/audience` |
| `bench` | The request bench: the subscribers list at its defaults, searched and sorted, and the posts list's bell reload, over `BENCH_ROWS` readers, with each visit's latency, queries and response size |

## Logins

Every staff member logs in at `/admin/login` with the password `password` and opens the titles they work for, in their language and, for the board member in Berlin, their time zone. When a case names a role as its persona, the conformance runner acts as the first staff member who took that role.

| Name | Email | Role | Titles | Language | Time zone |
|---|---|---|---|---|---|
| Linh Tran | `test@example.com` | admin | every title, without a row | English | Hanoi's |
| Minh Nguyen | `editor@example.com` | editor | The Forge, The Anvil | Vietnamese | Hanoi's |
| An Pham | `author@example.com` | author | The Forge | English | Hanoi's |
| Bao Le | `contributor@example.com` | contributor | The Forge | Vietnamese | Hanoi's |
| Chi Vo | `moderator@example.com` | moderator | The Forge, The Anvil | Vietnamese | Hanoi's |
| Dung Hoang | `viewer@example.com` | viewer | The Forge, The Anvil | English | `Europe/Berlin` |
| Hai Do | `invited@example.com` | author, unverified | The Forge | English | Hanoi's |

The admin's and the editor's authenticator apps use the Rust edition's demo secrets, which the seed encrypts with the application's key.

## Running it

```sh
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve
```

`DATABASE_URL` names the database, either in the environment or in `.env`. It can be a SQLite file, as above, or a PostgreSQL, MySQL or MariaDB URL such as `postgres://postgres@127.0.0.1/halogen_demo`, `mysql://root@127.0.0.1:3306/halogen_demo` or `mariadb://root@127.0.0.1:3306/halogen_demo`. The seed writes its covers, photos, deck and portraits under `storage/app`, which git ignores. Open `/admin` and sign in as a staff member, and the panel opens the first title they joined.

The panel reads its asset module and theme from `public/build` when it boots, and refuses to start without them, so a checkout whose Rust edition has no build yet needs `npm --prefix rust/examples/demo run build:theme` and `build:halogen` first, from the repository's root.

`laravel halogen:doctor` checks the panel's resources against the database's tables and the panel's settings, and `/admin/ready` answers `204` while those checks pass, which a deploy's readiness probe reads.

## Testing it

```sh
go vet ./...
go test ./...
```

The tests run on SQLite in memory, or on PostgreSQL, MySQL or MariaDB when `DATABASE_URL` names a database. Each test gets a database of its own on The Forge's seed, which `laraveltest.SeedOnce` seeds once beside `RefreshDatabase`, and fakes the `local` and `public` disks. The test client sets `APP_BASE_PATH` to this directory, so the panel finds its asset module and theme under `public/build` whichever package's test boots it. The Anvil has sections and tags with The Forge's slugs, so a test that reads one by its slug names its title too.

The conformance runner in `tests/conformance` sends every case of `conformance/http` outside `smoke/` through `halogentest`'s runner, to the host of the application's URL, as a browser on the panel sends them. It acts as the seeded staff member who first took the case's persona (`halogentest.ActAsFirst`) and checks every page against the contract. `tests/conformance/known-missing.json` lists each case that the Go edition doesn't pass yet, with the phase that makes it pass. The runner skips a listed case while it fails, fails a listed case that passes, and fails every other case that doesn't pass.

`halogentest.AssertResourceSmoke` walks a resource under The Forge, the default title of whoever runs it: every sort, filter and tab of the list, the pages or the modals, a save, a delete and a create. It then refuses the staff what the policies deny them. `tests/smoke` walks the posts, the sections and the tags as the editor; the areas' tests walk the meetups and the venues as the moderator, and the issues as the editor.

The feature tests sit in the area where their feature lives:

- `tests/panel`: `halogen:doctor` and the readiness route, the panel in each staff member's language and time zone, the Vietnamese messages for every message of Halogen's, the sidebar's desks and items, the Website cluster with its path, sub-navigation and breadcrumbs, the user menu with each staff member's portrait and the writers' drafts to clear, the alert before leaving unsaved changes, the magazine's logos, favicon, touch icon, manifest, colors, theme and asset module, the anvil of the way home, the Content Security Policy and where its reports go, the Settings page with its tools and its test email, the profile with its portrait and its password change, the login page's notice, the password reset and the email verification.
- `tests/security`: the security events that a denied request, an export's download and an import's start dispatch to an audit log's listeners, and the throttle on failed logins from one address whatever login they try.
- `tests/pages`: the home dashboard and the audience desk's, their widgets, filters and cache, and the removal of the bounced readers.
- `tests/posts`: the post form's layout, defaults, rules, tags and what each role may change; the content's blocks, mentions, tables and images; the cover and its licence, and the toast of a save over the server's limit; the View page; the list's columns and filters, and the chart above it; the post's Tags manager; the actions and their runs; the author's notification; the export and import; the saves and autosaves, their hooks, events, versions and spans; the queries of the list's partial reloads; each role's snapshot of the posts' schema; and the drafts without a date and the headlines in any case, in the list's order. A few run on a panel that the test adds beside the admin panel, without the panel's transactions or with a post's `updated_at` as its version, as a hostile configuration and a race need.
- `tests/taxonomy`: the sections' names, tree and accents, and a tag created from the post form.
- `tests/staff`: the staff list's columns and filter, the profile's entries, the managers under a staff record, a freelancer's fee statement, and a colleague's contact details on their own page.
- `tests/events`: a meetup's speakers, their headshots and the cap on them, its decks and "Upload slides", its agenda under the meetup, the venues, the venue select's option forms, the venue's activity below its View page, and the Calendar.
- `tests/audience`: a reader added by the community team, a reader found by their name with or without its accents, by part of their name or address, or by their address or their name alone, the list that counts its first 10,000 readers, the readers' export and import from the request to the finishing job that writes the file and tells its reader, an export that fails once its moderator leaves the community team, the charts above their list, an issue's sections and its sponsor's logo, and a sent issue's lock, with a save whose send races it on a panel of contested issues that the test adds.

`bench` measures the panel's busiest visits at the Rust bench's scales, 10,000 readers by default and 1,000,000 with `BENCH_ROWS`, through Go's benchmarks: `BENCH_ROWS=1000000 go test ./bench -run '^$' -bench . -benchtime 50x`. Each visit reports its median and 99th percentile latency, its queries, and its response's size, whole and gzipped. It runs on SQLite, or on a server database whose name holds `bench`.

## Coverage map

Each row names a feature, its place in the Go edition and the test that covers it, under the Rust edition's sections; a Rust section with nothing placed in Go yet is left out. [Not placed](#not-placed) lists what the Rust edition's panel has that this one doesn't place yet, with the task that brings it.

### The panel and its shell

| Feature | Place | Why it belongs there |
|---|---|---|
| A panel that every staff member enters, with its login, logout and login throttle | `admin/panel.go`, `policies.ViewPanel`; the cases `authentication/login`, `logout`, `throttle` and `csrf-token-mismatch` | The magazine's whole staff work in it |
| A login page of the host's in place of the panel's, whose form shows its components above the panel's fields (`Login`, `halogen.NewAccountPage`, `Form`) | `StaffLogin` in `admin/panel.go`: "For The Forge's staff", a callout that reminds a new colleague that their invitation sets their password; `tests/panel/account_test.go` | Whoever lands on the login page learns that the panel is the staff's, and a new colleague where their password comes from |
| The React renderer (`react.New()`) among the application's packages and as the panel's renderer, whose bundle the panel serves at `/vendor/halogen-react/`, with the first page's chunks preloaded from its manifest | `bootstrap/app.go`, `admin/panel.go` | The newsroom's own components, the map picker, the next meetup and the Calendar, are React components, so the panel draws with the React renderer, whose bundle the package embeds and serves without Node |
| An asset module that lists the components and pages it registers (`AssetModules`, `NewAssetModule`, `Components`, `Pages`), imported through the import map at its content hash, with the boot's refusal of a component that a page renders and no module lists | `/build/halogen-extensions.js`, which the Calendar's page needs; `tests/panel/theme_test.go` | The Calendar is the magazine's own page, which the browser loads from the module, and a page whose component no module registers fails the boot rather than a staff member's visit |
| A theme in place of the renderer's stylesheet, at its content hash, which joins the Inertia version (`Theme`) | `/build/halogen/theme.css`; `tests/panel/theme_test.go` | The Calendar and the map picker need utilities that no Halogen component uses, such as the month grid's fixed layout, which the theme compiles in the same pass as the renderer's classes |
| The user's name with their role, such as "An Pham (Author)" (`UserNameFunc`) | `admin/panel.go`, `models.Role`'s `Label`; the case `authentication/login` | A screenshot of the user menu tells a section editor from a writer |
| The user's portrait in the user menu (`UserAvatarFunc`) | The staff's `avatar` on the `public` disk; `tests/panel/theme_test.go` | Each staff member shows with the face that the website prints under their articles |
| The brand's logos: one for each theme, its height, and the mark that the collapsed sidebar shows (`BrandLogo`, `DarkModeBrandLogo`, `BrandLogoHeight`, `BrandLogoCollapsed`) | The magazine's wordmark, `public/logo.svg` and `public/logo-dark.svg`, and its anvil, `public/logo-mark.svg`; `tests/panel/theme_test.go` | The staff know the magazine's panel at a glance in either theme, and a sidebar folded to its icons has room for the anvil alone |
| `Favicon`, `TouchIcon`, `Manifest` and `ThemeColor` with a color for each theme | `public/favicon.ico`, `public/apple-touch-icon.png` and `/admin/manifest.webmanifest`; `tests/panel/theme_test.go` | Staff pin the panel to their phones' home screens, where it opens like an app, in the page's colors |
| `Colors`, from any opaque CSS color | `halogen.NewColors().Primary("#1447e6")`; `tests/panel/theme_test.go` | The accent is the blue of the logo's anvil, and its shades pass 4.5:1 in either theme |
| A panel icon replaced by its alias (`Icons`, `halogen.IconAliasDashboardNavigationItem`) | The way home in the sidebar, which wears the anvil; `tests/panel/theme_test.go` | The dashboard's item carries the magazine's logo in the line of the panel's other icons |
| `Translations("vi", ..)`, embedded from `admin/lang/halogen/vi.json`, and `LocaleFunc` | The panel; `tests/panel/languages_test.go` | The newsroom is in Hanoi: the panel speaks the staff member's `locale`, or else the first language of a guest's `Accept-Language`, through `language.ParseAcceptLanguage`, and a Vietnamese persona reads no English of Halogen's |
| The application's own catalog in English and Vietnamese (`Catalog`, `i18n.NewCatalog`, `Messages`, `Label`) | `admin/lang/newsroom`: the dashboards' "Days", "Ngày" in Vietnamese | The newsroom's own words follow the staff member's language as Halogen's do |
| The request's locale as its formatting locale, which every number, amount and date of the renderer takes | The post form's fee, which a staff member whose locale is `vi` reads as "2.500.000 ₫" and an English one as "₫2,500,000"; `tests/panel/languages_test.go` | A fee is typed and read as the staff member's language writes it |
| `Timezone("Asia/Ho_Chi_Minh")`, `TimezoneFunc` | The panel, and Dung Hoang's `Europe/Berlin`; `tests/panel/timezone_test.go` | The posts' dates and the publication date's picker read in Hanoi time from any browser, while the board member in Berlin reads them in his own zone |
| `FormDefaults(halogen.NewFormDefaults().WithoutSeconds())` | The panel's date and time pickers, such as the post's publication date and Publish's "Publish at"; `tests/posts/actions_test.go` | Posts are scheduled to the minute |
| `DatabaseTransactions()` | The panel; `tests/posts/saves_test.go` | Every write and every action's run commits with its hooks, its tags and its events, or not at all |
| `UnsavedChangesAlerts()` | The panel; `tests/panel/navigation_test.go` | A writer who leaves a half-edited post is asked first |
| `UserMenuItems` with a link that a policy's ability shows | "Style guide", for the staff who write and edit (`policies.ViewStyleGuide`); `tests/panel/navigation_test.go` | The magazine's style guide is a click away from whoever writes |
| A second `UserMenuItems` group, `navigation.NewActionMenuItem`, an `action.NewUserMenuAction` with a confirmation and a danger color | "Clear my drafts", for the writers (`admin/user_menu_actions.go`); `tests/panel/user_menu_test.go` | A writer starts their pitches over, and their published posts stay where they are |
| `EmailVerification()`, with the verify route that the application names `verification.verify` (`routes/web.go`) | The panel; `tests/panel/account_test.go` | Staff get in only with a verified email, so the seeded invitee stops at the prompt |
| `ErrorNotification(http.StatusRequestEntityTooLarge, ..)` | The panel; `tests/posts/uploads_test.go` | Writers attach photos straight from their cameras, which can pass the server's 16 MB |

### The publisher's titles (tenants)

| Feature | Place | Why it belongs there |
|---|---|---|
| Tenants: each title's pages under its slug, the titles a staff member works for, every title for an admin, and the first title they joined as the one the panel opens | `admin/panel.go`, `models.User`'s `Tenants`, `CanAccessTenant` and `DefaultTenant`; the case `tenancy/tenant-url` | The publisher runs two titles, and a writer for one never reaches the other |
| Records owned by their title (`TenantOwnershipRelationship` on `publication_id`) | The posts, sections, tags, subscribers and issues; the case `protected-state/relationship-scope`, `tests/smoke` | Each title has its own posts, sections, tags, readers and newsletter |
| Records shared by every title (`WithoutTenantScope`) | The staff, the meetups, their agenda items and the venues; `tests/staff`, `tests/events` | The publisher's staff and events serve both titles, so a staff member, a meetup, its programme or a venue has one record whichever title the panel shows |

### Navigation

| Feature | Place | Why it belongs there |
|---|---|---|
| Groups that fold away, one collapsed at first (`navigation.NewGroup`, `Collapsible`, `Collapsed`) | The desks: Newsroom, Events, Audience and Administration, collapsed (`admin/navigation.go`); `tests/panel/navigation_test.go` | Each role works at one or two desks, and most staff never open Administration |
| A resource's icon, group, sort and parent item (`NavigationIcon`, `NavigationGroup`, `NavigationSort`, `NavigationParentItem`) | The posts with the sections under them in the Newsroom, the meetups and venues at Events, the subscribers and issues at Audience, the staff in Administration; `tests/panel/navigation_test.go` | The sidebar reads as the magazine's desks |
| A resource item without a group | The tags, which lead the sidebar (`NavigationIcon("tags")`); `tests/panel/navigation_test.go` | The Rust edition gives the tags no item (`navigation = false`), since editors curate them from a post, and leads its sidebar with the Activity page. Until that page comes, the Go edition keeps the tags in its place |
| A cluster: one sidebar item that gathers its pages under a path of its own, which leads to the first page the user may open, with its sub-navigation and its breadcrumb (`halogen.NewCluster`, `Cluster`) | Website in Administration (`admin/navigation.go`), which files the Settings at `/admin/forge/website/settings`; the case `pages/schema-page-submit`, `tests/panel/website_test.go` | What keeps the magazine's website working sits behind one item of the desk that the fewest staff open |
| The panel's own items: a URL that a function builds for the user from a typed target, a link that opens in a new tab, each shown by a policy's ability (`navigation.NewItem`, `URLFunc` over the posts resource's `CreateURL`, `OpenURLInNewTab`, `VisibleFor`) | "New post" in the Newsroom (`policies.CreatePost`), "Analytics" in Administration (`policies.ViewAnalytics`); `tests/panel/navigation_test.go` | Writers start a post from wherever they are, on the title they work in, and the editors read the website's analytics on its own site |
| A page's badge that a function counts for the user (`NavigationBadgeFunc`) | The Calendar at Events: the meetups of the week; `tests/events/calendar_test.go` | Organisers and writers plan around the week's meetups |

### Security, delivery and tooling

| Feature | Place | Why it belongs there |
|---|---|---|
| A strict Content Security Policy on every response of the panel, with a nonce of its own on each, which scripts and style elements need, and the broadcast server's origin in `connect-src` when the panel broadcasts | The panel; the case `security/content-security-policy`, `tests/panel/csp_test.go` | A script that reaches a post's content never runs in an editor's browser, while the toasts that Reverb carries still reach the pages |
| `ContentSecurityPolicy(func(csp) { csp.ReportToPanel() })`, the throttled `POST /admin/csp-reports` that logs each report | The panel; `tests/panel/csp_test.go` | Whatever the policy refuses, such as a style that a plugin's update adds without the nonce, lands in the newsroom's log |
| Uploads that need `create`, or `update` of the record they name, or the action or page that they serve, the per-user throttle, `FilesDisk("local")` for the uploads that wait, and `MaxPendingUploadBytes` | The post's cover and the images in its content, the venues' photos, the speakers' headshots, the sponsors' logos, the meetups' decks, "Upload slides" and the profile's portrait; 64 MB for each writer; the cases `uploads/cover` and `uploads/private-cover`, `tests/posts/uploads_test.go`, `tests/events/slides_test.go`, `tests/panel/settings_test.go` | Viewers read every post but upload nothing, an upload serves the field, the action and the page that it was made for alone, and abandoned drafts can't fill the newsroom's disk |
| An upload that a save takes only from the session that made it, within its day | The post's cover; `tests/posts/uploads_test.go` | A token copied out of one writer's browser fills nobody else's post |
| Encrypted columns under a fixed test key | `models.User`'s second factor, `tests.New` | A seeded copy left by an earlier run still decrypts in the next one |
| PostgreSQL, MySQL, MariaDB and SQLite, through the drivers that the application lists (`laravel.Options.Drivers`), with Halogen's search, sort and date buckets per engine | `bootstrap/app.go`; CI's `go-databases` job, on the oldest and the latest release of each server | The publisher hosts the magazine on whichever database its host offers |
| `halogen:doctor`, with `--strict` and `--json`, and the readiness route (`console.Commands`, `ReadinessRoute`) | `bootstrap/app.go`, `admin/panel.go`; `tests/panel/doctor_test.go` | The deploy sends traffic to a release once its tables and its queue pass the checks |
| A request's stages in spans of their own, `halogen.authorize`, `halogen.validate`, `halogen.write` and `halogen.query`, through Laravel for Go's tracing | Every resource's pages and actions; `tests/posts/trace_test.go` | A slow save shows which stage took the time, and never the post's words |
| The list's records and what goes with them as lazy props over one read | The posts list; `tests/posts/query_counts_test.go` | The bell, the badges and the weekly chart reload without reading a post |
| Engine-specific DDL (`unaccent` and `immutable_unaccent`, the posts' full-text index, the subscribers' trigram indexes, `posts_fts` on SQLite, the redirects' binary collation on MySQL and MariaDB) | `database/migrations/search.go`, `newsroom.go`, `halogen.go` | The lists' searches read them, as the Rust edition's do |
| A deterministic seed with the Rust edition's keys, the discussions' rows keyed by their moment, and the files that its rows name stored on their disks | `database/seeders`; `tests/conformance` | A case names record keys, slugs and counts that hold in both editions, the review and planning threads keep the Rust edition's ULIDs, and every seeded cover, photo, deck and portrait opens |

### Resources

| Feature | Place | Why it belongs there |
|---|---|---|
| Policies by `Role`, each holding every ability its resource's pages need | `policies`; `tests/smoke` and each area's smoke test | A persona is a role, never an address, and no operation is open because its ability was left out |
| Simple resources, created and edited in the list's modal (`Simple`) | `admin/tags.go`, `admin/categories.go`; `tests/smoke/smoke_test.go` | A tag is a name and its hashtag, and a section is a name, its slug, its parent and its accent, so neither needs a page of its own |
| A record title attribute (`RecordTitleAttribute`) | The sections', tags', venues' and staff's names, the posts' headlines, the meetups' and agenda items' titles, the issues' subjects and the subscribers' addresses; `tests/posts/actions_test.go` | Editors call each record by the name the magazine uses, so its card, its messages and a bulk run's outcomes do too |
| A resource's own slug and labels (`Slug`, `ModelLabel`, `PluralModelLabel`, `NavigationLabel`) | The staff, at `/staff`, each a "staff member"; the agenda items, whose page is "Agenda"; `tests/staff`, `tests/events/agenda_test.go` | The magazine speaks of its staff, never of users, and of a meetup's agenda |
| A query scope (`QueryFunc`) | The posts (a writer's own) and the staff (a writer's own record); `tests/staff/relation_managers_test.go`, the case `relation-managers/related-scope` | A writer reaches only their own posts and record, and anyone else's is a 404 to them |
| A create that the policy refuses everyone | The staff, `policies.InviteStaff` | Staff join by an invitation that sets their own password, which the Go edition doesn't send yet, so no one adds a colleague from the panel |
| A model hook that reads the acting user (`auth.ID`, then `auth.User`) and refuses the write with the policy's words, while the seed, which acts as no one, writes freely | `models.Post`'s `Creating` and `Updating`; `tests/staff/relation_managers_test.go` | Writers see who reviews their post but never choose, through any form or manager |
| Hooks that change the values a fill, a create and a save read or write (`MutateBeforeFill`, `MutateBeforeCreate`, `MutateBeforeSave`, `FormData`) | The post's reading time from its words, and `publishNow`; `tests/posts/content_test.go`, `tests/posts/runs_test.go` | A post opens with a reading time to keep or correct, and a post that an editor publishes without a date goes out at once |
| Hooks after a create, a save and a delete (`AfterCreate`, `AfterSave`, `AfterDelete`), whose refusal rolls the write back | The post's `uniqueSlug` and `deleteCover`; `tests/posts/saves_test.go`, `tests/posts/uploads_test.go` | The post's model hooks derive its slug as they write, so only the saved post tells whether another post of the title has the address, and a deleted post's licensed cover leaves the private disk |
| A delete that a hook refuses with a conflict's message (`BeforeDelete`) | The staff's `handedOver` | A staff member's posts go with them, so their posts are handed over first |
| A resource that leaves the panel's transactions (`WithoutDatabaseTransactions`) | The subscribers; `tests/audience/subscribers_test.go` | The double opt-in mail that a create sends mustn't wait on a transaction |
| Version tokens and the conflict flash (`Version` on `lock_version`) | `admin/posts.go`; the case `writes/conflict`, `tests/posts/saves_test.go` | An editor and a writer co-edit a post, and neither overwrites the other's save |
| A form locked for a reason (`FormLockedFunc`): the reason's callout, read-only fields, no Save, a forced save's danger toast, and the lock checked again on the record that the save reads with its row locked | The issues, once sent; `tests/audience/issues_test.go`, with the contested issues as a race fixture | The readers already have a sent issue, so it can't change, and a send that races a save finds the issue locked before the save writes over it |
| A nested resource (`ParentResource`), whose list, pages and bulk actions answer under the parent record's path, behind the parent's breadcrumbs, and a record of another parent a `404` | The agenda items under their meetup, at `/admin/forge/meetups/{meetup}/agenda-items` (`admin/agenda_items.go`, `policies/agenda_items.go`); the case `nested/bulk-action`, `tests/events/agenda_test.go` | The editors plan a meetup's programme slot by slot on the meetup's own pages, which the community team reads, and a slot is reached through its meetup alone |
| The smoke test of a resource (`halogentest.AssertResourceSmoke`) | The posts, sections and tags in `tests/smoke/smoke_test.go`, the meetups in `tests/events/speakers_test.go`, the venues in `tests/events/venues_test.go`, the issues in `tests/audience/sections_test.go` | Each resource that the staff run from its own pages is walked through by the `Role` that runs it, and kept from the `Role`s that its policy keeps out |

### A resource's pages

| Feature | Place | Why it belongs there |
|---|---|---|
| A View page with an infolist (`Infolist`) | The posts and the venues; `tests/posts/view_test.go`, `tests/events/venues_test.go` | Colleagues read a post, and organisers check a venue's logistics |
| `MaxContentWidth(schema.WidthFull)`, with the form's buttons in a bar that stays in view | The posts' pages; `tests/posts/form_test.go` | The list's many columns and the form's two use the whole window |
| `Autosave(5 * time.Second)`, its quiet save back to the edit page, and the conflict that a save by hand meets too | The posts' edit page; `tests/posts/saves_test.go` | A writer's edit is saved as they pause, and an editor's save between two autosaves is never overwritten |
| A create page filled from its URL (`?fill[..]`), with what a field may not take left out | The posts; `tests/posts/form_test.go` | A link from elsewhere in the newsroom starts a post with its headline and tags |
| A save's own toast with an action (`SavedNotificationFunc`, `NotificationAction`) | The posts: a live post's save says that readers see it at once, with a View link; `tests/posts/saves_test.go` | Whoever saves a live post knows that readers already read it |
| The create's redirect to the list, and "Create & create another" (`CreatePageRedirectFunc`) | The subscribers; `tests/audience/subscribers_test.go` | The community team adds one reader after another from support requests |
| Header actions of the list, the edit page and the View page (`IndexHeaderActions`, `EditHeaderActions`, `ViewHeaderActions`) | The posts: the partner feed's sync and the import on the list, Publish and Open original on the post's pages; the case `actions/resource-action`, `tests/posts/actions_test.go` | An editor syncs or imports the partners' articles from the list, and publishes or checks the original of the post they read or edit |
| A record's sub-navigation, each item shown to whoever may open its page (`RecordSubNavigation`, `halogen.NewSubNavigation`, `View`, `Edit`, `Resource`, `Page`) | Meetups: View, Edit and Agenda; Staff: View, Edit and Contact details; `tests/events/agenda_test.go`, `tests/staff/contact_details_test.go` | A meetup and a colleague each hold more than one page can show |
| A page of a record's own over typed data (`halogen.NewRecordPage`, `Form`, `MountFunc`, `SubmitFunc`), its submit under the resource policy's `Update`, its read-only form for the others and a `403` for a submit sent anyway | Staff → Contact details (`admin/staff_contact.go`): the address and the time zone, at `/admin/forge/staff/{member}/contact-details`; `tests/staff/contact_details_test.go` | The editors keep a colleague's address and time zone current without the profile's role, password and portrait, writers keep their own, and viewers read them |

### Form fields

| Feature | Place | Why it belongs there |
|---|---|---|
| `TextInput`, `MaxLength`, `Autofocus` | Post `title`; `tests/posts/form_test.go` | A writer types the headline first |
| `Email`, `Unique` | Staff `email`, Subscriber `email` | |
| `Tel`, `Copyable` | Venue `phone`; `tests/events/venues_test.go` | Organisers paste the venue's number into their phones on the night |
| `URL`, `PrefixIcon("globe")` | Venue `website`; `tests/events/venues_test.go` | |
| `Datalist`, `Autocapitalize(schema.AutocapitalizeWords)`, `Autocomplete(schema.AutocompleteAddressLevel2)` | Venue `city`; `tests/events/venues_test.go` | The cities that already host meetups come first, and another is typed as it is, capitalized on a phone |
| `Integer`, `MinLength(5)` and `MaxLength(6)` on a string, `Autocomplete(schema.AutocompletePostalCode)` | Venue `postal_code`; `tests/events/venues_test.go` | Vietnamese and Singaporean postcodes are six digits and Thai ones five, and the browser's contact AutoFill fills the postcode itself |
| `MinLength(2)`, `MaxLength(2)`, `OneOf("VN", "SG", "TH")` | Venue `country_code`; `tests/events/venues_test.go` | The Forge's meetups happen in three countries |
| `Rules(rule.AlphaNum)`, `Rules(rule.AlphaDash)`, `Rules(rule.Timezone)` | Tag `handle`, Speaker `github`, the contact details' time zone | A hashtag can't hold a dash, a GitHub account holds nothing else, and a time zone is one the panel can show times in |
| `MutateDehydratedStateFunc(strings.ToLower)` | Subscriber `email`; `tests/audience/subscribers_test.go` | A reader can't subscribe twice in two cases |
| Number inputs with bounds and a suffix, and a money input | The post's reading time ("min") and fee in đồng, a venue's capacity ("seats"), a speaker's minutes, an agenda item's minutes | A reading time is between one minute and ten hours, a fee is never negative, a room holds at least one, and a slot lasts between five minutes and four hours |
| `Textarea`, `Rows`, `Autosize`, `MaxLength`, `RequiredIf(&p.Stage, models.StageReady)`, `BelowContent(form.NewCharacterCountSlot())` | The post's excerpt; `tests/posts/form_test.go` | A post can't be ready to publish without its teaser, and the writer sees how much room is left |
| `Select` with `EnumOptions`, `DisabledOn(halogen.OperationEdit)` | The staff's role | A role is chosen when a colleague joins |
| `Relationship`, `Preload`, `OptionLabelFunc` | Meetup `venue_id`, "Toong Hoàn Kiếm (Hà Nội)"; `tests/events/venues_test.go` | The venues are few, and each is named with its city |
| `CreateOptionForm`, `EditOptionForm`, through the related resource's policy, write path and `VisibleFor` fields | Meetup `venue_id`; Post `tags`; `tests/events/venues_test.go`, `tests/taxonomy/tags_test.go` | A moderator adds a venue, or fixes one's address, while scheduling a meetup, and an editor who fixes a venue never receives its door code; an editor tags a post with a new topic without leaving it |
| A relationship select within its related resource's scope, whose forged choice of another title's record is a validation error | Post `category_id`; the case `protected-state/relationship-scope` | A post files under a section of its own title, never under the other title's section of the same name |
| A select whose options follow another field's value, checked again on the save (`OptionsFunc` over `&p.CategoryID`, `halogen.TenantKey`) | Post `subcategory_id` | The subsection belongs to the chosen section, within the request's title |
| `NewBelongsToManySelect`, whose options the related resource searches within its scope | Post `tags`; `tests/posts/form_test.go` | The tags sync in the save's transaction, and a contributor, who can't list the tags, keeps or removes the ones an editor chose but adds none |
| `NewTreeSelect`, `IgnoreRecord`, with the save's check over the tree's locked rows | Category `parent_id`; `tests/taxonomy/categories_test.go` | Sections nest, and a section under itself, however deep, would close a loop out of the tree |
| `ToggleButtons`, `EnumOptions`, `Colors`, `Icons`, `Grouped`, `Default` | Post `stage`; `tests/posts/form_test.go` | A post's stage keeps one color and one icon wherever it shows, and a post starts as a draft |
| `ToggleButtons.Multiple`, `Tooltips`, `HiddenButtonLabels`, and a list of choices that may hold none | Venue `amenities`; `tests/events/venues_test.go` | Wi-Fi, step-free access, a projector and parking read as their icons alone, each named by its tooltip and to a screen reader, and a venue may have none of them |
| `ToggleButtons.Boolean` | Issue `track_opens` | Tracking a reader's opens is a yes or a no |
| `Radio`, `EnumOptions`, `Descriptions`, `Inline`, `Default`, and `Radio.Boolean` | Post `visibility` and `comments_enabled`; `tests/posts/form_test.go` | Three choices, each with who reads the post, and readers comment unless an editor closes the thread |
| `Radio` with `DisabledOptionsFunc` | Issue `status`, whose Sent no editor picks | An issue is sent by the mailing, never by hand |
| `CheckboxList` with `Columns` | Subscriber `interests`, "Editions" | A reader picks the editions they receive |
| `Checkbox.Accepted`, `VisibleWhen(form.Field(&p.Cover).Filled())` | Post `cover_licensed`; `tests/posts/uploads_test.go` | A cover needs the rights to it, and only a post with a cover asks |
| `Toggle` with a helper text | Agenda item `confirmed`, "Agreed with its speaker: it can move, but not go." | A slot that its speaker agreed to stays on the programme, and the editors know why they can't remove it |
| `ColorPicker`, `Swatches` | Category `color`; `tests/taxonomy/categories_test.go` | The section's accent on the website, picked from the theme's palette or typed, and refused unless it is a hex color |
| `DateTimePicker` with `MinDate`, `DatePicker`, `TimePicker` with `MinutesStep(5)` | Post `published_at` from the magazine's first issue, Post `expires_on`, Agenda item `starts_at` | A slot starts on the meetup's programme by the five minutes |
| `DateTimePicker` with `Timezone`, `DefaultFunc`, `AfterDate(form.RelativeDateNow)` | Issue `send_at`, on Hanoi time, the next Monday at 08:00 | The newsletter goes out on Monday mornings, never in the past |
| `DateRangePicker`, `Timezone`, `MinutesStep(15)` | Meetup "When", from `starts_at` to `ends_at`, on Hanoi time | Meetups keep Hanoi time, wherever the organiser is, and venues book their rooms by the quarter hour |
| `Hidden` with `FillOnCreateFunc`, beside a read-only select of the same column that the create page hides | Post `user_id` | A post is the creating staff member's, and the edit page shows whose it is without letting anyone change it |
| `Hidden` with a `Default` | Subscriber `source`, "panel" | A reader added by the team is told apart from one who signed up |
| `FileUpload.Image`, `Disk("local")`, `Directory`, `AcceptedFileTypes`, `MaxSize`, `ImageAspectRatio`, `ImageDimensions` | Post `cover`; the cases `uploads/cover` and `uploads/private-cover`, `tests/posts/uploads_test.go` | Licensed photos stay private, behind signed previews, at the 16:9 and 640 pixels of the website's cover slot |
| `FileUpload.Avatar`, `CircleCropper`, `Disk("public")`, `Visibility(halogen.FileVisibilityPublic)` | Staff `avatar`, and the profile's "Portrait" | The staff page and the website crop the portrait alike |
| `FileUpload` on a list, `Reorderable`, `MaxFiles(10)`, `PanelLayout(schema.PanelLayoutGrid)`, `AppendFiles` | Venue `photos`; `tests/events/venues_test.go` | The first photo leads, the venue's page has room for ten, and an organiser judges a room by its photos side by side, with the latest at the end |
| `AcceptedFileTypes("application/pdf")`, `MaxSize(20_480)`, `StoreFileNamesIn(&m.SlideNames)`, `Downloadable`, beside a `Hidden` field of the names | Meetup `slides`; `tests/events/slides_test.go` | The speakers' decks, posted after the meetup, which the website offers under the names their speakers gave them |
| `RichEditor` on HTML: a toolbar of groups with a heading menu, floating toolbars over tables and grids, a custom block, mentions, `MinHeight`, `ResizableImages`, `DisabledWhen`, and attachments on the private disk (`FileAttachmentsDisk`, `FileAttachmentsDirectory`, `FileAttachmentsAcceptedFileTypes`, `FileAttachmentsMaxSize`) through the upload route, with the stored image's ID in its `data-id` and the attachments' tamper check | Post `content`; `tests/posts/content_test.go`, `tests/posts/rich_content_test.go`, `tests/posts/uploads_test.go` | The article's benchmark tables, pros and cons, meetup cards that invite to a meetup to come and keep their preview once it starts, and @-mentions of the staff the writer may see; its images stay private, a forged or another post's image is refused, an image the article drops is deleted, and a ready post's copy is frozen |
| `RichEditor` on TipTap JSON, `ToolbarButtons`, `LinkProtocols("webcal")`, `FileAttachmentsVisibility(halogen.FileVisibilityPublic)` | Meetup `description` | A short public blurb needs a short toolbar, its images keep their public URLs, and it links the chapter's calendar feed |
| `RichEditor` with `MergeTags` and the merge tags tool | Issue `intro`, the editor's note | The note greets each reader by name, and email clients break tables, so the toolbar has none |
| `KeyValue`, `KeyLabel`, `ValueLabel`, `KeyPlaceholder`, `ValuePlaceholder`, `VisibleFor(policies.ViewVenueDetails)` | Venue `details`; `tests/events/venues_test.go` | The Wi-Fi network, the door code and who to call, which only the community team who opens the venue sees |
| `Repeater` with `Columns`, `ItemLabel`, `ItemNumbers`, `ExtraItemActions` (`action.NewCopyClientAction`), `AddActionLabel`, `MaxItems`, `Cloneable`, `Collapsible`, `Distinct` across the items, `RequiredIfAccepted` | Meetup `speakers`; `tests/events/speakers_test.go` | Organisers drag the speakers into the order they take the stage, copy a keynote speaker's email, and no two speakers share a GitHub account |
| A `FileUpload` in a repeater's items, on the public disk, with tokens bound to the item field's path (`speakers.headshot`) | Speaker `headshot`; `tests/events/speakers_test.go` | The event page shows each guest speaker's headshot, and a token uploaded for another list's items, or a path the meetup doesn't hold, fills none |
| `Builder` with typed blocks, `BlockIcons`, `AddBetween`, `RequiresDeleteConfirmation`, `MaxItems`, a block's `MaxItems(1)`, `Cloneable`, `Collapsed` | Issue `sections`; `tests/audience/sections_test.go` | Headings, stories and sponsors in order, a late story goes in where it belongs, and an issue pays for itself with one sponsor at most |
| A `FileUpload` in a block, on the public disk (`sections.sponsor.logo`) | The sponsor block's `logo`; `tests/audience/sections_test.go` | The newsletter shows its sponsor's logo beside the blurb |
| `CodeEditor` with `Language(schema.LanguageJSON)` | The settings' "Structured data" | The publisher's JSON-LD, which the website embeds in every page, is edited as the JSON it is |

### Field behaviour and layouts

| Feature | Place | Why it belongs there |
|---|---|---|
| `NewFlex().From(schema.ContainerSize3XL)`, `WithoutGrow` on a `Group` | The post form: its Content section beside the Publishing and Search engines aside once the form has 48 rem; `tests/posts/form_test.go` | A writer writes in a column of a readable measure, with when and where the post runs kept in view |
| `Form.TableOfContents` | The post form | An article's form is long, and its sections are a click away |
| `Section`, `Description`, `Icon`, `Compact`, `Collapsible`, `Collapsed` | The post's "Publishing" and "Search engines" | When and to whom readers see the post sit together in the aside, and writers seldom open what search engines read |
| A section beside its heading and description, with its fields' labels inline (`Aside`, `InlineLabel`) | The settings' "Publication", with its labels inline, and "Search engines" | A settings page reads down its headings, each beside the fields it describes |
| `Grid` | The post's stage and tags, and its category and subcategory, side by side once the Content section has 28 rem | A writer sets the stage beside the tags and the section beside its subsection |
| `Fieldset` with a `FusedGroup` | The venue's Address, with its postcode and city in one control; `tests/events/venues_test.go` | An address reads as one block, and an envelope's postcode and city as one line |
| `Wizard`, `SkippableOn(halogen.OperationEdit)`, `NewStep` with a description and an icon | The issue's Compose, Sections and Schedule; `tests/audience/issues_test.go` | Each step validates before the next opens, and an issue that exists opens any step at once |
| `Callout` with a status, `UnorderedList` | The issue's Schedule step, and the login page's notice | The send time is Hanoi's whatever the editor's zone, and a sent issue can't be taken back, so the step lists what to check first; the login tells a newcomer where their password comes from |
| A field that a policy's ability hides (`VisibleFor`): left out of the form, the record and the write | The fee (`policies.ViewFee`), the featured flag (`policies.FeaturePosts`) and the venue's details (`policies.ViewVenueDetails`); the case `protected-state/forged-values`, `tests/posts/form_test.go`, `tests/events/venues_test.go` | Only an admin sees what the magazine pays a writer, featuring a post is the editors' call, and the door code stays with the community team |
| A field that a policy's ability locks (`EditableFor`) | The category and subcategory (`policies.ViewAnyCategories`), the published flag and its date (`policies.PublishPosts`); `tests/posts/form_test.go` | A contributor sees where their draft is filed and whether it is out, and an editor files and publishes it |
| A field that an expression shows or requires (`VisibleWhen`, `RequiredWhen`), never written while it is hidden | The publication date while the post is published; the issue's send time while it is scheduled; the case `protected-state/hidden-by-expression` | A draft has no publication date, and a scheduled issue needs its time |
| A disabled field with a Markdown hint in a color, its icon and the icon's tooltip | The canonical URL, "Set on **import**" in the info color, with a lock | Only the posts import sets the original's URL, and the reason sits beside the field |
| Unique fields, unique within the title, and a unique rule over the rows that a callback keeps, with its own message (`UniqueWhere`, `ValidationMessage(form.RuleKindUnique, ..)`) | The tag's name and handle, the section's slug, the issue's number, and the section's name among the top-level sections; `tests/taxonomy/categories_test.go` | Two tags with one name, or two sections at one URL, would confuse the title's website, while News › Releases and Events › Releases share a name |
| A field derived from another (`DeriveFrom`) | The tag's handle from its name, the section's slug, the post's SEO title | Editors paste the handle as a hashtag, the slug is the section's URL, and the SEO title follows the headline until edited |
| Live validation over Precognition (`LiveValidation`) | The section's slug; the case `precognition/validate-only` | A taken slug shows its error as the editor leaves the field, through one request that writes nothing |
| Entries in a form (`entries.NewTextEntry`, `NewComputedTextEntry`) shown on edit, and on the View page alone (`VisibleOn(halogen.OperationView)`) | The post's created date and word count; the staff profile's email verification; `tests/staff/profile_test.go` | A writer sees how long their post is as they edit it, and only the profile tells when the email was verified |

### Columns

| Feature | Place | Why it belongs there |
|---|---|---|
| Text columns with a weight, a font, a size, an icon from a function and their card places (`Weight`, `FontFamily`, `Size`, `IconFunc`, `CardTitle`, `CardBadge`, `CardMeta`) | The posts' headline, with a pin before a featured post's, and slug; `tests/posts/columns_test.go` | A pinned post is told at a glance, and on a phone the card shows its headline, stage, author and date |
| A badge column with its values' labels and colors (`Badge`, `Labels`, `Colors`) | The posts' stage, the staff's role, the subscribers' status | A stage, a role and a reader's status read as the newsroom names them |
| Relationship columns, sortable and searchable through a belongs-to relation, with a placeholder (`NewRelationshipTextColumn`) | The posts' author and section | An editor reads and finds a post by its writer, and sees which posts no section holds |
| A date column with its distance on hover (`SinceTooltip`), and in a time zone of its own | The posts' publication date; the meetups' start and the issues' send time on Hanoi time | |
| A money column that a policy's ability shows, with a default (`Money`, `Default(0)`, `VisibleFor`) | The posts' fee; `tests/posts/columns_test.go` | Only an admin sees what the magazine pays for a post, and a staff writer's post shows 0 ₫ |
| Count, sum and average columns over a relation (`NewCountTextColumn`, `NewSumTextColumn`, `NewAvgTextColumn`), with a header tooltip and a wrapped header | The tags', sections' and staff's posts, the posts' comments, the staff's fees (`policies.ViewFee`) and average reading time; `tests/staff/columns_test.go` | An editor sees which topics and colleagues write the most, and an admin what the magazine paid each writer |
| `NewImageColumn` on a private disk, its signed URLs only for whom may view the record | The posts' cover; the case `uploads/private-cover`, `tests/posts/uploads_test.go` | A licensed cover shows only to the staff who may view the post |
| `NewImageColumn` circular, with a default URL | The staff's portraits | Every colleague has a face in the list, a default one until they upload theirs |
| `NewImageColumn` stacked on a list, `Decorative`, `Limit(3)` | The venues' photos; `tests/events/venues_test.go` | An organiser recognises a venue by its first photos |
| `NewIconColumn` as a boolean | The agenda items' Confirmed | The editors see at a glance which slots their speakers agreed to |
| A copyable column with a prefix, an issue's number with `#`, and a limited subject | The tags' handle, the issues' number and subject | Editors copy the hashtag into a social post, and a long subject stays on one line |
| `Toggleable` columns | The staff's email and average reading time | |
| A column group over two columns (`ColumnGroup`, `NewColumnGroup`), a column manager in a modal of two columns (`ColumnManagerLayout`, `ColumnManagerColumns`) and a list whose rows select without a bulk action (`Selectable`) | The posts' Publishing group, over the published icon and the expiry date | An editor reads at a glance what is live and until when, and hides the expiry until a campaign needs it |
| Cards: a split of a stack and a column from a container size, on a content grid by size (`ColumnsLayout`, `NewSplit`, `NewStack`, `From`, `ResponsiveContentGrid`) | The venues: their photos, then their name and city beside their seats; `tests/events/venues_test.go` | An organiser recognises a venue by its photos and picks one by its room |
| A list sent whole that the browser sorts and searches, a count column included (`ClientSide`) | The sections and the venues; `tests/taxonomy/categories_test.go`, `tests/events/venues_test.go` | The magazine has a handful of sections and a few dozen venues, which an editor sorts and searches with no request |

### Filters

| Feature | Place | Why it belongs there |
|---|---|---|
| A ternary filter, a multiple select filter, and relationship select filters whose options keep to the related resource's scope, one preloaded with an option for no record (`NewRelationshipSelectFilter`, `Preload`, `EmptyOption`) | The posts' published, stage, author and section filters; the case `lists/filters`, `tests/posts/list_test.go` | Editors list the drafts, what is live, a writer's posts or a section's, and the posts that no section holds yet |
| A ternary filter under its own name (`Name("verified")`) | The staff's "Email verified"; `tests/staff/columns_test.go` | An editor finds the colleagues who never confirmed their address |
| Query filters: a toggle, a ternary over a relationship, and a form of their own with its chips, each chip clearing its field (`NewQueryFilter`, `Toggle`, `NewQueryTernaryFilter`, `Schema`, `QueryWithFunc`, `IndicatorsFunc`) | The posts' My posts, Has comments and Reading time; the case `lists/query-filters` | A writer finds their own posts, an editor the posts that readers answered, and a short read for the newsletter |
| A relationship filter's options narrowed and labelled for the list (`QueryFunc`, `OptionLabelFunc`) | The posts' author filter, which offers the writers alone and marks the contributors "(freelance)"; `tests/posts/list_test.go` | An editor filters by who writes, and tells the staff writers from the freelancers |
| The filters in a wide modal on a grid of their own (`FiltersLayout`, `FiltersFormWidth`, `FiltersFormSchema`, `NewResponsiveFiltersGrid`, `NewFiltersGrid`) | The posts' filters, six to a row and the reading time below | Editors combine several filters at once |
| A query builder of typed constraints over text, select and date columns, with OR blocks, beside deferred filters above the list in a collapsible form of sections, with defaults (`NewQueryBuilder`, `DeferFilters`, `FiltersLayoutBeforeContentCollapsible`, `Default`) | The subscribers' Rules, status, confirmed and subscribed date; the case `lists/query-builder` | The audience desk segments the readers for a sponsor's edition without a query of its own |

### Tabs, sorting and grouping

| Feature | Place | Why it belongs there |
|---|---|---|
| Tabs that narrow the list by a filter, a constraint or a query, with their counts in a deferred prop (`NewTab`, `Filter`, `Constraint` with `table.IsNull`, `QueryFunc`, `BadgeCount`, `BadgeColor`) | The posts' All, Needs review and Scheduled; the case `lists/tab-counts` | The editors' queue is the posts in review that no editor took on yet, and the week's plan is the posts still to go out |
| A default sort of two levels (`DefaultSortBy`, `NewSort`) | The posts, by stage, then the latest published; the case `lists/sort-and-pages` | An editor reads the list in the workflow's stages, the latest first within each |
| A default sort of one column (`DefaultSort`) | The agenda items, by their position on the programme | A meetup's programme reads in the order its slots run |
| The records without a value last, whichever way the column sorts, on every engine | The posts by publication date; `tests/posts/list_test.go` | A draft has no date yet, and an editor sorting by date wants the dated posts first either way |
| Text sorted without regard to case, the default collation | The posts by headline; `tests/posts/list_test.go` | A headline that starts with a lowercase brand name sorts among the others |
| Groups by a column and by a relation, collapsible, named in the URL (`Groups`, `NewGroup`, `NewRelationshipGroup`, `Collapsible`) | The posts by stage or by section; the case `lists/group` | The editors plan the week by stage, and the desk plans the front pages by section |
| Saved views, private or shared and one default per user, kept per title in their table, with the policy's ability to share (`Panel.SavedViews`, `savedviews.New`, `Policy.ShareViews`) | The posts' views, sharing for the editors and up; the case `lists/saved-view-of-another-owner`, `tests/posts/saved_views_test.go` | A writer keeps their own queue, and the desk shares the week's plan |
| A list without its query kept in the session and without saved views, striped (`WithoutQueryPersistence`, `WithoutSavedViews`, `Striped`) | The subscribers | A segment is built for one send, and a long list of addresses reads row by row |

### Search

| Feature | Place | Why it belongs there |
|---|---|---|
| Searchable columns, through a belongs-to relation too, and a column that the table doesn't show (`Searchable`) | The posts by headline and author, the staff by name and email, the sections, tags, venues, agenda items, issues and subscribers, these by their last name too; the case `lists/search` | Each list finds a record by the words the newsroom remembers it by |
| A search that folds case and accents: `unaccent` on PostgreSQL, the accent-insensitive collations of MySQL and MariaDB, and ASCII letters alone on SQLite until LG9 | The subscribers by name; `tests/audience/subscribers_test.go` | Readers' Vietnamese names are typed with and without their accents |
| A trigram search (`SearchMode(schema.SearchModeTrigram)`), which on PostgreSQL matches any part of a value through the `gin_trgm_ops` indexes of `immutable_unaccent`, folding its accents, and elsewhere searches as the default does | The subscribers' search, and their Email and Name boxes; `tests/audience/search_test.go` | Support finds a reader among a million by part of an address or a name, without reading every row |
| A search of its own on a column (`SearchableIndividually`), read from `search_columns[name]=` | The subscribers' address and name; `tests/audience/search_test.go` | Support looks a reader up by the address a bounce names, or by the name a reader signs with, and never finds one by the other |

### Pagination and counts

| Feature | Place | Why it belongs there |
|---|---|---|
| Pages by previous and next without a count (`SimplePaginate`), and by cursor (`CursorPaginate`) | The staff's Posts and Reviews managers; the cases `lists/cursor` and `lists/per-page`, `tests/staff/relation_managers_test.go` | A writer's posts page without counting them again, and the reviews scroll by cursor |
| A count that stops at a limit (`CountLimit(10_000)`), "10000+" past it, and an exact count under it | The subscribers; `tests/audience/search_test.go` | The team searches and filters a million readers rather than reading them through, so the list counts its first 10,000, and a search or a filter counts exactly |

### Exports and imports

| Feature | Place | Why it belongs there |
|---|---|---|
| An export of the list (`Export`, `export.New`, `action.NewExportAction`) with columns the list doesn't show (`export.NewColumn(&p.CanonicalURL).Label("Original URL")`, `export.NewRelationshipColumn(&p.Tags, "name").Separator("; ")`) | The posts, from the toolbar beside the selection's actions; `tests/posts/transfers_test.go` | Editors plan the week in a spreadsheet and send the syndication partners the list, with each syndicated post's original and its tags |
| The export's choice of columns, written in the list's order whatever order they were checked in, with the export's own columns after the table's (`halogentest.ExportChoice`, `ExportRows`) | The posts: a partner picks the columns of their file; `tests/posts/transfers_test.go` | Each partner wants a different sheet of the same list, without an editor cutting columns by hand |
| A workbook or a CSV file (`Formats(xlsx.Workbook{}, export.CSV{})`), the workbook queued behind a plan that checks the user again, written with the columns of the request by a finishing job that the queue retries, kept under the panel and the title it started in, and its file sent as a database notification | The subscribers; the case `exports/queued`, `tests/audience/exports_test.go` | The newsletter's mailing service and the sponsors' reports want a workbook, a quick count wants a CSV file, and a failed write on the disk is tried again rather than losing the file |
| An export of the selected records (`action.NewExportBulkAction`) | The subscribers: the readers selected for a sponsor's report; `tests/audience/exports_test.go` | A sponsor gets the readers who opted into its edition, never the whole list |
| The policy's export ability (`Policy.Export`), checked on the request and again by the queued plan, each range and the finishing job, and a streamed export that refuses a column it lacks, no column and a kind of file it doesn't offer | `policies.ExportSubscribers`, for admins and moderators; the case `exports/forbidden`, `tests/audience/exports_test.go` | Editors help with the readers, but the mailing list leaves the panel only through the community team: a moderator moved to the editors' desk before the plan runs exports no reader, and one moved while the export runs is told it failed, with no file left behind |
| An import (`Import`, `imports.New`, `action.NewImportAction`) that files a record by a column (`ResolveRecord(&p.CanonicalURL)`), a relationship column with a fallback (`imports.NewRelationshipColumn(&p.Category, "name").Fallback("News")`), a cast (`CastFunc`) and an example sheet under the import's ability | The posts, from the list's header: a partner's feed separated by semicolons, its licences dated day first, and a section the magazine lacks filed under News; `tests/posts/transfers_test.go` | Importing the same feed again updates its articles rather than filing them twice, and a viewer, who writes no post, files none from a feed |
| An import that updates the records it finds and fills the ones it adds (`ResolveRecord(&s.Email)`, `FillOnCreate(&s.Source, "import")`), with its headers guessed (`Guess`) and a blank cell that keeps the stored value (`IgnoreBlankState`), refusing a file it can't take and a mapping without its required columns, and its report sent by a finishing job that the queue retries | The subscribers: a meetup's sign-up sheet; the cases `imports/import` and `imports/example`, `tests/audience/imports_test.go` | A reader already on the list keeps their address and gets their name and editions updated, and the organizer learns at once what is wrong with a file |

### Entries (View pages)

| Feature | Place | Why it belongs there |
|---|---|---|
| Text entries with a size, a weight, a badge, a line clamp, a limit, a placeholder, a copy button, HTML sanitized on the server, a date and its distance, and a computed entry with its tooltip | The post's View page; `tests/posts/view_test.go` | Colleagues read the post as readers meet it, and a `<script>` that reached the database never runs on the page |
| Relationship entries as a limited, expandable list of badges, and a repeatable entry over a relation | The post's tags and comments; the venue's meetups in a grid of two; `tests/posts/view_test.go`, `tests/events/venues_test.go` | A post's topics and its thread, and what a venue has hosted, read on its page |
| Icon entries, boolean, and icon only with their labels | The post's published flag and visibility | The lock or the globe says Private or Public on hover and to a screen reader |
| Entries with an inline label, an icon, a number with a suffix, an alignment and a column span | The venue's address, capacity, city and phone; `tests/events/venues_test.go` | The address sits beside the capacity and the city beside the phone |
| Image entries on a disk: a private disk's signed URLs, a public disk's own, stacked and limited (`NewImageEntry`, `Disk`, `Stacked`, `Limit`) | The post's licensed cover on the `local` disk, the venue's photos on the `public` disk; `tests/posts/uploads_test.go`, `tests/events/venues_test.go` | A licensed cover reaches the colleagues who read the post by a URL that expires, and an organiser sees the room before booking it |
| A key-value entry that a policy's ability shows | The venue's details (`policies.ViewVenueDetails`); `tests/events/venues_test.go` | The door code reaches the community team alone, never a board member's browser |
| An entry that a policy's ability shows, whose value the others never receive, as money in a locale of its own (`Money("VND")`, `Locale("vi-VN")`) | The post's fee (`policies.ViewFee`), "2.500.000 ₫" whatever the reader's language; `tests/posts/view_test.go` | Only the admins who pay the writers see what a post earns, an amount in đồng as Vietnam writes it |
| An entry's suffix action, a record action named by its type or a URL action (`SuffixAction[Publish]`, `SuffixURLAction`) | The post's publication date with Publish, its canonical URL with Open original; `tests/posts/view_test.go` | An editor publishes, or checks the original, from the value it changes |
| A section that loads once it shows (`Lazy`) | The post's "Dates, words and comments" | The thread and the word count load only for whoever opens them |

### Actions

| Feature | Place | Why it belongs there |
|---|---|---|
| A record action as a type, with an icon, a color, a confirmation, a modal's field, a description over the record and a key binding, shown on the records that a function keeps (`action.NewRecordAction`, `ModalDescriptionFunc`, `KeyBindings`, `VisibleFunc`) | Publish, on each unpublished post's row and in its pages' headers; the case `actions/record-action`, `tests/posts/actions_test.go` | An editor publishes a writer's post at once, or at the time the modal sets, with the headline that readers will see in front of them |
| An action that the policy authorizes for each record, hidden from a user it denies, whose run answers the policy's own words | Publish (`policies.PublishPost`); the case `actions/denied-action`, `tests/posts/actions_test.go` | An editor publishes any post and an author their own, while a contributor's post waits for an editor |
| An extra action in a record action's modal footer, opened on the input that the modal holds (`ExtraFooterAction`, `Fill`) | Schedule instead (`SchedulePost`) beside Publish; `tests/posts/actions_test.go` | An editor about to publish plans the post for later from the same modal, at the time they had chosen |
| A run from the version that the page showed (`RequiresVersion`), refused once a save has moved it, and a run that moves the version as a save does | Publish and Publish selected; `tests/posts/runs_test.go` | An editor publishes the post they reviewed, never a version that its writer changed since |
| A precognitive run, which validates the modal's input and runs nothing, the built-in Delete included | Publish, Publish selected and Delete; `tests/posts/runs_test.go` | The modal shows its errors as the editor fills it, and a check never publishes or deletes a post |
| A modal that uploads files: its uploads bound to the action, its files stored after its input validates, kept when the run succeeds and deleted when it fails | "Upload slides" (`UploadSlides`) on each meetup's row, authorized by `policies.UpdateMeetup`; `tests/events/slides_test.go` | The speakers' decks join the meetup after the night, without opening its whole form, and a token uploaded for the meetup's own form serves no action, nor the other way round |
| A record action that answers with a file it streams (`Downloads`, `action.Download`) | Download fee statement (`DownloadFeeStatement`) in a staff member's row menu, for the admins (`policies.ViewFee`); `tests/staff/fee_statement_test.go` | Accounts reconcile a freelance writer's invoice with the fees of their posts, a statement that never has to fit in memory |
| A resource action in the list's header (`action.NewResourceAction`) | Sync partner feed (`SyncPartnerFeed`); the case `actions/resource-action`, `tests/posts/actions_test.go` | An editor pulls the syndication partners' articles in as drafts |
| A URL action on the records that have a URL, opened in a new tab (`action.NewURLAction`, `URLFunc`, `OpenURLInNewTab`) | Open original, on the syndicated posts; the case `actions/url-action` | An editor checks the original of a partner's article |
| A group of actions in a row's menu (`action.NewActionGroup`) | Open original, Edit and Delete on each post's row; View, Edit, Download fee statement and Delete on each staff member's | The rarer actions stay a click away, beside the row's Publish |
| A group of actions behind a labelled, outlined button (`action.NewActionGroup`, `Label`, `Icon`, `Button`, `Outlined`) | The Settings page's Tools; `tests/panel/settings_test.go` | The upkeep of the website, which the settings' editors reach for less often than the form, waits behind one button |
| A confirmation without input (`RequiresConfirmation`, `ModalDescription`) and a disabled action with the denial as its tooltip (`AuthorizationTooltip`) | Purge the website's cache (`PurgeCache`) in the Settings page's Tools, which starts a new generation of the website's page cache; `tests/panel/settings_test.go` | A website that runs slower for a while deserves a confirmation, and a viewer sees why the purge isn't theirs to run |
| The built-in Edit, View, Delete and bulk Delete, authorized by the resource's policy | The posts, meetups, venues, issues and staff (`policies.DeletePost`) | A writer deletes an unpublished post of their own, and an editor any unpublished post |

### Bulk actions

| Feature | Place | Why it belongs there |
|---|---|---|
| A bulk action that authorizes and runs on each selected record once, in its own transaction, which compares the version whatever the panel's transactions, skips a record with a reason and reports each record's outcome (`action.NewBulkAction`, `action.Skip`, the flash's `bulkOutcome`), at most ten runs a minute (`RateLimit`) | Publish selected, in the posts' toolbar; the case `actions/bulk-action`, `tests/posts/actions_test.go`, `tests/posts/runs_test.go` | An editor publishes the ready posts of a selection, the toast says how many were skipped, and a stuck button mustn't flood the website |
| The built-in bulk Delete on a nested resource, each record under the parent's path and its policy | The agenda items' toolbar: the slots that fell through, while a confirmed slot stays; the case `nested/bulk-action` | The editors clear a meetup's empty slots in one go, and a slot that its speaker agreed to can only move |

### Form actions

| Feature | Place | Why it belongs there |
|---|---|---|
| A form action in a section's header that sets fields of the form's state (`action.NewFormAction`, `Section.HeaderActions`, `form.State.Set`) | Publish now, beside the post form's Publishing heading; `tests/posts/runs_test.go` | An author or an editor turns Published on and dates it in one click, and the save publishes the post |
| A form action that runs only beside a field that the page shows the user | A test panel's action beside the fee; `tests/posts/runs_test.go` | An action over the fee runs only for the admin who sees the fee |
| A form action beside a field of a schema page's form (`HintAction`), run over the form's state as the browser holds it under the page's submit ability, which validates what it reads and answers a toast, at most five times an hour (`RateLimit(rate.PerHour(5))`) | Send a test email (`SendTestEmail`) beside the settings' contact address, for the editors; `tests/panel/settings_test.go` | An editor makes sure the magazine's mail goes out from an address before saving it, and the mail provider never takes the magazine for a spammer |

### Relation managers

| Feature | Place | Why it belongs there |
|---|---|---|
| A relation manager per relation, as a tab under the owner's edit page, whose table loads when its tab shows or with the page when a link opens the tab, its state under its own namespace | The staff's Posts and Reviews; `tests/staff/relation_managers_test.go` | An editor reads a writer's work and their reviews from the writer's record |
| The owner authorized as its page authorizes it, and the related resource's scope and policy over every row, create, link and unlink | The staff record's tabs; the cases `relation-managers/owner-policy` and `related-scope`, `tests/staff/relation_managers_test.go` | An editor manages a writer's posts, never an admin's, and a staff record shows only the posts that the posts resource lets the user reach |
| A manager's icon, its badge counted after the page shows (`BadgeFunc`) and its tab shown for the owner that a function keeps (`VisibleFunc`) | Posts with the post count; Reviews with the drafts that await review, "Awaiting review"; `tests/staff/relation_managers_test.go` | A moderator or a viewer writes nothing, so their record has no Posts tab, and an editor sees how many drafts wait |
| Associate and Dissociate on a has-many relation (`action.NewAssociateAction` with `QueryFunc`, `action.NewDissociateAction`) and the View modal | Reviews: unpublished posts only; `tests/staff/relation_managers_test.go` | An editor assigns a draft to a reviewer and releases it, and a published post awaits no review |
| Attach, Detach and bulk Detach on a belongs-to-many relation, the attach preloaded and searched by two columns, and a create that a function replaces (`action.NewAttachAction`, `SearchColumns`, `action.NewDetachAction`, `NewDetachBulkAction`, `NewCreateAction().CreateFunc`) | The post's Tags (`PostTags`); `tests/posts/relation_managers_test.go` | An editor retags a post, and a tag typed there that the title has already is the one the post takes |
| Hooks on a manager's own writes (`RelationManager`'s `AfterCreate` and `AfterSave`) | Posts: the posts' `uniqueSlug`; `tests/staff/relation_managers_test.go` | A post written from a writer's record takes no address that another post of the title holds |

### Pages and host components

| Feature | Place | Why it belongs there |
|---|---|---|
| A schema page over a singular record (`halogen.NewPage`, `Form`, `MountFunc`, `SubmitFunc`), in a cluster (`Cluster`), under the panel's transactions | Settings (the `Setting` row) in the Website cluster, which `policies.ViewSettings` opens; the case `pages/schema-page-submit`, `tests/panel/settings_test.go` | The publication's settings are one record, which the magazine edits rather than lists |
| A schema page's submit under its own ability (`SubmitFor`), with its denial above the read-only form, a `403` for a submit sent anyway, and its sidebar item for the staff who may open it alone | Settings, which viewers and authors read under "Only editors change the settings.", and which a moderator neither opens nor sees in the sidebar; `tests/panel/settings_test.go` | Everyone on the staff may look up the publication's address or tagline, and only editors change them |
| A schema page's header actions (`HeaderActions`), page actions under their own abilities, run at the page's `actions` route | Settings' Tools; `tests/panel/settings_test.go` | The tools that keep the website working sit above the settings they belong with |
| A schema page's uploads, for its file fields alone | The profile's portrait, while the settings, which have no file field, take none; `tests/panel/settings_test.go` | An upload serves the field it was made for, never a page that holds no file |
| A custom page with typed props, its own access and a query of its own (`halogen.NewCustomPage`, `Component`, `Slug`, `Title`, `Authorize`, `CalendarProps`, `CalendarQuery`), as wide as the window (`MaxContentWidth(schema.WidthFull)`), whose component the asset module registers | The Calendar at Events: the month's published posts and meetups on their days in the reader's time zone, a writer's own posts alone, each event linked to the page its reader may open, and its month paged by `?month=`; `tests/events/calendar_test.go` | Organisers and writers plan the month where it is laid out, and a month grid reads better the wider it is |
| A custom page's handler with its own authorization, whose URL the props carry (`Handler`, `halogen.HandlerURL`) | `MoveMeetup`: an organiser drops a meetup on another day of the Calendar, and a writer is refused with the handler's words; the case `pages/custom-page-handler`, `tests/events/calendar_test.go` | A meetup that changes date is rescheduled where the month is laid out, by the community team alone |

### Enums and write events

| Feature | Place | Why it belongs there |
|---|---|---|
| Enums that label, color and describe themselves, and name their icons | `models.Stage`, `models.Visibility`, `models.Role`, `models.Amenity` | A stage, a visibility, a role and an amenity read the same in every form, column and entry |
| Write events with the tags that a save links, and the action events (`halogentest.AssertWriteEvent`, `AssertActionEvent`) | The posts' saves and actions; `tests/posts/saves_test.go`, `tests/posts/actions_test.go` | The newsroom's record of each change names what the change touched |

### Widgets and dashboards

| Feature | Place | Why it belongs there |
|---|---|---|
| The home dashboard (`halogen.NewDashboard[models.User, widgets.DashboardFilters]("")`) with typed filters that the browser keeps (`PersistFilters`): a `DateRangePicker` and a relationship `Select` of the sections behind `policies.ViewAnyCategories`, validated before any widget reads them | `/admin/forge`: "Days", and the Section for those who may list the sections; `tests/pages/dashboard_test.go` | The editor-in-chief looks at the same days and section each morning, from wherever they open the panel |
| A stats overview sent with the page across the whole grid (`Eager`, `ColumnSpanFull`), a count compared with the days before (`Count`, `ComparePrevious`) with a daily trend as its sparkline (`Trend`, `Per(schema.IntervalDay)`, `Last(30)`), shown by an ability inside the widget | `AudienceOverview`: the readers who subscribed in the last 30 days against the 30 before, for the staff who may see readers, and the upcoming meetups; `tests/pages/dashboard_test.go` | What the editor-in-chief checks first each morning: whether the audience grows, and what meetups come |
| A sum and a maximum as money (`Sum`, `Max`, `Money("VND")`), in a widget behind an ability (`VisibleFor(policies.ViewFee)`), whose data a user it denies never receives, even by a reload that asks for it | `WriterFees`, "Writer fees this month", for the admins; the case `widgets/refused-widget`, `tests/pages/dashboard_test.go` | Pay stays private |
| A line chart of a daily trend between the filters' days (`NewLineChart`, `Between`), cached for each user (`Cache(10*time.Minute, time.Hour)`), behind `policies.ManageSubscribers` | `NewSubscribers`; `tests/pages/dashboard_test.go` | The count is costly and moves slowly, and readers' addresses are private |
| A doughnut chart of a partition by a relation's title (`NewDoughnutChart`, `Partition`), headed by the filters (`Heading`) | `PostsByCategory`: the published posts by section, or by subsection of the section that the filters choose; `tests/pages/dashboard_test.go` | The editor-in-chief balances the sections |
| A second dashboard at its slug, with its title, its sidebar item leading its desk, its access, its filters behind the header (`FiltersInModal`), a widget from a container size (`VisibleFrom(schema.ContainerSizeLG)`) and a page action in its header (`HeaderActions`, `action.NewPageAction`) | Audience → Overview, for the community team (`policies.ManageSubscribers`), with "Remove bounced readers"; `tests/pages/dashboard_test.go` | Readers' addresses are private, a phone leaves out a daily chart too narrow to read, and the team clears the bounced readers out of the list from their desk |
| Header widgets placed on the list (`HeaderWidgets`, `On(halogen.WidgetPageIndex)`), a stacked bar chart of weekly trends (`NewBarChart`, `Stacked`, `Per(schema.IntervalWeek)`, `Last(8)`) that reads the list's query (`TableQuery`) | The posts' list alone: the posts that each section published in each of the last eight weeks, a writer's own while the list keeps to My posts; `tests/posts/widgets_test.go` | The desk sees its rhythm above the posts, and a post's edit and View pages neither show nor compute it |
| Header widgets on every page of a resource: an area chart with its typed filter (`NewAreaChart`, `ChartFilter`, `Filter`, `GrowthPeriod`'s `Label`) and a pie chart (`NewPieChart`, `Labels`, `NewDataset`) | The subscribers: the audience's growth over the last 12 months or by year, and the readers by status as the list labels them; `tests/audience/widgets_test.go` | The audience desk looks at this year's months and at the years behind them |
| Footer widgets placed on the View page (`FooterWidgets`, `On(halogen.WidgetPageView)`), aware of the record (`RecordKey`), whose data loads apart from the page, and an empty state with an action (`NewEmptyState`, `Action`, the meetups' `CreateURL`) | The venue's View page: "Meetups held" and "Seats reserved", or "No meetups held yet" with "Plan a meetup" for those who may; the case `widgets/deferred-reload`, `tests/events/venue_activity_test.go` | An organiser reading about a venue sees what it has hosted, and a venue that has hosted nothing invites one |

### Notifications and auth pages

| Feature | Place | Why it belongs there |
|---|---|---|
| Database notifications (`databasenotifications.New("notifications")` among the application's packages before the panel, which the panel's boot checks, and `DatabaseNotifications`), stored in the action's transaction (`SendToDatabase`), with a link that marks them read, the bell and its unread count | Publish of another writer's post tells its author, "Published", with a link to the post's edit page; `bootstrap/app.go`, the case `notifications/mark-read`, `tests/posts/notifications_test.go` | Editors publish the contributors' posts, and the contributors need to know, while a publish that rolls back notifies nobody |
| The same notification as a toast on every page of the panel that its user has open (`Broadcasting`, `Broadcast`) | Publish; `tests/posts/notifications_test.go` | The author learns at once that their post is out |
| A toast that stays until the user closes it, with an action (`Notification.Persistent`, `NewNotificationAction`) | Publish's "Published.", with the post's headline and "View post"; `tests/posts/notifications_test.go` | The editor reads which post went out, and opens it or moves on |
| `PasswordReset()`: a link mailed to the address, the same answer whether or not an account has it, and no link for whom the panel keeps out | The staff's login; the case `authentication/password-reset-throttle`, `tests/panel/account_test.go` | Staff reset a forgotten password themselves, and the page tells no stranger who works at the magazine |
| The profile (`Profile`), a schema page that leads the user menu, with the login address read-only, the portrait, the bio and the language, and the password change, which keeps this session and ends the others | Staff: "Portrait", "Printed under your articles." and English or Tiếng Việt; the case `authentication/password-update`, `tests/panel/account_test.go` | Staff keep their own details and language, and a changed password signs out a laptop left logged in elsewhere |

### Test helpers

| Helper | Where it's used |
|---|---|
| `halogentest.ActAsFirst` | Every test that acts as a persona, and the conformance runner |
| `halogentest.ReadHTTPCases`, `ReadKnownMissing` and `ActAs` | `tests/conformance/conformance_test.go` |
| `halogentest.AssertResourceSmoke` | `tests/smoke/smoke_test.go`, `tests/events/speakers_test.go`, `tests/events/venues_test.go`, `tests/audience/sections_test.go` |
| `halogentest.ResourceAt`, with its `Autosave` | `tests/posts/runs_test.go`, `tests/posts/saves_test.go` |
| `halogentest.AssertSchemaSnapshot` | `tests/posts/snapshots_test.go` |
| `halogentest.ReadFormPage` and its field assertions | `tests/posts/uploads_test.go`, `tests/taxonomy/tags_test.go`, `tests/audience/issues_test.go`, `tests/events/slides_test.go`, `tests/events/speakers_test.go`, `tests/events/venues_test.go`, `tests/panel/settings_test.go` |
| `halogentest.Validate` | `tests/taxonomy/tags_test.go`, `tests/events/venues_test.go`, `tests/panel/settings_test.go` |
| `halogentest.AssertTableColumnExists`, `AssertTableFilterExists`, `AssertCanSeeTableRecords`, `AssertCanNotSeeTableRecords` and `AssertCountTableRecords` | `tests/posts/list_test.go`, `tests/posts/columns_test.go`, `tests/staff/columns_test.go` |
| `halogentest.ReadInfolist` | `tests/posts/view_test.go` |
| `halogentest.CallAction`, `CallActionAsShown`, `CallBulkAction`, `CallResourceAction` and `CallFooterAction`, with `ActionModal` and `FooterActionModal` | `tests/posts/actions_test.go`, `tests/posts/runs_test.go`, `tests/posts/notifications_test.go`, `tests/events/slides_test.go`, `tests/staff/fee_statement_test.go`, `tests/pages/dashboard_test.go`, `tests/panel/settings_test.go` |
| `halogentest.AssertRecordActionVisible`, `AssertRecordActionHidden`, `AssertRecordActionEnabled`, `AssertRecordActionURL`, `AssertHeaderActionVisible`, `AssertHeaderActionHidden`, `AssertBulkActionAllowed`, `AssertBulkActionNotAllowed`, `AssertActionHasLabel`, `AssertOutcome` and `AssertActionHalted` | `tests/posts/actions_test.go`, `tests/posts/runs_test.go`, `tests/posts/notifications_test.go`, `tests/staff/fee_statement_test.go`, `tests/staff/relation_managers_test.go` |
| `halogentest.AssertActionEvent` and `AssertWriteEvent` | `tests/posts/actions_test.go`, `tests/posts/saves_test.go`, `tests/posts/relation_managers_test.go`, `tests/staff/relation_managers_test.go` |
| `halogentest.AssertNotified` and `Toasts` | `tests/posts/actions_test.go`, `tests/posts/notifications_test.go`, `tests/posts/relation_managers_test.go`, `tests/staff/relation_managers_test.go`, `tests/audience/issues_test.go`, `tests/pages/dashboard_test.go`, `tests/panel/account_test.go`, `tests/panel/settings_test.go` |
| `halogentest.AssertDatabaseNotificationSent`, `AssertDatabaseNotificationNotSent` and `AssertNotificationBroadcast` | `tests/posts/notifications_test.go` |
| `halogentest.NewRelationManager` and `ReadRelationManager` | `tests/staff/relation_managers_test.go`, `tests/posts/relation_managers_test.go` |
| `halogentest.StatsOverviewData` | `tests/pages/dashboard_test.go`, `tests/events/venue_activity_test.go` |
| `halogentest.ChartData` | `tests/pages/dashboard_test.go`, `tests/posts/widgets_test.go`, `tests/audience/widgets_test.go` |
| `halogentest.AssertWidgetVisible` and `AssertWidgetHidden` | `tests/pages/dashboard_test.go` |
| `halogentest.Export`, `ExportChoice` and `ExportRows` | `tests/audience/exports_test.go`, `tests/posts/transfers_test.go` |
| `halogentest.QueuedExportPlan`, `AssertExportQueued`, `RunBatchThen`, `RunBatchCatch` and `QueuedExportFinish` | `tests/audience/exports_test.go` |
| `halogentest.Import`, `AssertImportQueued` and `ReadCSV` | `tests/audience/imports_test.go`, `tests/posts/transfers_test.go`, `tests/staff/fee_statement_test.go` |
| `halogentest.QueuedImportFinish` | `tests/audience/imports_test.go` |

### Not placed

These are what the Rust edition's panel has and the Go edition doesn't place yet, each with the place it lands in and the task that brings it:

- **The tenant menu and the tenant's name in the shared props**: `admin/panel.go`, T70.38.
- **The contributors' portal** at `/write`, a second panel whose home is the contributor's drafts (`home_url_with`), whose columns, filters and tabs take their labels from the `Portal` catalog, and which shows the Calendar too, from its own asset module: a panel of its own, T70.38, with its sign-up, T70.36.
- **The tags without a sidebar item** (`WithoutNavigation`, the Rust edition's `navigation = false`), with **the Activity page** leading the sidebar in their place: `admin/panel.go`, with the activity log, T70.33.
- **Global search** over the posts, staff, subscribers, meetups, agenda items and venues, with the newsroom catalog's words for its results' details: their resources and `admin/lang/newsroom`, T70.33.
- **The reindex that every save of a post starts** (`ReindexPost`, which writes its entry in the post's history): the post's `AfterSave`, with the activity log, T70.33.
- **The posts' full-text search** (`SearchMode(schema.SearchModeFullText)`, `SearchLanguage("english_unaccent")`, over the headline, slug, excerpt and content, the most relevant first until a sort is chosen, through the posts' full-text index and `posts_fts` on SQLite): `admin/posts.go`, T70.28. The Go module searches by full text; the posts resource takes the mode with the posts' other searches, and the posts' role snapshots with it.
- **Invite staff**, the slide-over in the Settings page's Tools that invites colleagues behind a password confirmation: `admin/settings.go`, T70.36.
- **Send a test email's own toast when it is throttled**, which says when the next test may go (the Rust edition's `rate_limited_notification_with`), in place of the panel's own: `admin/settings.go`, T70.23.
- **A colleague added from the staff list as an invitation** (a replaced create and the invitation that sets the member's own password), so `policies.InviteStaff` refuses every create, and with it **the staff's smoke test**: `admin/staff.go` and `tests/smoke`, T70.36.
- **Change role behind a password confirmation, and a change of email by a link sent to the new address**: the staff's rows and the profile, T70.36.
- **Multi-factor authentication**, the login's challenge and the profile's authenticator app and email codes: `admin/panel.go` and the profile, T70.34.
- **The shared account of a public deployment** (`DEMO_LOGIN_EMAIL` and `DEMO_LOGIN_PASSWORD` filled into the login's own fields, and `DEMO_NOTICE` as a second callout): `StaffLogin` in `admin/panel.go`, once an account page sets the defaults of the panel's fields, T70.18.
- **The staff form's vertical tabs and the time zone select**: `admin/staff.go` and the contact details, T70.7.
- **The staff record's Access page** (`Panel.Abilities`: each ability that the panel checks, allowed or denied for the member), in its sub-navigation: `admin/staff.go`, T70.29.
- **The Agenda item's badge in the meetup's sub-navigation** (the slots that no speaker has agreed to yet, in the warning color): `admin/agenda_items.go`, T70.29.
- **The subscribers' smoke test and View page**: `admin/subscribers.go`, T70.15.
- **The post's sub-navigation**: its Comments and Tags relation pages (the post's thread, moderated from its page) and its SEO preview, a read-only record page: `admin/posts.go`, T70.29.
- **The post's reviewer field** (`QueryFunc` over verified staff, `SearchableColumns`, `OptionLabelFunc`, shown while the post is in review or ready), and the reviewer's notification: `admin/posts.go`, T70.5.
- **The posts' other actions**: Submit for review, the Editorial group's Feature and Copy category to the selected posts, Preview post, and Change author with the new author's notification: `admin/posts.go`, T70.9.
- **The post's collaborative content** (`RichEditor.Collaborative`, its shared draft and attachments) and **the discussions**, a post's review thread and the next issue's planning thread, whose rows the seed holds: `admin/posts.go` and `admin/issues.go`, T70.37.
- **An infolist in an action's modal** (`action.Content`), the comment that Approve shows, and **a toast's action that runs a record action** (`NotificationAction.RunURL`): with the comments resource, T70.38.
- **The comments resource**, with **a comment's body in Markdown and its attachments** (`MarkdownEditor`, `AttachFiles`, the comments directory on the public disk) and **Add comment** on a post: `admin/comments.go` and `admin/posts.go`, T70.38.
- **The comments' queue**: its groups by day, the moderators' shared My spam sweep view, and Pending in the list's header with the queue's count (`ResourceURLAction`, which the Go edition doesn't build yet): `admin/comments.go`, with the comments resource, T70.38.
- **The pending comments on the dashboards**: the overview's count, which reloads as comments change, and the Pending comments table on the home and audience dashboards, polled every 30 seconds where no Reverb server reaches the panel: `admin/dashboard.go` and `admin/widgets`, with table widgets (T70.17), live widgets (T70.31) and the comments resource (T70.38).
- **Next meetup**, the dashboard's custom widget with its venue's map and a link to the Calendar's month, which the asset module already lists: `admin/dashboard.go`, with custom widgets, T70.25.
- **The venue's map** (the `MapPicker` custom field, the location column in the list's collapsible panel and the location entry on its View page, which the asset module already lists), **Locate on map**, the form action under its Address that drops a pin from OpenStreetMap, and the map's tiles in the Content Security Policy: `admin/venues.go` and `admin/panel.go`, with custom fields, columns and entries, T70.25.
- **The Redirects plugin**, with its resource, whose paths search exactly and sort by their bytes (`WithoutSearchFolding`, `SortCollation(table.CollationBinary)`), Check a link, its render hooks (the banner on a post's edit page and the notice at the end of the sidebar), its stylesheet and the download of the redirects that lead nowhere: a plugin of its own, T70.40.
- **A live field that the server fills** (`AfterStateUpdated`, a meetup's capacity from its venue): `admin/meetups.go`, T70.42.
- **The meetups' other actions and fields**: Add speakers to one meetup, Replicate in a group, the stream's key and URL, the programme's agenda items in the meetup's form, which writes the same slots as its Agenda page, the languages and audiences: `admin/meetups.go`, T70.9 and T70.42.
- **Schedule a meetup**, the venue View page's action in steps: `admin/venues.go`, T70.9.
- **The venue's Meetups relation manager**, loaded with the page: `admin/venues.go`, T70.11.
- **The AI tables and Bao Le's forgotten access token** (`halogen_oauth_*`, `halogen_access_tokens`): P54 and P55, after 1.0.

Like the Rust edition, this one places no rules that depend on the user and the record, since every rule of the magazine holds for everyone; no navigation built per user (`NavigationFunc`); no login rate limit or session lock of its own (`LoginRateLimit`, `SessionLock`, `SessionLockWait`); no check of a login beyond its password (`AccountPage.AuthenticateFunc`), since the magazine asks for no captcha; no upload in a page's header action; and no relation manager's import, which no manager of the magazine needs. The module's own tests cover each.
