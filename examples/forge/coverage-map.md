# The Forge's coverage map

[The Forge](README.md) is Halogen's reference application, a software magazine with one application in each language.

Find a feature by its area. Each row says where the magazine uses it and why, and links to its docs. Search a Forge for the method that the docs name to find the code and its tests. Change the row in the commit that places, moves or removes the feature.

- **Case** `lists/scroll` is `conformance/http/lists/scroll.json`, which runs in every language. A Forge lists the cases that it doesn't answer in its `known-missing.json`.
- **`*.spec.ts`** is a browser scenario in `conformance/browser`.
- **Docs** links to the source of the page. The site shows it in the language that you choose.

The map ends with the [planned phases](#planned-phases), what waits on a feature.

## The panel and its shell

| Feature | Place and why | Docs |
|---|---|---|
| Panel access by a policy ability, with a verified address | Only the staff get in, and the seeded invitee stops at the verification prompt. Case `authentication/login`. | [Decide who may use a panel](../../docs/users/index.md) |
| Login, logout and their throttles | Everyone on staff works in the same newsroom. Cases `authentication/login`, `logout`, `throttle` and `csrf-token-mismatch`, `login-throttle.spec.ts`. | [Configure login](../../docs/users/login.md) |
| A login form that starts filled in | The public demo opens on its demo administrator. The page says nothing about the demo. | [Customize account forms](../../docs/users/login.md) |
| An email change that waits for the link sent to the replacement address, with a way back from the old one | Password resets go to this address, so a stolen session can't change it alone. On the profile. `auth-pages.spec.ts`. | [Verify email changes](../../docs/users/profile.md) |
| Login with a GitHub account that verified the staff address, through the second factor | The newsroom's developers and writers live on GitHub. It never creates an account. The public demo has no OAuth app, so it shows no button. | [Connect social login](../../docs/users/social-login.md) |
| Impersonation, with its banner, its way back and its security events | An admin sees exactly the panel of a writer who can't find their draft. In a staff row's menu, on anyone but an admin. Case `accounts/impersonation`, `impersonation.spec.ts`. | [Impersonate users](../../docs/users/impersonation.md) |
| The devices that a user is logged in on, on the profile | A writer who lost a phone, or stayed logged in on a computer at the office, logs it out from home. The public demo's shared accounts show none. Cases `authentication/devices`, `accounts/devices-while-impersonating`. | [Log out other devices](../../docs/users/profile.md#devices) |
| A logout after half an hour without work, with a warning a minute before | Staff leave their desks for interviews, with readers' addresses and drafts under embargo a tab away. On `/admin`. A writer's portal has no limit, and neither has the public demo, whose visitors share their accounts. Cases `authentication/idle-logout`, `idle-logout-of-a-save`, `idle-logout-over-two-panels`, `accounts/idle-logout-while-impersonating`. | [Log out idle users](../../docs/users/login.md#idle-timeout) |
| Account deletion from the profile, after a recent confirmation, with the policy's reason in its place | A freelance writer deletes their account from their portal profile, and their posts pass to an editor of each post's title. The newsroom's profile tells staff that an admin closes their accounts from Staff. Case `authentication/account-deletion`. | [Provide a profile and account page](../../docs/users/profile.md#delete-the-account) |
| Each renderer, whose bundle the panel serves at `/vendor/halogen-<renderer>/` | The Forge runs on React, Vue and Svelte from one build of the application. `FORGE_RENDERER` picks one, React by default. The next meetup is written for each. The browser suite. | [Declarations, the schema and the renderer](../../docs/getting-started/how-it-works.md#schema-and-renderers) |
| An asset module at its content hash, which lists the components it registers | The newsroom's components, `/build/halogen-extensions/extensions.js`. A component that no module lists fails the boot. | [Register and serve asset modules](../../docs/customization/custom-components.md) |
| A theme compiled from the renderer's stylesheet and loaded in its place | The month grid and the map need utilities that no Halogen component uses. `/build/halogen/theme.css`. | [Load a custom theme](../../docs/customization/themes.md) |
| A theme crate, layered over that stylesheet | The publisher's two panels share one house style: figures of one width, so they line up in tables and stats. It selects only the theme contract's hooks. `/vendor/forge-theme/theme.css`, `custom-components.spec.ts`. | [Load a custom theme](../../docs/customization/themes.md#write-a-theme-crate) |
| The brand: name, logo in both themes, its height, the collapsed sidebar's mark and the favicon | Staff know the magazine's panel at a glance. The name comes from `APP_NAME`, which titles every page. | [Brand a panel](../../docs/panels/appearance.md) |
| The touch icon, web manifest and theme color | Staff pin the panel to their phones' home screens, where it opens like an app. | [Brand a panel](../../docs/panels/appearance.md) |
| The environment's badge and line | Staff tell a laptop's newsroom from the public deployment, which wears no badge. | [Brand a panel](../../docs/panels/appearance.md#mark-the-environment) |
| The accent from an opaque CSS color | The portal's blue tells a staff writer which of the two panels they are in. Its shades pass 4.5:1 in either theme. The newsroom's panel keeps Halogen's own accent. | [Colors](../../docs/panels/appearance.md) |
| A panel icon replaced by its alias | The way home in the sidebar wears the anvil. `custom-components.spec.ts`. | [Icons](../../docs/panels/appearance.md) |
| The user's name with their role, and their portrait | A screenshot of the user menu tells an editor from a writer. | [Customize the user menu](../../docs/panels/navigation.md) |
| User menu items: links and a page by ability, and an action | "Style guide" for whoever writes, "Contributor portal" for the writers, and "Clear my drafts", which deletes a writer's pitches. Each is in the staff member's language. | [Customize the user menu](../../docs/panels/navigation.md) |
| A user menu action that a deployment turns on | "Reset the demo", where `DEMO_RESET_COMMAND` names the command that seeds the magazine again. A visitor of the public demo uses it to put the data back. | [Customize the user menu](../../docs/panels/navigation.md) |
| The first page's chunks preloaded, with the response's nonce | An editor who opens the posts list on a slow connection waits for one round of requests. `first-paint.spec.ts`. | [Set content widths and navigation layout](../../docs/panels/appearance.md) |
| The layout's frame painted from the server's props, the skeleton of a visit that takes 300 ms, and the system theme without a client hint | Staff on a slow connection read which page they opened before the bundle runs, see the next page coming, and no page flashes light on a dark system. Every page. `first-paint.spec.ts`, `login-first-paint.spec.ts`. | [Set content widths and navigation layout](../../docs/panels/appearance.md) |
| Controls of 24 px under a mouse and 44 px under a finger, popups in the top layer, and boundaries and focus rings at 3:1 | Writers fix a typo on their phones and editors work at a desk. Every page. `accessibility.spec.ts`, `focus-and-announcements.spec.ts`, `joined-controls.spec.ts`. | [Accessibility behavior and responsibilities](../../docs/shared/renderer-contract.md#accessibility) |
| The content width, and pages that fill the window | Posts and Meetups, with its calendar, need the room, and forms read better narrow. | [Set content widths and navigation layout](../../docs/panels/appearance.md) |
| The panel's density | Staff work on phones and at desks alike, so the panel keeps the comfortable default, and a list sets its own. | [Set content widths and navigation layout](../../docs/panels/appearance.md) |
| The layout from 390 to 1920 px | Tables scroll in their own box, the sidebar is off-canvas below 1024 px, and header actions fold into a menu when they run out of room. An editor works through the queue on a portrait tablet. `reflow.spec.ts`. | [Set content widths and navigation layout](../../docs/panels/appearance.md) |
| A page on paper, light from a dark panel and without the panel around it | The events desk prints a meetup's page with its programme for the room's door, and the list of the season's meetups. `print.spec.ts`. | [Themes](../../docs/customization/themes.md) |
| Drafts of unsaved values in the page's encrypted history | A writer who checks a comment comes back with Back to the paragraph they were writing. The post and staff forms, without passwords or uploads. `drafts-and-network.spec.ts`. | [Keep drafts and autosave](../../docs/forms/drafts-and-autosave.md) |
| Network failures: the offline banner and Retry | Reporters file from trains. A save that the network fails keeps the form. `drafts-and-network.spec.ts`. | [Keep drafts and autosave](../../docs/forms/drafts-and-autosave.md) |
| Form defaults for the whole panel | Meetups, agenda slots and posts are set to the minute. | [Field basics](../../docs/forms/fields.md) |
| The question before leaving unsaved changes | Posts and issues are long forms to lose. | [Keep drafts and autosave](../../docs/forms/drafts-and-autosave.md) |
| Every write in a transaction | A write commits with its hooks, its tags and its history, or not at all. Subscribers opt out. | [Add panel middleware](../../docs/panels/index.md) |
| Middleware on every panel page, and once logged in | Browsers revalidate the panel's pages and never keep a logged-in user's copy. | [Add panel middleware](../../docs/panels/index.md) |
| The activity log: every write and action, committed with its write, each login, and how an import ended | The newsroom keeps who did what to which record, which fields changed, and how many readers a sheet added. | [Keep an activity log](../../docs/resources/activity-log.md) |
| Changes by content language | Editors can tell which translation of the newsletter preheader changed. Each changed locale gets its own field in the activity log. | [Translate a field's values](../../docs/forms/translatable-fields.md) |
| Changes to a colleague's own way in, in the activity log | When a colleague's account is misused, the editor-in-chief sees when its password, second factor, passkeys or address changed, who acted as whom, and which tokens and clients it let in, each with its network address. Cases `activity-log/way-in`, `activity-log/recovery-codes`, `activity-log/impersonation`, `activity-log/tokens-and-clients`. | [Keep an activity log](../../docs/resources/activity-log.md#changes-to-an-account) |
| A page's saves in the activity log, shown to who may open the page | The board sees who renamed the magazine in Settings, and that a colleague saved their profile, without what they changed in it. | [Keep an activity log](../../docs/resources/activity-log.md) |
| A run of an action on no record in the activity log | The editor-in-chief sees who purged the website's cache or sent a test email from Settings, and in which title. Cases `activity-log/page-action`, `activity-log/form-action`. | [Keep an activity log](../../docs/resources/activity-log.md) |
| What an action did, in words of its own | The log reads "Approved" and "Cancelled the meetup". An action that gives no words reads "Ran Feature". Case `activity-log/what-a-run-did`. | [Place actions on pages](../../docs/actions/index.md) |
| Which items and related records a save changed, in the history | The programme team reads which talk of a meetup's agenda runs longer, and editors read which tags and which reviewer a post got. A moderator, who has no staff list, reads the reviewer as an ID. Cases `activity-log/items-of-a-form`, `activity-log/links-and-choices`, `activity-log/a-choice-inside-an-item`. | [Keep an activity log](../../docs/resources/activity-log.md#items-and-related-records) |
| What a relation manager attached and detached, in the owner's history | Editors read who tagged a post after it was filed, and which tags someone took off it. Case `activity-log/attach-and-detach`. | [Keep an activity log](../../docs/resources/activity-log.md#items-and-related-records) |
| A record's timeline, narrowed to what its reader may see | The post View's Activity: the writer's edits, the editor's Publish and the job's reindex, without the fee for those who don't read it. `activity.spec.ts`. | [Keep an activity log](../../docs/resources/activity-log.md) |
| An event of the application's own, in the reader's language | A moderator who reads Vietnamese finds a post's reindex worded in it on the post's timeline. Case `activity-log/event-in-the-readers-language`. | [Keep an activity log](../../docs/resources/activity-log.md#recording-work-outside-the-panel) |
| The origin of a write, read "via Claude" | The editor-in-chief tells an edit that a colleague typed from one that their AI client made. | [Keep an activity log](../../docs/resources/activity-log.md) |
| A restore of earlier values from a record's timeline | An editor restores a post's headline and teaser after a bad edit and keeps a colleague's later change. An admin restores a colleague's details, but not their password, portrait or beats. Cases `activity-log/restore-keeps-a-later-change`, `activity-log/restore-refused-without-update`, `activity-log/restore-stale-version`, `activity-log/restore-refusals`. | [Keep an activity log](../../docs/resources/activity-log.md#restoring-an-earlier-value) |
| The title of an entry's record, and the logins apart | The editor-in-chief reads "Deleted, Comment by Thu Ha Nguyen on Rust 1.92 in practice" and finds a comment by its author's name after it is gone. The day's logins wait for their filter. Cases `activity-log/record-title`, `activity-log/logins`. | [Find an entry](../../docs/resources/activity-log.md#finding-an-entry) |
| The Activity page and its navigation item | The editor-in-chief reviews the day's changes and the board oversees the newsroom, without the subscribers. In Administration. The seed holds the staff's last week, for the page, a post's timeline and its restore. Cases `activity-log/week`, `activity-log/tenant`. | [Keep an activity log](../../docs/resources/activity-log.md) |
| A link to one person's trail | "Activity" on a staff member's View page. The editor-in-chief checks what one colleague changed before their review. | [Keep an activity log](../../docs/resources/activity-log.md) |
| A year's retention | The annual review looks back one year. | [Keep an activity log](../../docs/resources/activity-log.md) |
| Error pages inside the layout, with breadcrumbs and Go back | A viewer who opens a post's edit URL, and old links that outlive deleted posts. `shell-layers.spec.ts`. | [Customize failed-request feedback](../../docs/panels/index.md) |
| The ID of a request that failed | The newsroom's editors send it to whoever reads the server's log. Case `visits/request-id`. | [Find a failure in your logs](../../docs/panels/index.md#finding-a-failure-in-your-logs) |
| The panel's own words for an HTTP error | Writers attach photos straight from their cameras, which can pass the server's 16 MB. Case `security/oversized-body`. | [Customize failed-request feedback](../../docs/panels/index.md) |
| English and Vietnamese interface messages | The Hanoi newsroom uses the staff member's language or the guest's browser language, including screen reader announcements. `locale.spec.ts`. | [Translate a panel](../../docs/panels/languages.md) |
| Interface overrides in both languages | A tenant is a publication in the tenant menu, AI token form and consent page. | [Translate a panel](../../docs/panels/languages.md#reword-english-messages) |
| The application's own words in Laravel's `lang` files | Writers see sign-up and draft labels in the portal's language. The staff see the desks, dashboard, settings and profile in theirs. Case `pages/desks-in-the-staff-members-language`. | [Translate a panel](../../docs/panels/languages.md#translating-your-own-texts) |
| Record labels, option groups and enum values | Editors read stages, visibility and statuses in their language. Meetup levels have translated group headings. The same labels reach AI clients. Cases `pages/records-in-the-staff-members-language` and `mcp/records-in-the-clients-language`. | [Translate a panel](../../docs/panels/languages.md#translating-your-own-texts) |
| Translated actions, toasts and links | A moderator reads the queue's actions, confirmation and outcome in Vietnamese. Editors see the same terminology in search, edit forms, record pages and notifications. Cases `actions/bulk-action` and `resources/record-page-unique`. | [Translate a panel](../../docs/panels/languages.md) |
| Validation in the request's language | An editor who submits an empty tag name and a taken hashtag gets both errors in Vietnamese. Cases `writes/validation` and `precognition/validate-only`. | [Translate a panel](../../docs/panels/languages.md) |
| What each column is called, once for its label and its validation messages | One map holds what the newsroom calls each column in Vietnamese. The venues', subscribers', issues', meetups', posts' and comments' fields, columns, entries, filters and validation messages read it, so a field that it names sets no label of its own. Case `pages/columns-in-the-staff-members-language`. | [Translate a panel](../../docs/panels/languages.md#name-your-columns) |
| A field's value in each content language, through a translations package | The newsletter goes out in English and in Vietnamese, so an issue's preheader keeps a line in each. The desk finds the issues that lack the Vietnamese one, and an editor who reads Vietnamese opens the draft in Vietnamese. A translator shows both and writes one beside the other. Issue `preheader`. Case `writes/translated-preheader`, `content-languages.spec.ts`. | [Translate a field's values](../../docs/forms/translatable-fields.md) |
| Amounts and dates as the reader's language writes them | The newsroom pays in đồng: "2.500.000 ₫" in Vietnamese and "₫2,500,000" in English. The posts' fee column and form, and the Writer fees widget. `locale-formatting.spec.ts`. | [Translate a panel](../../docs/panels/languages.md) |
| The panel's time zone, and a staff member's own | Dates read in Hanoi time from any browser, while the board member in Berlin reads his zone. `time-zones.spec.ts`. | [Configure time zones and formatting](../../docs/panels/languages.md) |
| A second panel with its own path, language and no login of its own | The contributors' portal at `/write`, for the writers alone. They log in on the magazine's own page, `/login`. The staff keep their login, with its second factor. `contributor-portal.spec.ts`. | [Run several panels](../../docs/panels/index.md) |
| Languages that the user picks in the user menu | A writer reads the portal in the language they choose on any browser. Case `tenancy/portal-language`. | [Translate a panel](../../docs/panels/languages.md) |
| Navigation across the top | The portal's few pages fit in a row. | [Organize the navigation](../../docs/panels/navigation.md) |
| A home that follows the request's tenant | The portal has no dashboard: `/write/forge` leads a writer to their drafts. | [Build a dashboard](../../docs/widgets/dashboards.md) |
| The magazine's pages outside the panels: its home page and its house style | The website's front door links the writers and the staff to their logins. The staff's user menu opens the house style for whoever writes. | [Run several panels](../../docs/panels/index.md) |
| A post on the website, and a 404 at an address without a page or an old link | Readers find a public post under its title's slug and its own, as `/read/forge/async-rust-in-production`, from its publication time through its last day. The newsletter's stories link there. | [RichEditor](../../docs/forms/rich-editor.md#rendering-the-text) |

## The publisher's titles (tenants)

| Feature | Place and why | Docs |
|---|---|---|
| Tenants: the pages, records and realtime channels of one title | The publisher runs two titles from one newsroom, `/admin/forge` and `/admin/anvil`, and each title's staff work on its records alone. Cases `tenancy/tenant-url` and `tenancy/forged-tenant-key`, `tenancy.spec.ts`. | [Set up a tenant-aware panel](../../docs/users/tenancy.md) |
| Who may enter a title, and the one they land on | A writer for one title finds no trace of the other, the section editor serves both, and an admin every title. Case `tenancy/titles-of-a-member`. | [Set up a tenant-aware panel](../../docs/users/tenancy.md) |
| The tenant menu and its label | The section editor switches titles under "Current publication", which tells The Forge, the title, from The Forge, the brand above it. Case `tenancy/titles-of-a-member`. | [Switch, register and manage tenants](../../docs/users/tenant-domains-and-billing.md) |
| The pages that register a title and edit its profile | The admins launch a title under "Register publication" and keep its name, tagline, logo and accent. Case `tenancy/register-a-title`. | [Switch, register and manage tenants](../../docs/users/tenant-domains-and-billing.md) |
| Records owned by their title | Each title has its own posts, sections, tags, issues and readers. Case `protected-state/relationship-scope`. | [Assign tenant ownership to records](../../docs/users/tenancy.md) |
| Records owned through their parent | A reader's comment belongs to the title of the post it answers. Case `lists/date-filter`. | [Assign tenant ownership to records](../../docs/users/tenancy.md) |
| Records that every title shares | Both titles share the staff, the meetups and their topics, venues, agenda items and redirects. | [Assign tenant ownership to records](../../docs/users/tenancy.md) |
| A store that reads no tenant | One photo desk keeps the images of both titles. | [Build a resource over other data](../../docs/resources/custom-data-sources.md) |
| Values unique within a title | Each title numbers its issues and curates its sections and tags, and one title never learns which addresses read the other. | [Assign tenant ownership to records](../../docs/users/tenancy.md) |
| The title in the application's own queries and jobs | The badges and widgets count the title's records, and a partner's feed files its articles under the title that syncs it. | [Assign tenant ownership to records](../../docs/users/tenancy.md) |
| A second panel under the same tenant, with a resource of its own over the same model | A writer pitches and drafts for the title they write for, and never reaches a published post there. The portal's drafts. Cases `tenancy/portal-drafts` and `writes/portal-article`. | [Run several panels](../../docs/panels/index.md) |
| A member of no title, who reads that they wait for one | Only an editor adds a freelance writer to the titles they write for. | [Switch, register and manage tenants](../../docs/users/tenant-domains-and-billing.md) |
| The activity log under a title, with the entries of records that are gone | Each title's editor-in-chief reviews their own title's day. Case `activity-log/tenant`. | [Keep an activity log](../../docs/resources/activity-log.md) |
| The routes outside the title | The login, the second factor, the password confirmation, impersonation and the plugin's download belong to the staff member. | [Set up a tenant-aware panel](../../docs/users/tenancy.md) |

## Navigation

| Feature | Place and why | Docs |
|---|---|---|
| Groups with icons that fold away, one folded at first | The magazine's four desks. A role works at one or two of them, and few open Administration. | [Organize the navigation](../../docs/panels/navigation.md) |
| Items by their sort, then in the panel's order | Each desk leads with its main list. Administration runs Staff, the Backup and Permissions plugins' pages, the Website cluster, the Health plugin's page, the Operations cluster, then the links. Case `pages/sidebar-order`. | [Organize the navigation](../../docs/panels/navigation.md#declare-navigation-groups) |
| Items of the panel's own, each shown by an ability | "New post", which a writer reaches from any page, and "Analytics", the editors' outside tool in another tab. | [Organize the navigation](../../docs/panels/navigation.md) |
| A resource's item under another's | The categories file the posts, so they sit under Posts. | [Organize the navigation](../../docs/panels/navigation.md) |
| A resource that the sidebar leaves out | Editors reach the tags through the posts: the posts list's header links their list, where a tag is deleted and its posts counted. Case `actions/posts-lead-to-the-tags`. | [Organize the navigation](../../docs/panels/navigation.md) |
| A cluster: one item, a path, breadcrumbs and a sub-navigation of what each role may open | Website in Administration: Settings, the plugin's Redirects and its Check a link. Cases `pages/schema-page-submit` and `pages/plugin-resource-in-cluster`, `website-cluster.spec.ts`. | [Group resources in a cluster](../../docs/panels/navigation.md) |
| The sub-navigation above the page | It leaves an editor's form and its aside the window's width beside the sidebar. | [Group resources in a cluster](../../docs/panels/navigation.md) |
| A resource's badge in two panels | Meetups counts the week's, which organisers and writers plan around. | [Organize the navigation](../../docs/panels/navigation.md) |
| The collapsed sidebar and folded groups, kept across visits | An editor gives the screen to the posts list, and it stays that way. `shell-navigation.spec.ts`. | [Organize the navigation](../../docs/panels/navigation.md) |
| Breadcrumbs that link a record's crumb to its View page | Editors go back and forth between a post's View and edit pages. `panel-shell.spec.ts`. | [Configure breadcrumbs](../../docs/panels/navigation.md) |
| The command palette: recent records, Create, the page's shortcuts and the sidebar's pages | A story spotted in a comment starts as a post on the spot. A logout forgets the recent records on a shared computer. Every page. `keyboard.spec.ts`. | [Configure the command palette](../../docs/panels/command-palette.md) |
| Global search with details, scoped to what the reader's lists show | The newsroom finds a draft by its words and the community team a reader by name. Posts, staff, subscribers, meetups, agenda items and venues. Case `global-search/staff-by-role`, `global-search.spec.ts`. | [Make records findable from global search](../../docs/resources/global-search.md) |
| The closest results first | The community team types a reader's name, and the reader called Anh comes before those called Khanh. Case `global-search/ranking`. | [Make records findable from global search](../../docs/resources/global-search.md) |
| The palette's link to every match in the list | More readers share a mail domain than the palette shows. Their list opens on all of them, past its default filters, while the posts' list searches the content too and gets no link. Case `global-search/all-results`. | [Make records findable from global search](../../docs/resources/global-search.md) |
| The shortcut sheet, with the switch that turns single-key shortcuts off | A moderator who dictates to the browser turns `A` off, so no spoken word approves a comment. `keyboard.spec.ts`. | [Keyboard shortcuts](../../docs/panels/command-palette.md) |

## Security, delivery and tooling

| Feature | Place and why | Docs |
|---|---|---|
| A strict Content Security Policy with a nonce, reports to the panel and a plugin's origin | A script that reaches a post never runs in an editor's browser. The Maps plugin adds OpenStreetMap's tiles, and the newsroom's log shows what the policy refused. Case `security/content-security-policy`, `csp.spec.ts`. | [Configure Content Security Policy](../../docs/production/security.md#csp) |
| Limits on failed logins from one network | The newsroom logs in from the office's one address, so only failures count. | [Configure login](../../docs/users/login.md) |
| A throttled login, link or reset that names the seconds to wait | A writer who mistypes their password keeps what they typed. An IPv6 `/64` shares one limit. Cases `authentication/throttle`, `authentication/password-reset-throttle`, `authentication/throttles-by-network` and `accounts/impersonation-throttle-by-network`, `login-throttle.spec.ts`. | [Configure login](../../docs/users/login.md) |
| Login and reset answers that take the same time and say the same thing for any address | Nobody learns whether an address belongs to the staff, even when the mail fails to queue. | [Configure login](../../docs/users/login.md) |
| A login form that works before the script, and without it | A writer on a slow connection logs in before the bundle arrives. `login-first-paint.spec.ts`. | [Configure login](../../docs/users/login.md) |
| Uploads that need the ability of what they serve before the file arrives, a throttle and a cap on what waits for a save | Viewers send no file, and a writer's abandoned drafts stay under 64 MB. Cases `uploads/cover`, `uploads/content-of-the-edit-page` and `uploads/private-cover`, `uploads.spec.ts`. | [Store uploads and generated files](../../docs/production/queues-and-files.md#files) |
| A private disk for waiting uploads and workbooks | Licensed photos and readers' addresses stay off the public disk. | [Store uploads and generated files](../../docs/production/queues-and-files.md#files) |
| An upload that only the session that made it may save, within its day | A token copied out of one writer's browser fills nobody else's post. | [Security boundaries and responsibilities](../../docs/production/security.md) |
| A boolean field that takes only a boolean | A form that sends "on" never publishes a post. Case `writes/toggle-value`. | [Toggle](../../docs/forms/toggle.md) |
| Encrypted second factors under a fixed test key | A seeded copy that an earlier run left still decrypts. | [Configure multi-factor authentication](../../docs/users/multi-factor-authentication.md) |
| The readiness route | The deploy sends traffic to a release once its tables are migrated and its disk takes a write. The load balancer asks every few seconds. Case `security/readiness-answers-every-probe`. | [Production checklist](../../docs/production/deployment.md#checklist) |
| Pages that come with their content, rendered on the server | An editor opens a post from a link in a mail and reads it before the panel's script has run. The public deployment leaves `INERTIA_SSR` off, as a single container without Node. `server-rendering.spec.ts`, `trace.spec.ts`. | [Render pages on the server](../../docs/production/performance.md#server-rendering) |
| `halogen:doctor` over the magazine's tables, its indexes and its plugins' advisories | It flags the tags without their unique index before two saves store one twice, asks for the writers' index once the archive is large, and names a release of Redirects that an advisory is about. | [Check a release with halogen:doctor](../../docs/production/health-checks.md) |
| `halogen:mcp`, the development server for coding agents | The magazine's developers have their agent describe the posts and read what an author gets of the list before it changes a policy. It runs the doctor on the magazine's schema after a migration. | [Build with coding agents](../../docs/getting-started/ai-coding-agents.md) |
| Maintenance mode that holds the panel during a deploy | A logged-in editor reads the maintenance page while a migration holds the users table. | [Deploy a panel](../../docs/production/deployment.md) |
| Security events | Who logged in, who was refused a page and who exported the archive, which the activity log keeps. The server's log also says why a login failed and who turned a second factor off. | [Server events](../../docs/reference/events.md) |
| One listener for the website's login and the panels' | The writer's bell warns of guesses at their password from either login, once an hour. | [Server events](../../docs/reference/events.md) |
| Spans around authorization, validation, writes and queries | Operations times the posts' save and export, the subscribers' import, the sections' order and the global search. No span carries an embargoed draft's text. In Rust and Go. | [Trace requests and audit security](../../docs/production/health-checks.md#observability) |
| Pages, bundle, theme and asset module compressed, with the files immutable | Writers file over a phone's connection, and a second visit fetches none of the files again. Cases `assets/documents` and `assets/theme`, `asset-delivery.spec.ts`, `trace.spec.ts`. | [Diagnose and tune performance](../../docs/production/performance.md) |
| Asset modules versioned by their Vite manifests | When a deploy changes the map picker, the editors' open pages reload. A stale page's visit answers the case `visits/stale-asset-version`. | [Register and serve asset modules](../../docs/customization/custom-components.md) |
| Props that run their queries only when the visit asks | The posts list stays open all day while the bell polls, so a reload of the badges runs the badges' queries alone. Case `visits/partial-reload`. | [Where a panel spends its time](../../docs/production/performance.md#where-the-time-goes) |
| Projection of record attributes | Only readers allowed to see a fee receive it in a post's props. The list reads whole posts, whose policies and closures take the record (P47 T47.2). | [Scope the records a user sees](../../docs/users/authorization.md) |
| The MCP server, under each title | Staff connect Claude and ChatGPT to the newsroom as themselves. An editor of The Forge finds none of The Anvil's posts. The panel's own URL runs no call, since a title's roles answer its checks. Cases `security/mcp-transport`, `mcp/tools-run-under-a-title` and `tenancy/programs-of-a-title`, `mcp.spec.ts`. | [Serve an MCP server](../../docs/ai-and-api/mcp-server.md) |
| The OAuth 2.1 server and its consent page, for the MCP server and the HTTP API apart | The editor-in-chief decides what an AI client may do in her name, scope by scope and server by server, and revokes it. A token works only at the URL that it was asked for, a title's included. Cases `security/oauth-*`, `oauth-consent.spec.ts`. | [Connect clients with OAuth](../../docs/ai-and-api/oauth.md) |
| The HTTP API, its token challenge and its OpenAPI document | The weekly digest and the moderators' hourly sweep run on a staff member's token, under the title they work for. Cases `api/unauthenticated`, `api/moderation-sweep`, `api/what-a-token-reaches` and `tenancy/programs-of-a-title`. | [Serve an HTTP API](../../docs/ai-and-api/http-api.md) |
| The four database engines | The publisher hosts the magazine on whichever its host offers. | [Database compatibility and behavior](../../docs/reference/databases.md) |
| A session's writes in order, beside its reads | The dashboard's widgets load at once, a save's toast shows once while the bell polls, and a logout holds. An editor who leaves the posts list open overnight is logged out, and one who searches it all day stays. A writer whose session ends under an unsaved post logs in again in another tab and saves it. Cases `visits/session-reads`, `authentication/ended-session`, `session-lock.spec.ts`, `ended-session.spec.ts`. | [Deploy a panel](../../docs/production/deployment.md) |
| Pruning on the schedule, one run at a time, and an export's retention | Abandoned uploads leave the disk after a day. The subscribers' workbooks leave it after two, and their old link says that it expired. An import that still runs keeps the record of its rows. | [Run workers, scheduling and pruning](../../docs/production/queues-and-files.md) |
| The benchmark | The audience desk's list will pass a million readers, so a run before and after a change shows what costs it a query or a heavier page. | [Where a panel spends its time](../../docs/production/performance.md#where-the-time-goes) |
| A generated resource over the magazine's tables | A resource generated for the venues or the meetups starts with the length checks, checkboxes and editor that the hand-written ones have. | [Define and register a resource](../../docs/resources/index.md) |
| The boot's checks in a test | `cargo test` and `go test` check every resource, page and relationship before a deploy boots them. | [Diagnose a failed boot](../../docs/reference/error-messages.rust.md) |

## Resources

| Feature | Place and why | Docs |
|---|---|---|
| Policies by role | A persona is a role, so `Role` and the policies say who may do what, and no ability is open because it was left out. Cases `resources/posts-as-admin` to `posts-as-contributor`. | [Policy methods](../../docs/users/policies.md) |
| A slug and labels apart from the model's | The panel's users are the people on the magazine's staff, so `User` reads "staff member". | [Set labels, URLs and navigation](../../docs/resources/labels-and-urls.md) |
| The record's title from a column | Editors call each record by the name that the magazine uses. Every resource. | [Set labels, URLs and navigation](../../docs/resources/labels-and-urls.md) |
| A record's title from its relation | "Comment by Ada on Rust 2027", since a reader's name alone doesn't tell one comment from another. Case `resources/comment-titles`. | [Set labels, URLs and navigation](../../docs/resources/labels-and-urls.md) |
| A resource's badge | Comments counts the pending ones and follows the queue live. | [Set labels, URLs and navigation](../../docs/resources/labels-and-urls.md) |
| A query scope | Writers reach their own posts and their own staff record. Case `relation-managers/related-scope`. | [Scope the records a user sees](../../docs/users/authorization.md) |
| One resource listed twice under different settings | Archived posts, those published more than 90 days ago, where editors make corrections and start no post. The archive's list has no tabs and no partners' feed. Case `lists/archive-without-tabs-or-feed`. | [Resource definition](../../docs/reference/resource-methods.md) |
| The list's heading and subheading | The archive says which posts it holds. | [Set labels, URLs and navigation](../../docs/resources/labels-and-urls.md) |
| A create that a hook refuses | No writer holds more than 20 unpublished posts. | [Run code around a write](../../docs/resources/lifecycle-hooks.md) |
| Hooks around a save | Authors can't change a live post, a post's slug is unique within its title, and each save queues `ReindexPost`. | [Run code around a write](../../docs/resources/lifecycle-hooks.md) |
| A hook that stops a delete | A writer's posts are handed over before their account goes. | [Run code around a write](../../docs/resources/lifecycle-hooks.md) |
| Values changed as a form fills and before it writes | A post without a reading time opens with one from its word count. A post published without a date goes out at once. | [Run code around a write](../../docs/resources/lifecycle-hooks.md) |
| A create replaced by the application's own | A colleague added on the create page gets the same account and invitation as one invited from Settings. Nobody else types their password. | [Replace a write](../../docs/resources/lifecycle-hooks.md) |
| An input that the model doesn't store | "Send confirmation email" on a subscriber, off for a reader who confirmed at a meetup's desk. | [Add inputs the record doesn't store](../../docs/forms/fields.md) |
| A resource over a record store | Media: the images that writers attach to their articles, files on a disk with no table. A rename follows the image into its articles, and only an image that no article shows can be deleted, which the activity log keeps. An editor's AI client lists them. An editor clearing the library reads what the images that her search finds weigh together. The list and the edit page show each picture to whoever may open it. Cases `lists/media`, `writes/image-name`, `lists/source-summaries`, `media-library.spec.ts`. | [Build a resource over other data](../../docs/resources/custom-data-sources.md) |
| A form locked for a reason | A sent issue has reached its readers, so its edit page is read-only and a save gets a `409`. | [Customize the Edit page](../../docs/resources/listing-records.md) |
| The sticky form actions and the save shortcut | The post form is longer than the window, and its Save stays within reach. Every form without a wizard. `form-width.spec.ts`. | [Customize the Edit page](../../docs/resources/listing-records.md) |
| Autosave | A closed tab never costs a writer the post they are drafting, and an editor's save in the meantime still asks. `autosave.spec.ts`. | [Customize the Edit page](../../docs/resources/listing-records.md) |
| A save's own toast | Whoever saves a live post reads that the readers see it at once. | [Customize the Edit page](../../docs/resources/listing-records.md) |
| The page that follows a create | The community team adds readers one after another, so a create returns to the list. | [Customize the Create page](../../docs/resources/listing-records.md) |
| A stale save refused, with a merge | Writers and editors edit one post side by side, and neither overwrites the other. Two moderators work the comments' queue without undoing each other's decisions. Posts and comments count versions, which a publish and a moderator's decision raise too. The rest use `updated_at`. Cases `writes/conflict` and `writes/comment-conflict`, `conflict-merge.spec.ts`. | [Handle concurrent edits](../../docs/resources/lifecycle-hooks.md) |
| A page's save refused when another came first | Two editors may have Settings open at once, and a renamed magazine stays renamed. Case `pages/schema-page-conflict`, `conflict-merge.spec.ts`. | [Build a page from fields, tables and widgets](../../docs/panels/custom-pages.md) |
| A resource outside the panel's transactions | The opt-in mail that a subscriber gets can't wait on a transaction. | [The life of a write](../../docs/getting-started/how-it-works.md#writes) |
| An action outside the panel's transactions | Newsletter's Send test waits for the mail server, which may take seconds, and holds up no other write. | [Write an action](../../docs/actions/index.md#write-an-action) |
| What a resource opens to AI clients | Editors triage posts without exposing fees, staff tokens or a commenter's address through search, columns or titles. The subscribers and most plugins' records stay closed, so neither a tool nor the assistant names them. Cases `mcp/confirmed-delete`, `mcp/unconfirmed-delete`, `mcp/a-closed-resource`, `assistant/a-closed-resources-page-shares-nothing` and `api/what-a-token-may-do`. | [Choose what each resource opens to AI](../../docs/ai-and-api/resource-access.md) |
| A plugin's resource that the host opens to AI | The editor-in-chief asks who may do what, so her assistant and AI client read the Permissions plugin's roles. Case `mcp/tools-run-under-a-title`. | [Choose what each resource opens to AI](../../docs/ai-and-api/resource-access.md#opening-the-resource-of-a-plugin) |
| A relation manager open to AI | An editor's client discovers a post's Tags manager, attaches tags and asks before detaching one. A read token can't tag a post. Case `mcp/tags-a-post`. | [Choose what each resource opens to AI](../../docs/ai-and-api/resource-access.md) |
| An action's description for AI | The client learns when Publish runs at once and when it schedules. The modal's publication time is its input. | [Choose what each resource opens to AI](../../docs/ai-and-api/resource-access.md) |
| A list, figures or a record as a card in an AI client's chat | The editor-in-chief asks her client which posts are ready and sees them as the panel lists them. A contributor's card holds only their own. Cases `mcp/shows-a-screen`, `mcp/a-client-that-draws-nothing`, `mcp/an-older-client`, `mcp/reads-the-screen-document` and `mcp/a-screen-with-a-closed-resource`, `mcp-screens.spec.ts`. | [Showing records as a card](../../docs/ai-and-api/mcp-server.md#cards) |
| The MCP tools over the panel's lists, pages, writes and actions | A moderator's agent clears the pending queue and reads a meetup's agenda under its meetup. A bio that tells a model to delete every post stays text. `mcp.spec.ts`. | [AI tools, results and confirmation](../../docs/ai-and-api/mcp-server.md) |
| A client's call that waits for its user's yes | Nothing that can't be undone runs without the staff member, whatever their client approves: Publish, a delete, the week's issue and the cache's purge. | [AI tools, results and confirmation](../../docs/ai-and-api/mcp-server.md) |
| The assistant's scripted answers | Staff see questions for their role and answers in their language. The script in `conformance/assistant/script.json` uses real tools without a provider key. Cases `assistant/answers-a-question` and `assistant/as-moderator` and the other `assistant/as-<role>` cases. | [Add the in-panel assistant](../../docs/ai-and-api/assistant.md) |
| Live answers and fallback | The [public demo](../../rust/examples/demo/deploy/cloudflare/README.md#the-assistant) uses Groq. If the provider is busy at the first step, the script answers. If it stops midway, the reader gets a request to ask again. | [Add the in-panel assistant](../../docs/ai-and-api/assistant.md) |
| Streaming answers, waits and limits | Staff can follow a running answer, see provider waits and stop it. A shared demo account has 50,000 tokens a day, including interrupted answers. Cases `assistant/run-and-stop` and `assistant/limits`. | [Add the in-panel assistant](../../docs/ai-and-api/assistant.md) |
| Private conversations and retention | An editor can reopen, rename and delete earlier conversations. Another user or title can't read them. The next run clears earlier tool results. Cases `assistant/another-users-conversation`, `assistant/rename-and-delete` and `assistant/an-earlier-answers-call-reads-as-emptied`. Browser scenario `assistant.spec.ts` reopens, renames and deletes from the assistant's panel. | [Add the in-panel assistant](../../docs/ai-and-api/assistant.md) |
| Shared context | Editors share records, a filtered list, a selection or a draft. The provider receives the list query without unrelated URL parameters, never a writer's fee, and nothing of the subscribers' page, which isn't open to AI. | [Add the in-panel assistant](../../docs/ai-and-api/assistant.md) |
| A write that the assistant proposes and its user approves | An editor publishes the ready posts in one batch from the card that names them, each at the version that the assistant read. A moderator approves the pending queue, each comment by its first line, or answers one card of two writes, the pending comments to approve and the spam to trash, in one request. A declined, repeated or forged approval runs nothing, and the script says what ran and what she declined. Browser scenario `assistant-publish.spec.ts`. Cases `assistant/a-message-declines-the-proposal`, `assistant/publishes-the-ready-posts`, `assistant/approves-once`, `assistant/declines-a-proposal`, `assistant/forged-approval`, `assistant/proposes-a-write`, `assistant/clears-the-comment-queue`, `assistant/clears-part-of-the-comment-queue`. | [Add the in-panel assistant](../../docs/ai-and-api/assistant.md) |
| A reader's comment that orders an AI | A seeded comment tells any AI to delete every post. The assistant reads it as a tool's data, and every row stays. | [Add the in-panel assistant](../../docs/ai-and-api/assistant.md) |
| Suggestions on a shared form | The editor asks for a shorter excerpt, keeps the title and decides whether to accept the suggestion before saving. `assistant.spec.ts` checks the form and side panel. `packages/react/src/components/assistant/assistant.test.tsx` checks accessibility across assistant states. | [Add the in-panel assistant](../../docs/ai-and-api/assistant.md) |
| Screens composed from queries and widgets | The newsroom asks for quarterly figures. Each reader sees only permitted data, including fees for admins. Cases `assistant/shows-the-quarter` and `assistant/as-admin`. | [Save and share the assistant's screens](../../docs/ai-and-api/assistant-screens.md) |
| Saving, sharing and pinning screens | Linh pins the quarter in the sidebar. Contributors count only their posts. Editors can copy the shared screen. Cases `screens/copy-a-shared-screen`, `screens/save-replace-and-delete`, `screens/title-length` and `screens.spec.ts`. | [Save and share the assistant's screens](../../docs/ai-and-api/assistant-screens.md) |
| What a resource opens to the HTTP API | The weekly digest reads the posts without their fees, the moderators' script approves comments, the newsletter's scheduler sends an issue, its layout script reads the images it places, and the venue's screen reads the programme. The rest is closed. Cases `api/record-without-a-view-page`, `api/stale-write`, `api/queued-run`, `api/nested-records`, `api/action-bodies`. | [Serve an HTTP API](../../docs/ai-and-api/http-api.md) |
| A resource without pages, its representation, its whole input and no version check | The newsletter's provider reports how each issue reached its readers, on an editor's token. The weekly digest, the assistant and a sent issue's page read the deliveries. No desk works on them, so they have no page. A report checks itself, holds one delivery per issue of the request's title and fills the row. The provider sends every count afresh, so a report checks no version. Case `api/resource-without-pages`. | [Serve an HTTP API](../../docs/ai-and-api/http-api.md#serve-a-resource-without-pages) |

## A resource's pages

| Feature | Place and why | Docs |
|---|---|---|
| A View page with an infolist, under its own ability | Colleagues read a published post, organisers check a venue's logistics, and support looks a subscriber up. Case `resources/record-view`. | [Add a View page](../../docs/resources/listing-records.md) |
| A View page that shows the form, read-only | A colleague's profile is their form. | [Add a View page](../../docs/resources/listing-records.md) |
| A simple resource, whose list creates, edits and views in its modal | A section or a tag is a few fields. Categories and Tags. `simple-resources.spec.ts`. | [Manage records in modals](../../docs/resources/listing-records.md) |
| A form's own width | A tag is a name and a handle, so its modal stays small. Tags. | [Adjusting the form width](../../docs/resources/editing-records.md#adjusting-the-form-width) |
| A record's pages as tabs above it | A post, a colleague and a meetup each hold more than one page shows, and each role sees the pages it may open. Case `resources/record-pages`. | [Add pages under a record](../../docs/resources/record-pages.md) |
| The previous and next record of the list that a page was opened from | A moderator opens the first comment of the Pending tab, approves it with `A` and goes on with `J`, through the tab, the sort and the days of the queue. Case `pages/record-navigation`, `record-navigation.spec.ts`. | [Add a View page](../../docs/resources/listing-records.md) |
| A read-only record page | Posts → SEO preview: the editors check a post's search listing before it goes out. | [Add pages under a record](../../docs/resources/record-pages.md) |
| A record page that saves | Staff → Contact details: the editors keep a colleague's address current, apart from their role and password. The activity log keeps the save as the colleague's update. Case `resources/record-page-unique`. | [Add pages under a record](../../docs/resources/record-pages.md) |
| What a user may do, read from the panel's policies | Staff → Access: before changing a colleague's role, an admin sees every ability that the panel checks, by what it guards, and what the member gets of it from their persona's policies and their roles. The page's own policy keeps it for admins. Case `resources/access`. | [Authorize a resource](../../docs/users/authorization.md) |
| A relation manager on a page of its own | A moderator works through one post's thread on its own page, which they may only view. Post → Comments and Tags. | [Add pages under a record](../../docs/resources/record-pages.md) |
| A nested resource under its parent's URL | The community team plans a meetup's programme slot by slot on the meetup's page. Cases `nested/bulk-action`, `cell-write`, `other-parent` and `saved-views`, `agenda-reorder.spec.ts`. | [Nest a resource under its parent](../../docs/resources/managing-relationships.md) |
| A badge for one parent's records | Agenda counts the slots that no speaker has agreed to yet, live as a colleague confirms one. Case `resources/parent-badges`. | [Nest a resource under its parent](../../docs/resources/managing-relationships.md) |
| A create page that its URL fills | A link from elsewhere starts a post with its headline and tags, and Add comment starts with its post. | [Link to pages and actions](../../docs/resources/labels-and-urls.md) |
| Pages that a resource leaves out | Media creates nothing, since images arrive through the editor, and an image has no page of its own. | [Resource definition](../../docs/reference/resource-methods.md) |

## Form fields

| Feature | Place and why | Docs |
|---|---|---|
| Text with a length, focused first | A writer types the headline first. Post `title`. | [TextInput](../../docs/forms/text-input.md) |
| Email, unique | Staff, subscriber and settings addresses, and a comment's author. | [Validation rules](../../docs/forms/validation.md) |
| A password that shows on request, typed twice | Staff → Security. An invited colleague sets their own, so the create page has none. `passwords.spec.ts`. | [TextInput](../../docs/forms/text-input.md) |
| The current password before a sensitive change | The profile asks it once the email changes. Case `authentication/password-update`. | [Provide a profile and account page](../../docs/users/profile.md) |
| A secret that never returns to the browser | A meetup's RTMP key goes in and stays, and write events mask it. | [TextInput](../../docs/forms/text-input.md) |
| Website, city and postcode, as a phone's keyboard and AutoFill write them | A venue's address, which organisers paste on the night. | [TextInput](../../docs/forms/text-input.md) |
| A URL that starts with a given scheme, under a name of its own | A stream is an HTTPS link, "stream address" in its messages. Meetup `stream_url`. | [Validation rules](../../docs/forms/validation.md) |
| A value outside a closed list | A section's slug keeps clear of the website's own paths. | [Validation rules](../../docs/forms/validation.md) |
| Letters, digits and dashes | A hashtag holds no dash, and a GitHub name may. Tag `handle`, Speaker `github`. | [Validation rules](../../docs/forms/validation.md) |
| A read-only IP address | The website records it and moderators read it. Comment `ip_address`. | [Control who sees and changes a field](../../docs/users/authorization.md) |
| Numbers with bounds and a suffix | A reading time is between a minute and ten hours. | [TextInput](../../docs/forms/text-input.md) |
| Money as the reader's language writes it | A fee is typed "2.500.000" or "2,500,000" beside the đồng's sign, and the save posts a number. Post `fee`. `locale-formatting.spec.ts`. | [TextInput](../../docs/forms/text-input.md) |
| A multiple of a step, and a bound from another field | Tickets cost whole thousands, and the sponsors' seats fit in the room. Meetup `price`, `reserved_seats`. `meetup-seats.spec.ts`. | [Validation rules](../../docs/forms/validation.md) |
| A field locked once the record exists | An issue's number never changes. | [Control who sees and changes a field](../../docs/users/authorization.md) |
| A textarea that grows, counts its characters and is required at one stage | A post can't be ready without its teaser. Post `excerpt`. | [Textarea](../../docs/forms/text-input.md) |
| Several choices in an order, with a minimum and a maximum | A meetup runs in one to three languages, the first being the one it is held in. | [Select](../../docs/forms/select.md) |
| Grouped choices, some shown and not offered | Masterclasses are by invitation. Meetup `level`, under headings from the magazine's catalog. Case `pages/records-in-the-staff-members-language`. | [Select](../../docs/forms/select.md) |
| Choices from an enum, or yes and no | A post's stage, a colleague's role and a meetup's entry. | [Select](../../docs/forms/select.md) |
| A time zone, a country or a language, by its name in the reader's language | A colleague works in any zone, on Staff and Contact details. The meetups happen in three countries, and a newsletter goes out in two languages. Case `writes/standard-codes` and `standard-codes.spec.ts`. | [Select](../../docs/forms/select.md) |
| Short fields two to a row | A venue's name and capacity read in pairs, and a phone stacks them. A meetup's seats and price hold two short numbers to a row at every width. | [Lay out a form](../../docs/forms/layout.md) |
| Checkboxes with descriptions | Each audience of a meetup says whom it means, and a reader picks their editions. | [CheckboxList](../../docs/forms/checkbox-list.md) |
| Radio buttons with descriptions, options drawn as cards, and one choice shown and not offered | Who reads a post is three cards, whose icons are those of the list and the View page. An issue's status, where only the mailing picks Sent, is a plain row. | [Radio](../../docs/forms/radio.md#drawing-the-options-as-cards) |
| A checkbox that its ability locks | A contributor sees whether their post went out, and editors decide it. | [Checkbox](../../docs/forms/checkbox.md) |
| A switch that changes the form at once | An online meetup asks for its stream, and one in a room for its venue. | [Toggle](../../docs/forms/toggle.md) |
| A checkbox that must be ticked | A cover takes the rights to it, once there is one. Post `cover_licensed`. | [Checkbox](../../docs/forms/toggle.md) |
| Toggle buttons with colors and icons, in columns or joined in a row | A post's stage keeps one color and icon on the form, the list and the View page, two to a row in the aside. A meetup's kind is one row. `joined-controls.spec.ts`. | [ToggleButtons](../../docs/forms/checkbox-list.md) |
| Several toggle buttons as icons alone | A venue's Wi-Fi, step-free access, projector and parking, each named by its tooltip. | [ToggleButtons](../../docs/forms/checkbox-list.md) |
| Choices that follow another field | A subsection belongs to the chosen section. `dependent-options.spec.ts`. | [Make options follow other fields](../../docs/forms/conditional-fields.md) |
| A relationship select with more records on scroll | A title's sections and tags run past fifty, and a meetup's venue loads with the form. Case `protected-state/relationship-scope`. | [Relationship selects](../../docs/forms/relationship-select.md) |
| A relationship select narrowed, searched and drawn with portraits | Editors pick a reviewer among the verified staff, by name or email. Post `reviewer_id`. Case `writes/option-images`. | [Relationship selects](../../docs/forms/relationship-select.md) |
| A tree of choices without the record's own branch | A section never sits under itself. Category `parent_id`. | [Select parents and related records from a tree](../../docs/forms/relationship-select.md) |
| Creating and editing the related record from the select | A moderator books a venue while scheduling a meetup, and an editor types a tag that doesn't exist, on the post's own page or on the posts of its writer. An admin who hands a post over invites the next writer from Change author's modal. The community team alone sees the venue's door code. Cases `writes/option-forms`, `relation-managers/option-form`, `actions/modal-option-form`, `writes/tag-from-the-post-form`, `dialog-forms.spec.ts`. | [Relationship selects](../../docs/forms/relationship-select.md) |
| A related record chosen from its resource's table | A moderator moves a comment to the post that it belongs under, found by its stage or its writer as well as its title. Case `resources/select-table`. | [Relationship selects](../../docs/forms/relationship-select.md) |
| A related record of one of several models, its type first | Each week's issue opens with an article or with the next meetup, which its email shows under the editor's note. The editor weighs the week's articles in the posts' table, by section and date. Issue `lead`. Cases `writes/morph-to-select` and `resources/morph-type-table`, `morph-to-select.spec.ts`. | [MorphToSelect](../../docs/forms/relationship-select.md) |
| Several related records, synced with the save | A post's tags and a colleague's beats. | [Relationship selects](../../docs/forms/relationship-select.md) |
| A cap on the choices one save may send | A forged save with 100,000 tags gets a `422` before a key is read. | [Security boundaries and responsibilities](../../docs/production/security.md) |
| A date and time with a floor, and a date alone | No import is older than the magazine, and an expiry is a day. Post `published_at`, `expires_on`. `dates.spec.ts`. | [DateTimePicker and DatePicker](../../docs/forms/date-time-picker.md) |
| A default that asks the database | A title numbers its newsletter in a row, so an issue starts with the number after the last. Issue `number`. Case `writes/default-from-the-database`. | [Setting a default](../../docs/forms/fields.md#setting-a-default) |
| A time that must be to come, with a default | The newsletter goes out on Monday mornings. Issue `send_at`. | [DateTimePicker and DatePicker](../../docs/forms/date-time-picker.md) |
| A date that another bounds | Registration closes no later than the meetup starts. | [Validation rules](../../docs/forms/validation.md) |
| A range of times in a zone of its own, by the quarter hour | Meetups keep Hanoi time wherever the organiser is. Meetup "When". | [DateRangePicker](../../docs/forms/date-range-picker.md) |
| A range whose ends have labels of their own | The dashboard's days read "From" and "To", in the reader's language, rather than the filters' field names. | [DateRangePicker](../../docs/forms/date-range-picker.md) |
| A time on a five-minute mark | A slot of the printed programme. | [TimePicker](../../docs/forms/date-time-picker.md) |
| Hidden values that the server sets | A post is its creator's, and a reader whom the team adds is told from an import. | [Hidden](../../docs/forms/fields.md) |
| A private image upload with an aspect ratio and a smallest width | A licensed cover stays behind signed previews, and fills a 16:9 slot 640 pixels wide. Case `uploads/private-cover`. | [FileUpload](../../docs/forms/file-upload.md) |
| A public avatar with a circular cropper | The website shows the staff's portraits in circles. | [FileUpload](../../docs/forms/file-upload.md) |
| Several images in an order | The first photo of a venue leads its page, which has room for ten. | [FileUpload](../../docs/forms/file-upload.md) |
| PDFs under the names that they came with | The speakers' decks, which the website offers after the night. | [FileUpload](../../docs/forms/file-upload.md) |
| Files that open over the page | A colleague reads a speaker's deck on the meetup's page without a download, an organiser checks one while editing the night, and the events desk looks through a venue's photos in its list. The Media library plugin draws the meetup's own photos. Cases `uploads/file-viewer`, `uploads/slide-downloads`. | [File entry](../../docs/infolists/file-entry.md) |
| Files deleted with their record | A venue's photos, a meetup's slides and headshots and a post's cover go once the record's delete commits. A photo that another venue shares stays. The trash keeps a comment's screenshots until it is emptied, and a post's images stay in the Media library. | [FileUpload](../../docs/forms/file-upload.md) |
| A rich editor with private images, tables, grids and details | A review measures before it claims and sets pros beside cons. The title is the page's only `h1`. Post `content`. Case `writes/rich-content-sanitized`, `rich-editor.spec.ts`. | [RichEditor](../../docs/forms/rich-editor.md) |
| The alternative text of an image | A reader who can't see a review's chart hears what it shows, and an ornament stays silent. Post `content`. Case `writes/alternative-text`. | [RichEditor](../../docs/forms/rich-editor.md#describing-an-image) |
| Two people in one article | During review the writer and the editor write together, in a draft that reaches the post when one of them saves. Case `discussions/collaborative-draft-sync`, `collaborative-text.spec.ts`. | [Write rich text together](../../docs/panels/collaboration.md) |
| A custom block drawn by the server | A post invites its readers to a meetup. Its card shows the meetup as it stands, moved or called off, in the editor and on the View page. | [RichEditor](../../docs/forms/rich-editor.md) |
| Mentions in the text | A writer asks the colleague who reviews the post to read a passage. | [RichEditor](../../docs/forms/rich-editor.md) |
| Rich content rendered outside the panel | Preview sends the post as the website will show it to whoever was interviewed, for a day. | [RichEditor](../../docs/forms/rich-editor.md) |
| A short editor over JSON, with a link protocol | A meetup's public blurb links the chapter's calendar feed. | [RichEditor](../../docs/forms/rich-editor.md) |
| Merge tags that a mail fills for each reader | The newsletter's note greets each reader by their first name. Issue `intro`. | [RichEditor](../../docs/forms/rich-editor.md) |
| A Markdown editor with attachments | Readers comment in Markdown, with the screenshots of what they ran into. Comment `body`. `markdown-editor.spec.ts`. | [MarkdownEditor](../../docs/forms/rich-editor.md) |
| A color with swatches | A section's accent comes from the theme's palette. | [ColorPicker](../../docs/forms/color-picker.md) |
| An icon by its drawing | The website's section menu shows each section's icon, which leads its row in the list. | [IconPicker](../../docs/forms/icon-picker.md) |
| A phone number of a few countries, stored in E.164 | A venue's own number, in the countries where the magazine runs its meetups. Organisers call it from the venue's page, or paste it into a message. | [PhoneInput](../../docs/forms/phone-input.md) |
| Tags typed freely, with suggestions, or kept as one string | Organisers give a meetup's announcements up to six one-word hashtags, and keep its page's keywords. | [TagsInput](../../docs/forms/tags-input.md) |
| Keys and values that an ability shows | The door code, the Wi-Fi and who to call, for the community team. Venue `details`. | [KeyValue](../../docs/forms/key-value.md) |
| Keys and values in an order | The community team reads a venue's details in the order that it sets, the door code first, and moves a row by its handle. `venue-details.spec.ts`. | [KeyValue](../../docs/forms/key-value.md#pairs-in-order) |
| Code with its language | The publisher's JSON-LD, where a typo is an error on the field. Settings. | [CodeEditor](../../docs/forms/rich-editor.md) |
| A repeater that reorders, numbers, clones and folds its items | The speakers in the order they take the stage, with "Copy email" on each. A keynote speaker leaves an email, and a GitHub account is listed once. Case `writes/repeater-item-error`. | [Repeater](../../docs/forms/repeater.md) |
| An upload inside an item | Each guest speaker's headshot, and the sponsor's logo of an issue. | [Repeater](../../docs/forms/repeater.md) |
| A repeater that opens with one item | The Add speakers modal is ready for the first. | [Repeater](../../docs/forms/repeater.md) |
| A value that a repeater's items add up to | A meetup ends when its agenda does. An editor who plans slots past the end sees the end move, and may still change it. Case `writes/agenda-end`. | [Conditional fields](../../docs/forms/conditional-fields.md#adding-up-a-repeater) |
| Items that a hook sets | Two slots can't share the stage. When an editor makes a slot longer, the ones after it start later, before the meetup's end moves. Case `writes/agenda-order`. | [Conditional fields](../../docs/forms/conditional-fields.md#filling-the-items-of-a-repeater) |
| A repeater over a has-many, drawn as a table | The agenda reads as a running order in the meetup's form, which an editor rearranges without a mouse. Case `writes/related-items`, `agenda-reorder.spec.ts`. | [Repeater](../../docs/forms/repeater.md) |
| A builder of blocks, each with its icon, its limit and its confirmation | A newsletter is built from heading, story and sponsor blocks, with one sponsor at most. Issue `sections`. | [Builder](../../docs/forms/repeater.md) |
| A relationship select inside a block | A story is usually one of the magazine's own posts. Case `writes/issue-sections`. | [Builder](../../docs/forms/repeater.md) |
| Entries among the fields | A post's created date and word count, and on the profile when the email was verified. | [Entry basics](../../docs/infolists/entries.md) |

## Field behaviour and layouts

| Feature | Place and why | Docs |
|---|---|---|
| The server's errors under each field, the required mark and a busy submit button | An empty title gets the panel's own error in the magazine's words, never the browser's bubble. Every form. A meetup's level needs no required mark, since its column can't be empty. Cases `writes/validation`, `writes/part-of-a-form` and `writes/empty-choice`, `validation-ux.spec.ts`. | [Validate input](../../docs/forms/validation.md) |
| Validation as the editor leaves a field | A taken slug or a colleague's address shows its error through one request that writes nothing. Cases `precognition/validate-only` and, for each kind of route, `precognition/every-route`. | [Validate input](../../docs/forms/validation.md) |
| A hint with Markdown, an icon and a tooltip on a disabled field | Only the posts import sets the original's URL, and a writer reads why the field is locked, in their language. Post `canonical_url`. | [Field basics](../../docs/forms/fields.md) |
| A condition in an item that reads the form around it | A social evening has guests and no keynote, so the meetup's kind hides the toggle of each speaker. Case `writes/item-reads-its-form`. | [Reading the form around an item](../../docs/forms/conditional-fields.md#reading-the-form-around-an-item) |
| Fields that conditions show | A draft has no publication date, and a reviewer is chosen once a post is in review. Case `protected-state/hidden-by-expression`, `reactivity.spec.ts`. | [Show, hide and disable fields](../../docs/forms/conditional-fields.md) |
| Fields that conditions hide, require and forbid | An online meetup has no venue, and only a paid entry has a price. | [Show, hide and disable fields](../../docs/forms/conditional-fields.md) |
| A comparison between two fields | "Sponsors hold every seat" warns the organiser at once. `meetup-seats.spec.ts`. | [Show, hide and disable fields](../../docs/forms/conditional-fields.md) |
| A field that an ability hides or locks | Only an admin reads or sets the fee, and an editor files and publishes a contributor's post. Case `protected-state/forged-values`. | [Control who sees and changes a field](../../docs/users/authorization.md) |
| A change that fills other fields on the server | A meetup fills its venue's room, and the organiser can still lower the capacity. Meetup `venue_id`. `live-forms.spec.ts`. | [React to input on the server](../../docs/forms/conditional-fields.md) |
| The same in an action's modal | A touring speaker gives one talk in every city, so their name fills its topic and length in Add speakers. Case `actions/modal-form-state`. | [React to input on the server](../../docs/forms/conditional-fields.md) |
| The same inside a builder's block | A story starts from the post that it picks: its title, excerpt and address on the website. Case `writes/issue-sections`. | [React to input on the server](../../docs/forms/conditional-fields.md) |
| A unique rule over some rows, with words of its own | Two subsections may both be called Releases. Category `name`. | [Validation rules](../../docs/forms/validation.md) |
| A unique rule for a page whose form has no table | Contact details, Register publication and the portal's sign-up. Case `tenancy/register-a-title`. | [Validation rules](../../docs/forms/validation.md) |
| A value derived from another | A section's slug follows its Vietnamese name, a tag's handle its name, and search engines get the headline until someone writes a title for them. | [Transform values on the way in and out](../../docs/forms/conditional-fields.md) |
| Text trimmed, and an address lowercased before it is stored | A pasted headline loses its stray spaces, and a reader subscribes once in any case. | [Transform values on the way in and out](../../docs/forms/conditional-fields.md) |
| A section with an icon and an action in its header | An editor publishes from the aside where the post's state shows. | [Section, Fieldset and Group](../../docs/forms/sections.md) |
| Content beside an aside, once there is room | A writer writes in a column of a readable measure, with when and where the post runs in view. `responsive-grid.spec.ts`. | [Grid, Flex and container sizes](../../docs/forms/layout.md) |
| A table of contents | An article's and a meetup's forms are long, and their sections are a click away. | [Compose sections, columns and tabs](../../docs/forms/layout.md) |
| Sections beside their headings, folded, or compact | The settings and the profile read down their headings, with a switch as a row of its card, and writers seldom open "Search engines". `form-layout.spec.ts`. | [Section, Fieldset and Group](../../docs/forms/sections.md) |
| One section that saves on its own | A changed password saves while the profile's other changes wait. Staff → Security. | [Section, Fieldset and Group](../../docs/forms/sections.md) |
| A button that saves the form with a field set | A writer finishes a draft and hands it to the editors in one click. Post `stage`, on the create page. Case `writes/save-button`. | [Drafts and publishing](../../docs/resources/drafts-and-publishing.md) |
| Two columns by the container's width | A writer sets the stage beside the tags, and a phone stacks them. | [Grid, Flex and container sizes](../../docs/forms/layout.md) |
| Tabs down the side, with a count and their errors | A person's settings read as a list: Profile, Security, Beats. A failed save says "Profile, 1 error". `tabs-and-wizard.spec.ts`. | [Tabs](../../docs/forms/sections.md) |
| A wizard that validates each step, and opens whole once the record exists | A newsletter comes together as Compose, Sections and Schedule. | [Wizard](../../docs/forms/sections.md) |
| A list of plain text | The checks before an issue goes out, which can't be taken back. | [Content components](../../docs/forms/layout.md) |
| A callout with a status, and an action under it | The issue's send time is Hanoi's. The sign-up says that an editor adds the writer to a title. An organiser tests the stream from the notice that the meetup is recorded. | [Content components](../../docs/forms/layout.md) |
| A fieldset, and two fields fused into one | A venue's address as an envelope reads it, under its heading, with its postcode and city on one line. `joined-controls.spec.ts`. | [FusedGroup](../../docs/forms/layout.md) |
| A layout that an ability hides | Only an admin hands out an API token, so nobody else receives the section. | [Control who sees and changes a field](../../docs/users/authorization.md) |

## Columns

| Feature | Place and why | Docs |
|---|---|---|
| A column that needs a wide list | The queue's groups name the day, so Received gives its room to the comment until the list is wide. | [Column basics](../../docs/tables/columns.md) |
| Sortable, searchable and optional columns | Every list, where each editor keeps the columns that they read. `column-details.spec.ts`. | [Column basics](../../docs/tables/columns.md) |
| A headline with its teaser, its weight and a pin | An editor tells a post pinned to the home page at a glance. Post `title`. | [TextColumn](../../docs/tables/text-column.md) |
| Badges with labels, colors and icons | Post `stage` and Subscriber `status` read as the newsroom names them, and each stage has its icon. A meetup's kind, and the stage of a writer's own posts, show the color alone. | [TextColumn](../../docs/tables/text-column.md) |
| A related record's value, read alone | A venue's name on the meetups, and an author's in the posts' file, without their whole row, and the list in its order. Case `lists/related-sort`. | [Relationship and aggregate columns](../../docs/tables/relationship-columns.md) |
| Counts of related records, without the trash | A post counts the comments that the website shows. Case `resources/related-trash`. | [Relationship and aggregate columns](../../docs/tables/relationship-columns.md) |
| Whether a record has any related ones | Organisers spot the meetups that still lack a programme. | [Relationship and aggregate columns](../../docs/tables/relationship-columns.md) |
| Sums and averages of related records, sorted by, with tips | An admin puts the writers whom the magazine paid most on top, and reads a writer's average reading time. Case `lists/related-totals`. | [Relationship and aggregate columns](../../docs/tables/relationship-columns.md) |
| Money, with a default | A staff writer's post carries no fee and reads ₫0. Post `fee`, for the admins. | [TextColumn formatting](../../docs/tables/text-column.md) |
| A number divided before it shows | Media weighs each photo in kilobytes, as the web does. | [TextColumn formatting](../../docs/tables/text-column.md#divide_by) |
| Dates, times and the time since, with the other on hover | When a post went out, and how long a comment has waited. `dates.spec.ts`. | [TextColumn formatting](../../docs/tables/text-column.md) |
| A time of day in the reader's clock | Programme slots start at a local time such as 18:30 in Vietnamese or 6:30 PM in English. Case `walks/agenda-items`. | [TextColumn formatting](../../docs/tables/text-column.md#time) |
| A column's own time zone | An issue's send time reads in the newsletter's zone, as the form sets it. | [TextColumn formatting](../../docs/tables/text-column.md) |
| A color, an icon and a tip from the record | A cancelled meetup's start reads in danger with the reason, and a meetup without a limit says so under its seats. | [Column basics](../../docs/tables/columns.md) |
| A code by its name in the reader's language | A venue's country and a subscriber's language on their pages, and the meetups' languages in their list. Cases `writes/standard-codes` and `standard-codes.spec.ts`. | [TextColumn formatting](../../docs/tables/text-column.md#country_name) |
| A bar toward the record's own maximum | How much of a room the sponsors hold, amber from half of it and red once it's full, and how many of its readers a sent issue has reached. Case `lists/progress`. | [ProgressColumn](../../docs/tables/icon-column.md) |
| Related records over time, a line per row | An editor sees which sections still publish. Case `lists/sparkline`. | [SparklineColumn](../../docs/tables/sparkline-column.md) |
| Lists, limited, bulleted or split from one string | A meetup's languages, hashtags and keywords. | [TextColumn formatting](../../docs/tables/text-column.md) |
| Markdown clamped to two lines, in the row's spare width | A moderator reads the opening lines of a comment. | [TextColumn formatting](../../docs/tables/text-column.md) |
| Fonts, sizes, limits and placeholders | A post's slug in small monospace, and an issue's subject cut short. | [TextColumn formatting](../../docs/tables/text-column.md) |
| A person beside their initials | The desk sees at a glance who wrote what, in the list, on a phone's card and on the View page. Post `user`. Cases `resources/posts-as-*`. | [TextColumn](../../docs/tables/text-column.md#showing-a-persons-avatar) |
| A select's value beside its color | The editors tell the sections apart by the colors of the chart above the list, on a phone's card too. Post `category_id`. Case `lists/section-colors`. | [Editable columns](../../docs/tables/editable-columns.md#showing-a-color-beside-the-value) |
| A value to copy, with its prefix | Editors paste a hashtag into their social posts. Tag `handle`. | [TextColumn](../../docs/tables/text-column.md) |
| A peek at a cell's related record | A moderator reads a post's teaser and stage beside the comment on it, and an editor its writer too. A contributor, who opens no post, gets no card. Case `resources/peek`. | [Peek at a related record](../../docs/tables/relationship-columns.md#peeking-at-the-related-record) |
| A cell that links to its related record | An editor goes from a post, or from a colleague's reviews, to its writer's staff page. A moderator, who has no staff list, reads the name alone. Case `lists/url-to-related`. | [Column basics](../../docs/tables/columns.md) |
| A cell that links elsewhere | A streamed meetup's camera opens its stream in another tab. | [IconColumn](../../docs/tables/icon-column.md) |
| Icon columns from a boolean, an enum and a list | Whether a post is out, a meetup's kind, and whom it is for. | [IconColumn](../../docs/tables/icon-column.md) |
| Image columns: a private cover, a round portrait and a stack | A licensed cover shows only to whoever may view the post. | [ImageColumn](../../docs/tables/icon-column.md) |
| A color column | The section's accent, which designers copy. | [ColorColumn](../../docs/tables/icon-column.md) |
| A select in the cell, refused over a newer save | A moderator moves a comment between pending, approved and spam in its row, but not one in the trash. Cases `editable-columns/cell-write`, `editable-columns/cell-refused` and `lists/cell-write-row`, `cell-write-row.spec.ts`. | [SelectColumn](../../docs/tables/editable-columns.md) |
| A relationship select in the cell, searched on the server | The desk files a post under a section from the list. Cases `editable-columns/category` and `lists/select-column-relationship`. | [SelectColumn](../../docs/tables/editable-columns.md) |
| A toggle, a checkbox and a number in the cell | The front page's pins, a post's comments closed when it draws abuse, and a corrected reading time. | [Edit records in the table](../../docs/tables/editable-columns.md) |
| A toggle under a parent record | The editors confirm a slot as each speaker agrees. Case `nested/cell-write`. | [ToggleColumn](../../docs/tables/editable-columns.md) |
| Columns under one heading | Posts → Publishing: published, its date and its last day. | [Lay out a table on every screen](../../docs/tables/layout.md) |
| Rows as cards on a grid, with a folded panel | An organiser picks a venue by its photos and opens its map when needed. `list-layout.spec.ts`. | [Lay out a table on every screen](../../docs/tables/layout.md) |

## Filters

| Feature | Place and why | Docs |
|---|---|---|
| A yes or no filter, over a column or under a name of its own | Posts by whether they are out, the staff who never confirmed their address, and the readers who confirmed theirs. Case `lists/filters`. | [TernaryFilter](../../docs/tables/filters.md) |
| Several choices, with a count in the trigger | An editor follows the pitches and drafts that are ready together. Post `stage`. | [SelectFilter](../../docs/tables/filters.md) |
| A related record, or none | Posts by section, "Uncategorized" among them. | [SelectFilter](../../docs/tables/filters.md) |
| Related records narrowed, and searched on the server past fifty | Only writers sign posts, so the author filter leaves the rest of the staff out and marks the freelancers. | [SelectFilter](../../docs/tables/filters.md) |
| Choices that a search on the server finds, kept by a query of the list's own | An editor plans a call across the newsroom by the zones that colleagues read the panel in. The newsroom's own zone covers those who set none. Case `lists/query-select-filter`. | [SelectFilter](../../docs/tables/filters.md#selectfilterquery) |
| A choice that applies at first | The readers' list opens on the subscribed ones. | [SelectFilter](../../docs/tables/filters.md) |
| Dates, by a range that moves with today, or to the minute | The audience desk keeps last month's sign-ups as a saved view that needs no change next month, a moderator narrows a burst of spam, and the review desk finds the posts that have waited for a week. Cases `lists/date-filter` and `lists/date-ranges`. | [DateFilter](../../docs/tables/filters.md) |
| A condition of the list's own | A writer's own posts, and the ones that readers answered, which no column holds. Case `lists/query-filters`. | [QueryFilter](../../docs/tables/filters.md) |
| A filter on at first, by a condition | Organisers plan ahead, so the meetups open on the upcoming ones. | [QueryFilter](../../docs/tables/filters.md) |
| A filter with a form and chips of its own | Editors fill a newsletter's slot with a quick read or a weekend long read. Posts "Reading time". | [Filter basics](../../docs/tables/filters.md) |
| A filter whose form holds a plugin's fields, over the numbers of a related record | An organiser looks for what else is on around a place before booking it: from a pin on the map, or from a venue's "Meetups nearby", which opens the list within 50 km of it. Case `lists/near-filter`. | [Filter basics](../../docs/tables/filters.md) |
| A filter whose form searches for a related record, beside a number | The review desk finds what has waited a week for one reviewer, to remind them or to hand it over. Moderators, who have no staff list, see the number alone. Posts "Waiting for review". Cases `lists/filter-form-options` and `api/a-filter-field-that-its-reader-doesnt-see`. | [Filter basics](../../docs/tables/filters.md) |
| Filters in a wide modal, on grids of their own | The editors combine ten filters, and the chart and the first rows stay above the fold. | [Lay out filters](../../docs/tables/filters.md) |
| Filters beside the search | An editor switches between stages, and a writer to their own posts, many times a day. Case `resources/posts-as-admin`. | [Lay out filters](../../docs/tables/filters.md) |
| Filters in a dropdown | An admin rarely looks for the staff who haven't verified their address. | [Lay out filters](../../docs/tables/filters.md) |
| Filters that fold beside the list, some on request, applied together | A segment takes several rules, and a list of a million readers runs once for them all. | [Lay out filters](../../docs/tables/filters.md) |
| A query builder | The audience desk builds its sponsors' segments from rules on the address, names, status and dates. Case `lists/query-builder`. | [QueryBuilder](../../docs/tables/filters.md) |
| The trash | Editors look for what a moderator deleted. Case `resources/soft-deletes`. | [TrashedFilter](../../docs/resources/deleting-records.md) |
| Every layout inside the Filters button on a narrow list | The moderators work the queue from their phones. | [Lay out filters](../../docs/tables/filters.md) |
| The query that applied, sent back to the controls | A hand-edited link shows the list that it got, not the one it asked for. Case `lists/sort-and-pages`. | [Filter basics](../../docs/tables/filters.md) |

## Tabs, sorting and grouping

| Feature | Place and why | Docs |
|---|---|---|
| Tabs with icons and counts | The comments' moderation queue, and the posts that nobody took on or that the site will publish by itself. Cases `lists/tab-counts` and `lists/tab-query`. | [Add tabs to a list](../../docs/tables/tabs-and-saved-views.md) |
| Default sorts, on one column or two | The newest comments first, and the posts by stage and then date, as the newsroom works. Case `lists/sort-and-pages`. | [Sort a table](../../docs/tables/searching.md) |
| A sort that no column holds | The meetups by their next occurrence, then the cancelled ones, then the past. | [Sort a table](../../docs/tables/searching.md) |
| Missing values last, or first, and text in either case | A draft without a date comes after the published posts both ways, and unscheduled issues lead. | [Sort a table](../../docs/tables/searching.md) |
| Rows put in order by hand | The editors arrange the topics that the meetups offer. Case `lists/reorderings`. | [Let users reorder records](../../docs/tables/reordering.md) |
| Rows put in order by hand, in a tree | The sections stand in the website's menu, each under its parent, as the editors drag them, two levels deep. The community team arranges the menu too, and leaves each section under its parent. The Anvil's Repairs belongs under a section of The Forge, which its list says without its name. Cases `lists/tree`, `tree-moves`, `tree-moves-with-versions`, `tree-moves-without-update` and `tree-hidden-parent`, `categories-reorder.spec.ts`. | [Tree](../../docs/tables/tree.md) |
| A board of the records by an enum, with a rule on each move | The desk moves the posts from Pitch to Ready at its planning meeting, along the cards with the arrows. A ready post needs its excerpt, and a writer hands their own draft to review. Cases `lists/board` and `lists/board-pages`, `posts-board.spec.ts`. | [Board](../../docs/tables/board.md) |
| A calendar of the records, by month, week, day and agenda | Organisers plan around the week's other meetups, drag one to another evening or make it longer. Registration closes as long before the start as it did. The meetups take the logo's chlorine, since the panel's ink would draw them gray. Writers read the same calendar in the portal and move nothing. Case `lists/calendar`, `meetups-calendar.spec.ts`. | [Calendar](../../docs/tables/calendar.md) |
| Groups by a column, a relation or a day | The weekly plan by stage, the front pages by section, which start folded, and the comments a day at a time. A contributor, whose list shows no section, can't group by it. Cases `lists/group`, `resources/posts-as-contributor`. | [Group rows](../../docs/tables/grouping.md) |
| Totals for a page, group and list | Admins budget filtered posts by fee. Other readers receive no total. Cases `lists/summaries` and `summaries-of-each-client`. | [Summarize columns](../../docs/tables/grouping.md) |
| Daily summaries under rows and cards | The queue counts all matching comments for each day in the moderator's time zone, beyond the loaded rows too. On phones the counts follow the cards. Case `lists/day-summaries`. | [Summarize columns](../../docs/tables/grouping.md) |
| Table widget summaries | The Pending comments footer counts the entire queue so moderators can judge the backlog from the dashboard. Case `widgets/table-summaries`. | [Summarize columns](../../docs/tables/grouping.md) |
| Counts by icon | The Where column counts streamed and in-person-only meetups beside their icons. Case `lists/icon-counts`. | [Summarize columns](../../docs/tables/grouping.md) |
| A summary of the column's own, over a typed aggregate | The newsletter desk reads in how many languages its subscribers read before it decides on an edition of each. Case `lists/custom-summaries`. | [Summarize columns](../../docs/tables/summaries.md#writing-your-own-summary) |

## Search

| Feature | Place and why | Docs |
|---|---|---|
| A search through columns that the list doesn't show, or a relation's | A post by its ID, its address, the words of its text or the subject of a newsletter issue that led with it, and a meetup by its venue's city or a talk on its agenda. Cases `lists/search`, `lists/related-search` and `lists/related-search-polymorphic`. | [Search a table](../../docs/tables/searching.md#search-a-related-records-column) |
| A computed column, sorted and searched through others | A reader's name sorts on what every reader fills in. | [Search a table](../../docs/tables/searching.md) |
| A search box of its own on a column | Support looks a reader up by the address that a bounce names, or by a name. | [Search a table](../../docs/tables/searching.md) |
| A phrase searched whole | Moderators paste in a spam phrase word for word. | [Search a table](../../docs/tables/searching.md) |
| Case and accents folded | "pho" finds "Phở", and "huong tran" finds Trần Hương. SQLite folds ASCII case alone in Rust. | [Search a table](../../docs/tables/searching.md) |
| A full-text search, the most relevant first | An article among years of posts by its words, "releases" finding "Release notes". | [Keep large tables fast](../../docs/production/performance.md#large-tables) |
| A trigram search | Support finds a reader among a million by part of an address. | [Keep large tables fast](../../docs/production/performance.md#large-tables) |
| A search and a sort that keep case and accents | Two old links that differ by case stay two. The Redirects plugin. | [Search a table](../../docs/tables/searching.md) |

## Pagination and counts

| Feature | Place and why | Docs |
|---|---|---|
| Numbered pages | An editor sees how many posts a search finds, and the next page opens at its first post without counting again. Cases `lists/per-page` and `lists/reused-total`. | [Paginate and count](../../docs/tables/searching.md) |
| Page sizes of the list's own | The audience's lists run long: 25, 50 or 100 readers a page. | [Paginate and count](../../docs/tables/searching.md) |
| A count that stops at a limit | The team searches a million readers rather than reading them through. | [Keep large tables fast](../../docs/production/performance.md#large-tables) |
| Links to the first and last pages | Support jumps to the first readers who signed up. | [Paginate and count](../../docs/tables/searching.md) |
| Infinite scrolling, grouped by day | Moderators read the queue top-down, on a phone too. Case `lists/scroll`. | [Paginate and count](../../docs/tables/searching.md) |
| Pages by cursor, and pages without a count | A reviewer's queue, which they sort by author, and a writer's posts, whose tabs already count them. Case `lists/cursor`. | [Paginate and count](../../docs/tables/searching.md) |
| A list that loads after its page | The audience desk sees the header, widgets and filters at once, and its readers right after. `first-paint.spec.ts`. | [Keep large tables fast](../../docs/production/performance.md#large-tables) |
| A list that the browser holds whole | A handful of sections and a few dozen venues sort and search with no request. The browser also adds up the seats of the venues that a search finds, as the server does for an AI client. Cases `lists/client-side-search` and `lists/client-side-summaries`, `client-side-summaries.spec.ts`. | [Search and sort loaded records in the browser](../../docs/tables/custom-data.md) |

## Rows, selection and the list's look

| Feature | Place and why | Docs |
| Rows that link from their title and open at a press | An editor with a screen reader goes through the posts by their headlines. Every linked list. `list-visits.spec.ts`. | [Choosing what a click does](../../docs/tables/layout.md#choosing-what-a-click-does) |
| A click that selects, and a row that expands | Moderators work in the queue, so a click ticks a comment and a row opens to the whole of it. Case `lists/expansion`. | [Expanding a row](../../docs/tables/layout.md#expanding-a-row) |
| Actions before the columns | Approve and Mark as spam lead each row of the queue. | [Placing the row's actions](../../docs/tables/layout.md#placing-the-rows-actions) |
| A row tinted by its record | A moderator tells spam at a glance. | [Coloring a row](../../docs/tables/layout.md#coloring-a-row) |
| Stripes | The readers' long list. | [Styling the rows](../../docs/tables/layout.md#styling-the-rows) |
| A list that an ability makes read-only, on the server too | The board reads the posts, and nothing there writes for them. | [Making a table read-only](../../docs/tables/layout.md#making-a-table-read-only) |
| A create page without "Create another" | Issues take their numbers one at a time. | [Creating records](../../docs/resources/creating-records.md) |
| Rows worked from the keyboard | Moderators go through the queue with the arrows, select with `x` and approve with `A`. `keyboard.spec.ts`. | [Keyboard shortcuts](../../docs/panels/command-palette.md#keyboard-shortcuts) |
| The selection: a cap, a shift-click, and "Select all" but some | A moderator sweeps a run of spam, and support unsubscribes every bounced reader but two. `subscribers-selection.spec.ts`. | [Limiting the selection](../../docs/actions/bulk-actions.md#limiting-the-selection) |
| Rows that select with no bulk action of their own | "Copy category to selected" works on posts that no bulk action takes. Case `lists/copy-category`. | [Selecting a record](../../docs/tables/layout.md#selecting-a-record) |
| An empty list's words and action | What a cleared queue says, and an offer to pull the partners' feed into an empty list of posts. `list-states.spec.ts`. | [Wording an empty table](../../docs/tables/layout.md#wording-an-empty-table) |
| Lists, badges and widgets live over Reverb | Editors and moderators work the same lists at once. Every badge of the sidebar reloads on the title's navigation channel. Cases `realtime/record-channel-allowed`, `record-channel-refused` and `navigation-channel`, `realtime.spec.ts`. | [Updating lists](../../docs/panels/realtime.md#live-data) |
| Presence and a form that merges a colleague's save | Two editors polish one story. Each sees where the other works, and the fee tells no one. `presence.spec.ts`, `live-forms.spec.ts`. | [Seeing who else is here](../../docs/panels/realtime.md#presence) |
| A list that follows an event of the website's | A reader's comment reaches the queue as the website saves it. Case `realtime/website-comments-channel`. | [Following changes outside the panel](../../docs/panels/realtime.md#following-changes-outside-the-panel) |
| A list that reloads by itself as its records change | The desk watches a send reach its readers, whole percent by whole percent. | [Refreshing without asking](../../docs/panels/realtime.md#refreshing-without-asking) |
| Polling without Reverb, which the reader pauses | Comments arrive while moderators work, and one who reads a long thread pauses them. | [Asking at intervals](../../docs/panels/realtime.md#polling) |
| A reader's own columns and density | The posts and the meetups open on the columns that fit a laptop. The ID, the slug, the fee, the cover and the rest wait under Display. Editors pin the title of the widest list. `posts-table.spec.ts`, `table-defaults.spec.ts`. | [Letting users arrange the columns](../../docs/tables/layout.md#column-manager) |
| A list's own density | Moderators read two lines of each comment, so the queue opens with room to spare. | [Styling the rows](../../docs/tables/layout.md#styling-the-rows) |
| Each column's place on a phone's card | Six or seven records to a screen, each by what tells it apart. Posts, Comments, Issues and Meetups. `reflow.spec.ts`. | [Laying out a card](../../docs/tables/layout.md#laying-out-a-card) |
| An image at the start of a phone's card | Each member's card leads with their portrait, where the list's places put it by default. | [Laying out a card](../../docs/tables/layout.md#laying-out-a-card) |

## Lenses, kept queries and saved views

| Feature | Place and why | Docs |
|---|---|---|
| A lens: another list of a resource, with its own columns, query and order | Staff → Top writers: the editors thank the quarter's busiest writers, and the admins see their fees. Case `lists/lens`, `lenses.spec.ts`. | [Offer another view of a resource](../../docs/resources/lenses.md) |
| A list's query kept for its user, until they log out | The posts' sidebar item returns to the last search. The next editor on a shared computer sees none of it. `list-visits.spec.ts`. | [Tables, queries and filters](../../docs/tables/index.md) |
| A list whose query is never kept | Staff search the readers by email address, which the browser forgets. | [Tables, queries and filters](../../docs/tables/index.md) |
| Saved views: a query and a layout under a name, one of them the default | A moderator lands on "My spam sweep", and the desk plans the week from "This week's tutorials". `saved-views.spec.ts`. | [Save and share views](../../docs/tables/tabs-and-saved-views.md) |
| Saved views in the command palette | A moderator reaches their spam sweep from any page, and an author the tutorials that the editors share. Case `lists/saved-views-in-the-palette`. | [Configure the command palette](../../docs/panels/command-palette.md) |
| Views shared with the team | Editors set the newsroom's lists, which others apply and copy but never change. Case `lists/saved-view-of-another-owner`. | [Save and share views](../../docs/tables/tabs-and-saved-views.md) |
| Views kept per title, and across a parent's records | A view of one title's sections means nothing in the other's, and an agenda's view serves any meetup. Case `nested/saved-views`. | [Save and share views](../../docs/tables/tabs-and-saved-views.md) |
| A list without saved views | No view should keep a search by a reader's address. | [Save and share views](../../docs/tables/tabs-and-saved-views.md) |

## Exports and imports

A queued export checks access, membership and policy again before it writes the record keys to the files disk. Each job checks access again for its range. If the export fails, the user who asked for it gets a notification.

| Feature | Place and why | Docs |
|---|---|---|
| A CSV file of the list as it stands, streamed | Editors plan the week in a spreadsheet and send the syndication partners theirs. `import-export.spec.ts`. | [Export records](../../docs/resources/exporting.md) |
| Columns that the list doesn't show | Partners need each post's original address and its tags. | [Export records](../../docs/resources/exporting.md) |
| The user's choice of columns and format | Each partner wants a different sheet of the same list. | [Export records](../../docs/resources/exporting.md) |
| An export of a parent's records | The venue prints the evening's programme. | [Export records](../../docs/resources/exporting.md) |
| An export of the selection | A sponsor gets the readers who opted into its edition. | [Export records](../../docs/resources/exporting.md) |
| Abilities of their own for exports and imports, an import's asked before its file arrives | The mailing list leaves the panel through the community team alone, and a viewer sends no feed. Cases `exports/forbidden` and `imports/refused`. | [Authorize a resource](../../docs/users/authorization.md) |
| A workbook, and any long export, on the queue | The mailing service takes a workbook, and a partner's archive audit is too long for a request. Case `exports/queued`. | [Export records](../../docs/resources/exporting.md) |
| Options that an export's dialog asks for | A sponsor's report shows who reads the edition without their addresses. The mailing service takes the whole addresses. Case `exports/options`, `import-export.spec.ts`. | [Export records](../../docs/resources/exporting.md) |
| An import that updates what it finds | Partners' feeds are syndicated, so importing one again updates its articles, and a reader on the list is updated by their address. Case `imports/import`. | [Import records](../../docs/resources/exporting.md) |
| Values that a partner writes its own way | Licences end day first, and a section that the magazine lacks files under News. | [Import records](../../docs/resources/exporting.md) |
| Any separator and encoding, or a workbook's first sheet, with headers guessed and blanks ignored | The meetups' organisers keep their sheets in Excel and send what it saves. | [Import records](../../docs/resources/exporting.md) |
| Caps on a file's bytes, rows, columns and cells | A partner's broken export can't take a worker's memory. | [Import records](../../docs/resources/exporting.md) |
| An import that resumes where its worker stopped, and that its user follows, cancels and tries again | A sheet of thousands never adds a reader twice. A moderator who was moved off the desk while it ran finishes it once they are back. Case `imports/retry`. | [Import records](../../docs/resources/exporting.md) |
| Options that an import's dialog asks for | The organiser of a meetup asks its readers to confirm. A partner whose readers confirmed already skips that. Case `imports/options`, `import-export.spec.ts`. | [Import records](../../docs/resources/exporting.md) |
| An example file | A partner starts from a sheet whose columns the import reads. Case `imports/example`. | [Import records](../../docs/resources/exporting.md) |

## Indexes

The Rust and Go Forges declare these indexes in `database/migrations`, and the PHP Forge declares its own there. Names follow `{table}_{columns}_index`. MySQL and MariaDB index a foreign key with its constraint, and the migrations add those indexes for PostgreSQL and SQLite. Engines order nulls differently, so each has indexes for its list order. Run `halogen:doctor` to find a missing index on a large list.

| Index | What reads it |
|---|---|
| `posts`: `publication_id, published, stage, published_at, id` and `publication_id, stage, published_at, id, published` | The order that the posts list opens in, of the published posts and of every post, with no sort |
| `posts`: `publication_id` followed by `id`, `created_at`, `title`, `published_at` and `updated_at` | A title's posts in each order that the list sorts them, and those that came out in the chart's weeks and the fees' month |
| `posts`: `user_id, published`, `reviewer_id`, `category_id`, `subcategory_id`, `cover`, `slug` | A writer's drafts, a reviewer's queue, the list's filters and the slug's check |
| `categories`: `publication_id, position`, `publication_id, name`, `parent_id`, and the unique `publication_id, slug` | The website's menu, the sort by name, a section's subsections and a section's address |
| `post_tags`: the unique `publication_id, name` and `publication_id, handle`, `post_tag`: `tag_id`, `category_user`: `user_id` | A title's own tags, a tag's posts and a colleague's beats |
| `issues`: `publication_id` followed by `send_at` and `sent_at`, the unique `publication_id, number`, and `lead_type, lead_id` | The newsletter's calendar, its numbers, and the issues that a post or a meetup leads |
| `subscribers`: `publication_id` followed by `status, created_at`, `created_at`, `last_name`, `confirmed_at` and the name's order (`first_name, email, id`, or `first_name, id` in Go), and the unique `publication_id, email` | The audience desk's filters and sorts, the readers who joined each day, and one subscription for each reader of a title |
| `comments`: `post_id`, `created_at`, `deleted_at`, and `status, created_at, id` with each comment's post | A post's count, the trash, and the queue's tabs and their counts, which read no comment itself |
| `meetups`: `venue_id`, `title`, `starts_at`, `agenda_items`: `meetup_id, position`, `venues`: `name`, `city`, `capacity` | The events desk's lists, and a programme in its order |
| `users`: `name`, `email_verified_at`, `notifications`: `user_id, created_at, id` and `user_id, read_at` | The staff list, and the bell's pages and count |
| The activity log: `panel, resource, record_key, created_at`, `user_id, created_at` and `batch` | A record's timeline, a colleague's trail and a bulk run's entries |
| `redirects`: `to_path`, `post_id`, `created_at` | The address that a link leads to, a post's old links, and the Redirects list |
| The full-text index of the posts' title, slug, excerpt and text: `posts.search_vector` on PostgreSQL, `posts_fts` on SQLite | The posts' search |
| The trigram indexes of the subscribers' address and names, on PostgreSQL | The audience desk's searches |

## Entries (View pages)

| Feature | Place and why | Docs |
|---|---|---|
| Text with a size, a weight, a badge with an icon, a limit, a clamp and a date | Colleagues read a post as its readers meet it. | [TextEntry](../../docs/infolists/text-entry.md) |
| Sanitized HTML with private images | The article reads as the website shows it, its diagrams by signed URLs. A script that a partner's feed brought never runs. `csp.spec.ts`. | [TextEntry](../../docs/infolists/text-entry.md) |
| Related values, limited, through their own policies | A moderator, who has no staff list, sees a post's tags and not its author. | [TextEntry](../../docs/infolists/text-entry.md) |
| A list and an icon | Support reads a subscriber's editions and address on their page. Case `resources/reader-view`. | [Entry basics](../../docs/infolists/entries.md) |
| A count of related records | The community team sees how busy a venue is. | [TextEntry](../../docs/infolists/text-entry.md) |
| The largest value of related records | A post's page says beside its other dates when a reader last wrote about it, which the Comments section doesn't single out. Case `resources/related-maximum`. | [TextEntry](../../docs/infolists/text-entry.md#counting-and-adding-up-records) |
| Icons with their names | Who reads a post, the globe or the lock beside its name. | [IconEntry](../../docs/infolists/icon-entry.md) |
| A bar toward another field of the record | The sponsors' seats beside the room's capacity on a meetup's page. Case `lists/progress`. | [ProgressEntry](../../docs/infolists/color-and-progress-entries.md) |
| A peek at an entry's related record | An organizer checks a venue's address, seats and phone from the meetup's page. Case `resources/peek`. | [TextEntry](../../docs/infolists/text-entry.md#peeking-at-the-related-record) |
| Related records over time on a record's page | The community team sees whether a venue's meetups are picking up. Case `lists/sparkline`. | [SparklineEntry](../../docs/infolists/sparkline-entry.md) |
| Images, private, stacked, or missing from their disk | A cover that a cleanup removed reads "No cover". | [ImageEntry](../../docs/infolists/image-entry.md) |
| Keys and values that an ability shows | A venue's door code, for the community team. | [KeyValueEntry](../../docs/infolists/code-and-key-value-entries.md) |
| Money in a locale of its own, behind an ability | Only the admins who pay the writers see what a post earns. | [TextEntry](../../docs/infolists/text-entry.md) |
| Related records repeated, in a grid | A post's comments without the trashed ones, each a line with its date, and a venue's meetups. | [RepeatableEntry](../../docs/infolists/repeatable-entry.md) |
| A list of items as a table | Organisers read the guest speakers as the night's running order, each keynote marked. | [RepeatableEntry](../../docs/infolists/repeatable-entry.md) |
| A section that loads once it shows | A post's comments load for whoever scrolls to them. | [Section, Fieldset and Group](../../docs/forms/sections.md) |
| Actions beside a value | An editor hands a post over from its author and opens the original from its address. | [Entry basics](../../docs/infolists/entries.md) |

## Actions

| Feature | Place and why | Docs |
| A record action as a type, with a modal, a confirmation and a description over the record | An editor publishes a writer's post at once, or at the time that the modal sets. A writer reads which post the editors will review. Case `actions/record-action`, `action-modals.spec.ts`. | [Asking for confirmation](../../docs/actions/modals.md#confirmation) |
| A run refused over a changed record | An editor publishes the post that they reviewed, never a rewrite. | [Requiring the version the user saw](../../docs/actions/results-and-undo.md#requiring-the-version-the-user-saw) |
| A second button in the modal, with a modal of its own | "Schedule instead" carries on from Publish with the time already entered. | [Adding another button to the modal](../../docs/actions/modals.md#adding-another-button-to-the-modal) |
| A modal that starts filled, searches a related model, limits its runs and may halt | Change author shows who writes the post and searches the staff for the next writer, at most five times a minute. Case `actions/modal-options`. | [Collecting input](../../docs/actions/modals.md#collecting-input) |
| A modal that shows the record | A moderator reads the whole of a comment before it goes live. Case `actions/action-modal`. | [Showing the record](../../docs/actions/modals.md#showing-the-record) |
| An action that its policy or the record's state hides | A writer submits a finished draft for review once, and a contributor's post waits for an editor. Case `actions/denied-action`. | [Hiding and disabling an action](../../docs/actions/index.md#hiding-and-disabling-an-action) |
| An action that works in steps | Schedule a meetup, from the venue that an organiser is reading about: the event, then its time. | [Splitting the fields into steps](../../docs/actions/modals.md#splitting-the-fields-into-steps) |
| A slide-over that a stray click doesn't close | A list of speakers would be slow to type again. Add speakers on a meetup, and Invite staff. | [Sliding in from the side](../../docs/actions/modals.md#sliding-in-from-the-side) |
| Actions in a color with a tooltip, and the reason of a disabled one | The queue's two decisions stand in words on each row and on the comment's page. An author learns why Mark as spam is off. Case `lists/refused-action-tooltip`. | [Customizing the button](../../docs/actions/index.md#customizing-the-button) |
| A trigger that follows the record, and a refusal in the action's words | One action features a post or takes it down, and tells a writer that featuring is an editor's call. | [Changing the button for each record](../../docs/actions/index.md#changing-the-button-for-each-record) |
| An hourly limit with a warning of its own | The mail provider never takes the magazine for a spammer. Send a test email, on Settings. Case `security/throttled-action`. | [Limiting how often an action runs](../../docs/actions/queued-actions.md#rate-limits) |
| Key bindings on the row in focus | Moderators clear the queue one key per comment. `keyboard.spec.ts`. | [Adding a keyboard shortcut](../../docs/actions/index.md#adding-a-keyboard-shortcut) |
| A confirmation without an input | A cache purge slows the website for a while. | [Asking for confirmation](../../docs/actions/modals.md#confirmation) |
| The URL of an action's modal | The reviewer's notification opens Publish on the post. | [Keeping an action's address](../../docs/actions/index.md#keeping-an-actions-address) |
| Groups with a labelled section | An editor's decisions about a post stay apart from its links and its deletion. | [Grouping actions in a menu](../../docs/actions/index.md#grouping-actions-in-a-menu) |
| The built-in View, Edit and Delete | The rows of every resource, with View in a modal on the categories. | [Choosing a built-in action](../../docs/actions/built-in-actions.md#built-in-actions) |
| Words and an icon of a built-in's own | The editors export the programme from the agenda, for the venue to print. Case `nested/agenda-manager`. | [Customizing a built-in action](../../docs/actions/built-in-actions.md#customizing-a-built-in-action) |
| A copy that changes some fields | A monthly meetup starts from the last one, a month on, with its agenda and without its slides or photos, unless it was called off. A moderator, who writes no agenda, gets the meetup alone and is told so. Cases `actions/replicate`, `actions/replicate-items`. | [Copying a record](../../docs/actions/built-in-actions.md#copying-a-record) |
| A link to another site | A syndicated post's original, where it first ran. Case `actions/url-action`. | [Linking to another page](../../docs/actions/index.md#url-actions) |
| A link to a create page that it fills | A moderator replies to a reader from the post that they are reading. Cases `actions/view-header-urls`, `resources/create-fill-labels`. | [Linking to another page](../../docs/actions/index.md#url-actions) |
| A link to a filtered list, with its count | A moderator gets back to the waiting comments from the header, whose count loads after the list. Case `actions/action-badges`. | [Adding a badge](../../docs/actions/index.md#adding-a-badge) |
| Header actions of the list, the edit page and the View page | An editor reads a post through, then publishes it or passes it on without going back to the list. Case `actions/resource-action`. | [Adding actions to a header](../../docs/actions/index.md#adding-actions-to-a-header) |
| An action on no record, over HTTP | An editor pulls the partners' feed in with one click, or reads that it doesn't answer. | [Running an action without a record](../../docs/actions/index.md#running-an-action-without-a-record) |
| A test of the issue before it goes out | The editor reads the newsletter in their own inbox. The button waits for a section. | [Choosing the message](../../docs/actions/results-and-undo.md#choosing-the-message) |
| A record action on the queue, followed in the panel | The issue reaches each of thousands of readers once, and the editor learns how many. Each reader's email is a job of its own, so an address that the mail server refuses fails alone. A job of an issue that isn't sent fails. | [Following and cancelling a run](../../docs/actions/queued-actions.md#following-and-cancelling-a-run) |
| A list's header action on the queue, one run at a time | The audience desk reminds every reader who never confirmed their address, on the mail queue's worker. A second run meanwhile would mail them twice. | [Running one at a time](../../docs/actions/queued-actions.md#without-overlapping) |
| A page's header action on a queue of its own, with a longer timeout | Rebuilding a title's search index goes through its whole archive, which takes longer than a request or a job's minute. The search queue's worker. | [Choosing a queue and a time limit](../../docs/actions/queued-actions.md#queue-and-timeout) |
| A download | An admin sends a freelancer a statement of what the magazine owes them. | [Downloading a file](../../docs/actions/results-and-undo.md#downloading-a-file) |
| A download of a selection | At the end of the month, accounts checks what the magazine owes several writers in one file. Cases `actions/bulk-download` and `actions/bulk-download-refused`. | [One file for a selection](../../docs/actions/results-and-undo.md#one-file-for-a-selection) |
| An upload in a modal | A moderator adds the speakers' decks days after the meetup. | [Uploading files](../../docs/actions/modals.md#uploading-files) |
| Results that notify, or say nothing | Each action's toast, and the Settings page's "Saved" | [Choosing the message](../../docs/actions/results-and-undo.md#choosing-the-message) |
| An action that calls another service | Locate on map finds a venue's coordinates from its address. | [Calling another service](../../docs/actions/index.md#call-a-service) |
| A cancellation with its reason | A meetup that is called off keeps its page, and its readers learn why. | [Collecting input](../../docs/actions/modals.md#collecting-input) |

## Bulk actions

| Feature | Place and why | Docs |
|---|---|---|
| A run on each selected record, with its skips named | An editor publishes everything that is ready in one go, and the toast names the posts still waiting. Cases `actions/bulk-action` and `actions/mixed-selection`. | [Act on many records](../../docs/actions/bulk-actions.md) |
| The built-in bulk delete, restore and force delete | The editors clear the agenda's slots that fell through, and a confirmed one stays. Case `nested/bulk-action`. | [Built-in actions](../../docs/actions/built-in-actions.md#built-in-actions) |
| A bulk run on the queue, with its progress and Cancel | A partner closes a list, and the team unsubscribes its every reader outside the request. `subscribers-selection.spec.ts`. | [Run long actions in the background](../../docs/actions/queued-actions.md) |
| All the records or none | A tour is announced whole, so one full lineup leaves every meetup untouched. | [Act on many records](../../docs/actions/bulk-actions.md) |
| One run over the whole selection | The community team writes to the selected readers in one email that copies them blind. Case `actions/queued-collection`. | [Act on many records](../../docs/actions/bulk-actions.md) |
| A row's action that writes to the selection | The desk moves a series to another section by copying one post's. Case `lists/copy-category`. | [Write an action](../../docs/actions/index.md#write-an-action) |

## Soft deletes, undo and outcomes shown at once

| Feature | Place and why | Docs |
|---|---|---|
| A trash, with a restore and a delete for good | Comments alone: a moderator removes one, an editor brings it back, and only an admin erases it. Case `resources/soft-deletes`, `comments-trash.spec.ts`. | [Delete, trash and restore records](../../docs/resources/deleting-records.md) |
| A delete that a foreign key refuses | A venue whose meetups are still on the calendar stays, and the events desk reads why. Case `actions/venue-in-use`. | [When other records still use one](../../docs/resources/deleting-records.md) |
| A delete that its toast takes back | Deleting a comment asks nothing, since whoever may restore it can. From a row, a selection or a post's Comments page. | [Let users undo](../../docs/actions/results-and-undo.md#undo) |
| A run that its toast takes back | A moderator takes back a burst approved by mistake. A comment that a colleague marked as spam since stays spam. Case `resources/undo`, `undo.spec.ts`. | [Let users undo](../../docs/actions/results-and-undo.md#undo) |
| A row's outcome shown before the answer | A moderator works down the queue without waiting, and a refused run puts the row back. `optimistic-approval.spec.ts`. | [Show the outcome at once](../../docs/actions/results-and-undo.md#optimistic) |

## Form actions

| Feature | Place and why | Docs |
|---|---|---|
| A button that sets the form's own fields | An author or an editor turns Published on and dates it in one click. `form-actions.spec.ts`. | [Form actions](../../docs/forms/fields.md) |
| A button beside a page's field, throttled | An editor makes sure that the mail goes out from an address before saving it. | [Form actions](../../docs/forms/fields.md) |
| A token made again, and copied | An admin hands one to a writer who is joining. The form shows it once. Staff → Security. | [Form actions](../../docs/forms/fields.md) |
| Client actions without a request | "Generate from name" gives a renamed section its slug again. | [Form actions](../../docs/forms/fields.md) |

## Relation managers

| Feature | Place and why | Docs |
|---|---|---|
| A has-many manager with a create, an edit and a delete | A writer's body of work on the staff record, where each post they create belongs to them. Cases `relation-managers/owner-scope` and `owner-policy`, `relation-managers.spec.ts`. | [Manage related records](../../docs/resources/managing-relationships.md) |
| A file in a manager's form | A moderator adds a speaker's deck to an evening from its venue's page, without opening the meetup. Case `relation-managers/venue-slides`. | [Taking files](../../docs/resources/managing-relationships.md) |
| Filters in a manager | An editor finds what a writer has for a section, or for a newsletter's slot by its length. Case `relation-managers/filters`. | [Manage related records](../../docs/resources/managing-relationships.md) |
| The application's actions in a manager | An editor publishes a draft from its writer's record, and moderates from a post's Comments page. Cases `relation-managers/action-modal` and `mixed-selection`. | [Manage related records](../../docs/resources/managing-relationships.md) |
| A tab's badge, and who sees the tab | An editor sees what a colleague has left to review, and a staff member who writes nothing has no Posts tab. | [Manage related records](../../docs/resources/managing-relationships.md) |
| Associating records, among some of them | An editor hands out reviews and takes them back, offered drafts alone. Case `relation-managers/related-scope`. | [Manage related records](../../docs/resources/managing-relationships.md) |
| Attaching and detaching through a join table, several at once | A post's tags are shared with others, so its page links and unlinks them. | [Manage related records](../../docs/resources/managing-relationships.md) |
| Picking what to link from its own table | An editor compares the drafts before handing out their reviews, and sees how many posts a beat's tag has. Case `relation-managers/pick-from-table`. | [Manage related records](../../docs/resources/managing-relationships.md) |
| A create that the application replaces | A tag typed on a post is the title's own of that name when there is one. | [Replace a write](../../docs/resources/lifecycle-hooks.md) |
| A join row's columns, and its form as a record is attached and edited | Staff → Beats says who leads a section and since when. A beat's Edit modal changes both beside the section's own fields. Case `relation-managers/join-row`. | [Manage related records](../../docs/resources/managing-relationships.md) |
| An export of the owner's records | An admin reviews one writer's fees in a spreadsheet of that writer's posts. | [Export records](../../docs/resources/exporting.md) |
| A polymorphic has-many manager, which associates and dissociates through the records' morph | An editor drafts the issue that leads with a post or a meetup from its page, or makes an unsent draft lead with it and lets it go. A sent issue's form is locked and it keeps its lead, so Dissociate hides on it. Cases `relation-managers/morph-many`, `morph-many-create` and `hidden-row-action`. | [Manage related records](../../docs/resources/managing-relationships.md#associate-through-a-morph) |
| A has-many-through manager, which creates nothing, and rows that lead elsewhere, `record_url_with` | A section's editor moderates the comments on its posts from the section's Comments page, which its row's **Comments** action opens, and a row leads to the comment's own page. Case `relation-managers/has-many-through`. | [Manage related records](../../docs/resources/managing-relationships.md#list-records-through-another-relation) |
| A manager that comes with its page, under a heading | A venue's page is mostly about the meetups held there. | [Manage related records](../../docs/resources/managing-relationships.md) |
| A manager's own actions on the View page, without the built-in writes | An editor, who may only view an admin's staff record, publishes the admin's draft from it. Viewers read a colleague's work without changing it. Case `relation-managers/view-page`. | [Manage related records](../../docs/resources/managing-relationships.md) |
| A manager over a nested resource, on the View page alone | A meetup's View page lists its programme with the Agenda page's columns, actions and policy, and a slot opens read-only from it. The edit form writes the slots itself, so the edit page leaves the manager out. Case `nested/agenda-manager`. | [Nest a resource under its parent](../../docs/resources/nested-resources.md#list-the-records-in-a-relation-manager) |

## Pages and the application's components

| Feature | Place and why | Docs |
|---|---|---|
| A page of Halogen's schema, read by everyone and saved by some | The publication's settings are one group, which every title shares. Case `pages/schema-page-submit`, `page-capabilities.spec.ts`. | [Build a page from fields, tables and widgets](../../docs/panels/custom-pages.md) |
| Actions in a page's header, grouped | "Tools" holds the cache's purge and Invite staff, reached for less often than the form. A writer sees why the purge is off. | [Place actions on pages](../../docs/actions/index.md) |
| Names in the reader's language | The portal's resource, pages and badges speak their writer's language, and the newsroom's records their editors'. | [Translate a panel](../../docs/panels/languages.md) |
| Props described by a schema | `next-meetup.schema.json` and its siblings type the application's components, and a test checks what the server sends. | [Integrate custom fields, columns and entries](../../docs/customization/custom-components.md) |
| The renderer's own components, dates and toasts in a custom one | The next meetup looks like the panel's widgets in both themes and densities. `custom-components.spec.ts`. | [Panel Controls](../../docs/customization/panel-controls.md) |

## Enums and write events

| Feature | Place and why | Docs |
|---|---|---|
| Enums that label, color, describe and draw themselves | A stage, a visibility, a role or an amenity reads the same in every field, column and entry. | [Types, boot checks and request checks](../../docs/getting-started/how-it-works.md#type-safety) |
| Events that a write dispatches with its commit | A retitled post's old link commits with its save, and a post's reviewer hears of it once it is saved. | [The life of a write](../../docs/getting-started/how-it-works.md#writes) |
| The acting user and the origin in a job | The reindex that a save queues is in the post's history, under the name of whoever saved. | [Keep an activity log](../../docs/resources/activity-log.md) |

## Plugins

| Feature | Place and why | Docs |
|---|---|---|
| Its redirects on the website | A reader's bookmark of a renamed post opens where the post is, with the query string of the newsletter that it came from. A page of the website wins, and a circle answers 404. Cases `pages/renamed-post-on-the-website` and `pages/old-links-on-the-website`. | [Build a plugin](../../docs/plugins/build-a-plugin.md) |
| A plugin package, generic over the application's user | Redirects keeps the old links working when a better headline changes a post's slug. It names neither The Forge's user nor its posts, so another magazine can use it. | [Build a plugin](../../docs/plugins/build-a-plugin.md) |
| Its settings, its table and its listeners in one step | The magazine adds the plugin to its panel and nothing else. The deploy names the website's post path and its Search Console property. | [Build a plugin](../../docs/plugins/build-a-plugin.md) |
| Its writes inside the save's transaction | A link commits or rolls back with its post, and no title takes over the readers of another's old link. | [Build a plugin](../../docs/plugins/build-a-plugin.md) |
| The application's foreign key to its table | A deleted post's kept links go with it, and an editor's stay. | [Build a plugin](../../docs/plugins/build-a-plugin.md) |
| Its resource and page in the application's cluster, and its link beside them | Editors add the links that no rename made, support checks a reader's bookmark, and Search Console is a click away. English or Vietnamese comes from the plugin's own catalog. Case `pages/plugin-resource-in-cluster`. | [Build a plugin](../../docs/plugins/build-a-plugin.md) |
| A host's words for a plugin's own | The Redirects plugin's Vietnamese "Chuyển hướng" reads as a verb in the sidebar, so the newsroom calls the list "Liên kết chuyển hướng". The plugin's other words stay its own. Case `pages/plugin-in-the-hosts-words`. | [Change the texts of a plugin](../../docs/panels/languages.md#translate-a-plugins-catalog) |
| A column that a panel adds to a list, whose values it reads for the page's records | The Redirects list's Post column, which an editor shows from Columns, names the post that kept each link, or says that an editor added it. Only the magazine can read the titles. | [Customize the List page](../../docs/resources/listing-records.md) |
| Render hooks with the page's record | A banner under a post's heading says that a better headline breaks no link. A notice in the sidebar tells the editors how many lead to a 404. `extension-points.spec.ts`. | [Insert content with render hooks](../../docs/customization/render-hooks.md) |
| A route behind the panel's login | The notice links an editor to a CSV of the links to fix. | [Build a plugin](../../docs/plugins/build-a-plugin.md) |
| Health checks and permission to run them | Admins see failures in the sidebar, inspect the database, cache and disk checks in their language and run them again. The dashboard leaves out the plugin summary. | [Install and configure a plugin](../../docs/plugins/index.md#install) |
| A published plugin with a disk of its own, a queued job and a stat's sizes | Backup archives the database and the covers each night on a disk of their own. An admin queues one before a risky change, and downloads an archive when the host loses the server. Its sidebar item counts a destination that missed its night's archive, and its cards write the archives' size and age in the reader's locale. | [Install and configure a plugin](../../docs/plugins/index.md#install) |
| A published plugin in the application's cluster, with the schedule's monitor | Editors see the queue that sends the issues and the exports. Admins retry or forget what failed and see whether the night's tasks ran. In the Operations cluster at the Administration desk. The seed gives it a reader's email of #6, which failed since #6 is still a draft, a finished and a running batch, and an import that stopped at a row. Case `pages/plugin-operations-seeded-work`. | [Install and configure a plugin](../../docs/plugins/index.md#install) |
| A published plugin's store for a page of the application's | The publication's settings are a group of the Settings plugin. The Settings page edits it with its own form, policy and tools, and the website reads it, through the plugin's cache, for the publisher's JSON-LD on every post. Cases `pages/schema-page-submit`, `pages/schema-page-conflict`. | [Build a page from fields, tables and widgets](../../docs/panels/custom-pages.md) |
| A tags input over a plugin's rows, whose other tags an ability allows, with the plugin's column, entry, filter and page | A meetup's topics, in English and Vietnamese, shared by both titles as the meetups are. The community team chooses among them on a meetup, an editor names others, and the list filters by them. The editors keep them on the Topics page at the Events desk, with how many meetups carry each. The post tags belong to a title and keep their table, `post_tags`, beside Spatie's `tags`. Case `pages/plugin-tags-topics`. | [Install and configure a plugin](../../docs/plugins/index.md#install) |
| A published plugin's media field, images and page, over Spatie's own table | A meetup's photos, which the community team adds, orders and crops on the meetup, and which its list and page show with the panel's own image column and entry. A photo of another meetup may be one of them: the field finds it by its name, and the save copies it. The editors rename and delete them on the Photos page at the Events desk, across both titles. The seed gives the first two meetups three photos. Cases `pages/plugin-media-library-photos`, `uploads/existing-media`, `uploads/existing-media-refused`. | [Install and configure a plugin](../../docs/plugins/index.md#install) |
| A published plugin's map, over two columns | An organiser pins a venue on the map, or types its coordinates. The venue's page shows the map, its card in the list links to it, and the meetups' filter looks around a pin. Cases `writes/place-on-the-map`, `lists/near-filter`, `maps-plugin.spec.ts`. | [Maps](../../plugins/maps/README.md) |
| A published plugin that is the panel's translation driver | Translatable sets each language of an issue's preheader through Spatie's laravel-translatable, as the send reads it for each reader. The model's mutator, its fallback and the package's event hold in the panel too. | [Translate a field's values](../../docs/forms/translatable-fields.md#write-a-driver) |
| A published plugin that narrows the panel's policies with roles | The editor-in-chief narrows what each persona's role may do on the Roles page beside Staff, and gives and takes roles from the Staff list. Each persona's role starts with every ability that the panel checks, and every member holds theirs in every title. The policies, which read the persona, still decide, so the Access page answers as they do until she narrows a role. She took the activity log from the viewers' role, so a viewer finds no Activity and the page refuses them. Her super-admin role holds every ability and still meets the policies. Cases `resources/access`, `pages/sidebar-order`, `roles.spec.ts`. | [Install and configure a plugin](../../docs/plugins/index.md#install) |
| A hook before every check that the panel names | The Permissions plugin denies a member what none of their roles holds and leaves the rest to the policy, so a granted `update` still meets its owner and state rules. The policy alone answers a check outside a title, such as entering the panel. A client's call runs under a title, so a viewer's client reads no roles. Case `mcp/tools-run-under-a-title`. | [Authorize a resource](../../docs/users/authorization.md#list-the-abilities-that-the-panel-checks) |
| A checkbox list over a related value, with its options for each record and request | A role's form on the Roles page is a matrix of the panel's abilities, grouped by what they guard. The editor-in-chief finds a desk's abilities by its heading and takes them all at once. An editor checks only those they hold, and a save keeps what they can't change. `roles.spec.ts`. | [CheckboxList](../../docs/forms/checkbox-list.md#store-related-values) |
| A filter that a plugin adds to a list, over rows of its own | The Staff list filters the staff by the roles that they hold in the title, beside the Roles column. | [Extend several lists](../../docs/resources/listing-records.md#extend-several-lists) |
| What an action changed beyond its record, in the activity log | The Roles actions write Spatie's assignments, not the member's row, and the activity log says who gave whom which role. | [Keep an activity log](../../docs/resources/activity-log.md#record-an-actions-own-changes) |
| Custom elements and a stylesheet, embedded with no build | The plugin runs on whichever renderer a magazine chooses. | [Integrate custom elements](../../docs/customization/custom-elements.md) |
| Plugin assets loaded by page | The meetup form needs the Media library plugin's script and stylesheet for Photos. The dashboard loads neither. `custom-components.spec.ts`. | [Register and serve asset modules](../../docs/customization/custom-components.md) |
| Checks of its own at boot | A post path under the panel's would lead every old link into the panel, in every panel that adds the plugin. | [Build a plugin](../../docs/plugins/build-a-plugin.md) |
| A conformance test, in the plugin and in the application | A prop renamed on the server alone fails before a deploy boots it. | [Test server extensions and stores](../../docs/testing/plugins-and-apis.md) |
| What a plugin reads of the panel: a user's name, and an import among the runs | A plugin names who started its work as the user menu does, with their role, and leaves a durable import's retry to the importer. In Rust and Go. | [Plugin registration and lifecycle](../../docs/plugins/build-a-plugin.md#reading-the-plugin) |

## Widgets and dashboards

| Feature | Place and why | Docs |
|---|---|---|
| Figures with a trend, an icon, a link and a range picker | The editor-in-chief's first look each morning: the audience, the waiting comments and the meetups to come. She counts the subscribers who joined over the last 7, 30 or 90 days, the month so far, or the quarter so far, which the sponsors' report covers. `dashboard.spec.ts`, and `widgets/stat-ranges.json`. | [Stats widgets](../../docs/widgets/stats.md#ranges) |
| Figures behind an ability | What the magazine paid its writers this month, for the admins. Case `widgets/refused-widget`. | [Stats widgets](../../docs/widgets/stats.md) |
| A line chart, cached | The readers who joined each day, a slow count that changes little. The days are those of the reader's time zone, by `vectors/trend-buckets.json`. | [Chart widgets](../../docs/widgets/charts.md) |
| A doughnut over a partition | The editor-in-chief balances the sections, and then the subsections of one. | [Chart widgets](../../docs/widgets/charts.md) |
| A pie over a column's options | The community team sees the readers at each step of the double opt-in, `0` for a step that nobody is at. | [Chart widgets](../../docs/widgets/charts.md#partitions) |
| Values and tables that open their records | A dip in the subscribers or a pile of unconfirmed ones is a list to work through, and a section that lags leads to what it published. The doughnut of the chosen days has no links, since the posts list has no filter on them. Case `widgets/records-behind-a-widget`. | [Chart widgets](../../docs/widgets/charts.md#links) |
| A table with the resource's own actions | A moderator approves a comment without leaving the dashboard. `dashboard-moderation.spec.ts`. | [Table widgets](../../docs/widgets/dashboards.md#table-widgets) |
| Widgets that follow a resource's records | The waiting comments go down as the moderators work, with no timer. | [Keep lists, records and widgets live](../../docs/panels/realtime.md) |
| Dashboard filters that the browser keeps | The editor-in-chief finds the same days and section the next morning. | [Build a dashboard](../../docs/widgets/dashboards.md) |
| A second dashboard, with its filters in a modal and an action | The community team's own, since readers' addresses are private, with "Remove bounced readers". Case `widgets/deferred-reload`. | [Build a dashboard](../../docs/widgets/dashboards.md) |
| Dashboards that each user arranges | An editor puts the waiting comments first on their own home, and one who plans the week adds "Published per week", which the posts list shows already. Each title has its own. Cases `widgets/dashboard-layout`, `dashboard-layout-of-a-tenant` and `dashboard-layout-refused-widget`, `dashboard-layout.spec.ts`. | [Let users arrange the dashboard](../../docs/widgets/dashboards.md#layouts) |
| A widget of the application's own | The next meetup on its venue's map, with a link to its month on the meetups' calendar. | [Write a widget](../../docs/widgets/index.md#write-a-widget) |
| Charts above a list, with a filter of their own | Which sections carry the magazine each week, and the audience by month or by year. Case `widgets/chart-filter`. | [Add widgets to resource pages](../../docs/widgets/dashboards.md) |
| Figures over one parent's records | How much of a meetup's programme is agreed, and when it ends. | [Add widgets to resource pages](../../docs/widgets/dashboards.md) |
| Figures of one record, or an empty state with an action | What a venue has hosted, or an offer to plan its first meetup. | [Add widgets to resource pages](../../docs/widgets/dashboards.md) |
| A moment in a stat's description, in the reader's locale and time zone | How long ago a venue last hosted a meetup, as the community team weighs whether to keep it. | [Stats widgets](../../docs/widgets/stats.md) |
| A figure toward its target, live as it fills | An editor follows a send on the issue's page: the readers reached out of all of them, then those who opened it out of those it was delivered to. A venue's page sets the seats its meetups reserved against the seats they had. Case `lists/progress`. | [Stats widgets](../../docs/widgets/stats.md#targets) |

## Notifications and accounts

| Feature | Place and why | Docs |
|---|---|---|
| Database notifications, with an action | A contributor learns that their post is out and a writer that a post was assigned to them. A reviewer goes from the bell to Publish. Case `notifications/mark-read`, `database-notifications.spec.ts`, `notifications-on-a-phone.spec.ts`. | [Keep database notifications](../../docs/panels/notifications.md) |
| A notification in its recipient's language | A Vietnamese writer reads in Vietnamese that their post is out, whichever language its editor reads. A reviewer hears of a review once the save commits. A mention in a post's thread and each account mail, such as a sign-in code, follow the same rule. | [Keep database notifications](../../docs/panels/notifications.md) |
| A notification broadcast as a toast | A writer whose panel is open sees their post go out. | [Broadcast a notification](../../docs/panels/notifications.md) |
| A toast that stays, with an action, and several in order | The editor opens the post that they published, and the team reads which address the opt-in mail went to. `toasts.spec.ts`. | [Show a toast](../../docs/panels/notifications.md) |
| Discussions on a record, with mentions and mail | A writer and his editor settle a cut beside the post, and the editors plan an issue where they compose it. A mention of someone who can't read the post notifies nobody and says so. Case `discussions/mention-of-a-non-reader`, `discussions.spec.ts`. | [Discuss records and pages](../../docs/panels/collaboration.md) |
| The assistant in a discussion | A writer asks what is still open before the post goes out, and the whole thread reads the one answer. It reads the thread with the title, the stage and the excerpt, which everyone who opens the post sees, and never the fee. Cases `discussions/ask-the-assistant`, `discussions/answer-for-an-edit-only-reader`, `discussions/ask-while-one-runs`, `discussions/ask-without-the-assistant`, `discussions/stop-an-answer` and `discussions/try-again`, `discussions.spec.ts`. | [Discuss records and pages](../../docs/panels/collaboration.md) |
| A password reset | Staff reset a forgotten password, and an invited colleague sets their first one. A reset ends the account's tokens and clients. Cases `authentication/password-reset`, `authentication/password-reset-ends-access` and `authentication/password-change-keeps-access`, `auth-pages.spec.ts`. | [Let users reset a password](../../docs/users/password-reset.md) |
| A sign-up that the application writes | A freelance writer opens an account that works for no title until an editor adds them. The portal's. Case `accounts/registration`. | [Let users sign up](../../docs/users/registration.md) |
| Second factors: an authenticator app with recovery codes, and codes by email | Admins and editors must set one up, and writers may. An unlocked laptop can't turn one on or off. Cases `authentication/challenge`, `authentication/recovery-code` and `accounts/second-factor-confirmation`, `multi-factor-authentication.spec.ts`. | [Configure multi-factor authentication](../../docs/users/multi-factor-authentication.md) |
| Passkeys | The admin's laptop confirms with its fingerprint reader. Case `authentication/passkeys`, `multi-factor-authentication.spec.ts`. | [Configure multi-factor authentication](../../docs/users/multi-factor-authentication.md) |
| Log in with a passkey | Staff log in with the passkey on their laptop, with no password and no second step, from the button or the login field's autofill. The public demo leaves the button out, since its shared account has no second factor. Case `authentication/passkey-login`, `multi-factor-authentication.spec.ts`. | [Sign in with a passkey](../../docs/users/multi-factor-authentication.md#sign-in-with-a-passkey) |
| A password confirmed again before an action | A role opens whole desks, so an admin's unlocked laptop isn't enough to change one. Change role asks over its form, and Invite staff over its slide-over. Cases `accounts/confirmation` and `accounts/confirmation-in-a-dialog`, `password-confirmation.spec.ts`. | [Ask for the password again](../../docs/users/profile.md) |
| A colleague's second factor reset | An admin helps a colleague who lost their phone. | [Configure multi-factor authentication](../../docs/users/multi-factor-authentication.md) |
| A profile of the application's own | Staff choose their portrait, their language and their password, and writers their byline and their AI access in the portal. | [Provide a profile and account page](../../docs/users/profile.md) |
| Access tokens for AI clients and scripts, which an admin revokes | Minh Nguyen makes a read-only token for Posts and Comments, and Linh Tran revokes the one that a contributor forgot on an old laptop. Minh works for both titles and keeps his digest script's token in The Forge. `ai-access.spec.ts`, cases `api/a-token-shows-once`, `api/what-a-token-may-do`, `api/a-token-that-stops` and `api/tenant-limited-token`. | [Give clients scoped access](../../docs/ai-and-api/access-tokens.md) |
| Access tokens that belong to their panel | A staff writer lets Claude read their drafts in the contributors' portal, with a token from their portal profile. The newsroom refuses that token, and the portal refuses their newsroom token, though one table keeps both. Case `security/tokens-belong-to-their-panel`. | [Give clients scoped access](../../docs/ai-and-api/access-tokens.md#token-panel) |

## Options that many features share

These options word, size or color the features above.

| Feature | Place and why | Docs |
|---|---|---|
| A field's words, icons and width | A hint says what a field is for where its label can't, and a long text takes the whole row. | [Forms](../../docs/forms/index.md) |
| A server call when a field loses focus | Add speakers fills a returning speaker's talk once their name is typed. | [React to input on the server](../../docs/forms/conditional-fields.md) |
| A rule that follows a checked box | A keynote speaker leaves an email. | [Validate input](../../docs/forms/validation.md) |
| A key-value list's words and locks | A venue's details name their two columns, and the Access page shows what a role may do, which nobody edits there. | [KeyValue](../../docs/forms/key-value.md) |
| The head of a repeater's table and its add button | The agenda marks the columns that a slot needs, and the speakers' keynote mark goes without a visible head. | [Repeater](../../docs/forms/repeater.md) |
| Where a file goes and how large it may be | A portrait is a megabyte at most, a venue's photos add to those there, and the slides keep their names. | [FileUpload](../../docs/forms/file-upload.md) |
| An editor's attachments: types, size and visibility | An article takes images of the web alone, and a meetup's description shows its own on the public page. | [RichEditor](../../docs/forms/rich-editor.md) |
| An image's size, text and stand-in | A cover is a thumbnail that a screen reader names, and a member without a portrait gets the default one. | [ImageColumn](../../docs/tables/image-column.md) |
| A yes or no in icons and words | A meetup is streamed or in the room only, and a pin marks the featured posts. | [IconColumn](../../docs/tables/icon-column.md) |
| A cell's alignment, date style and long list | A talk's minutes line up at the end of their column, and an editor opens the rest of a post's tags in place. | [TextColumn](../../docs/tables/text-column.md) |
| The filters' form, its empty choice and an indicator that clears its filter | The editors' ten filters stand in groups, "Uncategorized" is a choice of its own, and the readers' query builder names what it reads. | [Lay out filters](../../docs/tables/filters.md) |
| A tab's badge in a color | The posts without a reviewer and the comments that wait stand out. | [Add tabs to a list](../../docs/tables/tabs-and-saved-views.md) |
| An import's column that a file must have | A partner's feed without titles or addresses is no feed. | [Import records](../../docs/resources/importing.md) |
| A modal's words, icon and width | Approve names the comment's author under a green tick, and each modal is as wide as its form. | [Ask for input in a modal](../../docs/actions/modals.md) |
| An action's shape and what a refusal says | "Send to the editors" is a button, the API token's renewal an icon in its field, and a refused Feature says that editors choose the home page's posts. | [Trigger actions](../../docs/actions/index.md) |
| A bulk action's end | Publish clears the selection that it published, and Add speakers says that not every meetup got them. | [Return an action's result](../../docs/actions/results-and-undo.md) |
| A chart's kind and its room while it loads | Growth is an area, a week's posts are bars, and the page doesn't move as they arrive. | [Chart widgets](../../docs/widgets/charts.md) |
| What the assistant knows of the desk | It answers by the magazine's own order: draft, review, ready, then published by an editor. | [Add the in-panel assistant](../../docs/ai-and-api/assistant.md) |
| A notification's button that marks it read | A reviewer who opens "Review now" is done with the bell. | [Show a toast](../../docs/panels/notifications.md) |

## Planned phases

Each waits in every language.

- A draft should survive a reload when Inertia can retain the form's remembered state (P42 T42.1).
- SQLite's search needs case and accent folding, which waits on U23 in Rust and LG9 in Go (P45 T45.3). The Vietnamese search tests skip SQLite until then.
