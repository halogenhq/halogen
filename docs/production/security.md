---
title: Security
description: What a panel guards with no code of yours, from the login to the browser's history, where it fails closed, and what stays yours.
type: concept
related:
  - core-concepts/authorization
  - production/csp
  - production/checklist
  - production/observability
  - users-and-access/policies
prerequisites:
  - core-concepts/authorization
---

A panel holds the records your team works on, so most of its defaults are about who may reach them and what may leave the server. This page follows a request from the login to the browser's history: at each step, what Halogen guards with no code of yours, and what it leaves to you. Each feature's own page has the details.

Halogen's typed builders hold many of these rules, so a mistake tends to fail the build or the boot before it reaches a user. Where a rule can only be checked as the request runs, such as which tenant a request is under, it fails closed: a request that can't be placed reaches nothing rather than everything.

## Who gets in

`Panel::new` takes the policy method that decides who may use the panel, and it runs on every request of a logged-in user, so a user whose access is revoked is out at their next click. The `AdminPolicy::view_panel` that `halogen:install` writes admits users only while `APP_ENV` is `local` or `testing`, so a fresh install stays closed in production until you write your own rule. [Decide who may use a panel](../users-and-access/panel-access.md) shows it.

The login gives nothing away and can't be sprayed:

- A user the access rule turns away gets the same answer as a wrong password, so the login never tells who has an account. A password reset answers every request alike, and a failure to queue its email goes to your error reporting, not to the page.
- Failed logins are throttled in two buckets: one login from one address at most five times a minute, and one address at most five times a minute whatever logins it tries. A successful login counts in neither, so colleagues behind one office address never lock each other out.
- Over either bucket, no password is checked, not even a right one, and the form names the seconds to wait.

These throttles count by `request.ip()`, which is the load balancer's address until your application trusts it: [Deploy a panel](deployment.md#trust-the-load-balancer-and-the-hosts) shows how. Every page tells search engines `noindex, nofollow`.

## What a request may reach

Once a user is in, every request is checked again, on its own:

- **Policies.** Every resource has a complete policy: `#[halogen::resource]` calls each policy method by name, so a method the policy lacks fails the build. The list asks `view_any`, a create `create`, an edit or a save `update` of the record, a delete `delete`. A schema page asks its policy, a dashboard and a custom page their `authorize`, a widget its `can_view`.
- **Actions.** An action is a type, and its `authorize` method is required, so no action exists without a check. Before it runs, the panel looks its record up within the resource's query scope and confirms that the record offers the action to the user. A bulk action asks for each selected record.
- **Scope.** Every read of a resource stays within its [`query`](../resources/scoping.md): the list, its search and its exports, the record's pages, the actions and the writes. A record outside it answers `404`. A relationship select, filter or relation manager reaches only the related records the related resource's scope allows, and a relationship whose model has no resource in the panel keeps it from booting.
- **Fields.** A field with `visible_to` or `editable_by` is left out of the page, or shown read-only, for any other user, and a save neither validates nor writes it.
- **Tenants.** In a panel with tenants, a tenant that doesn't exist and one the user doesn't belong to both answer `404`. Every query of a resource carries the tenant's condition before your `query` hook, a create writes the tenant itself, and a resource that doesn't say whose its records are keeps the panel from booting. [Multi-tenancy](../panels/tenancy.md) covers the rest.

Everything you hand a builder is trusted configuration: a URL action's closure, a custom component's props, a custom block's HTML, a brand color. When part of such a value comes from a user, validate it before the builder sees it.

## What leaves the server

No page receives a model as it is. `#[halogen::resource]` generates a struct of the route key, the record's title and the columns the resource shows, and pages receive their records as that struct, so a column the resource doesn't declare can't leak. Passwords and the model's `#[serde(skip)]` fields never enter it. `without_projection` sends whole records, and `halogen:doctor` reports it.

- **History.** Browsers keep every Inertia page in their history, props included. The panel encrypts that history and drops the key at logout, so the records a page showed can't be brought back afterwards. Browsers encrypt only over HTTPS or on `localhost`.
- **Files.** Private files are shown through signed URLs that last 30 minutes, and the panel's own files, uploads waiting for a save and the files of exports and imports, sit on a private disk that the boot checks. [Store uploads and files](files.md) explains the disks.
- **Exports.** An export picks its records as the list does, within the scope, the tenant and the export ability. A streamed export's link works once, for five minutes, for the user who started it. A queued export's file is reachable only by its user, while the ability still allows it, and expires after the panel's retention. Every cell a spreadsheet would read as a formula gets a leading quote.
- **Errors.** A failed write's toast shows the error's message and its place in the code only while `APP_DEBUG` is on.

## What comes in

