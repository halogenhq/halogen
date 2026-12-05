# Security

- [Introduction](#introduction)
- [Authorization](#authorization)
- [Scoping queries](#scoping-queries)
- [Model attribute exposure](#model-attribute-exposure)
- [Validating user input](#validating-user-input)
- [HTML sanitization](#html-sanitization)
- [Panel access](#panel-access)
- [History encryption](#history-encryption)
- [CSRF and throttling](#csrf-and-throttling)
- [Processing caps](#processing-caps)
- [Stale writes](#stale-writes)
- [File uploads and rich editor attachments](#file-uploads-and-rich-editor-attachments)
- [Exports and imports](#exports-and-imports)
- [Security events](#security-events)
- [Content Security Policy](#content-security-policy)
- [The boot check](#the-boot-check)
- [Reporting a vulnerability](#reporting-a-vulnerability)

## Introduction

This page describes what Halogen protects on its own and what remains the application's responsibility, with a link to the page that documents each feature in full.

Halogen's defaults are stricter than Filament's, and many of them are enforced by its typed builders, so a mistake surfaces when the code compiles or the panel boots rather than when a user meets it. Halogen treats everything that the application passes to its builders as trusted configuration: a URL action's closure, a custom component's props, a brand color, a font. When a user controls any part of such a value, validate it before it reaches a builder.

## Authorization

**Every resource has a policy, and the policy has every method.** `#[halogen::resource(model = Post, policy = PostPolicy)]` calls the policy's methods directly, so a missing method is a compile error that names it. The resource checks:

- `view_any` for the list and its endpoints, and `create` for a create;
- `update` on the record for the edit page and each update, and `delete` on the record for a delete;
- `update` for the View page, or the policy's `view` when the resource sets `view = true`;
- `view`, `update` and `delete` on each row of the list, whose answers decide which links the row shows.

A policy sees the record as it is before the write. A rule about the values that a user writes, such as who may own a post, belongs in the resource's [`rules`](resources.md#rules-that-need-the-user).

**Every request checks again.** The panel's access rule, the policy method that `Panel::new` takes, runs on every request of a logged-in user, so a user who loses access is out by their next click. Each page, endpoint and action checks its own authorization on every request too: a schema page its `policy`, a custom page its `authorize`, a relation manager the related resource's policy, a widget its `can_view`, and a table widget its resource's `view_any`. A [live field](fields.md#live-fields)'s request is authorized as the save of its page: the policy's `create` on the create page, and its `update` of the record, within the query scope, on the edit page.

**Actions authorize themselves.** An action is a type with a required `authorize` method, so no action exists without its authorization. Before an action runs, the panel finds the record within the resource's query scope and checks that the record offers the action to the user. A [bulk action](actions.md#bulk-actions) authorizes each selected record, and skips the records it doesn't allow rather than failing the whole selection.

**Fields can be limited to some users.** [`visible_to` and `editable_by`](fields.md#who-sees-and-changes-a-field) take a policy method, which the server calls both when it builds the page and when it validates a save. For any other user, the page leaves the field and its value out, or shows it read-only, and the save neither validates nor writes it.

Test authorization end to end through the panel's routes, with a user of each role: `halogen::testing` sends a resource's requests and asserts on what each user sees and may do (see [Testing](testing.md)). The application's own routes, jobs and commands don't pass through the panel, so they need their own checks.

## Scoping queries

A resource's [`query`](resources.md#scoping-the-records) scopes every read of its records: the list and its exports, the bulk actions, the View and edit pages, the actions and the writes. A record outside the scope is a `404`, and so is a route key that doesn't parse as the model's key type.

The scope also bounds every relationship whose related model has a resource:

- A relationship select offers only the records in the related resource's scope for the user, and a create or update that writes any other key is a field error, whether or not the user may list the related records.
- A relationship entry on the View page shows only the related records in that scope, and none to a user whom the related resource's policy doesn't allow to `view_any`.
- A relation manager keeps to the related resource's scope and policy, and so do an import's updates.

The query string never names a database column directly: a list may be sorted, searched and filtered only by the columns that its table declares for it.

## Model attribute exposure

Records reach the browser projected. For each resource, `#[halogen::resource]` generates a struct holding only the route key, the record title and the columns that its table or form shows, and each page receives records of that struct. A column that the resource doesn't declare has no field in the struct and can't reach a page. A field that the built table or form doesn't show to the user, such as one that `visible_to` denies, is left out at run time. Password fields are never sent, and the model's `#[serde(skip)]` fields never enter the struct. The user that every page shares is a typed `PanelUser`, never the serialized model.

The resource argument `without_projection` sends whole records instead, as the model serializes them. Keep secrets out of the model's JSON before using it.

## Validating user input

The server validates every write, with Laravel for Rust's validator and the rules of the form's typed fields; the browser's checks only spare the user a round trip. Each field decodes its input as its column's type, so a value of another type is a field error rather than a write (see [Validation](fields.md#validation)).

Every URL that the panel builds a link from passes a scheme allow-list, in Rust and again in the browser: a URL action's, a record URL, an entry's, a notification action's, and the rich editor's links and images. A relative URL passes, and so do `http`, `https`, `mailto` and `tel`, judged as a browser parses them, so a `javascript:` URL disguised with spaces, tabs or capitals is still refused. The allow-list stops script and nothing more: it doesn't check that a host is yours, so build links that must stay within the application from its routes.

`Panel::colors`, `Panel::font`, `Panel::theme`, `Panel::icons` and the props of custom components and render hooks are configuration. A render hook of the document or of the login form renders for guests too, so its props are public; the rest reach only the users whom the panel lets in. The builders refuse values that could break out of the CSS they write:

- A brand color of `Colors` must parse as an opaque CSS color, and the panel writes it back as a hex of its own.
- A `ThemeColor` refuses `;`, `{`, `}`, `<` and `>`.
- A font family refuses the same characters, as well as quotes and backslashes.

Each of them panics on a value it refuses, so check a user's colors and fonts against what the application supports before they reach a builder.

## HTML sanitization

The server sanitizes the [rich editor](fields.md#files-and-rich-content)'s content on every save, against an allow-list of the elements, attributes and URL schemes that the editor produces. The stored content is safe whatever the browser sends: a `<script>`, an `onerror` attribute or a `javascript:` link is removed.

The Markdown editor stores Markdown as written, raw HTML included, as Filament's does. Its preview renders through DOMPurify; sanitize the Markdown wherever the application renders it itself.

## Panel access

- **Who may log in.** `Panel::new` takes the access rule. The `AdminPolicy::view_panel` that `halogen:install` writes admits users with a verified email address, and only while `APP_ENV` is `local` or `testing`. Tests reach the panel, and a fresh install fails closed in production until you write your own rule (see [Installation](installation.md#who-may-enter-the-panel)). `any_user` admits every logged-in user and is meant for development only.
- **Login.** A user whom the rule denies sees the same message as for a wrong password, so the login page doesn't reveal who has an account. Failed attempts are throttled in two buckets: five a minute for one login from one IP address, and five a minute from one IP address whatever the login, so an address can't try one password against many accounts. [`Panel::login_rate_limit(Limit::per_minute(n))`](panel.md#authentication-pages) changes the second bucket. A successful login counts in neither, so staff who share an office's address don't lock each other out. The attempts of one address take turns through a lock of the application's cache, from the check to the count, so attempts sent at once can't all pass before the first failure is counted.
- **The client's address.** The throttles that count by IP address read `request.ip()`. Behind a load balancer or a CDN, that is the proxy's address unless the application trusts the proxy, and every user then shares one bucket. List the proxies' networks with `middleware.trust_proxies([..])` in `src/app.rs`, as [Laravel for Rust's middleware guide](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#trusting-proxies) explains, and never trust `"*"` when more than one proxy forwards the request.
- **Password reset.** [`Panel::password_reset`](panel.md#authentication-pages) answers every request alike, so it doesn't reveal who has an account either. A reset link works once, within 60 minutes, and a reset logs the user out of their other sessions.
- **Email verification.** `Panel::email_verification` holds a user whose email address isn't verified on its prompt, and answers a request that expects JSON with a `403`.
- **Search engines.** Every page of the panel carries `noindex, nofollow`.
- **Error details.** A write that fails with a server error shows a toast. The toast names the error's message and the place in the code it came from only while `APP_DEBUG` is on, so keep `APP_DEBUG` off in production (see [Deployment](deployment.md#the-environment)).

The session and its guard belong to the application, so logging in to the panel also logs the user in to the application.

## History encryption

The browser keeps each Inertia page in its history, props included. The panel encrypts that history, and logging out clears the key, so the records that a page showed can't be restored from the history after logout. Browsers encrypt only in a secure context, over HTTPS or on `localhost`. `Panel::without_history_encryption()` turns the encryption off.

## CSRF and throttling

Every write of the panel passes Laravel for Rust's `PreventRequestForgery`, which lets every `GET` through, so nothing that writes or starts work answers a `GET`: starting an export is a `POST`, as running an action is. A request with an expired token gets a toast asking the user to try again, and the form keeps its values.

The panel's cookies are encrypted, except the three that the browser writes itself: `appearance`, the chosen theme, `prefers_color_scheme`, the system's color scheme, and `sidebar_state`, whether the sidebar is collapsed.

The panel throttles every endpoint that a user could repeat to wear down an account or the server:

| What | Limit |
|---|---|
| Login | 5 failed attempts a minute for one login and IP address, and 5 a minute for one IP address, `Panel::login_rate_limit` |
| Password reset | 2 requests and 2 resets a minute |
| Email verification | 2 links sent a minute |
| The current password, when the profile asks for it | 5 attempts a minute |
| Live validation (Precognition) and [live fields](fields.md#live-fields) | 60 requests a minute for each user, the two counted together |
| An action with `rate_limit(n)` | `n` runs a minute for each user, and for each record on a record action. Above it the action doesn't run, and the answer is a `429` with a toast |
| Export starts | 10 a minute for each user, across the panel's resources; above it a `429` with a toast |
| Import starts | 5 a minute for each user, across the panel's resources; above it a `429` with a toast |
| Uploads | 60 a minute for each user; above it a `429` |

## Processing caps

The panel caps how much one request may ask it to process, so a crafted query string or payload can't run away with the server:

| What | Cap |
|---|---|
| Records a bulk action runs on, `Table::max_selectable_records` | 1,000; a larger selection runs on none |
| Records a page holds | 100 |
| A search | 1,000 characters, split into at most 50 words |
| Values of one filter | 1,000 |
| Items a repeater or builder processes, `max_items_for_processing` | 500 |
| Values of a multiple select, a `belongs_to_many` select, a checkbox list or a tags input, `max_items_for_processing` | 500; more is a `422` on the field before any value is read. A `belongs_to_many` field's keys are de-duplicated, and those that the record doesn't already link are checked with one `in (..)` query |
| Items a repeatable entry processes | 1,000 |
| Rows a streamed export writes, `ExportAction::max_rows` | 50,000, within the 5 minutes of `timeout`; a larger list is queued, or refused when the panel has no database notifications |
| Rows an import file holds, `ImportAction::max_rows` | 10,000; a larger file is refused before any row is written |

## Stale writes

Each record on the edit and View pages carries a version. An update that finds the record changed since the page loaded writes nothing and lets the user merge the changes (see [Stale saves](resources.md#stale-saves)). This keeps colleagues from overwriting each other's work. It is not a security boundary: the server doesn't require the version, so a client that leaves it out writes regardless.

## File uploads and rich editor attachments

A file field uploads each file before the form is saved, to `{panel}/uploads`. That endpoint checks that the user may write the file before it validates the file against the field's rules: on the create page, that the policy's `create` allows them; on the edit page, which names its record, that the record is in their query scope and the policy's `update` allows them; and on either page, that they may change the field. A user who may only view records can't upload.

Each user uploads at most 60 files a minute. [`Panel::max_pending_upload_bytes(bytes)`](panel.md#requests-and-writes) caps the total size of a user's uploads that no save has taken yet, and an upload beyond it is a `422`. With that cap set, a user's uploads take turns through a lock of the application's cache, so uploads sent at once can't each count the same pending bytes.

An upload answers with a token, which the form submits in place of the file: the upload's path, its field and the session's CSRF token, encrypted with the application's key and valid for 24 hours. A save accepts only a token from its own session for the same field, or a path that the edited record already holds, so a user can't make a save store someone else's upload or point a field at an arbitrary file on the disk. Uploads wait on the panel's [files disk](#exports-and-imports), and the scheduled `halogen:prune` deletes those that no save took within a day.

A file on a private disk is shown through a signed URL that lasts 30 minutes. The rich editor's images are always held to the same rule: each image's `data-id` must be a token that the session uploaded for that field, or an image that the record already holds, or the save is a `422`. [Deployment](deployment.md#uploads-and-files) covers where the files live.

## Exports and imports

**Formula injection.** A spreadsheet treats a cell that starts with `=`, `+`, `-`, `@`, a tab or a carriage return as a formula. Every such cell of a CSV export, and of an import's file of failed rows, gets a single quote in front, except a signed number such as `-5`. An XLSX export writes text and numbers, never formulas. `ExportColumn::without_formula_injection_protection()` opts out a column that holds only trusted values.

**Exports** start with a `POST` to `{panel}/{resource}/exports`, carrying the list's query string in its body, and select the records as the list does: through the resource's scope, its policy's `view_any`, and the search, filters and sort that the table declares.

- A streamed export answers with a signed link to `{panel}/{resource}/exports/streams/{token}`, which works once, within five minutes, for the user who started it, even when two requests for it arrive at once. The download reads the records again and checks the panel's access rule again before its first byte.
- A queued export checks the access rule in each of its jobs. Its file sits in its user's own directory for the resource it came from, and only that user's download through that resource reaches it, while the policy's `view_any` still lets them list the records. Only the notification sent to that user links to it.

**Imports** write each row through the resource's form, as the create and edit pages do: the form's rules validate the row, the policy's `create` or `update` authorizes it, the query scope bounds the records it may update, and the hooks and write events run. A row that fails any of these goes into the failures' file with its reason, and the other rows are written. Each job checks the panel's access rule again before it writes, and runs at most once, so no row is written twice. The failures' file is kept the way a queued export's file is.

**Private files.** The uploads waiting for a save, a queued export's file, and an import's rows and failures live on the panel's files disk, [`Panel::files_disk("local")`](panel.md#requests-and-writes), which is the application's default disk unless set, or on the disk that an export's or import's `file_disk(..)` names. The panel serves them only through its own authorized downloads, so it refuses to boot when one of these disks isn't configured or is public: the `public` disk, a local disk marked `public()`, a public Laravel Cloud bucket, or a read-through disk over one of them. `Panel::allow_public_files_disk()` opts out. The panel can't read an S3 bucket's policy, which decides for its files, so keep that bucket private.

Schedule [`halogen:prune`](deployment.md#uploads-and-files). It deletes the uploads that no save took within a day and the export and import files older than a week, and it reports each file it can't delete and exits with a failure, so a failed delete never fails a user's upload. [Exports and imports](resources.md#exports-and-imports) shows how to add them to a resource.

## Security events

At each point that belongs in a security trail, the panel dispatches an event from `halogen::events` and logs it through `tracing`, with the panel's path, the user's key or the login typed, and the client's address, never a password or a record's values:

| Event | When | Logged at |
|---|---|---|
| `LoginFailed` | A wrong password, a login that no account has, or a user whom the access rule denies | `warn` |
| `Lockout` | A login over the throttle of its login or of its address | `warn` |
| `LoggedIn`, `LoggedOut` | A login, a logout | `info` |
| `PasswordResetRequested` | A request for a reset link, whether or not the login has an account | `info` |
| `PasswordReset` | A password set through a reset link | `info` |
| `AuthorizationDenied` | A `403` to a logged-in user, or a denied save that returns to its form with a toast, with the request's method and path | `warn` |
| `ExportDownloaded` | A streamed export, or a queued export's file, downloaded | `info` |
| `ImportStarted` | An import queued, with its row count | `info` |

Listen to them like any other event, with `#[listener]`, to keep an audit trail or to raise an alert on a burst of `LoginFailed`. A listener that fails is reported, and the request carries on. [`assert_security_event`](testing.md#security-events) tests them. Laravel for Rust 0.2 dispatches no authentication events of its own ([laravel/rust-framework#411](https://github.com/laravel/rust-framework/issues/411) tracks them), so the panel dispatches these from its own handlers.

## Content Security Policy

Every response of the panel carries a strict Content Security Policy, with a nonce that changes on every request:

```text
default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
frame-ancestors 'self'
```

**Scripts** run only with the request's nonce, together with the scripts they load through `'strict-dynamic'`, so an [asset module](plugins.md#asset-modules) needs no source of its own. The policy has no `'unsafe-eval'`: the panel evaluates its forms' conditions with an interpreter, never as code. The nonce is given to the bundle's `<script>`, the import map, the module preloads, the colors' `<style>` and a `csp-nonce` meta tag. The middleware of `Panel::middleware` runs after the policy is set, so it can read the nonce with `laravel::view::csp_nonce()` and give it to a script of its own.

**Styles** follow the same rule. Stylesheets load from the panel's origin: Halogen's, or the [custom theme](panel.md#custom-theme) that replaces it, the fonts' stylesheet beside it, and the stylesheets of `Panel::font`. The `<style>` elements that the panel adds as it runs carry the nonce that the page's `<meta property="csp-nonce">` holds for the whole document: UI SDK, on which the panel's components are built, reads that tag itself for the CSS its components need, and the progress bar, Inertia's error dialog, the chart's colors and the rich editor take the same nonce from the panel's script. Only `style` attributes keep `'unsafe-inline'`, in `style-src-attr`, since the components place and size what they show with them and a nonce can't apply to an attribute. A component of an asset module that adds a `<style>` element must give it the same nonce, `document.querySelector('meta[property="csp-nonce"]').nonce`, or the browser refuses it.

In debug mode, the framework's error page for a server error is sent without the policy, since its inline script and styles carry no nonce. A server error during a visit still shows in Inertia's error dialog, which keeps the page's policy, so read its details in the log or on a full page load.

`content_security_policy` adds the sources that the application's own content needs, such as the CDN of its users' avatars:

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

`Directive` names `ScriptSrc`, `StyleSrc`, `ImgSrc`, `FontSrc`, `ConnectSrc`, `MediaSrc`, `FrameSrc`, `WorkerSrc` and `FrameAncestors`, and a `StyleSrc` source applies to both `style-src` and `style-src-elem`. `add` panics on a source that holds whitespace, `;` or `,`, on `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` or `*` in `script-src`, and on `'unsafe-inline'` in `style-src`. Halogen's end-to-end tests fail on any violation that the browser reports.

### Violation reports

`report_to_panel()` asks browsers to report each violation to the panel's own `POST {panel}/csp-reports`, which logs it at the `warn` level with the page's path, the directive, the refused source and where the violation happened, never the page's query string or a sample of the refused code. The route takes no session or CSRF token, since browsers send reports without them, and accepts at most 60 reports a minute from each address, of at most 64 KB each. `report_to("https://reports.example.com/csp")` sends the reports to a reporting service instead. Either way, the policy names the endpoint in `report-to`, which the `Reporting-Endpoints` header defines, and in the older `report-uri`, for browsers without the Reporting API.

### Rolling out a stricter policy

A change that could make the policy refuse something the panel shows, such as an asset module that adds `<style>` elements or a source you mean to drop, is safest rolled out in report-only mode first:

1. Send the policy with `report_only()`, as `Content-Security-Policy-Report-Only`, with its reports going to `report_to_panel()` or `report_to(..)`. Browsers refuse nothing and report what they would have refused.
2. Use every page for a while, as the staff do, and read the reports: each names the directive and the source it would refuse.
3. Fix each source, by giving its `<style>` the nonce or by adding its origin with `add`, until the reports stop.
4. Remove `report_only()`, and keep the reports on to catch what a later change breaks.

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

When the application boots, the panel checks its resources, pages and plugins, and rather than serve a panel that would misbehave, it fails the boot with a list of every problem it found: two resources or pages with one slug, a slug that one of the panel's own routes takes, an empty label, a relationship whose related model has no resource to scope and authorize its records, a relationship select of a column that no relation of the model holds, a form field that a resource can't save, a create that could leave a required column out, or an invalid `regex`. The `panel_boots` test that `halogen:install` writes runs the same checks under `cargo test` (see [Testing](testing.md#the-boot-check)).

The boot check reads the code. [`halogen:doctor`](deployment.md#checking-a-release) reads the database and the configuration. Among its findings are a `.unique()` field whose column has no unique index of its own, which two simultaneous saves could both pass, `any_user` outside `local` and `testing`, `without_history_encryption` and `allow_public_files_disk`.

## Reporting a vulnerability

Report a vulnerability privately, as [`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md) describes.
