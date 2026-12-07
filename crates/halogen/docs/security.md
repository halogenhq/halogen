# Security

- [Introduction](#introduction)
- [Panel access](#panel-access)
- [Authorization](#authorization)
- [Scoping queries](#scoping-queries)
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

This page walks a request from the login page to the browser's history. At each step it names what Halogen guards by itself, what is left to the application, and the page that documents the feature in full.

Halogen's defaults are strict, and many of its rules live in its typed builders, so a mistake fails the build or the boot rather than reaching a user. Whatever the application passes to a builder counts as trusted configuration: a URL action's closure, a custom component's props, a custom block's HTML, a brand color, a font. When a user controls any part of such a value, validate it before the builder sees it.

## Panel access

**Who may enter.** `Panel::new` takes the policy method that decides who uses the panel. The `AdminPolicy::view_panel` that `halogen:install` writes admits users with a verified email address, and only while `APP_ENV` is `local` or `testing`. Tests can therefore reach the panel, while a fresh install stays closed in production until the application writes its own rule (see [Installation](installation.md#who-may-enter-the-panel)). `any_user` admits everyone who is logged in, and belongs to development alone.

The panel shares the application's session and guard: logging in to the panel logs the user in to the application as well.

**Logging in.** The login form's fields are validated with their own rules before any account is looked up. A user whom the access rule turns away then reads the same answer as a wrong password, so the login page never reveals who has an account. Failures are throttled in two buckets:

- a single login, tried from one IP address, fails at most five times a minute;
- one IP address fails at most five times a minute, whichever logins it tries, so it can't spray one password across many accounts. [`Panel::login_rate_limit(Limit::per_minute(n))`](panel.md#authentication-pages) sets this bucket.

A successful login counts in neither bucket, so colleagues who share an office's address never lock each other out. A lock in the application's cache serializes one address's attempts from the check to the count, so a burst sent all at once can't get through before its first failure is counted. An attempt over either bucket has no password checked, not even a right one: the form keeps what the user typed, and the error on the login field says how many seconds to wait.

A [login page of the application's own](panel.md#login-pages-of-your-own) can check the request before the password through its `authenticate`, against a captcha for instance. Its refusal counts as a failed attempt, and because it comes before the password, it reveals nothing about the account.

**The client's address.** The throttles that count by address read `request.ip()`. Behind a load balancer or a CDN, that address is the proxy's until the application trusts the proxy, and every user then shares a single bucket. Name the proxies' networks with `middleware.trust_proxies([..])` in `src/app.rs`, as [Laravel for Rust's middleware guide](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#trusting-proxies) shows. Avoid `"*"` when a request crosses more than one proxy, since `"*"` then takes a proxy's address for the client's. On Laravel Cloud, the framework trusts the proxy in front of the application without any setting.

**Resetting a password.** [`Panel::password_reset`](panel.md#authentication-pages) answers every request for a link alike. An address that no account has, a user whom the access rule refuses, a second request within a minute of a link, and an email that fails to queue all read as a link sent. A failure to queue goes to the application's error reporting rather than to the page, so neither the answer nor its timing reveals who has an account. A reset link works once and expires after 60 minutes, and the reset ends the user's other sessions. Past its limit, the page keeps its form and names the wait, as the login does. [Reset pages of the application's own](panel.md#login-pages-of-your-own) have an `authenticate` too: the page that asks for a link runs it before any account is looked up, and gives the same answer to every request it lets through, while the page that sets the password runs it before the link's token is checked.

**Verifying an email address.** `Panel::email_verification` holds a user whose address is unverified on its prompt, and answers a request that expects JSON with `403`.

**What the pages give away.** Every page of the panel carries `noindex, nofollow` for search engines. When a write fails with a server error, a toast says so, and only while `APP_DEBUG` is on does it show the error's message and the place in the code where it arose. Production therefore runs with `APP_DEBUG` off (see [Deployment](deployment.md#the-environment)).

## Authorization

**Every resource has a complete policy.** `#[halogen::resource(model = Post, policy = PostPolicy)]` calls each policy method by name, so a method missing from the policy fails the build and names itself. The resource asks for:

- `view_any` before the list and each of its endpoints, and `create` before any create;
- `update` of the record before the edit page and every update, and `delete` of the record before a delete;
- `update` before the View page, or `view` instead when the resource sets `view = true`;
- `view`, `update` and `delete` of each row of the list, to choose the links that the row offers.

The policy judges the record as it stood before the write. A rule about what the user writes, such as who may become a post's owner, belongs in the resource's [`rules`](resources.md#rules-that-need-the-user).

**Exports and imports have abilities of their own.** A policy may add `export` and `import` methods, which the resource finds when they exist and replaces with a default when they don't, so a policy without them still builds. The panel asks them through `ResourceAbility::Export` and `ResourceAbility::Import`:

- an export needs `view_any`, then the policy's `export`, which allows by default;
- an import needs the policy's `import`, which defaults to `create`, or to `view_any` for an import that only updates records.

The panel leaves the Export and Import buttons, and the export's bulk action, out of the pages of a user whom the ability refuses, and asks it again on every request that starts, downloads or runs the work, as [Exports and imports](#exports-and-imports) describes.

**Every request is checked afresh.** The access rule runs on each request of a logged-in user, so a user whose access is revoked is out by their next click. Every page, endpoint and action repeats its own check on each request too: a schema page asks its `policy`, a custom page and a [dashboard](panel.md#more-dashboards) their `authorize`, a relation manager the related resource's policy, a widget its `can_view`, and a table widget its resource's `view_any`. A dashboard that refuses a user answers `403` on its page, its filters' options and its header actions alike. A [live field](fields.md#live-fields)'s request passes the check that saving its page would pass: `create` on the create page, and on the edit page `update` of the record, which it looks up within the query scope. A rich editor's [custom blocks](fields.md#custom-blocks), the form of a block and its previews, and its [mentions](fields.md#mentions-and-merge-tags) ask that the user see the editor's field and that the resource's policy allow them `view_any` or `create`.

**Every action authorizes itself.** An action is a type whose `authorize` method is required, so no action exists without one. Before an action runs, the panel looks its record up within the resource's query scope and confirms that the record offers the action to the user. A [bulk action](actions.md#bulk-actions) asks for each selected record, and passes over those it refuses rather than failing the whole selection. A toast's button that [runs a record action](actions.md#notification-actions) posts to that action's own endpoint, so it passes the checks of the record's own trigger, whoever received the toast.

**A field can belong to some users alone.** [`visible_to` and `editable_by`](fields.md#who-sees-and-changes-a-field) take a policy method, which the server asks both when it builds the page and when it validates a save. For every other user, the page leaves the field and its value out, or shows it read-only, and a save neither validates nor writes it.

Test authorization through the panel's own routes, once with a user of each role: `halogen::testing` sends a resource's requests and asserts on what each user sees and may do (see [Testing](testing.md)). The application's own routes, jobs and commands don't pass through the panel, and need checks of their own.

## Scoping queries

A resource's [`query`](resources.md#scoping-the-records) bounds every read of its records: the list and its exports, the bulk actions, the View and edit pages, the actions and the writes. A record outside it answers `404`, and so does a route key that doesn't parse as the model's key type.

A relationship whose related model has a resource stays inside that resource's scope:

- A relationship select offers only the related records within the user's scope, and a create or update that submits any other key fails on the field, whether or not the user may list the related records.
- A dashboard's relationship filter offers, and accepts, only the related records within that scope, through the dashboard's own route of options, and a user whom the related resource's policy refuses `view_any` gets none of them.
- A relationship entry on the View page lists only the related records within that scope, and none at all for a user whom the related resource's policy refuses `view_any`.
- A relation manager follows the related resource's scope and policy, and so do an import's updates and the related records that its relationship columns look up.
- A rich editor's mentions search only the mentioned model's records within its resource's scope, and only for a user whom that resource's policy allows `view_any`, so the editor offers no one whom the user couldn't list. A panel without a resource of the mentioned model answers its search with `403`.

No column name travels from the query string to the database: a list sorts, searches and filters only by the columns that its table declares for each.

## Model attribute exposure

No page receives a model as it is. For each resource, `#[halogen::resource]` generates a struct of the route key, the record's title and the columns that the resource's table or form shows, and pages receive their records as that struct. A column the resource doesn't declare has no field in it, so no page can leak it. A field that the built table or form hides from the user, as `visible_to` does, is dropped at run time. Passwords never leave the server, and the model's `#[serde(skip)]` fields never enter the struct. The user that every page shares is a typed `PanelUser`, not the serialized model.

`without_projection` makes a resource send whole records instead, as the model serializes them, so keep secrets out of the model's JSON before using it.

## Validating user input

The server validates every write with Laravel for Rust's validator and the rules of the form's typed fields; the browser's checks only spare the user a round trip. Each field decodes its input as its column's type, so a value of the wrong type is an error on the field and never a write (see [Validation](fields.md#validation)). The forms of the login pages and the dashboards' filters go through the same validation, with the rules of their own fields.

A custom block's form is validated too: the block that the user inserts or edits takes its config only from values that pass the form's rules. A block that the content already holds is previewed from the config that the content stores, which the server decodes as a save keeps it, without the form's rules, so a meetup card keeps its preview once its meetup has started. That config is what a save would keep anyway, as [HTML sanitization](#html-sanitization) describes.

Every URL that the panel turns into a link passes a scheme allow-list, once in Rust and once in the browser: a URL action's, a record URL, an entry's, a notification action's, and the links and images of the rich editor. Relative URLs pass, and so do `http`, `https`, `mailto` and `tel`, beside the schemes that a rich editor's `link_protocols` adds for its own links. Those can never be `javascript`, `vbscript`, `data`, `blob` or `file`, which panic while the panel builds the form. The list reads a URL the way a browser parses it, so a `javascript:` URL disguised with spaces, tabs or capitals is still refused. It stops script, not foreign hosts: build the links that must stay inside the application from its routes.

## HTML sanitization

The server sanitizes every save of the [rich editor](fields.md#the-rich-editor), whether it holds HTML or TipTap's JSON, against an allow-list of what the editor itself writes: its marks and blocks, its tables, grids and collapsible sections, their alignments and column widths, the keys of the text colors that the field offers, and its links. Whatever the browser sends, the stored content is safe: no `<script>`, event attribute such as `onerror`, `style` beyond the editor's own properties, or `javascript:` link survives, and a JSON document's nodes nest at most 100 deep.

The allow-list widens only with what the field declares, and checks each declaration's values:

- A [plugin](fields.md#plugins) adds the elements, nodes and marks that it names, each with the attributes that it names, and a URL attribute among them keeps only the URLs that the editor's links take.
- A [custom block](fields.md#custom-blocks) is kept when the field declares its type and its config decodes into the block's struct, which writes the config again. Any other block is dropped with everything inside it, so a request that sends a block past the editor stores nothing of it.
- A mention is kept by a field that declares mentions, and a merge tag by a field that declares that tag. Any other mention or tag becomes the plain text that it showed.

[`rich_content::render`](fields.md#rendering-rich-content) runs the same allow-list over stored content before a page of the application shows it, whatever wrote the content, so a row written outside the panel renders as safely as one that the editor saved. Each custom block that the renderer declares renders through its own `render`, and a merge tag's value is text, which the HTML escapes.

Markdown that the panel renders passes the same allow-list on the server before any page receives it:

- a notification's [`markdown_body`](actions.md#results-and-notifications), so a body built from what users wrote, such as a reader's name, can't run script in a toast or in the drawer of notifications;
- the [`Text::markdown`](fields.md#hints-helper-text-and-slots) of a field's hint or helper text.

The [Markdown editor](fields.md#the-markdown-editor) stores Markdown exactly as written, raw HTML included. Its preview passes through DOMPurify, and wherever the application renders that Markdown itself, it sanitizes it there.

## Configuration values

`Panel::colors`, `Panel::font`, `Panel::theme`, `Panel::icons` and the props of custom components and render hooks are configuration. The render hooks of the document and of the login form render for guests as well, so their props are public, and so is everything that a login page's form shows. Everything else reaches only the users whom the panel admits.

A custom block's `render` and `preview` return HTML that the application trusts: the editor shows the preview as it is, and `rich_content::render` writes the block's HTML into the page. Build it with a view, which escapes the values that it prints, or escape whatever the block's config or the database hands it. A block previews any config that decodes into it, a stored one included, so its `render` shows what the block's own record lets every user of the editor see, as a meetup card shows a meetup's title, time and place.

The builders refuse values that could break out of the CSS they write:

- A brand color of `Colors` must parse as an opaque CSS color, which the panel writes back as a hex of its own.
- A `ThemeColor` and a rich editor's `TextColor` refuse `;`, `{`, `}`, `<` and `>`, and a text color's key takes only ASCII letters, digits, `-` and `_`.
- A font family refuses those characters, quotes and backslashes.
- An editor's `min_height` and `max_height` refuse `;`, `{`, `}`, `<` and `>`.

Each builder panics on a value it refuses, so check a user's colors and fonts against what the application supports before they reach one.

## Stale writes

The edit and View pages carry each record's version. An update that finds the record changed since its page loaded writes nothing, and offers the user a merge of the changes (see [Stale saves](resources.md#stale-saves)). This keeps colleagues from overwriting each other's work, but it is no safeguard: the server doesn't require the version, and a client that leaves it out writes anyway.

## File uploads and rich editor attachments

A file field, and a rich or Markdown editor that attaches images, sends each file to `{panel}/uploads` ahead of the save, naming what the upload is for. The endpoint checks the user's right to write there before it checks the file against the field's rules:

| The upload is for | The user must |
|---|---|
| A resource's create page | Pass the policy's `create` |
| A resource's edit page, which names its record | Find the record within their query scope, a `404` otherwise, and pass the policy's `update` of it |
| The modal of a record action or a resource action | Be offered the action by its record, within their query scope, or for an action on no record, be allowed to run it, and pass its `authorize`, as a run does |
| A schema page's form, or the modal of one of its header actions | Pass the page's policy, and the action's `authorize` |

Wherever it goes, the field must be one that the user sees and may change, or the upload is a `403`, and a path that names no file field is a `404`. So a user who may only read records can't upload anything.

**The file's rules.** The upload checks the file against the field's rules, by its content rather than its name: `accepted_file_types`, the size, and for an image, its kind, its dimensions and its shape. An image field takes JPEG, PNG, GIF, BMP and WebP images, and an editor's attachments PNG, JPEG, GIF and WebP ones unless the field narrows them, and both refuse an SVG, which can carry scripts. The save checks the waiting file again, in case the rules changed since it uploaded. An upload request stays under the server's limit, 16 MB unless `LimitUploads` raises it.

**Pending uploads.** A user uploads at most 60 files a minute. [`Panel::max_pending_upload_bytes(bytes)`](panel.md#requests-and-writes) caps the combined size of a user's uploads that no save has claimed yet, and refuses an upload beyond it with `422`. With the cap set, a lock in the application's cache serializes a user's uploads, so parallel uploads can't each count the same pending bytes. Uploads wait in the user's own directory of the panel's [files disk](#exports-and-imports), and the scheduled `halogen:prune` removes the ones that no save claimed within a day.

**Tokens.** The upload answers with a token, which the form submits in place of the file: the upload's path, what it is for and the field's path within it, the file's name and the session's CSRF token, encrypted with the application's key and valid for 24 hours. A save, a page's submit or an action's run takes a token only from its own session and for its own field in its own form or modal, so a token uploaded for an action's modal never fills the resource's form, and one uploaded for a lenient field never fills a strict one. Anything else that a file field submits must be a path that the record already holds, or the save fails with `422`, so nobody can make a save keep another user's upload or point a field at an arbitrary file on the disk. A field that keeps its files' names takes them from the uploads and from what the record held, never from the input.

**Rich editor attachments** follow the same rules, always. Each image's `data-id` must be a token that the session uploaded for that editor's field, or the path of an image that the record already holds, or the save fails with `422`. The save stores each upload inside its transaction, and once it commits, deletes the images that the content no longer holds.

**Markdown editor attachments** follow them as well, while the editor's toolbar holds `AttachFiles`. The editor inserts each image as `![name](token)`, and the save stores the file on the attachments' disk and writes its URL in the token's place. An image whose URL lies on that disk must be one that the record already holds, so another record's image, or a token that the session didn't upload for the field, fails the save with `422`, while an image from another host is left as written. Markdown keeps its images' URLs, so its attachments' disk serves public ones, the `public` disk unless the field names another.

Files on a private disk are shown through signed URLs that expire after 30 minutes, and so are a rich editor's private images, both in the editor and where `rich_content::render` shows them. [Deployment](deployment.md#uploads-and-files) covers where the files live.

## Exports and imports

**Formula injection.** A spreadsheet reads a cell that starts with `=`, `+`, `-`, `@`, a tab or a carriage return as a formula. A CSV export, the file of an import's failed rows and an import's example file put a single quote in front of every such cell, except a signed number such as `-5`. An XLSX export writes text and numbers and never a formula. `ExportColumn::without_formula_injection_protection()` exempts a column whose values are all trusted.

**Exports** start with a `POST` to `{panel}/{resource}/exports`, whose body carries the list's query string, the columns and the kind of file that the dialog chose, and the keys of the selected records for the export of a selection. They pick their records as the list does: within the resource's scope, under the export ability, and by the search, filters and sort that the table declares. A column that the export doesn't offer, or a kind of file that it doesn't write, is a `422`. The keys of a selection only narrow the list's records, so a key outside the user's scope writes nothing.

- A streamed export answers with a signed link to `{panel}/{resource}/exports/streams/{token}`. The link works once, for five minutes, and only for the user who started the export, even when two requests for it race. The download reads the records afresh, and checks the panel's access rule and the export ability again before it sends anything.
- A queued export checks the access rule and the export ability in each of its jobs, and keeps the columns that its user chose, which a job refuses with `403` once the export stops offering them. Its file lands in its user's own directory for its resource, and only that user's download through that resource reaches it, for as long as the export ability still lets them export the records. Only the notification sent to that user links to it.

**Retention.** The files of queued exports and the rows that imports failed on stay for the panel's [`exports_retention`](panel.md#requests-and-writes), a week unless set. Past it, the panel answers a download of one with `410` and a page that says the file expired, whether or not `halogen:prune` has deleted it yet, so a link in an old notification never hands out records that the application meant to let go. The file's name dates it, so the check reads neither the disk nor the database.

**Imports** start with a `POST` to `{panel}/{resource}/import`, under the import ability. The panel reads the file during the request, in a thread of its own, and stops at the first cap that it reaches, before it reads the rest:

- the file's bytes, [`ImportAction::max_bytes`](resources.md#exports-and-imports), 20 MiB by default, which the route's upload limit follows;
- for an Excel workbook, the bytes that its files unpack to, ten times `max_bytes` (`MAX_UNPACKED_RATIO`), which the panel reads from the archive's directory before it unpacks anything, since the workbook's shared strings are read whole before its first cell. A read past the size that the directory declares for a file fails, so a workbook can't unpack to more than it declares;
- its rows, `ImportAction::max_rows`;
- 200 columns in a row, and 32 KiB in a cell, counted as the cell's text grows, its escaped quotes included.

A file over a cap, a file that is neither CSV nor an Excel workbook, and a file without rows answer `422` on the file, and no row is written. A 16 MB line of commas is thus refused at its two hundred and first cell, without holding more than that line in memory, and a small workbook whose strings would unpack to gigabytes is refused before any of them is read.

Each row then passes through the resource's form, as the create and edit pages write it: the form's rules validate it, the policy's `create` or `update` authorizes it, the query scope bounds the records it may update, and the hooks and write events run. An import that only updates records looks each one up by the value that its column's field writes, and a row that finds none creates nothing. A row that fails any of these goes to the file of failures with its reason, and the others are written. Each job checks the panel's access rule and the import ability again before it writes, and runs at most once, so no row is written twice. The file of failures leaves out the cells of an [`ImportColumn::sensitive`](resources.md#exports-and-imports) column, and is kept as a queued export's file is, for as long as the import ability still lets its user import and within the retention. The example file at `{panel}/{resource}/import/example` is under the import ability as well.

**Private files.** Uploads that wait for a save, queued exports' files, and imports' rows and failures live on the panel's files disk, [`Panel::files_disk("local")`](panel.md#requests-and-writes), which defaults to the application's default disk, or on the disk that an export's or import's `file_disk(..)` names. The panel hands them out only through its own authorized downloads, so it refuses to boot when one of those disks is unconfigured or public: the `public` disk, a local disk marked `public()`, a public Laravel Cloud bucket, or a read-through disk over any of them. `Panel::allow_public_files_disk()` lifts the check. An S3 bucket's policy, which decides who reaches its files, is beyond the panel's view, so keep such a bucket private.

Schedule [`halogen:prune`](deployment.md#uploads-and-files). It removes the uploads that no save claimed within a day, and the export and import files older than the retention, so exported records leave the disk once the application stops needing them. It reports each file it can't remove and exits with a failure, so a failed removal never fails a user's upload. [Exports and imports](resources.md#exports-and-imports) shows how a resource adds them.

## CSRF and throttling

Every write passes Laravel for Rust's `PreventRequestForgery`, which lets every `GET` through, so no endpoint that writes or starts work answers a `GET`: an export starts with a `POST`, just as an action runs with one. When a request's token has expired, a toast asks the user to try again, and the form keeps what they typed.

The panel encrypts its cookies, apart from the three that the browser writes itself: `appearance`, the chosen theme; `prefers_color_scheme`, the system's color scheme; and `sidebar_state`, whether the sidebar is collapsed.

Each endpoint that a user could call over and over to wear down an account or the server has a throttle:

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

The searches that fill a relationship select and a rich editor's mentions have no throttle of their own: each answers one page of the records in the user's scope, 50 of them unless a select's `options_limit` sets another number.

The login pages treat a throttled attempt as invalid input instead of answering `429`, so the user stays on the form with what they typed and reads the wait beside the field.

## Processing caps

A single request can ask the panel for only so much work, so a crafted query string or payload can't tie up the server:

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

Browsers keep every Inertia page in their history, props included. The panel encrypts that history and drops the key at logout, so once the user has logged out, the records a page showed can't be brought back from the history. Browsers encrypt only in a secure context, which means HTTPS or `localhost`. `Panel::without_history_encryption()` turns the encryption off.

## Content Security Policy

Every response of the panel carries a strict Content Security Policy, with a nonce that changes on every request:

```text
default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
frame-ancestors 'self'
```

**Scripts.** A script runs only when it carries the request's nonce, or when a script that carries it loads it, through `'strict-dynamic'`; that is how an [asset module](plugins.md#asset-modules) runs without a source of its own in the policy. There is no `'unsafe-eval'`: the panel evaluates its forms' conditions with an interpreter, never as code. The nonce goes on the bundle's `<script>`, the import map, the module preloads, the colors' `<style>` and a `csp-nonce` meta tag. The middleware of `Panel::middleware` runs once the policy is in place, so it can read the nonce with `laravel::view::csp_nonce()` for a script of its own. A custom block's preview is HTML that the editor inserts, so a `<script>` in it never runs, and neither does an inline event handler.

**Styles.** Stylesheets come from the panel's origin: Halogen's, or the [custom theme](panel.md#custom-theme) that replaces it, the fonts' stylesheet beside it, and those of `Panel::font`. A `<style>` element that the panel adds as it runs carries the nonce that the page's `<meta property="csp-nonce">` holds for the whole document. UI SDK, on which the panel's components are built, reads that tag itself for the CSS its components need, and the panel's script gives the same nonce to the progress bar, Inertia's error dialog, the chart's colors and the rich editor. `'unsafe-inline'` covers `style` attributes alone, in `style-src-attr`: the components use them to position and size what they draw, and a nonce can't apply to an attribute.

A component of an asset module that adds a `<style>` element of its own gives it the same nonce, `document.querySelector('meta[property="csp-nonce"]').nonce`, or the browser drops it.

In debug mode, the framework's error page for a server error goes out without the policy, because its inline script and styles have no nonce. A server error during a visit still opens Inertia's error dialog under the page's policy, so its details are in the log, or on a full page load.

`content_security_policy` adds the sources that the application's own content needs, such as the CDN that serves its users' avatars:

```rust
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

`Directive` names `ScriptSrc`, `StyleSrc`, `ImgSrc`, `FontSrc`, `ConnectSrc`, `MediaSrc`, `FrameSrc`, `WorkerSrc` and `FrameAncestors`, and a `StyleSrc` source goes into both `style-src` and `style-src-elem`. `add` panics on a source that is empty or holds whitespace, `;` or `,`; on `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` or `*` in `script-src`; and on `'unsafe-inline'` in `style-src`. Halogen's end-to-end tests fail on any violation that the browser reports.

### Violation reports

With `report_to_panel()`, browsers report each violation to the panel's own `POST {panel}/csp-reports`. The route logs it at the `warn` level with the page's path, the directive, the origin of the refused source and where the violation happened, and never with the page's query string or a sample of the refused code. Browsers send reports without cookies or a CSRF token, so the route requires neither; it takes at most 60 reports a minute from an address, each of at most 64 KB. `report_to("https://reports.example.com/csp")` sends them to a reporting service instead. Either way, the policy names the endpoint twice: in `report-to`, which the `Reporting-Endpoints` header defines, and in `report-uri`, for browsers without the Reporting API.

### Rolling out a stricter policy

Before a change that could make the policy refuse something the panel shows, such as an asset module that adds `<style>` elements, or a source you mean to drop, run the policy in report-only mode:

1. Send it as `Content-Security-Policy-Report-Only` with `report_only()`, and send its reports to `report_to_panel()` or `report_to(..)`. Browsers then refuse nothing and report what they would have refused.
2. Use every page for a while, as the staff do, and read the reports, each of which names a directive and the source it would refuse.
3. Fix each source, by giving its `<style>` the nonce or by allowing its origin with `add`, until the reports stop.
4. Drop `report_only()`, and keep the reports on to catch what a later change breaks.

```rust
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

Wherever something belongs in a security trail, the panel dispatches an event of `halogen::events` and logs it through `tracing`. Every event carries the panel's path, and none carries a password or a record's values:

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

A `#[listener]` hears them like any other event, to keep an audit trail or to raise an alert on a burst of `LoginFailed`. A listener that fails is reported, and the request carries on. [`assert_security_event`](testing.md#security-events) asserts them in tests. Laravel for Rust 0.2 dispatches no authentication events of its own ([laravel/rust-framework#411](https://github.com/laravel/rust-framework/issues/411) tracks them), so the panel dispatches these from its own handlers.

## The boot check

While the application boots, the panel inspects its resources, pages, dashboards and plugins, and refuses to serve a panel that would misbehave. The boot fails with a list of every problem it finds:

- two resources or pages with one slug, or a slug that one of the panel's own routes or login pages takes;
- a login page's slug that isn't a single path segment;
- an empty label;
- a relationship whose related model has no resource to scope and authorize its records, a dashboard's relationship filter among them, or a relationship select of a column that no relation of the model holds;
- a form field that its resource can't save, a create that could leave a required column out, or an invalid `regex`;
- an import, a queued export or an XLSX export on a panel without `database_notifications`, which would leave its user no word of how it went and no link to its file;
- an exports retention that counts months or years, or isn't positive, which panics as the panel is built.

The `panel_boots` test that `halogen:install` writes runs the same checks under `cargo test` (see [Testing](testing.md#the-boot-check)).

The boot check reads the code, while [`halogen:doctor`](deployment.md#checking-a-release) reads the database and the configuration. The doctor reports, among other findings, a `.unique()` field whose column has no unique index of its own, which two saves at the same moment could both pass, `any_user` outside `local` and `testing`, `without_history_encryption` and `allow_public_files_disk`.

## Reporting a vulnerability

Send a vulnerability privately, through the channel that [`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md) describes, rather than in a public issue.