The server validates every write with the typed fields' rules, and each field decodes its input as its column's type, so a value of the wrong type is an error on the field, never a write. The browser's checks only spare the user a round trip.

- **HTML.** The rich editor's content is sanitized on every save, against an allow-list of what the editor itself writes: no `<script>`, no event attribute, no `javascript:` link survives. `rich_content::render` applies the same list to stored content before a page of yours shows it, and notifications' Markdown goes through it too.
- **URLs.** Every URL the panel turns into a link passes an allow-list of schemes, in Rust and again in the browser: relative URLs, `http`, `https`, `mailto` and `tel`. A `javascript:` URL disguised with spaces, tabs or capitals is still refused.
- **Uploads.** A file goes to the panel before the form is submitted, and only for a field the user sees and may change, on a page they may write. The panel checks it by its content, not its name, refuses SVG for images, and answers with an encrypted token tied to the session, the form and the field. A save takes only its own tokens, so nobody can make it keep another user's upload or point a field at an arbitrary file.
- **Caps.** One request can ask for only so much work: 1,000 records for a bulk action, 100 records a page, 500 values for a multiple select or a repeater, a 1,000-character search, 20 MiB and 10,000 rows for an import, and a workbook refused before it unpacks past ten times its size.
- **Forgery and throttles.** Every write passes the framework's CSRF check, so nothing that writes or starts work answers a `GET`, an export included. Live validation, uploads, exports, imports and rate-limited actions each have a per-user throttle.

## What the browser runs

Every response carries a strict [Content Security Policy](csp.md): scripts and style elements run only with the request's nonce, there is no `'unsafe-eval'`, and the panel may be framed by its own origin alone. The panel evaluates its forms' conditions with an interpreter, never as code. Your own sources join through `content_security_policy`, which refuses to weaken the script policy.

## AI clients and the API

An AI client or an API caller acts as a user of the panel, through a personal access token, OAuth 2.1 or an identity provider's grant, and goes through the same handlers, policies, validation and activity log as the user's own clicks. Its credential carries scopes that narrow what the user may do and never widen it. Tokens are stored as SHA-256 hashes and shown in plain text once, a token issued for another resource is refused, and the MCP endpoint refuses an `Origin` that isn't the panel's own or one you allow. [One panel, three doors](../core-concepts/three-doors.md) explains the model.

## What remains yours

The panel's checks hold on the panel's own routes. Your application's own code does its part:

- **Your own routes, jobs and commands** don't go through the panel. They authorize themselves, and in a panel with tenants they narrow their queries with `halogen::tenancy::key`, which fails where no tenant was identified rather than reading every tenant's rows. A model's own finder, such as `Product::find`, reaches every tenant's rows.
- **The production environment**: `APP_DEBUG=false`, a stable `APP_KEY`, HTTPS, trusted proxies and hosts, private buckets. [Production checklist](checklist.md) lists each.
- **Configuration from users**: colors, fonts and HTML you pass to builders. A builder panics on a value it refuses, so check a user's values first.
- **The Markdown editor's content**, stored as the user wrote it. Its preview is sanitized, and wherever your app renders that Markdown, you sanitize it there.
- **Stale saves** are refused when a page sends the record's version, which keeps colleagues from overwriting each other. It isn't a guard: a client that leaves the version out writes anyway, under the same policies.
- **The trail**: the panel dispatches [security events](observability.md#read-the-security-events-in-the-logs); keeping them and alerting on them is your listener's job.

## Why it works this way

Filament closes its panels in production until `canAccessPanel` opens them, as Halogen does, but elsewhere it trusts by default. A missing policy or policy method allows the operation unless you turn on its strict mode, inline editable columns check no policy, caps on list inputs are validation rules you write, and the Content Security Policy header is yours to send. Halogen makes the strict choice the default because a Rust type system and a boot check make strictness cheap: a missing policy method is a compile error, an unscoped relationship or an ownerless tenant resource is a boot error, and a public files disk refuses to start rather than being quietly swapped for another. A loud failure in CI costs a minute; a quiet leak in production costs the records.

The trade-off is that a panel asks more of you up front: a complete policy, an owner for every tenant resource, a private disk. The doctor and the boot check name each, with the fix.

## Reporting a vulnerability

Report a vulnerability privately, through the channel that [`SECURITY.md`](https://github.com/halogenhq/halogen/blob/main/SECURITY.md) describes, never in a public issue.

## See also

- Concept: [Authorization](../core-concepts/authorization.md)
- How-to: [Content Security Policy](csp.md)
- Reference: [Production checklist](checklist.md)
- Reference: [Boot checks and errors](../reference/boot-errors.md)
- Testing: [Test authorization](../testing/authorization.md)
