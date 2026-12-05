# Security

- [Introduction](#introduction)
- [Authorization](#authorization)
- [Scoping queries](#scoping-queries)
- [Validating user input](#validating-user-input)
- [HTML sanitization](#html-sanitization)
- [Panel access](#panel-access)
- [Model attribute exposure](#model-attribute-exposure)
- [History encryption](#history-encryption)
- [Stale writes](#stale-writes)
- [CSRF and throttling](#csrf-and-throttling)
- [Processing caps](#processing-caps)
- [File uploads and rich editor attachments](#file-uploads-and-rich-editor-attachments)
- [Exports and imports](#exports-and-imports)
- [Security events](#security-events)
- [Content Security Policy](#content-security-policy)
- [The boot check](#the-boot-check)
- [Reporting a vulnerability](#reporting-a-vulnerability)

## Introduction

This page sums up what Halogen protects by default and what stays your application's job, and links to the page that documents each feature.

Halogen's defaults are stricter than Filament's, and its typed builders enforce many of them when your code compiles or when the panel boots, rather than when a user meets them. What you pass to the builders, such as a URL action's closure, a custom component's props or a color, is your application's configuration, which Halogen trusts: validate any part of it that a user controls before it reaches a builder.

## Authorization

**Every resource has a policy, and every policy method exists.** `#[halogen::resource(model = Post, policy = PostPolicy)]` calls the policy's methods directly, so a missing one is a compile error that names it:

- the list and its endpoints check `view_any`, and a create checks `create`;
- the edit page and each update check `update` on the record, and a delete checks `delete`;
- the View page checks `update`, or the policy's `view` when the resource sets `view = true`;
- the list receives the abilities that the policy allows on each row, `view`, `update` and `delete`, and shows only the matching links.

The policy sees the record as it was before the write. A rule on the values a user writes, such as a post's owner, belongs in the resource's [`rules`](resources.md#rules-that-need-the-user).

**Every request checks again.** The panel's access rule, the policy method that `Panel::new` takes, runs on every request of a logged-in user, so a user who loses access is out on their next click. Each page, endpoint and action also checks its own authorization on each request: a schema page its `policy`, a custom page its `authorize`, a relation manager the related resource's policy, a widget its `can_view`, and a table widget its resource's `view_any`.

**Actions authorize themselves.** An action is a type whose `authorize` method is required, so an action can't exist without its authorization. A run finds the record in the resource's query scope and checks that the record offers the action to the user before it runs. A [bulk action](actions.md#bulk-actions) authorizes each selected record, and skips those it doesn't allow rather than failing the selection.

**Fields can be limited to some users.** [`visible_to` and `editable_by`](fields.md#who-sees-and-changes-a-field) take a policy method, which the server calls when it builds the page and again when it validates: for any other user, the page leaves the field and its value out, or shows it read-only, and the save neither validates nor writes it.

Test authorization end to end, with a user of each role, through the panel's routes: `halogen::testing` sends a resource's requests and asserts on what each user sees and may do (see [Testing](testing.md)). Your own routes, jobs and commands don't pass through the panel, so they need their own checks.

## Scoping queries

A resource's [`query`](resources.md#scoping-the-records) scopes every read: the list, its exports, bulk actions, the View and edit pages, the actions and the writes. A record outside the scope is a `404`, and so is a key that doesn't parse as the model's route key type.

The scope also bounds the relationships whose related model has a resource. A relationship select offers only the records in the related resource's scope for the user, and a create or update that writes any other key is a field error, whether or not the user may list the related records. A relationship entry of the View page shows only the related records in that scope, and none to a user whom the related resource's policy doesn't allow to `view_any`. A relation manager's records keep to the related resource's scope and policy, and so do an import's updates.

The columns that a list may be sorted, searched and filtered by are the ones its table declares so; the query string never names a column directly.

## Validating user input

Every write is validated on the server, with Laravel for Rust's validator and the rules of the form's typed fields; the browser's checks are a convenience. Each field decodes its input as its column's type, so a value of another type is a field error rather than a write (see [Validation](fields.md#validation)).

The URLs that the panel links to from your data pass a scheme allow-list, in Rust and again in the browser: a URL action's, a record URL, an entry's, a notification action's, and the rich editor's links and images. Relative URLs, `http`, `https`, `mailto` and `tel` pass, as a browser parses them, so a `javascript:` URL hidden behind spaces, tabs or capitals is refused. The allow-list stops script and nothing else: it doesn't check that a host is yours, so build links that must stay in your application from your routes.

`Panel::colors`, `Panel::font`, `Panel::theme`, `Panel::icons` and the props of a custom component or a render hook are configuration. A render hook of the document or of the login form renders for guests too, so its props are public; the others reach only the users that the panel lets in. A brand color of `Colors` must parse as an opaque CSS color, which the panel writes back as a hex of its own; a `ThemeColor` refuses `;`, `{`, `}`, `<` and `>`, and a font's family a quote and a backslash too, which would break out of their declarations. Each panics on what it refuses, so validate a user's colors and fonts against what you support before they reach a builder.

## HTML sanitization

The [rich editor](fields.md#files-and-rich-content)'s content is sanitized on the server on every save, against an allow-list of the elements, attributes and URL schemes that the editor writes, so the stored content is safe whatever the browser sends: a `<script>`, an `onerror` attribute or a `javascript:` link is dropped.

The Markdown editor stores Markdown as written, which may hold raw HTML, as Filament's does. Its preview renders through DOMPurify; sanitize the Markdown wherever you render it yourself.

## Panel access

- **Who may log in.** `Panel::new` takes the access rule. The `AdminPolicy::view_panel` that `halogen:install` writes lets users with a verified email address in, and only while `APP_ENV` is `local` or `testing`, so your tests reach the panel and a fresh install fails closed in production until you write your rule (see [Installation](installation.md#who-may-enter-the-panel)). `any_user` lets every logged-in user in and is for development only.
- **Login.** A user whom the rule denies gets the message of a wrong password, so the login page doesn't reveal who has an account. Failed attempts are throttled in two buckets: five a minute for one login from one IP address, and five a minute from one IP address whatever the login, so that an address can't try one password on many accounts. [`Panel::login_rate_limit(Limit::per_minute(n))`](panel.md#authentication-pages) changes the second. A success counts in neither, so staff who share an office's address don't lock each other out. The attempts of one address take turns, through a lock of the application's cache, from the check to the count, so attempts sent at once can't all pass the buckets before the first failure counts.
- **The client's address.** The throttles that count by IP address read `request.ip()`. Behind a load balancer or a CDN, that is the proxy's address unless you trust the proxy, and every user then shares one bucket. List your proxies' networks with `middleware.trust_proxies([..])` in `src/app.rs`, as [Laravel for Rust's middleware guide](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#trusting-proxies) explains, and never trust `"*"` when more than one proxy forwards the request.
- **Password reset.** [`Panel::password_reset`](panel.md#authentication-pages) gives every request the same answer, so it doesn't reveal who has an account either. A link works once, for 60 minutes, and a reset logs the user out of their other sessions.
- **Email verification.** `Panel::email_verification` holds a user whose email address isn't verified on the prompt, and a request that expects JSON gets a `403`.
- **Search engines.** Every page of the panel carries `noindex, nofollow`.
- **Error details.** A write that fails with a server error shows a toast. Only while `APP_DEBUG` is on does the toast tell the error's message and the place in the code it came from, so keep `APP_DEBUG` off in production (see [Deployment](deployment.md#the-environment)).

The session and its guard are your application's, so logging in to the panel logs the user in to your application too.

## Model attribute exposure

Records reach the browser projected: each page receives a struct that `#[halogen::resource]` generates with only the route key, the record title and the columns that its table or form shows. A column that the resource doesn't declare has no field in the struct, so it can't reach a page, and a field that the built table or form doesn't show, such as one that `visible_to` denies the user, is left out at run time. Password fields are never sent, and the model's `#[serde(skip)]` fields never reach the struct. The user that every page shares is a typed `PanelUser`, never the serialized model.

The resource argument `without_projection` sends the pages whole records, as the model serializes them. Keep secrets out of the model's JSON before you use it.

## History encryption

The browser keeps each Inertia page, with its props, in its history. The panel encrypts that history, and logging out clears its key, so the records a page showed can't be restored from the history after logout. The browser encrypts only in a secure context, over HTTPS or on `localhost`. `Panel::without_history_encryption()` turns it off.

## Stale writes

Each record that the edit and View pages show carries a version, and an update that finds the record changed since writes nothing and lets the user merge (see [Stale saves](resources.md#stale-saves)). It keeps users from overwriting each other's work. It doesn't protect the record from a client that leaves the version out, which the server doesn't require.

## CSRF and throttling

Every write of the panel passes Laravel for Rust's `PreventRequestForgery`, which lets every `GET` through, so nothing that writes or starts work answers a `GET`: starting an export is a `POST`, as running any action is. An expired token gets a toast that asks the user to try again, and the form keeps its values. The panel's cookies are encrypted, except those that the browser writes: `appearance`, which holds the theme, `prefers_color_scheme`, the system's color scheme, and `sidebar_state`, whether the sidebar is collapsed.

| What | Limit |
|---|---|
| Login | 5 failed attempts a minute for one login and IP address, and 5 a minute for one IP address, `Panel::login_rate_limit` |
| Password reset | 2 requests and 2 resets a minute |
| Email verification | 2 links sent a minute |
| The current password, when the profile asks for it | 5 attempts a minute |
| Live validation (Precognition) and [live fields](fields.md#live-fields) | 60 requests a minute for each user, the two together |
| An action with `rate_limit(n)` | `n` runs a minute for each user, and on each record for a record action. Above it the action doesn't run, and the answer is a `429` with a toast |
| Export starts | 10 a minute for each user, across the panel's resources; above it a `429` with a toast |
| Import starts | 5 a minute for each user, across the panel's resources; above it a `429` with a toast |
| Uploads | 60 a minute for each user; above it a `429` |

## Processing caps

The panel caps what one request may ask it to process, so a crafted query string or payload can't run away with the server:

| What | Cap |
|---|---|
| Records a bulk action runs on, `Table::max_selectable_records` | 1,000; a larger selection runs on none |
| Records a page holds | 100 |
| A search | 1,000 characters, split into at most 50 words |
| Values of one filter | 1,000 |
| Items a repeater or builder processes, `max_items_for_processing` | 500 |
| Values of a multiple select, a `belongs_to_many` select, a checkbox list or a tags input, `max_items_for_processing` | 500; more is a `422` on the field before any value is read. A `belongs_to_many` field's keys are de-duplicated, and those the record doesn't link already are checked with one `in (..)` query |
| Items a repeatable entry processes | 1,000 |
| Rows a streamed export writes, `ExportAction::max_rows` | 50,000, within the 5 minutes of `timeout`; a larger list is queued, or refused without database notifications |
| Rows an import file holds, `ImportAction::max_rows` | 10,000; a larger file is refused before any row is written |

## File uploads and rich editor attachments

A file field uploads each file before the save, to `{panel}/uploads`, which checks that the user may write it before it validates the file with the field's rules: on the create page, that the policy's `create` allows them; on the edit page, which names its record, that the record is in their query scope and the policy's `update` allows them; and on either, that they may change the field. A user who may only view the records can't upload.

Each user uploads at most 60 files a minute. [`Panel::max_pending_upload_bytes(bytes)`](panel.md#requests-and-writes) caps the bytes of a user's uploads that no save has taken yet, above which an upload is a `422`; with it, a user's uploads take turns through a lock of the application's cache, so uploads sent at once can't each count the same pending bytes.

The answer to an upload is a token that the form submits in the file's place: the upload's path, its field and the session's CSRF token, encrypted with the application's key and valid for 24 hours. A save takes only a token of its own session for the same field, or a path that the edited record already holds, so a user can't make a save store another user's upload or point a field at any file on the disk. The uploads wait on the panel's [files disk](#exports-and-imports), and the scheduled `halogen:prune` deletes those that no save took within a day.

A file on a private disk is shown through a signed URL that lasts 30 minutes. The rich editor's images take the same tamper protection, which is always on: each image's `data-id` must be a token that the session uploaded for the field, or an image that the record already holds, or the save is a `422`. [Deployment](deployment.md#uploads-and-files) covers where the files live.

## Exports and imports

**Formula injection.** A spreadsheet runs a cell that starts with `=`, `+`, `-`, `@`, a tab or a carriage return as a formula. Every cell of a CSV export, and of an import's file of failed rows, that would start one gets a single quote in front, except a number with a sign, such as `-5`. An XLSX export writes text and numbers, never formulas. `ExportColumn::without_formula_injection_protection()` opts out a column that holds only trusted values.

**Exports** start with a `POST` to `{panel}/{resource}/exports`, with the list's query string in the body, and select the records as the list does: through the resource's scope, its policy's `view_any`, and the search, filters and sort that the table declares. A streamed export answers with a signed link to `{panel}/{resource}/exports/streams/{token}`, which works once, within five minutes, for the user who started it, even when two visits arrive at once. The records are read again there, and the panel's access rule is checked again before the first byte. Each job of a queued export checks the rule too. A queued export's file sits in its user's own directory for the resource it came from. Only that user's download through that resource reaches it, while the policy's `view_any` still lets them list the records, and only the notification sent to them links to it.

**Imports** write each row through the resource's form, as the create and edit pages do: the form's rules validate it, the policy's `create` or `update` authorizes it, the query scope bounds the records it may update, and the hooks and write events run. A row that fails any of these goes into the failures' file with its reason, and the other rows are written. Each job checks the panel's access rule again before it writes, and runs once at most, so no row is written twice. The failures' file is kept as a queued export's file is.

**Private files.** The uploads that wait for a save, a queued export's file and an import's rows and failures live on the panel's files disk, [`Panel::files_disk("local")`](panel.md#requests-and-writes), which is the default disk unless set, or on the disk that an export's or import's `file_disk(..)` names. The panel serves them only through its own authorized downloads, so it fails to boot when one of these disks isn't configured or is public: the `public` disk, a local disk marked `public()`, a public Laravel Cloud bucket, or a read-through disk over one of them. `Panel::allow_public_files_disk()` opts out. An S3 bucket's policy, which the panel can't read, decides for its files, so keep that bucket private. Schedule [`halogen:prune`](deployment.md#uploads-and-files): it deletes the uploads that no save took within a day and the export and import files older than a week, and reports each file it can't delete and exits with a failure, so a delete error never fails a user's upload.

[Exports and imports](resources.md#exports-and-imports) shows how to add them to a resource.

## Security events

The panel dispatches an event from `halogen::events` at each point that a security trail records, and logs it through `tracing` with the panel's path, the user's key or the login typed, and the address, never a password or a record's values:

| Event | When | Logged at |
|---|---|---|
| `LoginFailed` | A wrong password, a login that no account has, or a user whom the access rule denies | `warn` |
| `Lockout` | A login over the throttle of its login or of its address | `warn` |
| `LoggedIn`, `LoggedOut` | A login, a logout | `info` |
| `PasswordResetRequested` | A request for a reset link, whether or not the login has an account | `info` |
| `PasswordReset` | A new password set through a reset link | `info` |
| `AuthorizationDenied` | A `403` to a logged-in user, or a denied save that goes back to its form with a toast, with the request's method and path | `warn` |
| `ExportDownloaded` | A streamed export, or a queued export's file, downloaded | `info` |
| `ImportStarted` | An import queued, with its rows | `info` |

Listen to them as to any event, with `#[listener]`, to write an audit trail or alert on a burst of `LoginFailed`. A listener that fails is reported, and the request goes on. [`assert_security_event`](testing.md#security-events) tests them. Laravel for Rust 0.2 dispatches no authentication events of its own ([laravel/rust-framework#411](https://github.com/laravel/rust-framework/issues/411) tracks them), so the panel dispatches these from its own handlers.

## Content Security Policy

Every response of the panel carries a strict Content Security Policy, with a nonce that changes with each request:

```text
default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
frame-ancestors 'self'
```

Scripts run only with the request's nonce, along with the scripts they load through `'strict-dynamic'`, so an [asset module](plugins.md#asset-modules) needs no source of its own. The policy has no `'unsafe-eval'`: the panel evaluates its forms' conditions with an interpreter, never as code. The nonce reaches the bundle's `<script>`, the import map, the module preloads, the colors' `<style>` and a `csp-nonce` meta tag. The middleware of `Panel::middleware` runs after the policy is set, so it can read the nonce with `laravel::view::csp_nonce()` and give it to a script of its own.

Style elements need the nonce too. The stylesheets come from the panel's origin: Halogen's, or the [custom theme](panel.md#custom-theme) that replaces it, its fonts' and those of `Panel::font`. The `<style>` elements that the components add, the chart's colors, the rich editor's, Base UI's and the progress bar's, carry the nonce that the page's `csp-nonce` meta tag holds for the whole document, and the toasts, Base UI's, take their styles from the stylesheet. Only `style` attributes keep `'unsafe-inline'`, in `style-src-attr`, since the components place and size what they show with them. A component of your asset module that adds a `<style>` element gives it the same nonce, `document.querySelector('meta[property="csp-nonce"]').nonce`, or the browser refuses it.

In debug mode, the framework's error page of a server error goes without the policy, since its inline script and styles carry no nonce. A server error during a visit still shows in Inertia's error dialog, which takes the page's policy, so read its details in the log or on a full page load.

Add the sources that your own content needs, such as the CDN of your users' avatars:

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

`add` panics on a source that holds whitespace, `;` or `,`, on `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` or `*` in `script-src`, and on `'unsafe-inline'` in `style-src`. A `Directive::StyleSrc` source applies to `style-src` and `style-src-elem`. Halogen's end-to-end tests fail on any violation that the browser reports.

### Violation reports

`report_to_panel()` asks browsers to report each violation to the panel's own `POST {panel}/csp-reports`, which logs it at the `warn` level with the page's path, the directive, the refused source and where it happened, never the page's query string or a sample of the refused code. The route takes no session or CSRF token, as browsers send reports without them, and each address sends at most 60 reports a minute, of at most 64 KB each. `report_to("https://reports.example.com/csp")` sends them to a reporting service instead. Either way, the policy names the endpoint in `report-to`, which the `Reporting-Endpoints` header defines, and in the older `report-uri`, which browsers without the Reporting API read.

### Rolling out a stricter policy

Before a change that could refuse what the panel shows, such as an asset module that adds `<style>` elements or a source you mean to drop, roll it out in report-only mode:

1. Send the policy with `report_only()`, as `Content-Security-Policy-Report-Only`, and its reports with `report_to_panel()` or `report_to(..)`. Browsers refuse nothing and report what they would refuse.
2. Use every page for a while, as your staff do, and read the reports: each names the directive and the source that it would refuse.
3. Fix each source, by giving its `<style>` the nonce or adding its origin with `add`, until the reports are quiet.
4. Remove `report_only()`, and keep the reports on to see what a later change breaks.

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

## The boot check

The panel checks its resources, pages and plugins when the application boots, and fails the boot with a list of every problem rather than serving a panel that would misbehave: two resources or pages with one slug, a slug that one of the panel's own routes takes, an empty label, a relationship whose related model has no resource to scope and authorize its records, a relationship select of a column that no relation of the model holds, a form field that a resource can't save, a create that could leave a required column out, or an invalid `regex`. The `panel_boots` test that `halogen:install` writes runs the same checks in `cargo test` (see [Testing](testing.md#the-boot-check)).

The boot check reads the code. [`halogen:doctor`](deployment.md#checking-a-release) reads the database and the configuration: among its findings are a `.unique()` field whose column has no unique index of its own, which two saves at once could both pass, `any_user` outside `local` and `testing`, `without_history_encryption` and `allow_public_files_disk`.

## Reporting a vulnerability

Report a vulnerability privately, as [`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md) says.
