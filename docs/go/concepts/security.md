---
title: Security boundaries and responsibilities
description: Trace which checks protect a panel request, what reaches the browser and which decisions belong to your application.
type: explanation
related:
  - concepts/authorization
  - deployment/csp
  - deployment/checklist
  - deployment/observability
prerequisites:
  - concepts/authorization
---

Shop staff can open an order and change its delivery instructions. That access alone shouldn't let them change a price, download another user's export or see a field reserved for admins. Review each of those decisions where the panel makes it.

## Identity and operation boundaries

The [panel access ability](../users-and-access/panel-access.md) decides who may enter. The generated ability admits signed-in users in local development and tests and denies access in other environments. Replace it with your team's rule before deploying. Configure [email verification](../users-and-access/email-verification.md) separately when you require a verified address.

A missing account, a wrong password and a denial at panel entry give the same login failure. Halogen throttles failed attempts. Check which client address the application sees behind a reverse proxy so that unrelated users don't share one limit.

On a tenant panel, membership and ownership constrain which records a user can reach. Halogen supplies the tenant key on creation for an owned resource. The resource query can narrow the set further. A record outside the scope returns 404. For a reachable record, the policy decides whether to allow the requested operation.

Actions repeat their own authorization when they run. A bulk run checks each record. A job or application route that queries the model directly must apply its own access rules.

The assistant and MCP clients act as one of the panel's users, never with an account of their own, so a model reaches what its user may and no more. Every write that the assistant makes waits for its user's approval, which runs the frozen call once, under the policies of that moment. An admin who acts as someone else has no assistant.

## Data leaving the server

By default, projection limits the record data sent with a page to identifying information and the values the page needs. Review `WithoutProjection` carefully. It can send extra serialized columns, including values absent from the controls.

Use [field authorization](../forms/field-authorization.md) to withhold a form value. Review other places that show the same data, including table columns, infolists, custom page props and component props. Inspect the response as a user with limited access. A value in the response has already reached that user's browser.

Keep passwords out of model serialization. Password controls start empty. Halogen enables Inertia history encryption by default and clears history on logout. Serve the panel over HTTPS so the browser has a secure context.

Use [private storage](../deployment/files.md) for working files. Registration can identify a public local disk but can't read the access policy of every bucket. Protect the underlying files even when the panel issues temporary links.

A model reads only what a tool returns. The assistant sends nothing to a provider until `AI_PROVIDER` names one, and a message carries what its user shares and nothing more. Each resource's [`AI` function](../integrations/resource-access.md) and its `WithoutFields` decide what the tools return, a shared form's values included, and a secret never leaves. A record's text reaches the model as data inside a tool's result: a comment that tells it to delete every post grants nothing, and every write still waits for a person.

## Submitted values and browser execution [#what-comes-in]

The panel applies the application's CSRF check to browser writes. On the server, Halogen checks the operation and field permissions, decodes typed input and applies validation rules. Changing a disabled control in the browser can't grant the right to write the field.

An upload needs access to its destination. Halogen validates the file and gives the browser an encrypted token tied to the submission and session. The save checks the token and file rules again. Set content and size limits on the field.

Halogen sanitizes rich content according to the editor's rules. Sanitize Markdown where your application renders it. Review custom HTML and the modules that consume your props. The [Content Security Policy](../deployment/csp.md) limits script and style sources. Form expressions use data that the renderer interprets without evaluating JavaScript strings.

The assistant's answers render as text. Core's sanitizer draws no image and no HTML, and links only within the panel, so an answer can't carry the page's data elsewhere.

## Limits and operational responsibility

The largest default page size is 100. A selection can hold 1,000 records by default. Raising `MaxSelectableRecords` changes how much work a single bulk request can ask the server to do. Check query costs and indexes before increasing it. Search text, uploads and multiple selections have separate limits.

The assistant holds each user to its rate limit and daily token budget, and an answer to its steps, its calls and five minutes. Your provider bills what passes them.

Keep debug output off in production. Configure trusted hosts and proxies, keep the application key consistent across servers and restrict access to workers and logs. Review failed logins, lockouts and authorization denials in the security events.

A submitted record version helps detect a stale edit. The policy still has to authorize the save. Use database constraints for rules that must hold across simultaneous writes.

## Why it works this way

Go checks the types in a declaration. Registration can resolve a field pointer and verify that its relationship has a resource. Only the request identifies the user, tenant and current record. That is why the server checks a write even when the page has already decided which controls to show.

As with Filament, your application supplies the business rule. Test both an allowed request and a denial, then read the record to see what changed. Report security concerns through the private channel in the [security policy](../../shared/security-policy.md).

## See also

- Explanation: [How a panel handles a request](request-lifecycle.md)
- How-to: [Validate input](../forms/validation.md)
- Reference: [FileUpload](../forms/file-upload.md)
- Testing: [Test forms](../testing/forms.md)
