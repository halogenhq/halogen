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

Halogen checks panel entry, scopes record access and validates writes. Your application decides who should have access and supplies the infrastructure behind those checks. A compiling panel still needs policy tests, private storage and production configuration.

## Identity and operation boundaries

The panel access rule runs on authenticated requests. Installation generates a rule restricted to local development and testing, with verified email required when that column exists. Define the team's actual rule before deployment.

Login responses avoid distinguishing an unknown account from a wrong password or denied panel access. Failed attempts are throttled. Behind a reverse proxy, trusted proxy configuration determines whether limits see the client address or a shared proxy address.

Resources authorize their operations through policies. Actions require authorization, and bulk actions check records individually. A reachable record can have an operation denied; a record outside its scope returns `404`.

Tenant ownership constrains queries before the resource's scope. Creates assign ownership on the server. An application route or job that uses a model directly must apply its own boundaries; it doesn't inherit the panel's scoped lookup.

The assistant and MCP clients act as one of the panel's users, never with an account of their own, so a model reaches what its user may and no more. Every write that the assistant makes waits for its user's approval, which runs the frozen call once, under the policies of that moment. An admin who acts as someone else has no assistant.

## Data leaving the server

Projection sends the values a page declares, with identifying information. Declaring another column on the model doesn't automatically expose it. Field authorization removes denied fields and their values. Disabling projection sends a broader serialized record and requires a separate review.

Passwords excluded from model serialization remain excluded, and password inputs start blank. Custom page props and custom component props contain whatever your application supplies, so review those payloads as part of the same boundary.

Inertia history encryption protects stored page state in a secure browser context. Logout clears the key. HTTPS is therefore part of the deployment, not an optional visual detail.

Private files require authorized delivery. The boot check rejects identifiable public working-file disks, but it cannot inspect every remote bucket policy. Signed URLs, one-use downloads and retention limits also depend on stable secrets and private underlying storage.

A model reads only what a tool returns. The assistant sends nothing to a provider until `AI_PROVIDER` names one, and a message carries what its user shares and nothing more. Each resource's [`fn ai`](../integrations/resource-access.md) and its `without_fields` decide what the tools return, a shared form's values included, and a secret never leaves. A record's text reaches the model as data inside a tool's result: a comment that tells it to delete every post grants nothing, and every write still waits for a person.

## Submitted values and browser execution [#what-comes-in]

Server validation decodes typed values and applies field rules. Browser validation improves feedback without replacing those checks. Unauthorized field input doesn't become a write.

Uploads require permission to write the destination field. Saves consume encrypted tokens bound to their upload context, rather than accepting arbitrary filesystem paths. File content and size checks remain necessary even when a filename looks acceptable.

Rich-editor output is sanitized against its supported content rules. Markdown source needs sanitization wherever your application renders it. Trusted custom HTML is application code: putting a value in a custom component doesn't make it safe to execute.

The panel's Content Security Policy limits script and style sources. Expressions are interpreted as data and don't require evaluating JavaScript strings. Custom asset modules and external providers need documented CSP sources; broadening that policy changes the application's security boundary.

The assistant's answers render as text. Core's sanitizer draws no image and no HTML, and links only within the panel, so an answer can't carry the page's data elsewhere.

Browser writes use CSRF protection. Token-authenticated interfaces have their own credential and origin rules. A session cookie isn't a replacement for the bearer credential required by a machine interface.

## Limits and operational responsibility

Selection sizes, search lengths, multiple values and uploads have processing limits. Default page choices stop at 100, while the default selection cap is 1,000. Table configuration can allow larger pages within its configured bound. These limits complement indexes, rate limits and capacity planning.

The assistant holds each user to its [rate limit and daily token budget](../integrations/assistant.md#set-its-limits), and an answer to its steps, its calls and five minutes. Your provider bills what passes them.

Keep debug output disabled in production so failure details don't enter user feedback. Keep application keys stable across deployments, configure trusted hosts and proxies, protect queue credentials and rotate compromised access tokens.

Record versions prevent accidental stale overwrites when a version is supplied. They aren't an access-control mechanism. Database uniqueness and transactional constraints still protect invariants that a form cannot establish by itself.

Retain security events according to your requirements and alert on suspicious patterns. A log entry records an outcome; it doesn't undo an unauthorized external effect in custom application code.

## Why it works this way

The compiler can prove that required policy methods exist. Boot can inspect registered relationships and storage configuration. Only the request can evaluate the user's rights against the current record.

Halogen uses those layers rather than asking the browser to enforce authorization. PHP Filament similarly depends on application policies; the exact request and rendering mechanisms differ. In either application, policies must express the business rule and tests must prove the denials you care about.

Use the private channel in the [security policy](../../shared/security-policy.md) for vulnerability reports. Deployment and application security decisions belong alongside the panel configuration they protect.

## See also

- How-to: [Configure Content Security Policy](../deployment/csp.md)
- How-to: [Review production settings](../deployment/checklist.md)
- Testing: [Test authorization](../testing/authorization.md)
- Reference: [Panel configuration](../reference/configuration.md)
