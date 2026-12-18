---
title: Security boundaries and responsibilities
description: Understand the panel defaults that protect records and browser state, and the application choices those defaults depend on.
type: explanation
related:
  - concepts/authorization
  - deployment/csp
  - deployment/checklist
  - deployment/observability
prerequisites:
  - concepts/authorization
---

Halogen checks who enters the panel, scopes every record lookup and validates every write. Your application decides who should have access and supplies the infrastructure behind those checks. A panel that compiles still needs policy tests, private storage and production configuration.

## Identity and operation boundaries

The panel's access rule runs on every authenticated request. `halogen:install` generates `AdminPolicy::view_panel`, which admits users in local development and tests alone, and requires a verified email address when the user model has that column. Replace it with your team's rule before you deploy.

A login answers the same for an unknown account, a wrong password and a user whom the panel denies. Halogen throttles failed attempts by login and by address. Behind a reverse proxy, the trusted proxy configuration decides whether the limit sees the client's address or the proxy's, which every user shares.

Resources authorize each operation through their [policies](authorization.md). An action authorizes its run, and a bulk action checks each record. A reachable record can still have an operation denied, and a record outside the scope answers `404`.

Tenant ownership narrows each query before the resource's scope does, and a create takes its tenant on the server. An application route or job that queries a model directly applies its own boundaries: it doesn't inherit the panel's scoped lookup.

The assistant and MCP clients act as one of the panel's users, never with an account of their own, so a model reaches what its user may and no more. Every write that the assistant makes is a proposal that waits for its user's approval, which runs the frozen call once, under the policies of that moment. An admin who acts as someone else has no assistant.

## Data leaving the server

Projection sends the values that a page declares, with the record's identity. A column that the model has and no page declares stays on the server. Field authorization removes the fields that a user may not see, with their values. `#[halogen::resource(.., without_projection)]` sends the whole serialized record, so review such a resource on its own.

A password that the model doesn't serialize stays out of every page, and a password field starts blank. Custom page props and custom component props hold whatever your application supplies, so review those payloads as part of the same boundary.

Inertia's history encryption protects the page state that the browser stores, in a secure context, and logout clears its key. Serve the panel over HTTPS, since the encryption depends on it.

Private files need authorized delivery. The boot refuses a public disk for working files unless `Panel::allow_public_files_disk` allows it, but it can't read every remote bucket's policy. Signed URLs, one-use downloads and retention limits also depend on a stable `APP_KEY` and private underlying storage.

A model reads only what a tool returns. The assistant sends nothing to a provider until `AI_PROVIDER` names one or the assistant's `provider` or `provider_with` sets one, and a message carries what its user shares and nothing more. Each resource's [`fn ai`](../integrations/resource-access.md) and its `without_fields` decide what the tools return, a shared form's values included, and a secret never leaves. A record's text reaches the model as data inside a tool's result: a comment that tells it to delete every post grants nothing, and every write still waits for a person.

## Submitted values and browser execution [#what-comes-in]

Server validation decodes typed values and applies each field's rules. Browser validation gives earlier feedback and replaces none of those checks. Input for a field that the user may not change never reaches a write.

An upload needs permission to write its destination field. A save takes the encrypted token that the upload returned, bound to its context, and never a filesystem path. Set the field's content and size rules even when a filename looks acceptable.

The rich editor's output is sanitized against the content that it supports. Sanitize Markdown wherever your application renders it. Custom HTML is application code: putting a value in a custom component doesn't make it safe to execute.

The panel's Content Security Policy limits script and style sources. Expressions are data that the renderer interprets, never JavaScript strings that it evaluates. An asset module or an external provider needs its sources in the policy, and every source that you add widens the application's boundary.

The assistant's answers render as Markdown without images or HTML. Core's sanitizer keeps a link only when it stays within the panel, so an answer can't make a request to another site or carry the page's data there.

Browser writes need the CSRF token. The MCP server and the HTTP API take a bearer credential, which a session cookie never stands in for, and the MCP server refuses a page of an origin that it doesn't allow.

## Limits and operational responsibility

Selections, searches, multiple values and uploads have processing limits. A table offers pages of up to 100 records by default, and a selection holds up to 1,000 records unless `max_selectable_records` sets another number. Raising either changes how much work one request can ask of the server. These limits complement indexes, rate limits and capacity planning.

The assistant holds each user to its [rate limit and daily token budget](../integrations/assistant.md#set-its-limits), 10 messages a minute and a million tokens a day unless set. An answer stops at its steps, 10 unless set, at 8 tool calls a step and 20 in all, and after five minutes. Your provider bills what passes those limits.

Keep debug output off in production so that failure details stay out of the users' toasts. Keep the application key stable across deployments, configure trusted hosts and proxies, protect the queue's credentials and revoke access tokens that leak.

A record's version stops a save over values that changed since the form loaded, when the save carries one. It isn't an access check. Database uniqueness and transactions still protect the rules that one form can't establish alone.

Keep security events for as long as your requirements say, and alert on suspicious patterns. A log entry records an outcome: it doesn't undo an effect that your own code had outside the panel.

## Why it works this way

The compiler proves that the policy methods a resource needs exist. The boot inspects registered relationships and storage configuration. Only the request can weigh the user's rights against the current record.

Halogen uses those layers rather than asking the browser to enforce authorization. Filament also depends on the application's policies, though its request and rendering mechanisms differ. In either, the policies express the business rule, and the tests prove the denials that you care about.

Report a vulnerability through the private channel in the [security policy](../../shared/security-policy.md). Keep your deployment's security decisions beside the panel configuration that they protect.

## See also

- How-to: [Configure Content Security Policy](../deployment/csp.md)
- How-to: [Review production settings](../deployment/checklist.md)
- Testing: [Test authorization](../testing/authorization.md)
- Reference: [Configuration and environment](../reference/configuration.md)
