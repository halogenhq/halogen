# Security

- [Introduction](#introduction)
- [Panel access](#panel-access)
- [Authorization](#authorization)
- [Scoping queries](#scoping-queries)
- [Model attribute exposure](#model-attribute-exposure)
- [Validating user input](#validating-user-input)
- [HTML sanitization](#html-sanitization)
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

This page follows a request from the login page to the browser's history, and at each step says what Halogen guards on its own, what remains the application's job, and which page documents the feature in full.

Halogen starts strict, and its typed builders hold many of its rules, so a mistake fails the build or the boot instead of reaching a user. What the application hands a builder is trusted configuration: a URL action's closure, a custom component's props, a brand color, a font. Validate any part of such a value that a user controls before it reaches the builder.

## Panel access

**The access rule.** `Panel::new` takes a policy method that decides who may use the panel. `halogen:install` writes `AdminPolicy::view_panel`, which lets in users whose email address is verified, and only while `APP_ENV` is `local` or `testing`: tests reach the panel, and a fresh install stays shut in production until you write your own rule (see [Installation](installation.md#who-may-enter-the-panel)). `any_user` lets in everyone who is logged in, and is for development only.

**Login.** To a user whom the rule refuses, the login page says what it says to a wrong password, so it never tells anyone who has an account. It throttles failures in two buckets:

- one login from one IP address fails at most five times a minute;
- one IP address fails at most five times a minute whatever the login, so that it can't spray one password across many accounts. [`Panel::login_rate_limit(Limit::per_minute(n))`](panel.md#authentication-pages) sets this bucket.

Logins that succeed count in neither bucket, so colleagues behind one office address never lock each other out. An address's attempts are serialized by a lock in the application's cache, held from the check to the count, so a burst fired at once can't slip through before its first failure counts. An attempt over either bucket checks no password, even a right one: the form stays with what the user typed, and the error on the login field names the seconds to wait.

A [login page of the application's own](panel.md#login-pages-of-your-own) can check a request before the password, through its `authenticate`, such as against a captcha. A refusal there counts as a failed attempt, and since it comes before the password, it tells nothing about the account either.

**The client's address.** The throttles that count by address read `request.ip()`. Behind a load balancer or a CDN, that is the proxy's address until the application trusts the proxy, and then every user shares one bucket. Name the proxies' networks with `middleware.trust_proxies([..])` in `src/app.rs`, as [Laravel for Rust's middleware guide](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#trusting-proxies) shows. Don't trust `"*"` when the request passes more than one proxy, because `"*"` then reports a proxy's address as the client's. On Laravel Cloud, the framework trusts the proxy in front of the application with no setting.

**Password reset.** [`Panel::password_reset`](panel.md#authentication-pages) gives every request for a link the same answer: an address that no account has, a user whom the access rule refuses, a second request within a minute of a link, and an email that fails to queue all read as a link sent. The failure to queue goes to the application's error reporting instead of the page, so neither the answer nor its timing tells who has an account. A reset link works once and expires after 60 minutes, and the reset ends the user's other sessions. Over its limit, the page keeps its form and names the wait, as the login does.

**Email verification.** `Panel::email_verification` keeps a user whose address is unverified on its prompt, and gives a request that expects JSON a `403`.

**Search engines.** Every panel page carries `noindex, nofollow`.

**Error details.** When a write fails with a server error, a toast says so. Only while `APP_DEBUG` is on does it show the error's message and where in the code it arose, so production runs with `APP_DEBUG` off (see [Deployment](deployment.md#the-environment)).

The panel uses the application's session and guard, so a user who logs in to the panel is logged in to the application too.

## Authorization

**A resource can't exist without a complete policy.** `#[halogen::resource(model = Post, policy = PostPolicy)]` calls each policy method by name, so a method the policy lacks fails the build with its name. The resource asks:

- `view_any` before the list and its endpoints, and `create` before a create;
- `update` of the record before the edit page and each update, and `delete` of the record before a delete;
- `update` before the View page, or `view` when the resource sets `view = true`;
- `view`, `update` and `delete` of each row of the list, to decide which links the row offers.

The policy judges the record as it stands before the write. A rule about what the user writes, such as who may become a post's owner, goes in the resource's [`rules`](resources.md#rules-that-need-the-user).

**Nothing is authorized once for good.** The access rule runs on each request of a logged-in user, so someone whose access is revoked is out by their next click. Every page, endpoint and action repeats its own check on each request as well: a schema page asks its `policy`, a custom page its `authorize`, a relation manager the related resource's policy, a widget its `can_view`, and a table widget its resource's `view_any`. A [live field](fields.md#live-fields)'s request passes the check that saving its page would: `create` on the create page, and on the edit page `update` of the record, which it finds within the query scope.

**Every action carries its own authorization.** An action is a type whose `authorize` method is required, so none exists unauthorized. Before an action runs, the panel looks its record up within the resource's query scope and confirms that the record offers the action to the user. A [bulk action](actions.md#bulk-actions) asks for each selected record, and passes over the records it refuses instead of failing the whole selection. A toast's button that [runs a record action](actions.md#notification-actions) posts to that action's own endpoint, so it passes the same checks as the record's own trigger, whoever the toast reached.

**A field can belong to some users only.** [`visible_to` and `editable_by`](fields.md#who-sees-and-changes-a-field) take a policy method, which the server asks both as it builds the page and as it validates a save. For anyone else, the page omits the field and its value, or shows it read-only, and a save neither validates nor writes it.

Test authorization through the panel's own routes, once with a user of each role: `halogen::testing` sends a resource's requests and asserts on what each user sees and may do (see [Testing](testing.md)). The application's own routes, jobs and commands bypass the panel, and need checks of their own.

## Scoping queries

A resource's [`query`](resources.md#scoping-the-records) bounds every read of its records: the list and its exports, the bulk actions, the View and edit pages, the actions and the writes. A record outside it answers `404`, as does a route key that doesn't parse as the model's key type.

Every relationship whose related model has a resource stays inside that resource's scope:

- A relationship select lists only the related records that the user's scope holds, and a create or update that submits another key fails on the field, whether or not the user may list the related records.
- A relationship entry on the View page lists only the related records in that scope, and nothing at all for a user whom the related resource's policy refuses `view_any`.
- A relation manager follows the related resource's scope and policy, as an import's updates do.

No column name reaches the database from the query string: a list sorts, searches and filters only by the columns that its table declares for each.

## Model attribute exposure

A page never receives a model as it is. For each resource, `#[halogen::resource]` generates a struct of the route key, the record's title and the columns that its table or form shows, and pages receive their records as that struct. A column that the resource doesn't declare has no field there, so no page can leak it. A field that the built table or form hides from the user, as `visible_to` does, is dropped at run time. Passwords never leave the server, and the model's `#[serde(skip)]` fields never enter the struct. The user that each page shares is a typed `PanelUser`, not the serialized model.

`without_projection` on a resource sends whole records instead, as the model serializes them, so keep secrets out of the model's JSON before reaching for it.

## Validating user input

Every write is validated on the server, with Laravel for Rust's validator and the rules of the form's typed fields; checks in the browser only save the user a round trip. Each field decodes its input as its column's type, so a value of the wrong type is a field error, never a write (see [Validation](fields.md#validation)). The login pages' forms are validated the same way, with their own fields' rules, before any account is looked up.

Every URL the panel turns into a link passes a scheme allow-list, once in Rust and once in the browser: a URL action's, a record URL, an entry's, a notification action's, and the links and images of the rich editor. Relative URLs pass, as do `http`, `https`, `mailto` and `tel`, read the way a browser parses them, so a `javascript:` URL hidden behind spaces, tabs or capitals is still refused. The list stops script, not foreign hosts: build the links that must stay inside the application from its routes.

`Panel::colors`, `Panel::font`, `Panel::theme`, `Panel::icons` and the props of custom components and render hooks are configuration. The render hooks of the document and of the login form render for guests too, so their props are public, as is everything that a login page's form shows; everything else reaches only the users whom the panel admits. The builders reject values that could escape the CSS they write:

- A brand color of `Colors` must parse as an opaque CSS color, which the panel writes back as its own hex.
- A `ThemeColor` rejects `;`, `{`, `}`, `<` and `>`.
- A font family rejects those characters, quotes and backslashes.

Each of them panics on a value it rejects, so check a user's colors and fonts against what the application supports before they reach a builder.

## HTML sanitization

Each save of the [rich editor](fields.md#files-and-rich-content) is sanitized on the server against an allow-list of the elements, attributes and URL schemes that the editor itself produces. The stored content is safe whatever the browser sends: a `<script>`, an `onerror` attribute or a `javascript:` link doesn't survive.

A notification's [`markdown_body`](actions.md#results-and-notifications) renders to HTML on the server and passes the same allow-list before it leaves, so a body built from what a user wrote, such as a reader's name, can't run script in a toast or in the drawer of notifications.

The Markdown editor keeps Markdown exactly as written, raw HTML and all. Its preview goes through DOMPurify; wherever the application renders that Markdown itself, it sanitizes it there.

## Stale writes

The edit and View pages carry each record's version. An update that finds the record changed since its page loaded writes nothing, and offers the user a merge of the changes (see [Stale saves](resources.md#stale-saves)). That spares colleagues from overwriting each other's work, but it guards nothing: the server doesn't require the version, and a client that omits it writes regardless.

## File uploads and rich editor attachments

A file field sends each file ahead of the save, to `{panel}/uploads`, which checks the user's right to write before it checks the file against the field's rules:

- on the create page, the policy's `create` must allow the user;
- on the edit page, which names its record, the record must be in the user's query scope and the policy's `update` must allow them;
- on either page, the user must be allowed to change the field.

A user who may only read records uploads nothing.

A user uploads at most 60 files a minute. [`Panel::max_pending_upload_bytes(bytes)`](panel.md#requests-and-writes) bounds the combined size of a user's uploads that no save has claimed yet, and refuses an upload past it with a `422`. With the bound set, a user's uploads are serialized by a lock in the application's cache, so parallel uploads can't each count the same pending bytes.

The upload answers with a token, which the form submits in the file's place: the upload's path, its field and the session's CSRF token, encrypted with the application's key and good for 24 hours. A save takes a token only from its own session and for the same field, or a path that the edited record holds already, so nobody can make a save keep another user's upload or point a field at an arbitrary file on the disk. Uploads wait on the panel's [files disk](#exports-and-imports), and the scheduled `halogen:prune` removes those that no save claimed within a day.

Files on a private disk are shown through signed URLs that expire after 30 minutes. The rich editor's images always follow the upload rules: each image's `data-id` must be a token that the session uploaded for that field, or an image that the record holds already, or the save fails with a `422`. [Deployment](deployment.md#uploads-and-files) covers where the files live.

## Exports and imports

**Formula injection.** Spreadsheets read a cell that begins with `=`, `+`, `-`, `@`, a tab or a carriage return as a formula. A CSV export, and an import's file of failed rows, put a single quote before every such cell, signed numbers such as `-5` excepted. An XLSX export writes text and numbers, and never a formula. `ExportColumn::without_formula_injection_protection()` exempts a column whose values are all trusted.

**Exports** begin with a `POST` to `{panel}/{resource}/exports`, whose body carries the list's query string, and pick their records as the list does: within the resource's scope, under its policy's `view_any`, and by the search, filters and sort that the table declares.

- A streamed export answers with a signed link to `{panel}/{resource}/exports/streams/{token}`. The link works once, for five minutes, and only for the user who started the export, even when two requests for it race. The download reads the records afresh, and checks the panel's access rule again before it sends a byte.
- A queued export checks the access rule in each of its jobs. Its file lands in its user's own directory for its resource, and only that user's download through that resource reaches it, as long as the policy's `view_any` still lets them list the records. Only the notification sent to that user links to it.

**Imports** pass each row through the resource's form, as the create and edit pages do: the form's rules validate it, the policy's `create` or `update` authorizes it, the query scope bounds the records it may update, and the hooks and write events run. A row that fails any of these lands in the failures' file with its reason, and the rest are written. Each job checks the panel's access rule again before it writes, and runs no more than once, so no row is written twice. The failures' file is held as a queued export's file is.

**Private files.** Uploads awaiting a save, queued exports' files, and imports' rows and failures live on the panel's files disk, [`Panel::files_disk("local")`](panel.md#requests-and-writes), which defaults to the application's default disk, or on the disk that an export's or import's `file_disk(..)` names. The panel hands them out only through its own authorized downloads, so it won't boot when one of those disks is unconfigured or public: the `public` disk, a local disk marked `public()`, a public Laravel Cloud bucket, or a read-through disk over any of these. `Panel::allow_public_files_disk()` lifts the check. An S3 bucket's policy, which decides who reaches its files, is out of the panel's sight, so keep such a bucket private.

Schedule [`halogen:prune`](deployment.md#uploads-and-files). It removes the uploads that no save claimed within a day, and the export and import files older than a week. Each file it can't remove is reported, and the command exits with a failure, so a failed removal never fails a user's upload. [Exports and imports](resources.md#exports-and-imports) shows how a resource adds them.

## CSRF and throttling

Every write passes Laravel for Rust's `PreventRequestForgery`, which waves every `GET` through, so no endpoint that writes or starts work answers a `GET`: an export starts with a `POST`, as an action runs with one. When a request's token has expired, a toast asks the user to try again, and the form keeps what they typed.

The panel encrypts its cookies, except the three that the browser writes itself: `appearance`, the chosen theme; `prefers_color_scheme`, the system's color scheme; and `sidebar_state`, whether the sidebar is collapsed.

Every endpoint that a user could repeat to wear down an account or the server is throttled:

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
| Uploads | 60 a minute for each user; past it a `429` |
| [Violation reports](#violation-reports) | 60 a minute from each address, of at most 64 KB each |

The login pages answer a throttled attempt as invalid input, rather than with a `429`, so that the user stays on the form with what they typed and reads the wait beside the field.

## Processing caps

One request can ask the panel for only so much work, so a crafted query string or payload can't tie up the server:

| What | Cap |
|---|---|
| Records a bulk action runs on, `Table::max_selectable_records` | 1,000; a larger selection runs on none |
| Records a page holds | 100 |
| A search | 1,000 characters, split into at most 50 words |
| Values of one filter | 1,000 |
| Items a repeater or builder processes, `max_items_for_processing` | 500 |
| Values of a multiple select, a `belongs_to_many` select, a checkbox list or a tags input, `max_items_for_processing` | 500; more is a `422` on the field before any value is read. A `belongs_to_many` field's keys are de-duplicated, and those that the record doesn't link yet are checked with one `in (..)` query |
| Items a repeatable entry processes | 1,000 |
| Rows a streamed export writes, `ExportAction::max_rows` | 50,000, within the 5 minutes of `timeout`; a longer list is queued, or refused when the panel has no database notifications |
| Rows an import file holds, `ImportAction::max_rows` | 10,000; a longer file is refused before any row is written |

## History encryption

Browsers keep every Inertia page in their history, props and all. The panel encrypts that history and drops the key at logout, so the records a page showed can't come back from the history once the user has logged out. Browsers encrypt only in a secure context, which is HTTPS or `localhost`. `Panel::without_history_encryption()` switches the encryption off.

## Content Security Policy

Each response of the panel carries a strict Content Security Policy, whose nonce changes with every request:

```text
default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
frame-ancestors 'self'
```

**Scripts.** A script runs only with the request's nonce, or when such a script loads it, through `'strict-dynamic'`; that is how an [asset module](plugins.md#asset-modules) runs with no source of its own. There is no `'unsafe-eval'`: the panel runs its forms' conditions through an interpreter, never as code. The nonce goes on the bundle's `<script>`, the import map, the module preloads, the colors' `<style>` and a `csp-nonce` meta tag. The middleware of `Panel::middleware` runs once the policy is in place, so it can read the nonce with `laravel::view::csp_nonce()` for a script of its own.

**Styles.** Stylesheets come from the panel's origin: Halogen's, or the [custom theme](panel.md#custom-theme) that stands in for it, the fonts' stylesheet beside it, and those of `Panel::font`. A `<style>` element that the panel adds while it runs carries the nonce that the page's `<meta property="csp-nonce">` holds for the whole document. UI SDK, which the panel's components are built on, reads that tag itself for the CSS its components need; the progress bar, Inertia's error dialog, the chart's colors and the rich editor get the same nonce from the panel's script. `'unsafe-inline'` applies to `style` attributes alone, in `style-src-attr`: the components position and size what they draw with them, and a nonce can't apply to an attribute.

A component of an asset module that adds its own `<style>` element gives it the same nonce, `document.querySelector('meta[property="csp-nonce"]').nonce`, or the browser drops it.

In debug mode, the framework's error page for a server error is sent without the policy, because its inline script and styles have no nonce. A server error during a visit still opens Inertia's error dialog under the page's policy, so its details are in the log, or on a full page load.

`content_security_policy` allows the sources that the application's own content needs, such as a CDN that serves its users' avatars:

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

The directives that `Directive` names are `ScriptSrc`, `StyleSrc`, `ImgSrc`, `FontSrc`, `ConnectSrc`, `MediaSrc`, `FrameSrc`, `WorkerSrc` and `FrameAncestors`; a `StyleSrc` source goes into both `style-src` and `style-src-elem`. `add` panics on an empty source or one that holds whitespace, `;` or `,`, on `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` or `*` in `script-src`, and on `'unsafe-inline'` in `style-src`. Halogen's end-to-end tests fail on any violation the browser reports.

### Violation reports

With `report_to_panel()`, browsers report each violation to the panel's own `POST {panel}/csp-reports`. The route logs it at the `warn` level: the page's path, the directive, the refused source's origin and where the violation happened, and never the page's query string or a sample of the refused code. Browsers send reports without cookies or a CSRF token, so the route needs neither; it takes at most 60 reports a minute from an address, of at most 64 KB each. `report_to("https://reports.example.com/csp")` sends them to a reporting service instead. Either way, the policy names the endpoint twice: in `report-to`, which the `Reporting-Endpoints` header defines, and in `report-uri`, for browsers without the Reporting API.

### Rolling out a stricter policy

Before a change that might make the policy refuse something the panel shows, such as an asset module that adds `<style>` elements, or a source you plan to drop, run the policy in report-only mode:

1. Send it with `report_only()`, as `Content-Security-Policy-Report-Only`, with its reports going to `report_to_panel()` or `report_to(..)`. Browsers then refuse nothing, and report what they would have refused.
2. Work through every page for a while, as the staff do, and read the reports, each of which names a directive and the source it would refuse.
3. Fix each source, by giving its `<style>` the nonce or by allowing its origin with `add`, until no more reports arrive.
4. Drop `report_only()`, and leave the reports on to catch what a later change breaks.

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

Wherever something belongs in a security trail, the panel dispatches an event of `halogen::events` and logs it through `tracing`. Each event carries the panel's path, and none carries a password or a record's values:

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

A `#[listener]` hears them as it hears any event, to keep an audit trail or to alert on a burst of `LoginFailed`. A listener that fails is reported, and the request goes on. [`assert_security_event`](testing.md#security-events) asserts them in tests. Laravel for Rust 0.2 dispatches no authentication events of its own ([laravel/rust-framework#411](https://github.com/laravel/rust-framework/issues/411) tracks them), so the panel dispatches these from its own handlers.

## The boot check

As the application boots, the panel inspects its resources, pages and plugins, and refuses to serve a panel that would misbehave. The boot fails with the list of every problem found: two resources or pages with one slug, a slug that a route of the panel's own or one of its login pages takes, a login page's slug that isn't a single path segment, an empty label, a relationship whose related model has no resource to scope and authorize its records, a relationship select of a column that no relation of the model holds, a form field that its resource can't save, a create that could leave a required column out, or an invalid `regex`. The `panel_boots` test that `halogen:install` writes runs the same checks under `cargo test` (see [Testing](testing.md#the-boot-check)).

The boot check reads the code; [`halogen:doctor`](deployment.md#checking-a-release) reads the database and the configuration. Its findings include a `.unique()` field whose column lacks a unique index of its own, which two simultaneous saves could both pass, `any_user` outside `local` and `testing`, `without_history_encryption` and `allow_public_files_disk`.

## Reporting a vulnerability

Report vulnerabilities privately, as [`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md) describes.
