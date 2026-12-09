# Security

- [Introduction](#introduction)
- [Panel access](#panel-access)
- [Authorization](#authorization)
- [Scoping queries](#scoping-queries)
- [Tenants](#tenants)
  - [Finding the tenant](#finding-the-tenant)
  - [Every query of a resource](#every-query-of-a-resource)
  - [What the panel keeps beside the records](#what-the-panel-keeps-beside-the-records)
  - [Code outside the panel](#code-outside-the-panel)
  - [Testing isolation](#testing-isolation)
- [Model attribute exposure](#model-attribute-exposure)
- [Validating user input](#validating-user-input)
- [HTML sanitization](#html-sanitization)
- [Configuration values](#configuration-values)
- [Stale writes](#stale-writes)
- [File uploads and rich editor attachments](#file-uploads-and-rich-editor-attachments)
- [Exports and imports](#exports-and-imports)
- [CSRF and throttling](#csrf-and-throttling)
- [Processing caps](#processing-caps)
- [History encryption](#history-encryption)
- [Content Security Policy](#content-security-policy)
- [Security events](#security-events)
- [The boot check](#the-boot-check)
- [Reporting a vulnerability](#reporting-a-vulnerability)

## Introduction

This page follows a request through the panel, from the login page to the browser's history. At each step, it says what Halogen guards on its own, what it leaves to the application, and which page documents the feature in full.

Halogen's defaults are strict, and its typed builders hold many of its rules, so a mistake tends to fail the build or the boot before it can reach a user. Where a rule can only be checked as the request runs, as with the tenant a request is under, it fails closed: a request that can't be placed reaches nothing rather than everything. Whatever the application hands a builder is trusted configuration: a URL action's closure, a custom component's props, a custom block's HTML, a brand color, a font. When any part of such a value comes from a user, validate it before the builder sees it.

## Panel access

**Who may enter.** `Panel::new` takes the policy method that decides who may use the panel. The `AdminPolicy::view_panel` that `halogen:install` writes admits users whose email address is verified, and only while `APP_ENV` is `local` or `testing`. Tests can reach the panel that way, while a fresh install stays closed in production until the application writes a rule of its own (see [Installation](installation.md#who-may-enter-the-panel)). `any_user` admits everyone who is logged in, and is for development alone.

The panel uses the application's session and guard, so logging in to the panel logs the user in to the application too. In a panel with [tenants](#tenants), the user's membership of the tenant that the URL names is checked after the access rule, on every request under the tenant.

**Logging in.** The login form validates its fields with their own rules before it looks any account up. A user whom the access rule turns away then gets the same answer as a wrong password, so the login page never tells who has an account. Failed attempts are throttled in two buckets:

- one login, tried from one IP address, fails at most five times a minute;
- one IP address fails at most five times a minute, whatever logins it tries, so it can't spray one password across many accounts. [`Panel::login_rate_limit(Limit::per_minute(n))`](panel.md#authentication-pages) sets this bucket.

A successful login counts in neither bucket, so colleagues behind one office address never lock each other out. A lock in the application's cache makes one address's attempts take turns from the check to the count, so a burst sent all at once can't slip through before its first failure counts. Over either bucket, an attempt has no password checked, not even a right one: the form keeps what the user typed, and the error on the login field says how many seconds to wait.

A [login page of the application's own](panel.md#login-pages-of-your-own) can check the request before the password through its `authenticate`, against a captcha for instance. A refusal there counts as a failed attempt, and since it comes before the password, it tells nothing about the account.

**The client's address.** The throttles that count by address read `request.ip()`. Behind a load balancer or a CDN, that is the proxy's address until the application trusts the proxy, and every user then shares one bucket. Name the proxies' networks with `middleware.trust_proxies([..])` in `src/app.rs`, as [Laravel for Rust's middleware guide](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#trusting-proxies) shows. Avoid `"*"` when a request crosses more than one proxy, because `"*"` then takes a proxy's address for the client's. On Laravel Cloud, the framework trusts the proxy in front of the application with no setting at all.

**Resetting a password.** [`Panel::password_reset`](panel.md#authentication-pages) gives every request for a link the same answer. An address that no account holds, a user whom the access rule refuses, a second request within a minute of a link, and an email that fails to queue all read as a link sent. A failure to queue goes to the application's error reporting, not to the page, so neither the answer nor its timing tells who has an account. A reset link works once and expires after 60 minutes, and the reset ends the user's other sessions. Over its limit, the page keeps its form and names the wait, as the login does. [Reset pages of the application's own](panel.md#login-pages-of-your-own) have an `authenticate` as well: the page that asks for a link runs it before it looks any account up, and answers every request it lets through alike, and the page that sets the password runs it before it checks the link's token.

**Verifying an email address.** `Panel::email_verification` keeps a user whose address is unverified on its prompt, and answers `403` to a request that expects JSON.

**What the pages give away.** Every page of the panel tells search engines `noindex, nofollow`. When a write fails with a server error, a toast says so, and shows the error's message and the place in the code where it arose only while `APP_DEBUG` is on, which is why production runs with `APP_DEBUG` off (see [Deployment](deployment.md#the-environment)).

## Authorization

**Every resource has a complete policy.** `#[halogen::resource(model = Post, policy = PostPolicy)]` calls each policy method by its name, so a method that the policy lacks fails the build and names itself. The resource asks:

- `view_any` before the list and every endpoint of it, and `create` before any create;
- `update` of the record before its edit page and before every update of it, and `delete` of the record before its delete;
- `update` of the record before its View page, or `view` when the resource sets `view = true`;
- `view`, `update` and `delete` of each row of the list, to decide which links the row offers.

The policy sees the record as it was before the write, so a rule about what the user writes, such as who may become a post's owner, belongs in the resource's [`rules`](resources.md#rules-that-need-the-user). It sees only the records that reach it through the [query scope](#scoping-queries), and in a panel with tenants through the [tenant's](#tenants) condition first, so a policy never has to ask which tenant a record belongs to.

**Exports and imports have abilities of their own.** A policy may have `export` and `import` methods. The resource finds them when they exist and puts a default in their place when they don't, so a policy without them still builds. The panel asks them as `ResourceAbility::Export` and `ResourceAbility::Import`:

- an export needs `view_any`, then the policy's `export`, which allows by default;
- an import needs the policy's `import`, which defaults to `create`, or to `view_any` for an import that only updates records.

A user whom the ability refuses sees no Export or Import button, and no export bulk action. The panel asks the ability again on every request that starts, downloads or runs the work, and in every job, as [Exports and imports](#exports-and-imports) describes.

**Every request is checked afresh.** The access rule runs on each request of a logged-in user, so a user whose access is revoked is out at their next click, and so does the membership of a request's tenant, so a user taken off a tenant is out of it at their next click. Every page, endpoint and action also repeats its own check on each request:

- a schema page asks its `policy`, and a custom page and a [dashboard](panel.md#more-dashboards) their `authorize`;
- a dashboard that refuses a user answers `403` alike on its page, on its filters' options and on its header actions;
- a relation manager asks the related resource's policy, a widget its `can_view`, and a table widget its resource's `view_any`;
- a [live field](fields.md#live-fields)'s request passes the check that saving its page would pass: `create` on the create page, and on the edit page `update` of the record, which it looks up within the query scope;
- a rich editor's [custom blocks](fields.md#custom-blocks), with a block's form and its previews, and the editor's [mentions](fields.md#mentions-and-merge-tags) ask that the user see the editor's field, and that the resource's policy allow them `view_any` or `create`.

**Every action authorizes itself.** An action is a type, and its `authorize` method is required, so no action exists without one. Before an action runs, the panel looks its record up within the resource's query scope and confirms that the record offers the action to the user. A [bulk action](actions.md#bulk-actions) asks for each selected record, and passes over the records it refuses instead of failing the whole selection. A toast's button that [runs a record action](actions.md#notification-actions) posts to that action's own endpoint, so it passes the same checks as the record's own trigger, whoever received the toast.

**A field can belong to some users alone.** [`visible_to` and `editable_by`](fields.md#who-sees-and-changes-a-field) take a policy method, which the server asks both as it builds the page and as it validates a save. For any other user, the page leaves the field and its value out, or shows it read-only, and a save neither validates nor writes it.

Test authorization through the panel's own routes, once with a user of each role: `halogen::testing` sends a resource's requests and asserts on what each user sees and may do (see [Testing](testing.md)). The application's own routes, jobs and commands don't go through the panel, and need checks of their own.

## Scoping queries

Every read of a resource's records stays within its [`query`](resources.md#scoping-the-records): the list and its exports, the bulk actions, the View and edit pages, the actions and the writes. A record outside it answers `404`, and so does a route key that doesn't parse as the model's key type. In a panel with [tenants](#tenants), the tenant's condition comes before the `query` hook, which narrows the tenant's records and can never widen them.

Where a relationship's related model has a resource, the relationship stays within that resource's scope:

- A relationship select offers only the related records in the user's scope, and a create or update that submits a key outside it fails on the field, whether or not the user may list the related records.
- A dashboard's relationship filter offers and accepts only the related records within that scope, through the dashboard's own route of options, and offers none to a user whom the related resource's policy refuses `view_any`.
- On the View page, a relationship entry lists only the related records in that scope, and lists none for a user whom the related resource's policy refuses `view_any`.
- A relation manager follows the related resource's scope and policy, and so do an import's updates and the related records that an import's relationship columns look up.
- A rich editor's mentions search only the mentioned model's records within its resource's scope, and only for a user whom that resource's policy allows `view_any`, so the editor never offers someone the user couldn't list. On a panel without a resource of the mentioned model, the search answers `403`.

A relationship whose related model has no resource in the panel would check a submitted key with a bare `exists`, which accepts any row of the table, so the panel doesn't boot with one (see [The boot check](#the-boot-check)).

No column name goes from the query string to the database: a list sorts, searches and filters only by the columns that its table declares for each.

## Tenants

A panel with [tenants](panel.md#tenancy) serves several tenants from one database, such as the two titles of The Forge's publisher, and keeps each tenant's records from the others' members. It fails closed at every step: a request that names no tenant it may open answers `404`, a resource that doesn't say whose its records are keeps the panel from booting, and a query that runs where no tenant was identified reaches no record. A mistake therefore shows as a refusal or a failed boot, never as one tenant's records on another's pages.

### Finding the tenant

The panel's pages answer under `{panel}/{tenant}`, or on the tenant's own host with a [tenant domain](panel.md#tenant-domains). Once the user is logged in and has passed the panel's access rule and its gates, the panel finds the tenant that the path or the host names:

- **A tenant that doesn't exist and one that the user doesn't belong to both answer `404`**, as Filament's `IdentifyTenant` does, so a URL never tells a user which tenants exist beyond their own. `HasTenants::can_access_tenant` decides membership, on every request under the tenant.
- **The tenant's key goes into the request's hidden context**, where the resources' queries and `halogen::tenancy::key` read it, and which the request's queued jobs inherit. Nothing in the request's input can change it.
- **A tenant's pages answer on its host alone** with a tenant domain, so a tenant's path on another host answers `404` too. The login on the panel's host holds on the tenants' hosts once `SESSION_DOMAIN` names their parent domain, and in production the tenants' hosts are among the application's [trusted hosts](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#trusting-hosts).
- **The subscription is checked before the handler**, in a panel that [requires one](panel.md#billing): an unsubscribed tenant's visit or write gets a `303` to its billing page, and a request that expects JSON a `402`, so a write never reaches its handler and writes nothing.

What belongs to the user rather than to a tenant stays under the panel's own path, outside any tenant: the login pages, the second factor, the confirmation of a password, the user's own broadcast channel and the application's `routes` and `authenticated_routes`. A panel with tenants has no guest access, since a guest belongs to no tenant, and the boot fails with both.

### Every query of a resource

Each resource of a panel with tenants declares whose its records are: [owned by a tenant](resources.md#tenants) through a column of the tenant's key, a parent record that a tenant owns or a join table to the tenants, or shared between every tenant with `without_tenant_scope`. The panel doesn't boot while one of its resources declares neither, so a resource added to the panel never leaks by omission. A resource over a record store passes the check, and its store keeps to the tenant itself.

laravel-rust has no global scopes, so the resource's generated code puts the tenant's condition into each of its queries, before the resource's `query` hook. It holds on every read and write path: the list with its search, filters, tabs, counts and selections, the record's pages, the actions and bulk actions, the editable columns, the exports and imports, the global search, the relation managers, every relationship select's and filter's options with the `exists` check of a write, the uploads to a record's form and a widget's `Context::scope`. Another tenant's record answers `404`, as a record outside the query scope does. Where no tenant was identified, as in a console command, the condition matches no record rather than every record.

The writes hold to the tenant as the reads do:

- **The panel sets the owner.** A create writes the request's tenant into the record, or links it to the tenant through the join table, whatever its input says. The boot fails for a form field, a column or a filter that would write or filter what holds the tenant, so no request can choose it.
- **Every create and save checks what it wrote.** Inside its transaction, once it has written, the write checks that the request's tenant owns the record. A replaced write that ignored the tenant, or a parent of another tenant that reached the form, fails with a `403`, and the transaction rolls it back.
- **A refusal tells nothing of another tenant.** A `unique` rule looks for the value among the tenant's records alone, so the answer "already taken" never reveals what another tenant stores. A resource owned through its parent can't declare `unique()`, since its table holds no tenant to scope the check by, and the boot says so.
- **A relationship can only reach records through a resource.** The boot fails for a relationship select, a filter or a relation manager whose related model has no resource in the panel, since a bare `exists` check would accept another tenant's key.

The panel's own queued work carries the panel and the tenant of the request that started it: a queued export's jobs and its callback, an import's workflow, a queued action's runs and a discussion's deliveries. laravel-rust's queue hands a job the hidden context of the code that dispatched it, and Halogen's work carries its origin besides, so it reads the same tenant however it runs. A discussion's delivery checks again that its user still belongs to the tenant before it reaches them.

### What the panel keeps beside the records

What the panel stores or sends beside a resource's records is kept to the tenant as well:

- **Realtime.** The channels of a panel with tenants carry the tenant's segment, as `halogen.admin.forge.posts`, and each page authorizes them at its tenant's own endpoint, `{panel}/{tenant}/broadcasting/auth`, which checks the user's membership as every request under the tenant does. A write of one tenant reaches the pages of that tenant alone (see [Broadcasting](panel.md#broadcasting)).
- **The activity log.** Each entry records the tenant that its write ran under, and the Activity page keeps the entries of a deleted record to that tenant, since no scope can place a deleted record (see [Activity log](activity-log.md#tenants)).
- **Discussions.** A record's discussion is its tenant's, a page's discussion is held per tenant, and the mention picker offers only the tenant's members (see [Discussions](discussions.md#several-panels-and-tenants)).
- **Saved views, the browser's lists and widgets.** A list's [saved views](panel.md#saved-views) are kept per tenant, the query and column layout that the browser remembers per user and per tenant, and a cached widget's data per tenant.

### Code outside the panel

The tenant's condition lives in the panel's generated queries, and nowhere else. A query of the application's own reaches every tenant's rows until it narrows itself, and so does a model's finder, such as `Post::find`. [laravel/rust-framework#451](https://github.com/laravel/rust-framework/issues/451) asks for global scopes, which would let an application make the condition hold for every query of a model. Until then, the application's code outside the panel does its own part:

- **A query in a hook, an action's handler, a page's `mount`, a listener or a job** narrows itself with `halogen::tenancy::key::<Publication>()?`, the key of the request's tenant, or of the request that dispatched the job, or starts from a resource's `PostResource::scoped_query(&user)?`, which gives what the resource's list starts from. Both fail where no tenant was identified, so code that forgets its tenant errors rather than reading every tenant's rows.
- **A console command or a scheduled job** runs under no tenant. It decides which tenant it works for, and reads that tenant's records with a condition of its own.
- **A handler of the application's own routes** answers outside any tenant. When its input names a tenant, the handler checks the user's membership with `HasTenants::can_access_tenant` before it reads or writes anything of the tenant's. A custom page's handler under a tenant reads the panel's tenant with `request.extension::<Publication>()`.
- **A write of the application's own** writes the tenant's key itself, as The Forge's posts' Tags manager does when it [reuses a title's tag](resources.md#one-actions-write).

### Testing isolation

Two functions of `halogen::testing` hold a tenant-owned resource to its tenant through the panel's own routes (see [Testing](testing.md#tenants)):

- `assert_tenant_isolation::<PostResource, _>(&app, &editor, &forge, &post)` sends, under the user's own tenant, every request of the panel that could reach `post`, a record of another tenant: the list and its search, the record's pages, its update and its Precognition, its delete and bulk delete, the creates of its relation managers, every relationship field's and filter's options that relate to its model, an upload for its edit page, an export of its key and the global search. Each must leave the record out or refuse, and the record and its table must be as they were stored before.
- `assert_tenant_owns::<PostResource, _>(&app, &editor, &forge, forged, foreign)` creates records under the user's tenant: a create whose ownership column names another tenant must save one record under the user's tenant, and each create with a relationship value of another tenant must be refused with a validation error and save nothing.

Both read the records as the database stores them, past every scope and tenant, so a request that wrote anything fails the assertion even when the panel then hides the record. Run them for each tenant-owned resource, and test the application's own routes, jobs and commands that read tenants' records with tests of their own.

## Model attribute exposure

No page receives a model as it is. For each resource, `#[halogen::resource]` generates a struct of the route key, the record's title and the columns that the resource's table or form shows, and pages receive their records as that struct. A column that the resource doesn't declare has no field in it, so no page can leak it, and a field that the built table or form hides from the user, as `visible_to` does, is dropped at run time. Passwords never leave the server, and the model's `#[serde(skip)]` fields never enter the struct. The user that every page shares is a typed `PanelUser`, not the serialized model.

`without_projection` makes a resource send whole records, as the model serializes them, so keep secrets out of the model's JSON before you use it.

## Validating user input

The server validates every write with Laravel for Rust's validator and the rules of the form's typed fields; the browser's checks only spare the user a round trip. Each field decodes its input as its column's type, so a value of the wrong type is an error on the field, never a write (see [Validation](fields.md#validation)). The forms of the login pages and the dashboards' filters go through the same validation, with the rules of their own fields.

A custom block's form is validated as well: a block that the user inserts or edits takes its config only from values that pass the form's rules. A block that the content already holds is previewed from the config that the content stores, which the server decodes as a save would keep it, without the form's rules, so a meetup card keeps its preview after its meetup has started. That config is exactly what a save would keep anyway, as [HTML sanitization](#html-sanitization) describes.

Every URL that the panel turns into a link passes an allow-list of schemes, once in Rust and again in the browser: a URL action's, a record URL, an entry's, a notification action's, and the rich editor's links and images. Relative URLs pass, as do `http`, `https`, `mailto` and `tel`, and for a rich editor's own links, the schemes that its `link_protocols` adds. Those can never be `javascript`, `vbscript`, `data`, `blob` or `file`, which panic as the panel builds the form. The list reads a URL as a browser parses it, so a `javascript:` URL disguised with spaces, tabs or capitals is still refused. It keeps script out, not foreign hosts: build the links that must stay within the application from its routes.

## HTML sanitization

The server sanitizes every save of the [rich editor](fields.md#the-rich-editor), whether the content is HTML or TipTap's JSON, against an allow-list of what the editor itself writes: its marks and blocks, its tables, grids and collapsible sections with their alignments and column widths, the keys of the text colors that the field offers, and its links. Whatever the browser sends, the stored content is safe: no `<script>`, no event attribute such as `onerror`, no `style` beyond the editor's own properties and no `javascript:` link survives, and a JSON document's nodes nest at most 100 deep.

Only what the field declares widens the allow-list, and each declaration's values are checked:

- A [plugin](fields.md#plugins) adds the elements, nodes and marks that it names, each with the attributes that it names, and a URL attribute among them keeps only the URLs that the editor's links take.
- A [custom block](fields.md#custom-blocks) stays when the field declares its type and its config decodes into the block's struct, which writes the config afresh. Any other block is dropped with everything inside it, so a request that sends a block past the editor stores nothing of it.
- A mention stays in a field that declares mentions, and a merge tag in a field that declares that tag. Any other mention or tag becomes the plain text that it showed.

[`rich_content::render`](fields.md#rendering-rich-content) runs the same allow-list over stored content before a page of the application shows it, whatever wrote the content, so a row written outside the panel renders as safely as one that the editor saved. Each custom block that the renderer declares renders through its own `render`, and a merge tag's value is text, which the HTML escapes.

The Markdown that the panel renders goes through the same allow-list on the server before any page receives it:

- a notification's [`markdown_body`](actions.md#results-and-notifications), so that a body made of what users wrote, such as a reader's name, runs no script in a toast or in the notifications' drawer;
- a field's hint or helper text written with [`Text::markdown`](fields.md#hints-helper-text-and-slots).

The [Markdown editor](fields.md#the-markdown-editor) stores Markdown exactly as the user wrote it, raw HTML included. Its preview passes through DOMPurify, and wherever the application renders that Markdown itself, it sanitizes it there.

## Configuration values

`Panel::colors`, `Panel::font`, `Panel::theme`, `Panel::icons` and the props of custom components and render hooks are configuration. The render hooks of the document and of the login form render for guests too, so their props are public, as is everything that a login page's form shows. Everything else reaches only the users whom the panel admits.

A custom block's `render` and `preview` return HTML that the application vouches for: the editor shows the preview as it is, and `rich_content::render` writes the block's HTML into the page. Build that HTML with a view, which escapes the values it prints, or escape whatever the block's config or the database hands it. A block previews any config that decodes into it, a stored one included, so its `render` should show only what the block's own record lets every user of the editor see, as a meetup card shows a meetup's title, time and place.

Builders that write CSS refuse any value that could break out of it:

- A `Colors` brand color must parse as an opaque CSS color, and the panel writes it back as its own hex.
- A `ThemeColor` and a rich editor's `TextColor` refuse `;`, `{`, `}`, `<` and `>`, and a text color's key takes only ASCII letters, digits, `-` and `_`.
- A font family refuses the same characters, and quotes and backslashes as well.
- An editor's `min_height` and `max_height` refuse `;`, `{`, `}`, `<` and `>`.

A builder panics on a value it refuses, so check a user's colors and fonts against what the application supports before they reach one.

## Stale writes

The edit and View pages carry each record's version. An update that finds the record changed since its page loaded writes nothing, and offers the user a merge of the two sets of changes (see [Stale saves](resources.md#stale-saves)). This keeps colleagues from overwriting each other's work, but it guards nothing: the server doesn't require the version, and a client that leaves it out writes anyway.

## File uploads and rich editor attachments

A file field, and a rich or Markdown editor that attaches images, sends each file to `{panel}/uploads` before the form is submitted, under `{panel}/{tenant}/uploads` in a panel with tenants. The request names what the upload is for, its target, and the field's path within that target, such as `cover` or a repeater item's `speakers.photo`. The endpoint checks that the user may write to the target before it looks at the file:

| The upload is for | The user must |
|---|---|
| A resource's create page | Pass the policy's `create` |
| A resource's edit page, which names its record | Find the record within their query scope and the request's tenant, a `404` otherwise, and pass the policy's `update` of it |
| The modal of a record action or a resource action | Be offered the action by its record, within their query scope, or for an action on no record, be allowed to run it, and pass its `authorize`, as a run does |
| A schema page's form, or the modal of one of its header actions | Pass the page's policy, and the action's `authorize` |

Whatever the target, the field must be one that the user sees and may change, or the upload is a `403`, and a path that names no file field is a `404`. A user who may only read records therefore can't upload anything. A bulk action's modal, the user menu's actions, a builder's blocks and a `Repeater::has_many`'s items take no uploads, and a file field in any of them keeps the panel from booting. A relation manager's forms and actions take none either, and show their file fields locked.

**The file's rules.** The upload checks the file against the field's rules by its content, not its name: `accepted_file_types`, the size, and for an image, its kind, its dimensions and its shape. An image field takes JPEG, PNG, GIF, BMP and WebP images, and an editor's attachments PNG, JPEG, GIF and WebP images unless the field narrows them; both refuse SVG, which can carry scripts. When a save, a run or a page's submit takes the upload, it checks the waiting file's size, and an image's dimensions and shape, once more, in case the rules changed after the upload. An upload request stays under the server's limit, 16 MB unless `LimitUploads` raises it.

**Tokens.** The upload answers with a token, which the form submits in the file's place. The token holds the upload's path on the disk, its target and the field's path within it, the file's name, the session's CSRF token and its expiry, 24 hours on, all encrypted with the application's key. A save, a page's submit or an action's run takes a token only when the session that uploaded it is its own, the target is its own form or modal, and the field's path is the one the token names. So a token uploaded for an action's modal never fills the resource's form, and one uploaded for a lenient field never fills a strict one.

A token doesn't name a record. A user who may run an action on two records can spend one upload on either of them, and the run that takes it authorizes the record as every run does.

A file field may submit only its tokens, `null` and the paths that the record already holds; anything else fails the save with `422`, as does a token whose file is gone from the disk. Nobody can make a save keep another user's upload, or point a field at an arbitrary file of the disk. A field that keeps its files' names takes them from the uploads and from what the record held, never from the input.

**Pending uploads.** A user uploads at most 60 files a minute. [`Panel::max_pending_upload_bytes(bytes)`](panel.md#requests-and-writes) caps the combined size of the uploads of one user that nothing has taken yet, and refuses an upload past it with `422`. With that cap set, a lock in the application's cache makes the user's uploads take turns, so uploads sent side by side can't each count the same pending bytes. Uploads wait in the user's own directory of the panel's [files disk](#exports-and-imports), and the scheduled `halogen:prune` removes those that nothing took within a day.

**Rich editor attachments** always follow the same rules. Each image's `data-id` must be a token that the session uploaded for that editor's field, or the path of an image that the record already holds, or the save fails with `422`. The save stores each upload inside its transaction, and once the transaction commits, deletes the images that the saved content leaves out.

**Markdown editor attachments** follow them as well, while the editor's toolbar holds `AttachFiles`. The editor inserts each image as `![name](token)`, and the save stores the file on the attachments' disk and writes its URL in the token's place. An image whose URL lies on that disk must be one that the record already holds, so another record's image, or a token that the session didn't upload for the field, fails the save with `422`; an image from another host stays as written. Markdown keeps its images' URLs, so its attachments' disk serves public ones: the `public` disk, unless the field names another.

**Showing stored files.** The files of a private disk are shown through signed URLs that expire after 30 minutes, and so are a rich editor's private images, in the editor and wherever `rich_content::render` shows them. A field's download and open links to a private file are signed the same way, and show only to a user whom the policy lets `view` the record. [Deployment](deployment.md#uploads-and-files) covers where the files live.

## Exports and imports

**Formula injection.** A spreadsheet treats a cell that starts with `=`, `+`, `-`, `@`, a tab or a carriage return as a formula. A CSV export, the file of an import's failed rows and an import's example file put a single quote in front of every such cell, except a signed number such as `-5`. An XLSX export writes text and numbers, never a formula. `ExportColumn::without_formula_injection_protection()` exempts a column whose values are all trusted.

**Exports** start with a `POST` to `{panel}/{resource}/exports`. Its body carries the list's query string, the columns and the kind of file that the dialog chose, and for an export of a selection, the keys of the selected records. The export picks its records as the list does: within the resource's scope and the request's tenant, under the export ability, and by the search, filters and sort that the table declares. A column that the export doesn't offer, or a kind of file that it doesn't write, is a `422`. The keys of a selection only narrow the list's records, so a key outside the user's scope or tenant exports nothing.

- A streamed export answers with a signed link to `{panel}/{resource}/exports/streams/{token}`. The link works once, for five minutes, and only for the user who started the export, even when two requests for it race. The download reads the records afresh, and checks the panel's access rule and the export ability again before it sends anything.
- A queued export checks the access rule and the export ability in each of its jobs, which run under the tenant of the request that started it. It keeps the columns that its user chose, and a job refuses them with `403` once the export stops offering one of them. Its file lands in its user's own directory for its resource, which only that user's download through that resource reaches, and only while the export ability still lets them export the records. Only the notification sent to that user links to it.

**Retention.** The files of queued exports and the rows that imports failed on stay for the panel's [`exports_retention`](panel.md#requests-and-writes), a week unless set. Past it, a download of one answers `410` with a page that says the file expired, whether or not `halogen:prune` has deleted it yet, so a link in an old notification never hands out records that the application meant to let go. The file's name carries its date, so the check reads neither the disk nor the database.

**Imports** start with a `POST` to `{panel}/{resource}/import`, under the import ability. The panel reads the file within the request, in a thread of its own, and stops at the first cap that the file reaches, before it reads any further:

- the file's bytes, [`ImportAction::max_bytes`](resources.md#exports-and-imports), 20 MiB by default, which the route's upload limit follows;
- for an Excel workbook, the bytes that its files unpack to, ten times `max_bytes` (`MAX_UNPACKED_RATIO`). The panel reads them from the archive's directory before it unpacks anything, since a workbook's shared strings are read whole before its first cell, and a read past the size that the directory declares for a file fails, so a workbook can't unpack to more than it declares;
- its rows, `ImportAction::max_rows`;
- 200 columns in a row, and 32 KiB in a cell, counted as the cell's text grows, its escaped quotes included.

A file over a cap, a file that is neither CSV nor an Excel workbook, and a file without rows answer `422` on the file, and no row is written. A 16 MB line of commas is refused at its two hundred and first cell, without more than that line held in memory, and a small workbook whose strings would unpack to gigabytes is refused before any of them is read.

Each row then goes through the resource's form, as the create and edit pages write it: the form's rules validate it, the policy's `create` or `update` authorizes it, the query scope and the tenant bound the records that it may update, a create writes the tenant in, and the hooks and write events run. An import that only updates records looks each one up by the value that its column's field writes, and a row that finds no record creates none. A row that fails any of these steps goes to the file of failures with its reason, and the other rows are written. Each job runs under the tenant of the request that started the import, checks the panel's access rule and the import ability again before it writes, and runs at most once, so no row is written twice. The file of failures leaves out the cells of an [`ImportColumn::sensitive`](resources.md#exports-and-imports) column, and is kept as a queued export's file is: within the retention, and only while the import ability still lets its user import. The example file at `{panel}/{resource}/import/example` is under the import ability too.

**Private files.** The uploads that wait for a save, the files of queued exports, and the rows and failures of imports live on the panel's files disk, [`Panel::files_disk("local")`](panel.md#requests-and-writes), which is the application's default disk unless set, or on the disk that an export's or import's `file_disk(..)` names. The panel hands them out only through its own authorized downloads, so it refuses to boot when one of those disks is unconfigured or public: the `public` disk, a local disk marked `public()`, a public Laravel Cloud bucket, or a read-through disk over any of them. `Panel::allow_public_files_disk()` lifts the check. Who reaches an S3 bucket's files is up to the bucket's policy, which the panel can't see, so keep such a bucket private.

Schedule [`halogen:prune`](deployment.md#uploads-and-files). It removes the uploads that nothing took within a day, and the export and import files older than the retention, so exported records leave the disk when the application stops needing them. It reports each file that it can't remove and exits with a failure, so a failed removal never fails a user's upload. [Exports and imports](resources.md#exports-and-imports) shows how a resource adds them.

## CSRF and throttling

Every write passes Laravel for Rust's `PreventRequestForgery`, which lets every `GET` through, so no endpoint that writes or starts work answers a `GET`: an export starts with a `POST`, as an action runs with one. When a request's token has expired, the framework refuses it with its `TokenMismatch`, a `403` with an `X-CSRF-Error: token-mismatch` header; a toast then asks the user to try again, and the form keeps what they typed. Any other `403`, such as a policy's denial, keeps its own message.

The panel encrypts its cookies, except the three that the browser writes itself: `appearance`, the chosen theme; `prefers_color_scheme`, the system's color scheme; and `sidebar_state`, whether the sidebar is collapsed.

Every endpoint that a user could call over and over to wear down an account or the server is throttled:

| What | Limit |
|---|---|
| Login | 5 failed attempts a minute for one login and IP address, and 5 a minute for one IP address, `Panel::login_rate_limit`; past it a `422` on the login field that names the seconds to wait |
| Password reset | 2 requests and 2 resets a minute from one IP address, and 2 resets a minute for one login; past it a `422` on the login field that names the seconds to wait |
| Email verification | 2 links sent a minute |
| The current password, when the profile asks for it | 5 attempts a minute |
| Live validation (Precognition) and [live fields](fields.md#live-fields) | 60 requests a minute for each user, counted together |
| An action with `rate_limit(n)` | `n` runs a minute for each user, and for each record on a record action; past it the action doesn't run, and the answer is a `429` with a toast |
| Export starts | 10 a minute for each user, across the panel's resources; past it a `429` with a toast |
| Import starts | 5 a minute for each user, across the panel's resources; past it a `429` with a toast |
| Uploads, an editor's attachments included | 60 a minute for each user; past it a `429` |
| [Violation reports](#violation-reports) | 60 a minute from each address, of at most 64 KB each |

The searches behind a relationship select and a rich editor's mentions have no throttle of their own: each answers a single page of the records in the user's scope, 50 of them unless a select's `options_limit` sets another number.

The login pages treat a throttled attempt as invalid input rather than answering `429`, so the user stays on the form with what they typed, and reads the wait beside the field.

## Processing caps

One request can ask the panel for only so much work, so no crafted query string or payload can tie the server up:

| What | Cap |
|---|---|
| Records a bulk action runs on, `Table::max_selectable_records` | 1,000; a larger selection runs on none |
| Records a page holds | 100 |
| A search | 1,000 characters, split into at most 50 words |
| Values of one filter | 1,000 |
| Records a rich editor's mention search answers | 50 |
| Items a repeater or builder processes, `max_items_for_processing` | 500 |
| Values of a multiple select, a `belongs_to_many` select, a checkbox list or a tags input, `max_items_for_processing` | 500; more is a `422` on the field before any value is read. A `belongs_to_many` field's keys are de-duplicated, and those that the record doesn't link yet are checked with one `in (..)` query |
| Items a repeatable entry processes | 1,000 |
| Depth of a rich editor's JSON document | 100 levels of nodes; deeper nodes are dropped |
| Rows a streamed export writes, `ExportAction::max_rows` | 50,000, within the 5 minutes of `timeout`; a longer list is queued, or refused when the panel has no database notifications |
| Bytes an import file holds, `ImportAction::max_bytes` | 20 MiB; a larger file is refused before it is read, and a form larger than the panel's largest import, plus 1 MiB, is a `413` |
| Bytes an import workbook's files unpack to | Ten times `max_bytes`, 200 MiB by default; a larger workbook is refused before any of its files is unpacked |
| Rows an import file holds, `ImportAction::max_rows` | 10,000; a longer file is refused at its first row over the cap, before any row is written |
| Columns of an import file's row, and bytes of one of its cells | 200 and 32 KiB; a file over either is refused where it first goes over, before any row is written |

## History encryption

Browsers keep every Inertia page in their history, props included. The panel encrypts that history and drops the key when the user logs out, so the records that a page showed can't be brought back from the history after logout. Browsers encrypt only in a secure context: over HTTPS, or on `localhost`. `Panel::without_history_encryption()` turns the encryption off.

## Content Security Policy

Every response of the panel carries a strict Content Security Policy, with a nonce that changes on each request:

```text
default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
frame-ancestors 'self'
```

**Scripts.** A script runs only when it carries the request's nonce, or when a script that carries it loads it, through `'strict-dynamic'`, which is how an [asset module](plugins.md#asset-modules) runs with no source of its own in the policy. There is no `'unsafe-eval'`: the panel evaluates its forms' conditions with an interpreter, never as code. The nonce goes on the bundle's `<script>`, the import map, the module preloads, the colors' `<style>` and a `csp-nonce` meta tag. The middleware of `Panel::middleware` runs once the policy is in place, so it can read the nonce with `laravel::view::csp_nonce()` for a script of its own. A custom block's preview is HTML that the editor inserts, so neither a `<script>` in it nor an inline event handler ever runs.

**Styles.** Stylesheets come from the panel's origin: Halogen's own, or the [custom theme](panel.md#custom-theme) that replaces it, the fonts' stylesheet beside it, and those of `Panel::font`. A `<style>` element that the panel adds as it runs carries the nonce that the page's `<meta property="csp-nonce">` holds for the whole document. UI SDK, which the panel's components are built on, reads that tag itself for the CSS that its components need, and the panel's script hands the same nonce to the progress bar, Inertia's error dialog, the chart's colors and the rich editor. `'unsafe-inline'` covers `style` attributes alone, in `style-src-attr`: the components use them to place and size what they draw, and a nonce can't apply to an attribute.

A component of an asset module that adds a `<style>` element of its own must give it the same nonce, `document.querySelector('meta[property="csp-nonce"]').nonce`, or the browser drops it.

The framework's own error pages, its debug page for a server error included, carry the request's nonce on their inline script and styles, so they go out under the policy as every other page does. A server error during a visit opens Inertia's error dialog under the page's policy, so read its details in the log, or on a full page load.

`content_security_policy` allows the sources that the application's own content needs, such as a CDN that serves the users' avatars:

```rust,standalone_crate
# use app::*;
use halogen::Panel;
use halogen::csp::Directive;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .content_security_policy(|csp| csp.add(Directive::ImgSrc, ["https://cdn.example.com"]))
}
# fn main() {}
```

The directives that `Directive` names are `ScriptSrc`, `StyleSrc`, `ImgSrc`, `FontSrc`, `ConnectSrc`, `MediaSrc`, `FrameSrc`, `WorkerSrc` and `FrameAncestors`, and a `StyleSrc` source lands in both `style-src` and `style-src-elem`. `add` panics on a source that is empty or that holds whitespace, `;` or `,`; on `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` or `*` in `script-src`; and on `'unsafe-inline'` in `style-src`. Halogen's own end-to-end tests fail on any violation that the browser reports.

### Violation reports

With `report_to_panel()`, browsers report each violation to the panel's own `POST {panel}/csp-reports`. The route logs a report at the `warn` level with the page's path, the directive, the origin of the refused source and the place of the violation, never with the page's query string or a sample of the refused code. Browsers send reports without cookies or a CSRF token, so the route asks for neither, and takes at most 60 reports a minute from one address, each of at most 64 KB. `report_to("https://reports.example.com/csp")` sends the reports to a reporting service instead. Either way, the policy names the endpoint twice: in `report-to`, which the `Reporting-Endpoints` header defines, and in `report-uri`, for browsers without the Reporting API.

### Rolling out a stricter policy

Before a change that could make the policy refuse something that the panel shows, such as an asset module that adds `<style>` elements, or a source you mean to drop, run the policy in report-only mode first:

1. Send it as `Content-Security-Policy-Report-Only` with `report_only()`, with its reports going to `report_to_panel()` or `report_to(..)`. Browsers then refuse nothing, and report what they would have refused.
2. Use every page for a while, the way the staff do, and read the reports: each names a directive and the source that it would refuse.
3. Fix each source, by giving its `<style>` the nonce or by allowing its origin with `add`, until no more reports arrive.
4. Drop `report_only()`, and keep the reports on, to catch what a later change breaks.

```rust,standalone_crate
# use app::*;
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).content_security_policy(|csp| csp.report_only().report_to_panel())
}
# fn main() {}
```

## Security events

For each moment that belongs in a security trail, the panel dispatches an event of `halogen::events` and logs it through `tracing`. Each event carries the panel's path, and no event carries a password or a record's values:

| Event | When | Carries | Logged at |
|---|---|---|---|
| `LoginFailed` | A wrong password, a login that no account has, a user whom the access rule denies, or a request that the login page's `authenticate` refuses | The login typed, the client's address | `warn` |
| `Lockout` | A login over the throttle of its login or of its address | The login typed, the client's address | `warn` |
| `LoggedIn` | A login | The user's key, the client's address | `info` |
| `LoggedOut` | A logout | The user's key | `info` |
| `PasswordResetRequested` | A request for a reset link, whether or not the login has an account | The login typed, the client's address | `info` |
| `PasswordReset` | A password set through a reset link | The user's key, the client's address | `info` |
| `AuthorizationDenied` | A `403` to a logged-in user, or a denied save that returns to its form with a toast | The user's key, the request's method and path, without its query string | `warn` |
| `ExportDownloaded` | A streamed export, or a queued export's file, downloaded | The resource, the user's key, and a queued export's file name | `info` |
| `ImportStarted` | An import queued | The resource, the user's key, and the file's row count | `info` |

A `#[listener]` hears these as it hears any event, to keep an audit trail or to raise an alert on a burst of `LoginFailed`. A listener that fails is reported, and the request carries on. [`assert_security_event`](testing.md#security-events) asserts them in tests. Laravel for Rust 0.2 dispatches no authentication events of its own ([laravel/rust-framework#411](https://github.com/laravel/rust-framework/issues/411) tracks them), so the panel dispatches these from its own handlers. The [activity log](activity-log.md) records them beside the writes.

## The boot check

As the application boots, the panel inspects its resources, pages, dashboards and plugins, and refuses to serve a panel that would misbehave. The boot fails with a list of every problem it finds:

- two resources or pages that share a slug, or a slug that one of the panel's own routes or login pages already takes;
- a login page's slug that is not exactly one path segment;
- a label that is empty;
- a relationship whose related model has no resource to scope and authorize its records, a dashboard's relationship filter among them, or a relationship select of a column that no relation of the model holds;
- in a panel with tenants, a resource that declares no ownership; a tenant-owned resource in a panel without tenants or with tenants of another model; a field, column or filter that writes or filters what holds a record's tenant; a resource owned through a parent whose model has no tenant-owned resource in the panel, or through a relation that no foreign key holds; a `unique()` field on a resource owned through its parent; and two resources that own one model in different ways (see [What the boot checks](resources.md#what-the-boot-checks));
- a panel with tenants and guest access, a tenant domain that isn't one host with one `{tenant}` label, a billing provider without tenants or for another model than the tenants', and a required subscription without a billing provider;
- a form field that its resource can't save, a create that could leave a required column out, or an invalid `regex`;
- a file field where no upload can reach it: in a bulk action's or the user menu's modal, in a builder's block, or in a `Repeater::has_many`'s item;
- an import, a queued export or an XLSX export on a panel without `database_notifications`, which would leave its user with no word of how it went and no link to its file;
- an exports retention that counts months or years, or isn't positive, which panics as the panel is built.

Under `cargo test`, the `panel_boots` test that `halogen:install` writes runs the same checks (see [Testing](testing.md#the-boot-check)).

The boot check reads the code, and [`halogen:doctor`](deployment.md#checking-a-release) reads the database and the configuration. Among its findings, the doctor reports a `.unique()` field whose column has no unique index of its own, or, on a column-owned resource, none on the tenant's column with it, which two saves at the same moment could both pass; `any_user` outside `local` and `testing`; `without_history_encryption`; and `allow_public_files_disk`.

## Reporting a vulnerability

Report a vulnerability privately, through the channel that [`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md) describes, never in a public issue.
