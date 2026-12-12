# The Forge in Go

The Forge publishes two software magazines, The Forge and The Anvil. Editors commission articles, the photo desk manages images, moderators review discussions and the events team plans meetups. The newsletter desk sends each title’s issues to its readers. Contributors work in Vietnamese at `/write`.

The Go and Rust editions use the same seed and HTTP cases. The [coverage map](#coverage-map) pairs each feature with its declaration, tests and purpose in the magazine.

## Run the panel

Run the commands below in `go/examples/demo`. Its module resolves Halogen through `replace halogenhq.dev/halogen => ../..`. The link at `public/build` serves the Rust demo’s theme and asset module. To build them, run `npm --prefix rust/examples/demo run build:theme` and `npm --prefix rust/examples/demo run build:halogen` from the repository root.

Use a disposable database. Migration recreates the tables and the seed writes files to `storage/app`. Set `DATABASE_URL` in your environment or in `.env` for SQLite, PostgreSQL, MySQL or MariaDB.

```sh
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve --port=8001
```

Open `/admin` to visit the first title you joined. The title's menu at the top of the sidebar switches to your other titles, and for an admin it leads to the title's profile and to **Register publication** at `/admin/new`. Use ⌘K or Ctrl+K to search. Open **Newsroom → Media** to find the Hanoi meetup photos by file name. Both titles use the same private library. A post’s pages show its history, comment thread and search preview. Under **Administration**, admins and board members can review a title’s activity or open a staff profile to review a colleague’s work.

Readers comment on a public post that takes comments with `POST /posts/{post}/comments`, six times a minute at most. Each comment waits in the title's moderation queue, which shows it at once with Reverb and within 30 seconds without it.

Run `laravel queue:work` alongside the server for workbook exports, subscriber imports, Unsubscribe, Email the selected subscribers and Send. The person who starts a run can track its progress and cancel it under the top bar.

To broadcast changes to other open panels, set `BROADCAST_CONNECTION=reverb` and configure `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT` and `REVERB_SCHEME` using the [broadcasting guide](https://laravel.com/go/docs/0.x/broadcasting#configuration). Run `laravel reverb:start` alongside the server and worker. Without Reverb, lists and background runs poll for changes.

Run `laravel halogen:doctor` to check storage, panel configuration and database tables, including the activity log. A healthy panel returns HTTP 204 at `/admin/ready`.

## Logins

Sign in at `/admin/login` with `password`. Admins and editors also need a code. Add the setup key from the [staff seed](database/seeders/staff.go) to an authenticator app. The application key encrypts those keys. Staff manage factors on their profile. Admins can reset a colleague’s factors. Each HTTP persona uses the first seeded staff member in that role after the challenge.

| Name | Email | Role | Titles | Language | Time zone |
|---|---|---|---|---|---|
| Linh Tran | `test@example.com` | admin | every title, without a row | English | Hanoi's |
| Minh Nguyen | `editor@example.com` | editor | The Forge, The Anvil | Vietnamese | Hanoi's |
| An Pham | `author@example.com` | author | The Forge | English | Hanoi's |
| Bao Le | `contributor@example.com` | contributor | The Forge | Vietnamese | Hanoi's |
| Chi Vo | `moderator@example.com` | moderator | The Forge, The Anvil | Vietnamese | Hanoi's |
| Dung Hoang | `viewer@example.com` | viewer | The Forge, The Anvil | English | `Europe/Berlin` |
| Hai Do | `invited@example.com` | author, unverified | The Forge | English | Hanoi's |

GitHub sign-in needs `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` and `GITHUB_REDIRECT_URI`. Use `/admin/auth/github/callback` as the callback path. GitHub must verify an existing staff address. The panel checks access and the second factor.

Contributors register at `/write/register`, verify their address and wait for an editor to grant membership in a title. To invite staff, an admin opens **Settings → Tools → Invite staff** and confirms their identity. The invitation directs each colleague to the password reset page to request a personal link.

## Application layout

| Path | Responsibility |
|---|---|
| `bootstrap/app.go` | Register the database, migrations, seed, renderer, jobs, notifications and both panels. |
| `models`, `policies` | Define the records, membership of each title and the abilities of each role. |
| `database/migrations`, `database/seeders` | Create the tables, the workflow tables and `imported_rows` among them, and seed the same records in the same order as the Rust app. Dates follow the day of the seed and files go to the corresponding disks. |
| `admin` | Declare the resources, pages, actions and widgets under each title's path, such as `/admin/forge`. Configure the panels, accounts, palette, activity log and post indexing job. |
| `stores` | List the newsroom’s images directly from the private disk. |
| `routes`, `handlers`, `events` | Handle the throttled email verification link and the website's comment form outside the panel, and announce each comment to its title's queue (`CommentPosted`). |
| `public`, `resources/views` | Serve the wordmarks, icons, theme and asset module. Embed the meetup card that posts can include, and render an issue's email. |
| `tests`, `bench` | Check the application and measure common requests. |

## Run the tests

```sh
go vet ./...
DATABASE_URL='sqlite::memory:' go test ./...
```

The client supplies `APP_BASE_PATH` and the encryption key. Tests use `laraveltest.SeedOnce`, `RefreshDatabase` and fake local and public disks. Give server engines a dedicated test database. Include the title in lookups because The Forge and The Anvil share some section and tag slugs.

The runner in `tests/conformance` checks the HTTP cases outside `smoke/` against the contract. Sign-in cases use guest browsers. Recovery and impersonation give the admin a recovery code. Realtime cases use Reverb’s settings to sign grants. A passing case in `known-missing.json` fails the suite until its entry is removed. Smoke tests cover posts, sections, tags, meetups, venues and issues.

- Follow editorial work in `tests/posts`, `tests/actions` and `tests/taxonomy`. The photo desk’s search, file selection and paging checks live in `tests/media`.
- Follow a discussion from a post to the moderation queue in `tests/comments`. These tests cover the website's comment form, the queue's live parts and polling, Approve's modal, the trash, totals, ordering and undo after a later decision.
- Hold each title to its own records, members and background work in `tests/tenancy`. Two fixture panels there cover tenant domains and billing, which the magazine doesn't use.
- Look in `tests/panel` for sign-in, signed mail links, security events, guest reads, navigation, localisation and the command palette. Permissions live in `tests/security`, dashboards in `tests/pages` and timelines and pruning in `tests/activity`.
- Find staff access and contact details in `tests/staff` and agenda views in `tests/events`.
- In `tests/audience`, the queue and workflow fakes step through deliveries and imports. The mail fake checks each blind copy. The cancellation test uses the database queue because the fake stores no batch. It drains jobs with `queue:work --stop-when-empty`.

### Benchmarks

Use SQLite or a dedicated server database with `bench` in its name. The default seed creates 10,000 subscribers and 10,000 posts. To compare two sizes, run

```sh
BENCH_ROWS=10000,1000000 go test ./bench -run '^$' -bench . -benchtime 50x
```

The benchmarks measure lists, bulk deletion, bell reloads and post exports. Exports above the streaming limit run the plan, ranges and finishing job. The report gives median and 99th percentile latency, query counts and response sizes before and after gzip compression.

## Coverage map

Paths are relative to this application. Case names refer to `conformance/http`. The [remaining placements](#not-placed) identify the task responsible for each gap.

### The panel and its shell

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| The application catalog in English and Vietnamese (`Catalog`, `i18n.NewCatalog`, `Messages`, `Label`) | `admin/lang/newsroom` supplies the dashboards’ day labels and the palette’s author, category, venue, date and meetup labels. See `tests/panel/globalsearch_test.go`. | Staff read search details and dashboard filters in their own language. |
| Staff login, logout and throttling | `admin/panel.go`, `policies.ViewPanel`, the cases `authentication/login`, `logout`, `throttle` and `csrf-token-mismatch` | Everyone on staff works in the same newsroom. |
| The host's login form (`Login`, `halogen.NewAccountPage`, `Form`) | `StaffLogin` in `admin/panel.go`, `tests/panel/account_test.go` | The callout tells colleagues how to set their password from an invitation. |
| The React renderer (`react.New()`) among the application's packages and as the panel's renderer, whose bundle the panel serves at `/vendor/halogen-react/`, with the first page's chunks preloaded from its manifest | `bootstrap/app.go`, `admin/panel.go` | The newsroom's own components, the map picker, the next meetup and the Calendar, are React components, so the panel draws with the React renderer, whose bundle the package embeds and serves without Node |
| An asset module that lists the components and pages it registers (`AssetModules`, `NewAssetModule`, `Components`, `Pages`), imported through the import map at its content hash, with the boot's refusal of a component that a page renders and no module lists | `/build/halogen-extensions.js`, which the Calendar's page needs. `tests/panel/theme_test.go` | The Calendar is the magazine's own page, which the browser loads from the module, and a page whose component no module registers fails the boot rather than a staff member's visit |
| A theme in place of the renderer's stylesheet, at its content hash, which joins the Inertia version (`Theme`) | `/build/halogen/theme.css`. `tests/panel/theme_test.go` | The Calendar and the map picker need utilities that no Halogen component uses, such as the month grid's fixed layout, which the theme compiles in the same pass as the renderer's classes |
| The user's name with their role, such as "An Pham (Author)" (`UserNameFunc`) | `admin/panel.go`, `models.Role`'s `Label`. See the case `authentication/login` | A screenshot of the user menu tells a section editor from a writer |
| The user's portrait in the user menu (`UserAvatarFunc`) | The staff's `avatar` on the `public` disk. `tests/panel/theme_test.go` | Each staff member shows with the face that the website prints under their articles |
| The brand's logos: one for each theme, its height, and the mark that the collapsed sidebar shows (`BrandLogo`, `DarkModeBrandLogo`, `BrandLogoHeight`, `BrandLogoCollapsed`) | The magazine's wordmark, `public/logo.svg` and `public/logo-dark.svg`, and its anvil, `public/logo-mark.svg`. `tests/panel/theme_test.go` | The staff know the magazine's panel at a glance in either theme, and a sidebar folded to its icons has room for the anvil alone |
| `Favicon`, `TouchIcon`, `Manifest` and `ThemeColor` with a color for each theme | `public/favicon.ico`, `public/apple-touch-icon.png` and `/admin/manifest.webmanifest`. `tests/panel/theme_test.go` | Staff pin the panel to their phones' home screens, where it opens like an app, in the page's colors |
| `Colors`, from any opaque CSS color | `halogen.NewColors().Primary("#1447e6")`. `tests/panel/theme_test.go` | The accent is the blue of the logo's anvil, and its shades pass 4.5:1 in either theme |
| A panel icon replaced by its alias (`Icons`, `halogen.IconAliasDashboardNavigationItem`) | The way home in the sidebar, which wears the anvil. `tests/panel/theme_test.go` | The dashboard's item carries the magazine's logo in the line of the panel's other icons |
| `Translations("vi", ..)`, embedded from `admin/lang/halogen/vi.json`, and `LocaleFunc` | The panel. `tests/panel/languages_test.go` | The newsroom is in Hanoi: the panel speaks the staff member's `locale`, or else the first language of a guest's `Accept-Language`, through `language.ParseAcceptLanguage`, and a Vietnamese persona reads no English of Halogen's |
| The request's locale as its formatting locale, which every number, amount and date of the renderer takes | The post form's fee, which a staff member whose locale is `vi` reads as "2.500.000 ₫" and an English one as "₫2,500,000". `tests/panel/languages_test.go` | A fee is typed and read as the staff member's language writes it |
| `Timezone("Asia/Ho_Chi_Minh")`, `TimezoneFunc` | The panel, and Dung Hoang's `Europe/Berlin`. `tests/panel/timezone_test.go` | The posts' dates and the publication date's picker read in Hanoi time from any browser, while the board member in Berlin reads them in his own zone |
| `FormDefaults(halogen.NewFormDefaults().WithoutSeconds())` | The panel's date and time pickers, such as the post's publication date and Publish's "Publish at". `tests/posts/actions_test.go` | Posts are scheduled to the minute |
| `DatabaseTransactions()` | The panel. `tests/posts/saves_test.go` | Every write and every action's run commits with its hooks, its tags and its events, or not at all |
| `UnsavedChangesAlerts()` | The panel. `tests/panel/navigation_test.go` | A writer who leaves a half-edited post is asked first |
| `UserMenuItems` with a link that a policy's ability shows | "Style guide", for the staff who write and edit (`policies.ViewStyleGuide`). `tests/panel/navigation_test.go` | The magazine's style guide is a click away from whoever writes |
| A second `UserMenuItems` group, `navigation.NewActionMenuItem`, an `action.NewUserMenuAction` with a confirmation and a danger color | "Clear my drafts", for the writers (`admin/user_menu_actions.go`). `tests/panel/user_menu_test.go` | A writer starts their pitches over, and their published posts stay where they are |
| The application's `verification.verify` route | `routes/web.go`, `tests/panel/account_test.go` | The seeded invitee stops at the verification prompt before entering the newsroom. |
| `ErrorNotification(http.StatusRequestEntityTooLarge, ..)` | The panel. `tests/posts/uploads_test.go` | Writers attach photos straight from their cameras, which can pass the server's 16 MB |

### Accounts and access

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| `Registration`, `auth.NewRegistration`, `EmailVerification` | `Portal` in `admin/accounts.go`, `handlers/verification`, `accounts/registration` | A writer chooses their byline and verifies an address before an editor gives them a title. |
| `SocialLogin` with GitHub | `staffGitHub` in `admin/accounts.go`, `tests/panel/accounts_test.go` | Staff can use their verified GitHub address and keep the panel's second factor. |
| `EmailChangeVerification` and `auth.RequestEmailChange` | `admin/profile.go`, `tests/panel/accounts_test.go` | The profile asks for the current password. The login address stays the same until the replacement is verified. The original mailbox receives a link to cancel or undo the change. |
| `RequiresPasswordConfirmation` | Staff → Change role and Settings → Tools → Invite staff in `admin/accounts.go`, `accounts/confirmation` | An admin confirms their identity before granting access. Returning to a filtered staff list reopens the chosen colleague's action. |
| `Impersonation` and `auth.NewImpersonateAction` | `admin/staff.go`, `models/user.go`, `accounts/impersonation` | An admin can see a writer's panel and return through the banner. Both switches produce events. |
| Tenant access | `accounts/guest-list`, `tests/panel/guests_test.go` | Both panels protect their titles. A separate fixture checks that a public list and its infolist admit only the guests their policies allow. |

### The publisher's titles (tenants)

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| Tenants: each title's pages under its slug, the titles a staff member works for (`tenancy.HasTenants`), every title for an admin, and the first title they joined as the one the panel opens (`tenancy.HasDefaultTenant`) | `admin/panel.go`, `models.User`'s `Tenants`, `CanAccessTenant` and `DefaultTenant`. See the case `tenancy/tenant-url`, `tests/tenancy/membership_test.go` | The publisher runs two titles, and a writer for one never reaches the other, whose every page and write answers them as a title that doesn't exist would |
| The title's menu: its name and logo (`tenancy.Tenant`, `tenancy.HasTenantAvatar`), the staff member's other titles, loaded as the menu opens and each leading to the page they are on (`tenants`), the profile of the title (`TenantProfile`) and the page that registers one (`TenantRegistration`, with `RedirectFunc` to `tenancy.URL`) | `models.Publication`'s `TenantName` and `TenantAvatarURL`, `RegisterPublication` and `EditPublicationProfile` in `admin/publications.go`, under `policies.CreatePublication` and `UpdatePublication`. `tests/tenancy/membership_test.go`, `tests/tenancy/profile_test.go` | The section editor who serves both titles switches between them on the page she reads, and the admins launch a title, which takes no other title's slug nor a path of the panel, and keep its name, tagline, logo and accent |
| Records owned by their title (`TenantOwnershipRelationship` on `publication_id`), whose create takes the title from the URL whatever the request names, and whose unique fields are unique within the title | The posts, sections, tags, subscribers and issues. See the cases `protected-state/relationship-scope` and `tenancy/forged-tenant-key`, `tests/tenancy/isolation_test.go`, `tests/tenancy/ownership_test.go`, `tests/smoke` | Each title has its own posts, sections, tags, readers and newsletter, a reader may subscribe to each title once, and The Anvil's tag of a name leaves The Forge free to take it |
| Records owned through their parent (`TenantOwnershipRelationship` on a belongs-to relationship), within the scope of the panel's resource of the parent | The comments, through their post (`admin/comments.go`). `tests/tenancy/isolation_test.go`, `tests/comments/scroll_test.go` and `lists/date-filter` | A comment belongs to the title that owns its post, and its Comments badge, its queue and its date filter count that title's alone (`ScopedQuery`) |
| Records shared by every title (`WithoutTenantScope`) | The staff, the meetups, their agenda items and the venues. `tests/staff`, `tests/events` | The publisher's staff and events serve both titles, so a staff member, a meetup, its programme or a venue has one record whichever title the panel shows |
| The request's title in its code and in the jobs that it queues (`tenancy.Key`) | The invitations, the subsections' options, the partner feed's sync, Clear my drafts, Remove bounced readers, the title's profile, and `ReindexPost`, which carries the post alone. `tests/tenancy/ownership_test.go` | The host's own queries keep to the title of the request, and the reindex that a save queues notes the title it ran under |

### Navigation

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| Resources outside the sidebar (`WithoutNavigation`) and a policy-controlled item (`VisibleFor`) | Editors reach tags through posts. Activity sits in Administration beside Staff and Website. See `admin/activity.go` and `tests/panel/navigation_test.go`. | Admins and board members review the title’s history where they manage the newsroom. |
| Groups that fold away, one collapsed at first (`navigation.NewGroup`, `Collapsible`, `Collapsed`) | The desks: Newsroom, Events, Audience and Administration, collapsed (`admin/navigation.go`). `tests/panel/navigation_test.go` | Each role works at one or two desks, and most staff never open Administration |
| A resource's icon, group, sort and parent item (`NavigationIcon`, `NavigationGroup`, `NavigationSort`, `NavigationParentItem`) | The posts with the sections under them in the Newsroom, the meetups and venues at Events, the subscribers and issues at Audience, the staff in Administration. `tests/panel/navigation_test.go` | The sidebar reads as the magazine's desks |
| Cluster generation, path, landing page, breadcrumbs and sub-navigation (`make:halogen-cluster`, `halogen.NewCluster`, `Cluster`) | Website in `admin/navigation.go`, `tests/panel/website_test.go` and `pages/schema-page-submit` | One Administration item opens the first permitted page under Website. Settings lives at `/admin/forge/website/settings`. |
| The panel's own items: a URL that a function builds for the user from a typed target, a link that opens in another tab, each shown by a policy's ability (`navigation.NewItem`, `URLFunc` over the posts resource's `CreateURL`, `OpenURLInNewTab`, `VisibleFor`) | "New post" in the Newsroom (`policies.CreatePost`), "Analytics" in Administration (`policies.ViewAnalytics`). `tests/panel/navigation_test.go` | Writers start a post from wherever they are, on the title they work in, and the editors read the website's analytics on its own site |
| A page's badge that a function counts for the user (`NavigationBadgeFunc`) | The Calendar at Events: the meetups of the week. `tests/events/calendar_test.go` | Organisers and writers plan around the week's meetups |

### Security, delivery and tooling

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| A strict Content Security Policy on every response of the panel, with a nonce of its own on each, which scripts and style elements need, and the broadcast server's origin in `connect-src` when the panel broadcasts | The panel. See the case `security/content-security-policy`, `tests/panel/csp_test.go` | A script that reaches a post's content never runs in an editor's browser, while the toasts that Reverb carries still reach the pages |
| `ContentSecurityPolicy(func(csp) { csp.ReportToPanel() })`, the throttled `POST /admin/csp-reports` that logs each report | The panel. `tests/panel/csp_test.go` | Whatever the policy refuses, such as a style that a plugin's update adds without the nonce, lands in the newsroom's log |
| Uploads that need `create`, or `update` of the record they name, or the action or page that they serve, the per-user throttle, `FilesDisk("local")` for the uploads that wait, and `MaxPendingUploadBytes` | The post's cover and the images in its content, the venues' photos, the speakers' headshots, the sponsors' logos, the meetups' decks, "Upload slides" and the profile's portrait. 64 MB for each writer. See the cases `uploads/cover` and `uploads/private-cover`, `tests/posts/uploads_test.go`, `tests/events/slides_test.go`, `tests/panel/settings_test.go` | Viewers read every post but upload nothing, an upload serves the field, the action and the page that it was made for alone, and abandoned drafts can't fill the newsroom's disk |
| An upload that a save takes only from the session that made it, within its day | The post's cover. `tests/posts/uploads_test.go` | A token copied out of one writer's browser fills nobody else's post |
| Encrypted columns under a fixed test key | `models.User`'s second factor, `tests.New` | A seeded copy left by an earlier run still decrypts in the next one |
| PostgreSQL, MySQL, MariaDB and SQLite, through the drivers that the application lists (`laravel.Options.Drivers`), with Halogen's search, sort and date buckets per engine | `bootstrap/app.go`. CI's `go-databases` job, on the oldest and the latest release of each server | The publisher hosts the magazine on whichever database its host offers |
| `halogen:doctor`, with `--strict` and `--json`, and the readiness route (`console.Commands`, `ReadinessRoute`), with the probe that writes and deletes a file where uploads wait on the files disk | `bootstrap/app.go`, `admin/panel.go`. `tests/panel/doctor_test.go` | The deploy sends traffic to a release once its tables, its queue and the disk that its writers' uploads wait on pass the checks |
| A request's stages in spans of their own, `halogen.authorize`, `halogen.validate`, `halogen.write` and `halogen.query`, through Laravel for Go's tracing | Every resource's pages and actions. `tests/posts/trace_test.go` | A slow save shows which stage took the time, and never the post's words |
| The list's records and what goes with them as lazy props over one read | The posts list. `tests/posts/query_counts_test.go` | The bell, the badges and the weekly chart reload without reading a post |
| A record page's option labels, file URLs, action states and form actions as lazy props | The post's edit and View pages. `tests/posts/view_test.go` | A reload that asks for the record alone reads nothing else of the post |
| The navigation, the user menu and the resources that a user may create as once props, keyed by the user, the title, the locale and the catalog | The sidebar, the user menu and the command palette. `tests/panel/navigation_test.go`, `tests/panel/palette_test.go` | A staff member moving from page to page keeps the sidebar that the browser holds, and a change of title or language gives them the sidebar it reads |
| Engine-specific DDL (`unaccent` and `immutable_unaccent`, the posts' full-text index, the subscribers' trigram indexes, `posts_fts` on SQLite, the redirects' binary collation on MySQL and MariaDB) | `database/migrations/search.go`, `newsroom.go`, `halogen.go` | The lists' searches read them, as the Rust edition's do |
| A deterministic seed with the Rust edition's keys, the discussions' rows keyed by their moment, and the files that its rows name stored on their disks | `database/seeders`. `tests/conformance` | A case names record keys, slugs and counts that hold in both editions, the review and planning threads keep the Rust edition's ULIDs, and every seeded cover, photo, deck and portrait opens |

### Resources

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| `Clone`, `WithoutCreatePage` and `PageHeadingFunc` | Archived posts in `admin/post_pages.go` and `tests/posts/archive_test.go` | Editors correct posts published more than 90 days ago. Writers see only their own, and the shelf accepts no submissions. |
| A table over files (`TableSource`, `NewSourceTable`, `NewSourceResource`, `SourceQuery`, `SourcePage`) | Newsroom → Media in `admin/media.go`, `stores/media.go`, `tests/media/library_test.go` and `lists/media` | Editors and board members browse private article images from both titles. File names break ties when sorting by size or upload time so each image appears on one page. |
| `SoftDeletes`, `Restore` and `ForceDelete` | Comments in `admin/comments.go`, `policies/comments.go` and `resources/soft-deletes` | A moderator removes a comment from its thread and count. An editor can restore it. Only an admin can erase it for good. |
| Policies by `Role`, each holding every ability its resource's pages need | `policies`. `tests/smoke` and each area's smoke test | A persona is a role, never an address, and no operation is open because its ability was left out |
| Simple resources, created and edited in the list's modal (`Simple`) | `admin/tags.go`, `admin/categories.go`. `tests/smoke/smoke_test.go` | A tag is a name and its hashtag, and a section is a name, its slug, its parent and its accent, so neither needs a page of its own |
| A record title attribute (`RecordTitleAttribute`) | The sections', tags', venues' and staff's names, the posts' headlines, the meetups' and agenda items' titles, the issues' subjects and the subscribers' addresses. `tests/posts/actions_test.go` | Editors call each record by the name the magazine uses, so its card, its messages and a bulk run's outcomes do too |
| A resource's own slug and labels (`Slug`, `ModelLabel`, `PluralModelLabel`, `NavigationLabel`) | The staff, at `/staff`, each a "staff member". the agenda items, whose page is "Agenda". `tests/staff`, `tests/events/agenda_test.go` | The magazine speaks of its staff, never of users, and of a meetup's agenda |
| A query scope (`QueryFunc`) | The posts (a writer's own) and the staff (a writer's own record). `tests/staff/relation_managers_test.go`, the case `relation-managers/related-scope` | A writer reaches only their own posts and record, and anyone else's is a 404 to them |
| Staff creation through invitations | `policies.InviteStaff` and `admin.InviteStaff` | An admin invites colleagues to the current title. Each colleague chooses their own password. |
| A model hook that reads the acting user (`auth.ID`, then `auth.User`) and refuses the write with the policy's words, while the seed, which acts as no one, writes freely | `models.Post`'s `Creating` and `Updating`. `tests/staff/relation_managers_test.go` | Writers see who reviews their post but never choose, through any form or manager |
| Hooks that change the values a fill, a create and a save read or write (`MutateBeforeFill`, `MutateBeforeCreate`, `MutateBeforeSave`, `FormData`) | The post's reading time from its words, and `publishNow`. `tests/posts/content_test.go`, `tests/posts/runs_test.go` | A post opens with a reading time to keep or correct, and a post that an editor publishes without a date goes out at once |
| Hooks after a create, a save and a delete (`AfterCreate`, `AfterSave`, `AfterDelete`), whose refusal rolls the write back | The post's `uniqueSlug` and `deleteCover`. `tests/posts/saves_test.go`, `tests/posts/uploads_test.go` | The post's model hooks derive its slug as they write, so only the saved post tells whether another post of the title has the address, and a deleted post's licensed cover leaves the private disk |
| A delete that a hook refuses with a conflict's message (`BeforeDelete`) | The staff's `handedOver` | A staff member's posts go with them, so their posts are handed over first |
| A resource that leaves the panel's transactions (`WithoutDatabaseTransactions`) | The subscribers. `tests/audience/subscribers_test.go` | The double opt-in mail that a create sends mustn't wait on a transaction |
| Version tokens and the conflict flash (`Version` on `lock_version`) | `admin/posts.go`. See the case `writes/conflict`, `tests/posts/saves_test.go` | An editor and a writer co-edit a post, and neither overwrites the other's save |
| A form locked for a reason (`FormLockedFunc`): the reason's callout, read-only fields, no Save, a forced save's danger toast, and the lock checked again on the record that the save reads with its row locked | The issues, once sent. `tests/audience/issues_test.go`, with the contested issues as a race fixture | The readers already have a sent issue, so it can't change, and a send that races a save finds the issue locked before the save writes over it |
| A nested resource (`ParentResource`), whose list, pages and bulk actions answer under the parent record's path, behind the parent's breadcrumbs, and a record of another parent a `404` | The agenda items under their meetup, at `/admin/forge/meetups/{meetup}/agenda-items` (`admin/agenda_items.go`, `policies/agenda_items.go`). See the case `nested/bulk-action`, `tests/events/agenda_test.go` | The editors plan a meetup's programme slot by slot on the meetup's own pages, which the community team reads, and a slot is reached through its meetup alone |
| The smoke test of a resource (`halogentest.AssertResourceSmoke`) | The posts, sections and tags in `tests/smoke/smoke_test.go`, the meetups in `tests/events/speakers_test.go`, the venues in `tests/events/venues_test.go`, the issues in `tests/audience/sections_test.go` | Each resource that the staff run from its own pages is walked through by the `Role` that runs it, and kept from the `Role`s that its policy keeps out |

### A resource's pages

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| `RecordSubNavigation` with `View`, `Edit`, `Relation`, `Page` and `Resource` | Posts, staff profiles and meetups in `resources/record-pages`, `tests/staff/contact_details_test.go` and `tests/events/agenda_test.go` | Staff can reach each page their role allows, including the read-only SEO preview. |
| `Abilities` and `Allows` on the current panel | Staff → Access in `admin/access.go`, `resources/access` and `tests/staff/access_test.go` | An admin checks a colleague’s grants and sees which decisions depend on the record. |
| `ParentNavigationBadgeFunc` | Meetup → Agenda in `admin/agenda_items.go`, `resources/parent-badges` and `tests/events/agenda_test.go` | Organisers see how many speakers still need to confirm a slot on this programme. |
| A View page with an infolist (`Infolist`) | The posts and the venues. `tests/posts/view_test.go`, `tests/events/venues_test.go` | Colleagues read a post, and organisers check a venue's logistics |
| `MaxContentWidth(schema.WidthFull)`, with the form's buttons in a bar that stays in view | The posts' pages. `tests/posts/form_test.go` | The list's many columns and the form's two use the whole window |
| `Autosave(5 * time.Second)`, its quiet save back to the edit page, and the conflict that a save by hand meets too | The posts' edit page. `tests/posts/saves_test.go` | A writer's edit is saved as they pause, and an editor's save between two autosaves is never overwritten |
| A create page filled from its URL (`?fill[..]`), with what a field may not take left out | The posts. `tests/posts/form_test.go` | A link from elsewhere in the newsroom starts a post with its headline and tags |
| A save's own toast with an action (`SavedNotificationFunc`, `NotificationAction`) | The posts: a live post's save says that readers see it at once, with a View link. `tests/posts/saves_test.go` | Whoever saves a live post knows that readers already read it |
| The create's redirect to the list, and "Create & create another" (`CreatePageRedirectFunc`) | The subscribers. `tests/audience/subscribers_test.go` | The community team adds one reader after another from support requests |
| Header actions of the list, the edit page and the View page (`IndexHeaderActions`, `EditHeaderActions`, `ViewHeaderActions`) | The posts: the partner feed's sync and the import on the list, Publish and Open original on the post's pages. The issues: Send and Edit on the View page. See the case `actions/resource-action`, `tests/posts/actions_test.go`, `tests/audience/queued_test.go` | An editor syncs or imports the partners' articles from the list, publishes or checks the original of the post they read or edit, and sends an issue once they have read it through |
| Record page form (`halogen.NewRecordPage`, `Form`, `MountFunc`, `SubmitFunc`, `UniqueIn`) | Staff → Contact details in `admin/staff_contact.go`, `tests/staff/contact_details_test.go` and `resources/record-page-unique` | Editors can keep a colleague’s email while changing the time zone. Live validation and submission reject an address another colleague uses. Readers without Update see a read-only form and a forced submit returns 403. |

### Form fields

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| `TextInput`, `MaxLength`, `Autofocus` | Post `title`. `tests/posts/form_test.go` | A writer types the headline first |
| `Email`, `Unique` | Staff `email`, Subscriber `email` |  |
| `Tel`, `Copyable` | Venue `phone`. `tests/events/venues_test.go` | Organisers paste the venue's number into their phones on the night |
| `URL`, `PrefixIcon("globe")` | Venue `website`. `tests/events/venues_test.go` |  |
| `Datalist`, `Autocapitalize(schema.AutocapitalizeWords)`, `Autocomplete(schema.AutocompleteAddressLevel2)` | Venue `city`. `tests/events/venues_test.go` | The cities that already host meetups come first, and another is typed as it is, capitalized on a phone |
| `Integer`, `MinLength(5)` and `MaxLength(6)` on a string, `Autocomplete(schema.AutocompletePostalCode)` | Venue `postal_code`. `tests/events/venues_test.go` | Vietnamese and Singaporean postcodes are six digits and Thai ones five, and the browser's contact AutoFill fills the postcode itself |
| `MinLength(2)`, `MaxLength(2)`, `OneOf("VN", "SG", "TH")` | Venue `country_code`. `tests/events/venues_test.go` | The Forge's meetups happen in three countries |
| `Rules(rule.AlphaNum)`, `Rules(rule.AlphaDash)`, `Rules(rule.Timezone)` | Tag `handle`, Speaker `github`, the contact details' time zone | A hashtag can't hold a dash, a GitHub account holds nothing else, and a time zone is one the panel can show times in |
| `MutateDehydratedStateFunc(strings.ToLower)` | Subscriber `email`. `tests/audience/subscribers_test.go` | A reader can't subscribe twice in two cases |
| Number inputs with bounds and a suffix, and a money input | The post's reading time ("min") and fee in đồng, a venue's capacity ("seats"), a speaker's minutes, an agenda item's minutes | A reading time is between one minute and ten hours, a fee is never negative, a room holds at least one, and a slot lasts between five minutes and four hours |
| `Textarea`, `Rows`, `Autosize`, `MaxLength`, `RequiredIf(&p.Stage, models.StageReady)`, `BelowContent(form.NewCharacterCountSlot())` | The post's excerpt. `tests/posts/form_test.go` | A post can't be ready to publish without its teaser, and the writer sees how much room is left |
| `Select` with `EnumOptions`, `DisabledOn(halogen.OperationEdit)` | The staff's role | A role is chosen when a colleague joins |
| `Relationship`, `Preload`, `OptionLabelFunc` | Meetup `venue_id`, "Toong Hoàn Kiếm (Hà Nội)". `tests/events/venues_test.go` | The venues are few, and each is named with its city |
| `CreateOptionForm`, `EditOptionForm`, through the related resource's policy, write path and `VisibleFor` fields | Meetup `venue_id`. Post `tags`. `tests/events/venues_test.go`, `tests/taxonomy/tags_test.go` | A moderator adds a venue, or fixes one's address, while scheduling a meetup, and an editor who fixes a venue never receives its door code. an editor tags a post with another topic without leaving it |
| A relationship select within its related resource's scope, whose forged choice of another title's record is a validation error | Post `category_id`. See the case `protected-state/relationship-scope` | A post files under a section of its own title, never under the other title's section of the same name |
| A select whose options follow another field's value, checked again on the save (`OptionsFunc` over `&p.CategoryID`, `tenancy.Key`) | Post `subcategory_id` | The subsection belongs to the chosen section, within the request's title |
| `NewBelongsToManySelect`, whose options the related resource searches within its scope | Post `tags`. `tests/posts/form_test.go` | The tags sync in the save's transaction, and a contributor, who can't list the tags, keeps or removes the ones an editor chose but adds none |
| `NewTreeSelect`, `IgnoreRecord`, with the save's check over the tree's locked rows | Category `parent_id`. `tests/taxonomy/categories_test.go` | Sections nest, and a section under itself, however deep, would close a loop out of the tree |
| `ToggleButtons`, `EnumOptions`, `Colors`, `Icons`, `Grouped`, `Default` | Post `stage`. `tests/posts/form_test.go` | A post's stage keeps one color and one icon wherever it shows, and a post starts as a draft |
| `ToggleButtons.Multiple`, `Tooltips`, `HiddenButtonLabels`, and a list of choices that may hold none | Venue `amenities`. `tests/events/venues_test.go` | Wi-Fi, step-free access, a projector and parking read as their icons alone, each named by its tooltip and to a screen reader, and a venue may have none of them |
| `ToggleButtons.Boolean` | Issue `track_opens` | Tracking a reader's opens is a yes or a no |
| `Radio`, `EnumOptions`, `Descriptions`, `Inline`, `Default`, and `Radio.Boolean` | Post `visibility` and `comments_enabled`. `tests/posts/form_test.go` | Three choices, each with who reads the post, and readers comment unless an editor closes the thread |
| `Radio` with `DisabledOptionsFunc` | Issue `status`, whose Sent no editor picks | An issue is sent by Send, never by hand |
| `CheckboxList` with `Columns` | Subscriber `interests`, "Editions" | A reader picks the editions they receive |
| `Checkbox.Accepted`, `VisibleWhen(form.Field(&p.Cover).Filled())` | Post `cover_licensed`. `tests/posts/uploads_test.go` | A cover needs the rights to it, and only a post with a cover asks |
| `Toggle` with a helper text | Agenda item `confirmed`, "Agreed with its speaker: it can move, but not go." | A slot that its speaker agreed to stays on the programme, and the editors know why they can't remove it |
| `ColorPicker`, `Swatches` | Category `color`. `tests/taxonomy/categories_test.go` | The section's accent on the website, picked from the theme's palette or typed, and refused unless it is a hex color |
| `DateTimePicker` with `MinDate`, `DatePicker`, `TimePicker` with `MinutesStep(5)` | Post `published_at` from the magazine's first issue, Post `expires_on`, Agenda item `starts_at` | A slot starts on the meetup's programme by the five minutes |
| `DateTimePicker` with `Timezone`, `DefaultFunc`, `AfterDate(form.RelativeDateNow)` | Issue `send_at`, on Hanoi time, the next Monday at 08:00 | The newsletter goes out on Monday mornings, never in the past |
| `DateRangePicker`, `Timezone`, `MinutesStep(15)` | Meetup "When", from `starts_at` to `ends_at`, on Hanoi time | Meetups keep Hanoi time, wherever the organiser is, and venues book their rooms by the quarter hour |
| `Hidden` with `FillOnCreateFunc`, beside a read-only select of the same column that the create page hides | Post `user_id` | A post is the creating staff member's, and the edit page shows whose it is without letting anyone change it |
| `Hidden` with a `Default` | Subscriber `source`, "panel" | A reader added by the team is told apart from one who signed up |
| `FileUpload.Image`, `Disk("local")`, `Directory`, `AcceptedFileTypes`, `MaxSize`, `ImageAspectRatio`, `ImageDimensions` | Post `cover`. See the cases `uploads/cover` and `uploads/private-cover`, `tests/posts/uploads_test.go` | Licensed photos stay private, behind signed previews, at the 16:9 and 640 pixels of the website's cover slot |
| `FileUpload.Avatar`, `CircleCropper`, `Disk("public")`, `Visibility(halogen.FileVisibilityPublic)` | Staff `avatar`, and the profile's "Portrait" | The staff page and the website crop the portrait alike |
| `FileUpload` on a list, `Reorderable`, `MaxFiles(10)`, `PanelLayout(schema.PanelLayoutGrid)`, `AppendFiles` | Venue `photos`. `tests/events/venues_test.go` | The first photo leads, the venue's page has room for ten, and an organiser judges a room by its photos side by side, with the latest at the end |
| `AcceptedFileTypes("application/pdf")`, `MaxSize(20_480)`, `StoreFileNamesIn(&m.SlideNames)`, `Downloadable`, beside a `Hidden` field of the names | Meetup `slides`. `tests/events/slides_test.go` | The speakers' decks, posted after the meetup, which the website offers under the names their speakers gave them |
| `RichEditor` on HTML: a toolbar of groups with a heading menu, floating toolbars over tables and grids, a custom block, mentions, `MinHeight`, `ResizableImages`, `DisabledWhen`, and attachments on the private disk (`FileAttachmentsDisk`, `FileAttachmentsDirectory`, `FileAttachmentsAcceptedFileTypes`, `FileAttachmentsMaxSize`) through the upload route, with the stored image's ID in its `data-id` and the attachments' tamper check | Post `content`. `tests/posts/content_test.go`, `tests/posts/rich_content_test.go`, `tests/posts/uploads_test.go` | The article's benchmark tables, pros and cons, meetup cards that invite to a meetup to come and keep their preview once it starts, and @-mentions of the staff the writer may see. its images stay private, a forged or another post's image is refused, an image the article drops is deleted, and a ready post's copy is frozen |
| `RichEditor` on TipTap JSON, `ToolbarButtons`, `LinkProtocols("webcal")`, `FileAttachmentsVisibility(halogen.FileVisibilityPublic)` | Meetup `description` | A short public blurb needs a short toolbar, its images keep their public URLs, and it links the chapter's calendar feed |
| `RichEditor` with `MergeTags` and the merge tags tool, rendered for each reader (`richcontent.NewRenderer`, `MergeTagsFunc`) | Issue `intro`, the editor's note, which Send fills in for each reader. `tests/audience/queued_test.go` | The note greets each reader by name, and email clients break tables, so the toolbar has none |
| `KeyValue`, `KeyLabel`, `ValueLabel`, `KeyPlaceholder`, `ValuePlaceholder`, `VisibleFor(policies.ViewVenueDetails)` | Venue `details`. `tests/events/venues_test.go` | The Wi-Fi network, the door code and who to call, which only the community team who opens the venue sees |
| `Repeater` with `Columns`, `ItemLabel`, `ItemNumbers`, `ExtraItemActions` (`action.NewCopyClientAction`), `AddActionLabel`, `MaxItems`, `Cloneable`, `Collapsible`, `Distinct` across the items, `RequiredIfAccepted` | Meetup `speakers`. `tests/events/speakers_test.go` | Organisers drag the speakers into the order they take the stage, copy a keynote speaker's email, and no two speakers share a GitHub account |
| A `FileUpload` in a repeater's items, on the public disk, with tokens bound to the item field's path (`speakers.headshot`) | Speaker `headshot`. `tests/events/speakers_test.go` | The event page shows each guest speaker's headshot, and a token uploaded for another list's items, or a path the meetup doesn't hold, fills none |
| `Builder` with typed blocks, `BlockIcons`, `AddBetween`, `RequiresDeleteConfirmation`, `MaxItems`, a block's `MaxItems(1)`, `Cloneable`, `Collapsed` | Issue `sections`. `tests/audience/sections_test.go` | Headings, stories and sponsors in order, a late story goes in where it belongs, and an issue pays for itself with one sponsor at most |
| A `FileUpload` in a block, on the public disk (`sections.sponsor.logo`) | The sponsor block's `logo`. `tests/audience/sections_test.go` | The newsletter shows its sponsor's logo beside the blurb |
| `CodeEditor` with `Language(schema.LanguageJSON)` | The settings' "Structured data" | The publisher's JSON-LD, which the website embeds in every page, is edited as the JSON it is |

### Field behaviour and layouts

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| `NewFlex().From(schema.ContainerSize3XL)`, `WithoutGrow` on a `Group` | The post form: its Content section beside the Publishing and Search engines aside once the form has 48 rem. `tests/posts/form_test.go` | A writer writes in a column of a readable measure, with when and where the post runs kept in view |
| `Form.TableOfContents` | The post form | An article's form is long, and its sections are a click away |
| `Section`, `Description`, `Icon`, `Compact`, `Collapsible`, `Collapsed` | The post's "Publishing" and "Search engines" | When and to whom readers see the post sit together in the aside, and writers seldom open what search engines read |
| A section beside its heading and description, with its fields' labels inline (`Aside`, `InlineLabel`) | The settings' "Publication", with its labels inline, and "Search engines" | A settings page reads down its headings, each beside the fields it describes |
| `Grid` | The post's stage and tags, and its category and subcategory, side by side once the Content section has 28 rem | A writer sets the stage beside the tags and the section beside its subsection |
| `Fieldset` with a `FusedGroup` | The venue's Address, with its postcode and city in one control. `tests/events/venues_test.go` | An address reads as one block, and an envelope's postcode and city as one line |
| `Wizard`, `SkippableOn(halogen.OperationEdit)`, `NewStep` with a description and an icon | The issue's Compose, Sections and Schedule. `tests/audience/issues_test.go` | Each step validates before the next opens, and an issue that exists opens any step at once |
| `Callout` with a status, `UnorderedList` | The issue's Schedule step, and the login page's notice | The send time is Hanoi's whatever the editor's zone, and a sent issue can't be taken back, so the step lists what to check first. the login tells a newcomer where their password comes from |
| A field that a policy's ability hides (`VisibleFor`): left out of the form, the record and the write | The fee (`policies.ViewFee`), the featured flag (`policies.FeaturePosts`) and the venue's details (`policies.ViewVenueDetails`). See the case `protected-state/forged-values`, `tests/posts/form_test.go`, `tests/events/venues_test.go` | Only an admin sees what the magazine pays a writer, featuring a post is the editors' call, and the door code stays with the community team |
| A field that a policy's ability locks (`EditableFor`) | The category and subcategory (`policies.ViewAnyCategories`), the published flag and its date (`policies.PublishPosts`). `tests/posts/form_test.go` | A contributor sees where their draft is filed and whether it is out, and an editor files and publishes it |
| A field that an expression shows or requires (`VisibleWhen`, `RequiredWhen`), never written while it is hidden | The publication date while the post is published. the issue's send time while it is scheduled. See the case `protected-state/hidden-by-expression` | A draft has no publication date, and a scheduled issue needs its time |
| A disabled field with a Markdown hint in a color, its icon and the icon's tooltip | The canonical URL, "Set on **import**" in the info color, with a lock | Only the posts import sets the original's URL, and the reason sits beside the field |
| Unique fields, unique within the title, and a unique rule over the rows that a callback keeps, with its own message (`UniqueWhere`, `ValidationMessage(form.RuleKindUnique, ..)`) | The tag's name and handle, the section's slug, the issue's number, and the section's name among the top-level sections. `tests/taxonomy/categories_test.go` | Two tags with one name, or two sections at one URL, would confuse the title's website, while News › Releases and Events › Releases share a name |
| A field derived from another (`DeriveFrom`) | The tag's handle from its name, the section's slug, the post's SEO title | Editors paste the handle as a hashtag, the slug is the section's URL, and the SEO title follows the headline until edited |
| Live validation over Precognition (`LiveValidation`) | The section's slug. See the case `precognition/validate-only` | A taken slug shows its error as the editor leaves the field, through one request that writes nothing |
| Entries in a form (`entries.NewTextEntry`, `NewComputedTextEntry`) shown on edit, and on the View page alone (`VisibleOn(halogen.OperationView)`) | The post's created date and word count. the staff profile's email verification. `tests/staff/profile_test.go` | A writer sees how long their post is as they edit it, and only the profile tells when the email was verified |

### Columns

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| Text columns with a weight, a font, a size, an icon from a function and their card places (`Weight`, `FontFamily`, `Size`, `IconFunc`, `CardTitle`, `CardBadge`, `CardMeta`) | The posts' headline, with a pin before a featured post's, and slug. `tests/posts/columns_test.go` | A pinned post is told at a glance, and on a phone the card shows its headline, stage, author and date |
| A badge column with its values' labels and colors (`Badge`, `Labels`, `Colors`) | The posts' stage, the staff's role, the subscribers' status | A stage, a role and a reader's status read as the newsroom names them |
| Searchable, sortable relationship text (`NewRelationshipTextColumn`) | Author on the posts list | Editors can find stories by the writer's name. |
| A searchable relationship select with a placeholder and policy (`NewSelectColumn`, `Relationship`, `SearchableOptions`, `VisibleFor`) | Category in `admin/posts.go`. See `tests/posts/editable_cells_test.go`, `lists/select-column-relationship` and `editable-columns/category`. | An editor sees the section name, chooses among this title's sections and can clear the category if no subsection depends on it. A contributor leaves filing to an editor. |
| An editable status with fixed choices (`NewSelectColumn`, `Options`) | Status in `admin/comments.go` and `tests/comments/scroll_test.go` | A moderator changes a reply's status in the queue. A viewer can read the discussion and cannot moderate it. |
| A row that expands to an infolist, one at a time (`Expand`, `ExpandSingle`) | The comments queue: the whole comment under its row (`admin/comments.go`) | The row cuts a comment to two lines, and a moderator reads it whole without leaving the queue |
| A date column with its distance on hover (`SinceTooltip`), and in a time zone of its own | The posts' publication date. the meetups' start and the issues' send time on Hanoi time |  |
| A money column that a policy's ability shows, with a default (`Money`, `Default(0)`, `VisibleFor`) | The posts' fee. `tests/posts/columns_test.go` | Only an admin sees what the magazine pays for a post, and a staff writer's post shows 0 ₫ |
| Related counts, existence, sums and averages (`NewCountTextColumn`, `NewExistsTextColumn`, `NewSumTextColumn`, `NewAvgTextColumn`), wrapped headings and tooltips | Posts by tag, section and writer, comments per post, staff fees under `policies.ViewFee` and average reading time. See `tests/staff/columns_test.go`, `tests/comments/aggregates_test.go` and `resources/related-trash`. | Staff compare contributions and admins review fees. Moving a comment to the trash removes it from totals and count ordering, even without a relation manager. |
| `NewImageColumn` on a private disk, its signed URLs only for whom may view the record | The posts' cover. See the case `uploads/private-cover`, `tests/posts/uploads_test.go` | A licensed cover shows only to the staff who may view the post |
| `NewImageColumn` circular, with a default URL | The staff's portraits | Every colleague has a face in the list, a default one until they upload theirs |
| `NewImageColumn` stacked on a list, `Decorative`, `Limit(3)` | The venues' photos. `tests/events/venues_test.go` | An organiser recognises a venue by its first photos |
| A copyable column with a prefix, an issue's number with `#`, and a limited subject | The tags' handle, the issues' number and subject | Editors copy the hashtag into a social post, and a long subject stays on one line |
| `Toggleable` columns | The staff's email and average reading time |  |
| A column group over two columns (`ColumnGroup`, `NewColumnGroup`), a column manager in a modal of two columns (`ColumnManagerLayout`, `ColumnManagerColumns`) and a list whose rows select without a bulk action (`Selectable`) | The posts' Publishing group, over the published icon and the expiry date | An editor reads at a glance what is live and until when, and hides the expiry until a campaign needs it |
| Cards: a split of a stack and a column from a container size, on a content grid by size (`ColumnsLayout`, `NewSplit`, `NewStack`, `From`, `ResponsiveContentGrid`) | The venues: their photos, then their name and city beside their seats. `tests/events/venues_test.go` | An organiser recognises a venue by its photos and picks one by its room |
| A list sent whole that the browser sorts and searches, a count column included (`ClientSide`) | The sections and the venues. `tests/taxonomy/categories_test.go`, `tests/events/venues_test.go` | The magazine has a handful of sections and a few dozen venues, which an editor sorts and searches with no request |
| `NewIconColumn` with `Boolean` | Published on the posts list | Editors distinguish published stories at a glance |
| `ToggleColumn`, `TextInputColumn` and `CheckboxColumn` with version checks | Featured, Reading time and Comments open in `admin/posts.go`, covered by `tests/posts/editable_cells_test.go` | Admins pin stories and writers correct reading times or close a discussion without leaving the list |
| An editable toggle under a parent | Confirmed in `admin/agenda_items.go`, covered by `nested/cell-write` and `nested/other-parent` | Organisers confirm a talk only on its own meetup's agenda |
| A custom column in a collapsed panel | `LocationColumn` on venue cards in `admin/venues.go` and `tests/events/venue_map_test.go` | Organisers can check the map while keeping the list compact |

### Filters

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| `NewTrashedFilter` and a date filter with a time | Comments in `resources/soft-deletes` and `lists/date-filter` | Editors can include deleted comments or isolate the trash and narrow the queue by arrival time. |
| A ternary filter, a multiple select filter, and relationship select filters whose options keep to the related resource's scope, one preloaded with an option for no record (`NewRelationshipSelectFilter`, `Preload`, `EmptyOption`) | The posts' published, stage, author and section filters. See the case `lists/filters`, `tests/posts/list_test.go` | Editors list the drafts, what is live, a writer's posts or a section's, and the posts that no section holds yet |
| A ternary filter under its own name (`Name("verified")`) | The staff's "Email verified". `tests/staff/columns_test.go` | An editor finds the colleagues who never confirmed their address |
| Query filters: a toggle, a ternary over a relationship, and a form of their own with its chips, each chip clearing its field (`NewQueryFilter`, `Toggle`, `NewQueryTernaryFilter`, `Schema`, `QueryWithFunc`, `IndicatorsFunc`) | The posts' My posts, Has comments and Reading time. See the case `lists/query-filters` | A writer finds their own posts, an editor the posts that readers answered, and a short read for the newsletter |
| A relationship filter's options narrowed and labelled for the list (`QueryFunc`, `OptionLabelFunc`) | The posts' author filter, which offers the writers alone and marks the contributors "(freelance)". `tests/posts/list_test.go` | An editor filters by who writes, and tells the staff writers from the freelancers |
| The filters in a wide modal on a grid of their own (`FiltersLayout`, `FiltersFormWidth`, `FiltersFormSchema`, `NewResponsiveFiltersGrid`, `NewFiltersGrid`) | The posts' filters, six to a row and the reading time below | Editors combine several filters at once |
| A query builder of typed constraints over text, select and date columns, with OR blocks, beside deferred filters above the list in a collapsible form of sections, with defaults (`NewQueryBuilder`, `DeferFilters`, `FiltersLayoutBeforeContentCollapsible`, `Default`) | The subscribers' Rules, status, confirmed and subscribed date. See the case `lists/query-builder` | The audience desk segments the readers for a sponsor's edition without a query of its own |

### Tabs, sorting and grouping

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| Tabs that narrow the list by a filter, a constraint or a query, with their counts in a deferred prop (`NewTab`, `Filter`, `Constraint` with `table.IsNull`, `QueryFunc`, `BadgeCount`, `BadgeColor`) | The posts' All, Needs review and Scheduled. See the case `lists/tab-counts` | The editors' queue is the posts in review that no editor took on yet, and the week's plan is the posts still to go out |
| Pending, Approved and Spam tabs, badge counts and descending date groups | The moderation queue in `admin/comments.go` | The desk sees the waiting count in the sidebar and reads the latest replies together by day. |
| A list that follows a host's event on its title's channel (`LiveOnChannel[events.CommentPosted]("comments.{tenant}")`), and otherwise polls every 30 seconds with a pause (`Poll`, `PollingToggle`) | The comments queue, its tab counts and its Comments badge, on `comments.forge`, which the website feeds. `tests/comments/realtime_test.go` | A reader's comment reaches the moderators while they work through the queue, and a moderator who reads a long comment stops the queue moving under them |
| A default sort of two levels (`DefaultSortBy`, `NewSort`) | The posts, by stage, then the latest published. See the case `lists/sort-and-pages` | An editor reads the list in the workflow's stages, the latest first within each |
| A default sort of one column (`DefaultSort`) | The agenda items, by their position on the programme | A meetup's programme reads in the order its slots run |
| The records without a value last, whichever way the column sorts, on every engine | The posts by publication date. `tests/posts/list_test.go` | A draft has no date yet, and an editor sorting by date wants the dated posts first either way |
| Text sorted without regard to case, the default collation | The posts by headline. `tests/posts/list_test.go` | A headline that starts with a lowercase brand name sorts among the others |
| Groups by a column and by a relation, collapsible, named in the URL (`Groups`, `NewGroup`, `NewRelationshipGroup`, `Collapsible`) | The posts by stage or by section. See the case `lists/group` | The editors plan the week by stage, and the desk plans the front pages by section |
| Saved views, private or shared and one default per user, kept per title in their table, with the policy's ability to share (`Panel.SavedViews`, `savedviews.New`, `Policy.ShareViews`) | The posts' views, sharing for the editors and up. See the case `lists/saved-view-of-another-owner`, `tests/posts/saved_views_test.go` | A writer keeps their own queue, and the desk shares the week's plan |
| A list without its query kept in the session and without saved views, striped (`WithoutQueryPersistence`, `WithoutSavedViews`, `Striped`) | The subscribers | A segment is built for one send, and a long list of addresses reads row by row |
| `Reorderable` with `Policy.Reorder` | Sections in `admin/categories.go` and `tests/taxonomy/reorder_test.go` | Editors set the menu order across the whole title |
| Page, group and list totals with `Summarize` and `NewSum` | Fees on posts for readers with `ViewFee`, covered by `tests/posts/summaries_test.go` and `lists/summaries` | The budget includes every matching fee even when a group spans pages |
| Saved views across a nested resource’s parents | Agenda in `tests/events/agenda_test.go` and `nested/saved-views` | Organisers can reuse a default search, rename it or delete it from any meetup. The results stay on the current programme. |

### Search

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| Global search over field pointers (`GloballySearchableAttributes`) | Posts by headline and excerpt, staff by name and email, subscribers by email and name, meetups and agenda items by title, venues by name and city. See `tests/panel/globalsearch_test.go` and `global-search/staff-by-role`. | Staff can jump to a record from any desk. Each group respects the reader’s role, title and record scope, and links to View or Edit according to policy. |
| A phrase in one column (`WithoutSplitSearchTerms`) | Author and body in `admin/comments.go` | Moderators search for a phrase repeated across spam replies. |
| Search details and eager loading (`GlobalSearchResultDetailsFunc`, `ModifyGlobalSearchQueryFunc`) | `admin/globalsearch.go` shows the author and section of a post, the venue and date of a meetup and the meetup for an agenda item. | The details distinguish similar headlines and talks. Each slot opens under its own meetup. |
| Searchable columns, through a belongs-to relation too, and a column that the table doesn't show (`Searchable`) | The posts by headline and author, the staff by name and email, the sections, tags, venues, agenda items, issues and subscribers, these by their last name too. See the case `lists/search` | Each list finds a record by the words the newsroom remembers it by |
| A search that folds case and accents: `unaccent` on PostgreSQL, the accent-insensitive collations of MySQL and MariaDB, and ASCII letters alone on SQLite until LG9 | The subscribers by name. `tests/audience/subscribers_test.go` | Readers' Vietnamese names are typed with and without their accents |
| A trigram search (`SearchMode(schema.SearchModeTrigram)`), which on PostgreSQL matches any part of a value through the `gin_trgm_ops` indexes of `immutable_unaccent`, folding its accents, and elsewhere searches as the default does | The subscribers' search, and their Email and Name boxes. `tests/audience/search_test.go` | Support finds a reader among a million by part of an address or a name, without reading every row |
| A search of its own on a column (`SearchableIndividually`), read from `search_columns[name]=` | The subscribers' address and name. `tests/audience/search_test.go` | Support looks a reader up by the address a bounce names, or by the name a reader signs with, and never finds one by the other |
| `SearchModeFullText` with `SearchLanguage("english_unaccent")` | Posts in `admin/posts.go` | Editors can find a story by words in its text as well as its headline |

### Pagination and counts

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| Previous and next pages without a total (`SimplePaginate`) and cursors in both directions (`CursorPaginate`) | Posts and Reviews on a staff record. See `lists/cursor`, `lists/per-page`, `tests/staff/cursor_test.go` and `tests/staff/relation_managers_test.go`. | The editor can page back through assignments without recounting posts or losing the other tab's place. |
| Infinite scrolling and partial reloads by route key (`InfiniteScroll`, `row`) | Comments in `tests/comments/scroll_test.go`, `lists/scroll` and `lists/cell-write-row` | The queue appends pages as a moderator reads. After a change the browser receives the edited reply and its version, even when the reply left the active tab. |
| A count that stops at a limit (`CountLimit(10_000)`), "10000+" past it, and an exact count under it | The subscribers. `tests/audience/search_test.go` | The team searches and filters a million readers rather than reading them through, so the list counts its first 10,000, and a search or a filter counts exactly |
| `LazyLoaded`: the records, their abilities and the query as deferred props, after a page that paints the table's frame (`halogentest.LoadTable`) | The subscribers. `tests/audience/subscribers_test.go` | Counting and filtering the readers takes a moment, so the audience desk sees the list's header, widgets and filters at once and its readers right after |

### Exports and imports

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| An export of the list (`Export`, `export.New`, `action.NewExportAction`) with columns the list doesn't show (`export.NewColumn(&p.CanonicalURL).Label("Original URL")`, `export.NewRelationshipColumn(&p.Tags, "name").Separator(". ")`) | The posts, from the toolbar beside the selection's actions. `tests/posts/transfers_test.go` | Editors plan the week in a spreadsheet and send the syndication partners the list, with each syndicated post's original and its tags |
| The export's choice of columns, written in the list's order whatever order they were checked in, with the export's own columns after the table's (`halogentest.ExportChoice`, `ExportRows`) | The posts: a partner picks the columns of their file. `tests/posts/transfers_test.go` | Each partner wants a different sheet of the same list, without an editor cutting columns by hand |
| A workbook or a CSV file (`Formats(xlsx.Workbook{}, export.CSV{})`), the workbook queued behind a plan that checks the user again, written with the columns of the request by a finishing job that the queue retries, kept under the panel and the title it started in, and its file sent as a database notification | The subscribers. See the case `exports/queued`, `tests/audience/exports_test.go` | The newsletter's mailing service and the sponsors' reports want a workbook, a quick count wants a CSV file, and a failed write on the disk is tried again rather than losing the file |
| An export of the selected records (`action.NewExportBulkAction`) | The subscribers: the readers selected for a sponsor's report. `tests/audience/exports_test.go` | A sponsor gets the readers who opted into its edition, never the whole list |
| The policy's export ability (`Policy.Export`), checked on the request and again by the queued plan, each range and the finishing job, and a streamed export that refuses a column it lacks, no column and a kind of file it doesn't offer | `policies.ExportSubscribers`, for admins and moderators. See the case `exports/forbidden`, `tests/audience/exports_test.go` | Editors help with the readers, but the mailing list leaves the panel only through the community team: a moderator moved to the editors' desk before the plan runs exports no reader, and one moved while the export runs is told it failed, with no file left behind |
| An import (`Import`, `imports.New`, `action.NewImportAction`) that files a record by a column (`ResolveRecord(&p.CanonicalURL)`), a relationship column with a fallback (`imports.NewRelationshipColumn(&p.Category, "name").Fallback("News")`), a cast (`CastFunc`) and an example sheet under the import's ability | The posts, from the list's header: a partner's feed separated by semicolons, its licences dated day first, and a section the magazine lacks filed under News. `tests/posts/transfers_test.go` | Importing the same feed again updates its articles rather than filing them twice, and a viewer, who writes no post, files none from a feed |
| An import that updates the records it finds and fills the ones it adds (`ResolveRecord(&s.Email)`, `FillOnCreate(&s.Source, "import")`), with its headers guessed (`Guess`) and a blank cell that keeps the stored value (`IgnoreBlankState`), refusing a file it can't take and a mapping without its required columns, and its report sent as a database notification once its run finishes | The subscribers: a meetup's sign-up sheet. See the cases `imports/import` and `imports/example`, `tests/audience/imports_test.go` | A reader already on the list keeps their address and gets their name and editions updated, and the organizer learns at once what is wrong with a file |
| An import as a durable workflow, one run at a time for each staff member and list, whose chunks record each row they write in `imported_rows` in the row's transaction, so that a chunk that runs again skips the rows it wrote, and that writes itself a chunk whose job stopped before it finished | The subscribers: a meetup's sign-up sheet, a second sheet that waits for the first while a colleague's runs beside it. `tests/audience/imports_test.go` | A sheet runs to thousands of readers, and a worker restarted mid-import must neither start over nor add a reader twice |
| An import followed among the staff member's queued runs, with its progress under the top bar and Cancel, which stops it before its next chunk | The subscribers. `tests/audience/imports_test.go` | An organizer watches a meetup's sheet go in, and stops one sent by mistake so that the right one can import |

### Entries (View pages)

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| Text entries with a size, a weight, a badge, a line clamp, a limit, a placeholder, a copy button, HTML sanitized on the server, a date and its distance, and a computed entry with its tooltip | The post's View page. `tests/posts/view_test.go` | Colleagues read the post as readers meet it, and a `<script>` that reached the database never runs on the page |
| Relationship entries as a limited, expandable list of badges, and a repeatable entry over a relation | The post's tags and comments. the venue's meetups in a grid of two. `tests/posts/view_test.go`, `tests/events/venues_test.go` | A post's topics and its thread, and what a venue has hosted, read on its page |
| Icon entries, boolean, and icon only with their labels | The post's published flag and visibility | The lock or the globe says Private or Public on hover and to a screen reader |
| Entries with an inline label, an icon, a number with a suffix, an alignment and a column span | The venue's address, capacity, city and phone. `tests/events/venues_test.go` | The address sits beside the capacity and the city beside the phone |
| Image entries on a disk: a private disk's signed URLs, a public disk's own, stacked and limited (`NewImageEntry`, `Disk`, `Stacked`, `Limit`) | The post's licensed cover on the `local` disk, the venue's photos on the `public` disk. `tests/posts/uploads_test.go`, `tests/events/venues_test.go` | A licensed cover reaches the colleagues who read the post by a URL that expires, and an organiser sees the room before booking it |
| A key-value entry that a policy's ability shows | The venue's details (`policies.ViewVenueDetails`). `tests/events/venues_test.go` | The door code reaches the community team alone, never a board member's browser |
| An entry that a policy's ability shows, whose value the others never receive, as money in a locale of its own (`Money("VND")`, `Locale("vi-VN")`) | The post's fee (`policies.ViewFee`), "2.500.000 ₫" whatever the reader's language. `tests/posts/view_test.go` | Only the admins who pay the writers see what a post earns, an amount in đồng as Vietnam writes it |
| An entry's suffix action, a record action named by its type or a URL action (`SuffixAction[Publish]`, `SuffixURLAction`) | The post's publication date with Publish, its canonical URL with Open original. `tests/posts/view_test.go` | An editor publishes, or checks the original, from the value it changes |
| A section that loads once it shows (`Lazy`) | The post's "Dates, words and comments" | The thread and the word count load only for whoever opens them |

### Actions

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| `Undoable` and optimistic row patches, beside the queue's status select | Approve, Approve selected, Mark as spam and Mark selected as spam in `admin/comments.go`, `resources/undo` and `tests/comments/trash_test.go` | Moderators work down the list without waiting, and can reverse an approval once. A later decision survives the undo. |
| A record action's modal that shows the record's entries (`Content`), with a heading over the record, a key binding and the version that the queue showed (`ModalHeadingFunc`, `KeyBindings`, `RequiresVersion`) | Approve, "Approve Mai's comment?", with the comment and when it was posted, on A. `tests/comments/approve_test.go` | A moderator reads the comment whole before it shows on the website, and a comment that a colleague moderated since the queue loaded keeps their decision |
| `ResetMultiFactorAuthentication` and a computed badge | The Security section and record actions in Staff, `admin/mfa.go` and `tests/staff/mfa_test.go` | An admin can help a colleague who lost a device and the recovery codes. Staff manage their own factors on their profile. |
| A record action that reads the selection (`AccessSelectedRecords`) | `CopyCategoryToSelected` in `admin/copy_category.go`, `tests/posts/editable_cells_test.go` and `lists/copy-category` | Writers file a series under the source post's section and subsection. Only posts they can edit receive the change. |
| A record action as a type, with an icon, a color, a confirmation, a modal's field, a description over the record and a key binding, shown on the records that a function keeps (`action.NewRecordAction`, `ModalDescriptionFunc`, `KeyBindings`, `VisibleFunc`) | Publish, on each unpublished post's row and in its pages' headers. See the case `actions/record-action`, `tests/posts/actions_test.go` | An editor publishes a writer's post at once, or at the time the modal sets, with the headline that readers will see in front of them |
| An action that the policy authorizes for each record, hidden from a user it denies, whose run answers the policy's own words | Publish (`policies.PublishPost`). See the case `actions/denied-action`, `tests/posts/actions_test.go` | An editor publishes any post and an author their own, while a contributor's post waits for an editor |
| A queued record action (`Queued`) in the View page's header, confirmed, described over the record, hidden once its work is done and disabled while the record isn't ready (`ModalDescriptionFunc`, `VisibleFunc`, `DisabledFunc`), whose job checks the panel's access and the policy again and queues mail, with a toast that it runs in the background and a database notification that sums the run up | Send (`SendIssue`) on the issue's View page, behind `policies.SendIssue`, which mails each subscribed reader of the title. `tests/audience/queued_test.go` | The send reaches every subscribed reader, thousands of them, so the page answers at once and the editor learns from the notification how many readers it reached. an issue without a section has nothing to send, and a sent issue goes out once |
| An extra action in a record action's modal footer, opened on the input that the modal holds (`ExtraFooterAction`, `Fill`) | Schedule instead (`SchedulePost`) beside Publish. `tests/posts/actions_test.go` | An editor about to publish plans the post for later from the same modal, at the time they had chosen |
| A run from the version that the page showed (`RequiresVersion`), refused once a save has moved it, and a run that moves the version as a save does | Publish and Publish selected. `tests/posts/runs_test.go` | An editor publishes the post they reviewed, never a version that its writer changed since |
| A precognitive run, which validates the modal's input and runs nothing, the built-in Delete included | Publish, Publish selected and Delete. `tests/posts/runs_test.go` | The modal shows its errors as the editor fills it, and a check never publishes or deletes a post |
| A modal that uploads files: its uploads bound to the action, its files stored after its input validates, kept when the run succeeds and deleted when it fails | "Upload slides" (`UploadSlides`) on each meetup's row, authorized by `policies.UpdateMeetup`. `tests/events/slides_test.go` | The speakers' decks join the meetup after the night, without opening its whole form, and a token uploaded for the meetup's own form serves no action, nor the other way round |
| A record action that answers with a file it streams (`Downloads`, `action.Download`) | Download fee statement (`DownloadFeeStatement`) in a staff member's row menu, for the admins (`policies.ViewFee`). `tests/staff/fee_statement_test.go` | Accounts reconcile a freelance writer's invoice with the fees of their posts, a statement that never has to fit in memory |
| A resource action in the list's header (`action.NewResourceAction`) | Sync partner feed (`SyncPartnerFeed`). See the case `actions/resource-action`, `tests/posts/actions_test.go` | An editor pulls the syndication partners' articles in as drafts |
| A URL action on the records that have a URL, opened in another tab (`action.NewURLAction`, `URLFunc`, `OpenURLInNewTab`) | Open original, on the syndicated posts. See the case `actions/url-action` | An editor checks the original of a partner's article |
| A group of actions in a row's menu (`action.NewActionGroup`) | Open original, Edit and Delete on each post's row. View, Edit, Download fee statement and Delete on each staff member's | The rarer actions stay a click away, beside the row's Publish |
| A group of actions behind a labelled, outlined button (`action.NewActionGroup`, `Label`, `Icon`, `Button`, `Outlined`) | The Settings page's Tools. `tests/panel/settings_test.go` | The upkeep of the website, which the settings' editors reach for less often than the form, waits behind one button |
| A confirmation without input (`RequiresConfirmation`, `ModalDescription`) and a disabled action with the denial as its tooltip (`AuthorizationTooltip`) | Purge the website's cache (`PurgeCache`) in the Settings page's Tools, which regenerates the website's page cache. `tests/panel/settings_test.go` | A website that runs slower for a while deserves a confirmation, and a viewer sees why the purge isn't theirs to run |
| The built-in Edit, View, Delete and bulk Delete, authorized by the resource's policy | The posts, meetups, venues, issues and staff (`policies.DeletePost`) | A writer deletes an unpublished post of their own, and an editor any unpublished post |
| A relationship select in a record action | Change author in `tests/actions/change_author_test.go` and `tests/actions/relationship_scope_test.go` | Editors can reassign a story only to a writer in scope |

### Bulk actions

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| Delete, Restore and Force delete on a selection | The moderation toolbar in `tests/comments/trash_test.go` | An editor can restore a batch from its toast and an admin can erase selected spam. |
| A bulk action that authorizes and runs on each selected record once, in its own transaction, which compares the version whatever the panel's transactions, skips a record with a reason and reports each record's outcome (`action.NewBulkAction`, `action.Skip`, the flash's `bulkOutcome`), at most ten runs a minute (`RateLimit`) | Publish selected, in the posts' toolbar. See the case `actions/bulk-action`, `tests/posts/actions_test.go`, `tests/posts/runs_test.go` | An editor publishes the ready posts of a selection, the toast says how many were skipped, and a stuck button mustn't flood the website |
| One queued collection handler (`NewBulkCollectionAction`, `Queued`) | `EmailSelectedSubscribers` in `admin/email_subscribers.go`, `tests/audience/selection_test.go` and `actions/queued-collection` | One job rechecks the frozen selection, even above 100 readers. It sends one message with each eligible address copied blind once. The tests check outcomes, action events, recipients and the completion notification. |
| Queued bulk actions with progress, cancellation and completion notifications (`Queued`) | Unsubscribe (`UnsubscribeSelected` with confirmation) in the subscribers’ toolbar, `policies.ManageSubscriber` and `tests/audience/queued_test.go` | Editors can unsubscribe up to 100,000 readers from a closed list. Jobs process 100 keys each, recheck membership and access and skip ineligible readers. The starter can follow progress live or by polling and cancel pending jobs. |
| The built-in bulk Delete on a nested resource, each record under the parent's path and its policy | The agenda items' toolbar: the slots that fell through, while a confirmed slot stays. See the case `nested/bulk-action` | The editors clear a meetup's empty slots in one go, and a slot that its speaker agreed to can only move |
| `Atomic` and `action.Fail` | Add speakers on selected meetups in `tests/events/tour_test.go` | A tour needs a place at every stop before it can go ahead |

### Form actions

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| A form action in a section's header that sets fields of the form's state (`action.NewFormAction`, `Section.HeaderActions`, `form.State.Set`) | The publish button beside the post form's Publishing heading. `tests/posts/runs_test.go` | An author or an editor turns Published on and dates it in one click, and the save publishes the post |
| A form action that runs only beside a field that the page shows the user | A test panel's action beside the fee. `tests/posts/runs_test.go` | An action over the fee runs only for the admin who sees the fee |
| A form action beside a field of a schema page's form (`HintAction`), run over the form's state as the browser holds it under the page's submit ability, which validates what it reads and answers a toast, at most five times an hour (`RateLimit(rate.PerHour(5))`) | Send a test email (`SendTestEmail`) beside the settings' contact address, for the editors. `tests/panel/settings_test.go` | An editor makes sure the magazine's mail goes out from an address before saving it, and the mail provider never takes the magazine for a spammer |

### Relation managers

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| `Relation` pages under the post’s View policy | Comments and Tags in `admin/post_pages.go`, `tests/comments/trash_test.go` and `tests/posts/relation_managers_test.go` | A moderator can manage a thread without editing the article. The related resource authorizes each change. |
| A relation manager per relation, as a tab under the owner's edit page, whose table loads when its tab shows or with the page when a link opens the tab, its state under its own namespace | The staff's Posts and Reviews. `tests/staff/relation_managers_test.go` | An editor reads a writer's work and their reviews from the writer's record |
| The owner authorized as its page authorizes it, and the related resource's scope and policy over every row, create, link and unlink | The staff record's tabs. See the cases `relation-managers/owner-policy` and `related-scope`, `tests/staff/relation_managers_test.go` | An editor manages a writer's posts, never an admin's, and a staff record shows only the posts that the posts resource lets the user reach |
| A manager's icon, its badge counted after the page shows (`BadgeFunc`) and its tab shown for the owner that a function keeps (`VisibleFunc`) | Posts with the post count. Reviews with the drafts that await review, "Awaiting review". `tests/staff/relation_managers_test.go` | A moderator or a viewer writes nothing, so their record has no Posts tab, and an editor sees how many drafts wait |
| Associate and Dissociate on a has-many relation (`action.NewAssociateAction` with `QueryFunc`, `action.NewDissociateAction`) and the View modal | Reviews: unpublished posts only. `tests/staff/relation_managers_test.go` | An editor assigns a draft to a reviewer and releases it, and a published post awaits no review |
| Attach, Detach and bulk Detach on a belongs-to-many relation, the attach preloaded and searched by two columns, and a create that a function replaces (`action.NewAttachAction`, `SearchColumns`, `action.NewDetachAction`, `NewDetachBulkAction`, `NewCreateAction().CreateFunc`) | The post's Tags (`PostTags`). `tests/posts/relation_managers_test.go` | An editor retags a post, and a tag typed there that the title has already is the one the post takes |
| Hooks on a manager's own writes (`RelationManager`'s `AfterCreate` and `AfterSave`) | Posts: the posts' `uniqueSlug`. `tests/staff/relation_managers_test.go` | A post written from a writer's record takes no address that another post of the title holds |

### Pages and host components

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| A schema page over a singular record (`halogen.NewPage`, `Form`, `MountFunc`, `SubmitFunc`), in a cluster (`Cluster`), under the panel's transactions | Settings (the `Setting` row) in the Website cluster, which `policies.ViewSettings` opens. See the case `pages/schema-page-submit`, `tests/panel/settings_test.go` | The publication's settings are one record, which the magazine edits rather than lists |
| A schema page's submit under its own ability (`SubmitFor`), with its denial above the read-only form, a `403` for a submit sent anyway, and its sidebar item for the staff who may open it alone | Settings, which viewers and authors read under "Only editors change the settings.", and which a moderator neither opens nor sees in the sidebar. `tests/panel/settings_test.go` | Everyone on the staff may look up the publication's address or tagline, and only editors change them |
| A schema page's header actions (`HeaderActions`), page actions under their own abilities, run at the page's `actions` route | Settings' Tools. `tests/panel/settings_test.go` | The tools that keep the website working sit above the settings they belong with |
| A schema page's uploads, for its file fields alone | The profile's portrait, while the settings, which have no file field, take none. `tests/panel/settings_test.go` | An upload serves the field it was made for, never a page that holds no file |
| A custom page with typed props, its own access and a query of its own (`halogen.NewCustomPage`, `Component`, `Slug`, `Title`, `Authorize`, `CalendarProps`, `CalendarQuery`), as wide as the window (`MaxContentWidth(schema.WidthFull)`), whose component the asset module registers | The Calendar at Events: the month's published posts and meetups on their days in the reader's time zone, a writer's own posts alone, each event linked to the page its reader may open, and its month paged by `?month=`. `tests/events/calendar_test.go` | Organisers and writers plan the month where it is laid out, and a month grid reads better the wider it is |
| A custom page's handler with its own authorization, whose URL the props carry (`Handler`, `halogen.HandlerURL`) | `MoveMeetup`: an organiser drops a meetup on another day of the Calendar, and a writer is refused with the handler's words. See the case `pages/custom-page-handler`, `tests/events/calendar_test.go` | A meetup that changes date is rescheduled where the month is laid out, by the community team alone |
| A host's field and entry with typed props, which their `<name>.schema.json` describes (`form.NewCustomField`, `entries.NewCustomEntry`, `Props`, `halogentest.AssertCustomProps`), and OpenStreetMap's tiles in the policy's `img-src` (`ContentSecurityPolicy`, `Add`) | The venue's `location`: the `MapPicker` on its form, starting over Hanoi, and the `LocationEntry` on its View page. `tests/events/venue_map_test.go`, `tests/panel/csp_test.go` | Every venue has its spot on the map, which organisers find by looking at the streets rather than by looking up coordinates |

### Enums, write events and activity

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| Write and action events (`halogentest.AssertWriteEvent`, `AssertActionEvent`) | Post saves, linked tags and actions in `tests/posts/saves_test.go` and `tests/posts/actions_test.go`. | Editors can tell which fields and links a write changed. |
| Activity log and View timeline (`ActivityLog`) | `admin/activity.go` and `tests/activity/activity_test.go` cover post edits, the successful members of a bulk publish and a deleted post. | Readers see the changes their role permits. The board can follow a headline edit without seeing the writer’s fee. |
| The Activity page (`ActivityLogPage`) and a staff member’s link (`ActivityURL`) | Admins and the board filter history by actor, resource, event, date or record key. See `tests/activity/activity_test.go` and `activity-log/tenant`. | Each title reviews its own records. A deleted record’s history stays with the title that made the change. |
| Post indexing after a save (`AfterSave`, `activitylog.Log.Record`) | `admin/reindex.go` queues `ReindexPost` after the address check and records the job under the original staff member and the title that `tenancy.Key` reads from the job's context. `tests/activity/activity_test.go`, `tests/tenancy/ownership_test.go` | The post’s timeline connects its edit to the website’s index. A refused save leaves neither a job nor a history entry. |
| Retention (`ActivityLogRetention`, `halogen:prune`) | The panel in `admin/panel.go` keeps 365 days. See `tests/activity/activity_test.go`. | The annual review covers a year of editorial work. |
| Enums that label, color and describe themselves, and name their icons | `models.Stage`, `models.Visibility`, `models.Role`, `models.Amenity` | A stage, a visibility, a role and an amenity read the same in every form, column and entry |

### Widgets and dashboards

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| The home dashboard (`halogen.NewDashboard[models.User, widgets.DashboardFilters]("")`) with typed filters that the browser keeps (`PersistFilters`): a `DateRangePicker` and a relationship `Select` of the sections behind `policies.ViewAnyCategories`, validated before any widget reads them | `/admin/forge`: "Days", and the Section for those who may list the sections. `tests/pages/dashboard_test.go` | The editor-in-chief looks at the same days and section each morning, from wherever they open the panel |
| A stats overview sent with the page across the whole grid (`Eager`, `ColumnSpanFull`), a count compared with the days before (`Count`, `ComparePrevious`) with a daily trend as its sparkline (`Trend`, `Per(schema.IntervalDay)`, `Last(30)`), shown by an ability inside the widget, and reloaded as the comments change (`Live[models.Comment]`) | `AudienceOverview`: the readers who subscribed in the last 30 days against the 30 before, for the staff who may see readers, and the upcoming meetups. `tests/pages/dashboard_test.go`, `tests/comments/realtime_test.go` | What the editor-in-chief checks first each morning: whether the audience grows, and what meetups come |
| A table widget of a resource's records on a tab, newest first, with the resource's row actions (`widgets.NewTableWidget`, `Filter(table.TabKey, ..)`, `DefaultSort`, `RecordActions`), live on the resource's channels, otherwise polled, and holding its place as it loads (`Poll`, `PlaceholderHeight`) | `PendingComments` on the home dashboard and on Audience → Overview. `tests/comments/approve_test.go`, `tests/comments/realtime_test.go`, `tests/pages/dashboard_test.go` | A moderator approves a waiting comment from the dashboard as from the queue |
| A sum and a maximum as money (`Sum`, `Max`, `Money("VND")`), in a widget behind an ability (`VisibleFor(policies.ViewFee)`), whose data a user it denies never receives, even by a reload that asks for it | `WriterFees`, "Writer fees this month", for the admins. See the case `widgets/refused-widget`, `tests/pages/dashboard_test.go` | Pay stays private |
| A line chart of a daily trend between the filters' days (`NewLineChart`, `Between`), cached for each user (`Cache(10*time.Minute, time.Hour)`), behind `policies.ManageSubscribers` | `NewSubscribers`. `tests/pages/dashboard_test.go` | The count is costly and moves slowly, and readers' addresses are private |
| A doughnut chart of a partition by a relation's title (`NewDoughnutChart`, `Partition`), headed by the filters (`Heading`) | `PostsByCategory`: the published posts by section, or by subsection of the section that the filters choose. `tests/pages/dashboard_test.go` | The editor-in-chief balances the sections |
| A second dashboard at its slug, with its title, its sidebar item leading its desk, its access, its filters behind the header (`FiltersInModal`), a widget from a container size (`VisibleFrom(schema.ContainerSizeLG)`) and a page action in its header (`HeaderActions`, `action.NewPageAction`) | Audience → Overview, for the community team (`policies.ManageSubscribers`), with "Remove bounced readers". `tests/pages/dashboard_test.go` | Readers' addresses are private, a phone leaves out a daily chart too narrow to read, and the team clears the bounced readers out of the list from their desk |
| Header widgets placed on the list (`HeaderWidgets`, `On(halogen.WidgetPageIndex)`), a stacked bar chart of weekly trends (`NewBarChart`, `Stacked`, `Per(schema.IntervalWeek)`, `Last(8)`) that reads the list's query (`TableQuery`) | The posts' list alone: the posts that each section published in each of the last eight weeks, a writer's own while the list keeps to My posts. `tests/posts/widgets_test.go` | The desk sees its rhythm above the posts, and a post's edit and View pages neither show nor compute it |
| Header widgets on every page of a resource: an area chart with its typed filter (`NewAreaChart`, `ChartFilter`, `Filter`, `GrowthPeriod`'s `Label`) and a pie chart (`NewPieChart`, `Labels`, `NewDataset`) | The subscribers: the audience's growth over the last 12 months or by year, and the readers by status as the list labels them. `tests/audience/widgets_test.go` | The audience desk looks at this year's months and at the years behind them |
| A widget that a host's component draws, with data that its `<name>.schema.json` describes (`widgets.NewCustom`, `CustomData`, `halogentest.CustomWidgetData`), and a custom page's URL in its link (`halogen.PageURL`) | `NextMeetup` on the home dashboard: the next meetup, its venue's place on the map and its month on the Calendar. `tests/events/venue_map_test.go` | The dashboard's next meetup leads to the month around it |
| Footer widgets placed on the View page (`FooterWidgets`, `On(halogen.WidgetPageView)`), aware of the record (`RecordKey`), whose data loads apart from the page, and an empty state with an action (`NewEmptyState`, `Action`, the meetups' `CreateURL`) | The venue's View page: "Meetups held" and "Seats reserved", or "No meetups held yet" with "Plan a meetup" for those who may. See the case `widgets/deferred-reload`, `tests/events/venue_activity_test.go` | An organiser reading about a venue sees what it has hosted, and a venue that has hosted nothing invites one |

### Notifications and auth pages

| Feature | Where to look | Why the magazine uses it |
|---|---|---|
| A challenge for each session with an authenticator app, recovery codes or email codes | Staff sign-in, required setup and the profile in `admin/panel.go`. The cases `authentication/challenge` and `authentication/recovery-code`, and `tests/staff/mfa_test.go` | Admins and editors can publish or manage staff, so a password alone cannot open their desks. Other staff can opt in. A writer without a phone can receive codes by email. |
| Database notifications (`databasenotifications.New("notifications")` among the application's packages before the panel, which the panel's boot checks, and `DatabaseNotifications`), stored in the action's transaction (`SendToDatabase`), with a link that marks them read, the bell and its unread count | Publish of another writer's post tells its author, "Published", with a link to the post's edit page. `bootstrap/app.go`, the case `notifications/mark-read`, `tests/posts/notifications_test.go` | Editors publish the contributors' posts, and the contributors need to know, while a publish that rolls back notifies nobody |
| Realtime lists (`Broadcasting`): a `halogen.RecordsChanged` for each write on the panel's private channels, once it commits, carrying the IDs of the record and its writer alone, and the list's records, actions, versions, groups, summaries and tab counts live on their resource's channel, gathered for 2 s behind the "N updated, Refresh" pill, with no poll while Reverb reaches the browser | Every list, the posts' among them, with Reverb. `tests/posts/realtime_test.go` | Editors and moderators work the same lists at once, and a bulk publish refreshes a colleague's list once |
| The channels' authorization at the title's `/admin/forge/broadcasting/auth`: a resource's channel by its `ViewAny`, a record's by its `View` or `Update` within the user's scope, a staff member's own channel, and none of another title's | Posts, tags and each staff member's notifications and queued runs. The cases `realtime/record-channel-allowed` and `realtime/record-channel-refused`, `tests/posts/realtime_test.go` | A contributor, who reads their own posts alone, never hears what happens to a colleague's, and The Anvil's writes stay The Anvil's |
| Presence on a record's channel, as the panel names the user and with their portrait, never their email address, and an edit form that follows the record's saves and deletion | The post form, with Reverb: two editors working on one post at once. `tests/posts/realtime_test.go` | Section editors and the editor-in-chief polish the same story before it goes out, and each sees who else has it open |
| The same notification as a toast on every page of the panel that its user has open (`Notification.Broadcast`) | Publish. `tests/posts/notifications_test.go` | The author learns at once that their post is out |
| A toast that stays until the user closes it, with an action (`Notification.Persistent`, `NewNotificationAction`) | Publish's "Published.", with the post's headline and "View post". `tests/posts/notifications_test.go` | The editor reads which post went out, and opens it or moves on |
| `PasswordReset()`: a link mailed to the address, the same answer whether or not an account has it, and no link for whom the panel keeps out | The staff's login. See the case `authentication/password-reset-throttle`, `tests/panel/account_test.go` | Staff reset a forgotten password themselves, and the page tells no stranger who works at the magazine |
| The profile page and password change | `admin/profile.go`, `authentication/password-update`, `tests/panel/account_test.go` | Staff edit their byline, login address, portrait, bio and language. A password change closes their other sessions. |

### Test helpers

| Helper | Tests |
|---|---|
| `ToastActionURL`, `UndoURL` and `AssertNoToastAction` | `tests/comments/trash_test.go` |
| `halogentest.AppAuthenticationCode`, `EmailAuthenticationCode` and `WithMultiFactorChallengePassed` | The test clock, queued mail and signed-in visits in `tests/staff/mfa_test.go` and the staff browser in `tests/staff/relation_managers_test.go` |
| `halogentest.GlobalSearch`, `AssertGlobalSearch`, `AssertGlobalSearchGroup`, `AssertGlobalSearchGroupMissing`, `AssertGlobalSearchResultURL` and `AssertGlobalSearchResultMissing` | `tests/panel/globalsearch_test.go` |
| `halogentest.AssertActivityLogged`, `AssertActivityNotLogged` and `AssertActivityQueued` | `tests/activity/activity_test.go` |
| `halogentest.ActAsFirst` | Every test that acts as a persona, and the conformance runner |
| `halogentest.ReadHTTPCases`, `ReadKnownMissing` and `ActAs` | `tests/conformance/conformance_test.go` |
| `halogentest.AssertResourceSmoke` | `tests/smoke/smoke_test.go`, `tests/events/speakers_test.go`, `tests/events/venues_test.go`, `tests/audience/sections_test.go` |
| `halogentest.ResourceAt`, with its `Autosave` | `tests/posts/runs_test.go`, `tests/posts/saves_test.go` |
| `halogentest.AssertSchemaSnapshot` | `tests/posts/snapshots_test.go` |
| `halogentest.ReadFormPage` and its field assertions | `tests/posts/uploads_test.go`, `tests/taxonomy/tags_test.go`, `tests/audience/issues_test.go`, `tests/events/slides_test.go`, `tests/events/speakers_test.go`, `tests/events/venues_test.go`, `tests/events/venue_map_test.go`, `tests/panel/settings_test.go` |
| `halogentest.AssertCustomProps` | `tests/events/venue_map_test.go` |
| `halogentest.Validate` | `tests/taxonomy/tags_test.go`, `tests/events/venues_test.go`, `tests/panel/settings_test.go` |
| `halogentest.AssertTableColumnExists`, `AssertTableFilterExists`, `AssertCanSeeTableRecords`, `AssertCanNotSeeTableRecords` and `AssertCountTableRecords` | `tests/posts/list_test.go`, `tests/posts/columns_test.go`, `tests/staff/columns_test.go` |
| `halogentest.ReadInfolist` | `tests/posts/view_test.go` |
| `halogentest.CallAction`, `CallActionAsShown`, `CallBulkAction`, `CallResourceAction` and `CallFooterAction`, with `ActionModal` and `FooterActionModal` | `tests/posts/actions_test.go`, `tests/posts/runs_test.go`, `tests/posts/notifications_test.go`, `tests/events/slides_test.go`, `tests/staff/fee_statement_test.go`, `tests/pages/dashboard_test.go`, `tests/panel/settings_test.go`, `tests/audience/queued_test.go` |
| `halogentest.AssertRecordActionVisible`, `AssertRecordActionHidden`, `AssertRecordActionEnabled`, `AssertRecordActionDisabled`, `AssertRecordActionURL`, `AssertHeaderActionVisible`, `AssertHeaderActionHidden`, `AssertBulkActionAllowed`, `AssertBulkActionNotAllowed`, `AssertActionHasLabel`, `AssertOutcome` and `AssertActionHalted` | `tests/posts/actions_test.go`, `tests/posts/runs_test.go`, `tests/posts/notifications_test.go`, `tests/staff/fee_statement_test.go`, `tests/staff/relation_managers_test.go`, `tests/audience/queued_test.go` |
| `halogentest.AssertActionEvent` and `AssertWriteEvent` | `tests/posts/actions_test.go`, `tests/posts/saves_test.go`, `tests/posts/relation_managers_test.go`, `tests/staff/relation_managers_test.go` |
| `halogentest.AssertNotified` and `Toasts` | `tests/posts/actions_test.go`, `tests/posts/notifications_test.go`, `tests/posts/relation_managers_test.go`, `tests/staff/relation_managers_test.go`, `tests/audience/issues_test.go`, `tests/pages/dashboard_test.go`, `tests/panel/account_test.go`, `tests/panel/settings_test.go` |
| `halogentest.AssertDatabaseNotificationSent`, `AssertDatabaseNotificationNotSent` and `AssertNotificationBroadcast` | `tests/posts/notifications_test.go`, `tests/audience/exports_test.go`, `tests/audience/imports_test.go`, `tests/audience/queued_test.go` |
| `halogentest.AssertRecordBroadcast` and `LiveProps` | `tests/posts/realtime_test.go`, `tests/comments/realtime_test.go` |
| `halogentest.AssertTenantIsolation` and `AssertTenantOwns` | `tests/tenancy/isolation_test.go` |
| `halogentest.NewRelationManager` and `ReadRelationManager` | `tests/staff/relation_managers_test.go`, `tests/posts/relation_managers_test.go` |
| `halogentest.StatsOverviewData` | `tests/pages/dashboard_test.go`, `tests/events/venue_activity_test.go` |
| `halogentest.ChartData` | `tests/pages/dashboard_test.go`, `tests/posts/widgets_test.go`, `tests/audience/widgets_test.go` |
| `halogentest.AssertWidgetVisible` and `AssertWidgetHidden` | `tests/pages/dashboard_test.go` |
| `halogentest.CustomWidgetData` | `tests/events/venue_map_test.go` |
| `halogentest.LoadTable` | `tests/audience/subscribers_test.go` |
| `halogentest.Export`, `ExportChoice` and `ExportRows` | `tests/audience/exports_test.go`, `tests/posts/transfers_test.go` |
| `halogentest.QueuedExportPlan`, `AssertExportQueued`, `RunBatchThen`, `RunBatchCatch` and `QueuedExportFinish` | `tests/audience/exports_test.go` |
| `halogentest.Import`, `ImportRow`, `AssertImportQueued` and `ReadCSV` | `tests/audience/imports_test.go`, `tests/posts/transfers_test.go`, `tests/staff/fee_statement_test.go` |
| `halogentest.RunImportWorkflow` and `RunBatchFinally` | `tests/audience/imports_test.go` |
| `halogentest.AssertActionQueued`, `AssertBulkBatch`, `AssertQueuedOutcome`, `QueuedRun`, `RunBatchFinally` and `QueuedRunFinish` | `tests/audience/queued_test.go` and `tests/audience/selection_test.go` |
| `halogentest.UpdateColumn`, `TableRecordVersion`, `AssertCellLabel` and `Reorder` | `tests/posts/editable_cells_test.go`, `tests/comments/scroll_test.go` and `tests/taxonomy/reorder_test.go` |
| `halogentest.AssertOutcome` and `AssertSavedViewMissing` | `tests/events/tour_test.go` and `tests/events/agenda_test.go` |
| `halogentest.VerificationLink`, `EmailChangeLinks`, `ConfirmPassword`, `ImpersonationURL`, `AssertImpersonating`, `AssertNotImpersonating` and `AssertSecurityEvent` | `tests/panel/accounts_test.go` |

### Not placed

| Desk | Remaining work | Task |
|---|---|---|
| Staff profiles | Give colleagues vertical tabs and a time zone select. | T70.7 |
| Events | Fill capacity from the venue, add speakers to individual meetups, replicate a meetup, manage streams, languages and audiences and edit the agenda in the form. | T70.42, T70.9 |
| Panel | Give the writers' portal its external login, draft home, catalog and Calendar. | T70.38 |
| Titles | Tenant domains, records owned through a join table and billing: the publisher keeps its titles under one host and doesn't bill itself, so fixture panels in `tests/tenancy` and the module's tests cover them, as the Rust edition's crate tests do. | None |
| Public programme | Both panels require a title. A public meetup programme needs a panel without tenants for `GuestAccess`. | P51 |
| Settings | Send each invitee a personal reset link directly from the action. Give a throttled test email its own toast. | LG4, T70.23 |
| Staff | Set login defaults and the public deployment notice. | T70.18 |
| Audience | Give subscribers a View page and a smoke test. | T70.15 |
| Media | Open, replace and delete an image with a version check through the record store. | T70.38 |
| Editorial | Select a verified reviewer and send reviewer and author notifications. Add Submit for review, Feature and Preview post. | T70.5, T70.9 |
| Collaboration | Share drafts and attachments and hold review and planning discussions. | T70.37 |
| Comments | Add comments on posts and share My spam sweep. Link to a record action from a toast. | T70.9, T70.17 |
| Venues | Locate on map from the address, schedule a meetup in steps and load the Meetups manager with the page. | T70.25, T70.9, T70.11 |
| Redirects | Search exact paths, sort by bytes, check links, render the banner and sidebar notice, load the plugin stylesheet and download broken redirects. | T70.40 |
| Future work | Add AI tables and Bao Le's forgotten access token. | P54, P55 |

The magazine uses standard login checks, session locking and navigation. Module tests cover custom authentication, custom colors, lazy computed columns, record-dependent rules, page action uploads, relation manager imports and immediate refresh with `AutoRefresh`. In the newsroom, editors choose when to apply updates so rows stay put while they work. Tests such as `tests/posts/projection_test.go` exercise opt-outs for projection and history encryption.
