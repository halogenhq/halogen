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

Shop's staff can open an order and change its delivery instructions. That access alone shouldn't let them change a price, download another user's export or see a field reserved for admins. Review each of those decisions where the panel makes it.

## Identity and operation boundaries

The [panel access ability](../users-and-access/panel-access.md) decides who may enter. The ability that `halogen:install` generates admits signed-in users in local development and tests, and denies everyone in other environments. Replace it with your team's rule before you deploy. Configure [email verification](../users-and-access/email-verification.md) separately when you require a verified address.

A missing account, a wrong password and a denial at panel entry give the same login failure. Halogen throttles failed attempts by login and by address. Check which client address the application sees behind a reverse proxy, so that unrelated users don't share one limit.

On a tenant panel, membership and ownership narrow the records that a user can reach. Halogen supplies the tenant key on a create for an owned resource. The resource's query can narrow the set further. A record outside the scope answers `404`. For a reachable record, the [policy](authorization.md) decides whether to allow the requested operation.

An action authorizes its run again when it runs, and a bulk run checks each record. A job or an application route that queries the model directly applies its own access rules.

The assistant and MCP clients act as one of the panel's users, never with an account of their own, so a model reaches what its user may and no more. Every write that the assistant makes is a proposal that waits for its user's approval, which runs the frozen call once, under the policies of that moment. An admin who acts as someone else has no assistant.

## Data leaving the server

Projection limits the record data that a page sends to its identity and the values that the page declares. Review `WithoutProjection` on its own: it sends the serialized record, with columns that no control shows.

Use [field authorization](../forms/field-authorization.md) to withhold a form value. Review the other places that show the same data, such as table columns, infolists, custom page props and component props. Inspect a response as a user with limited access: a value in the response has already reached that user's browser.

Keep passwords out of model serialization, and a password field starts blank. Halogen turns on Inertia's history encryption unless `WithoutHistoryEncryption` turns it off, and clears the history on logout. Serve the panel over HTTPS so that the browser has the secure context that the encryption needs.

Use [private storage](../deployment/files.md) for working files. `Register` refuses a public disk for them unless `AllowPublicFilesDisk` allows it, but it can't read every remote bucket's policy. Protect the underlying files even when the panel issues temporary links.

A model reads only what a tool returns. The assistant sends nothing to a provider until `AI_PROVIDER` names one or the assistant's `Provider` or `ProviderFunc` sets one, and a message carries what its user shares and nothing more. Each resource's [`AI` function](../integrations/resource-access.md) and its `WithoutFields` decide what the tools return, a shared form's values included, and a secret never leaves. A record's text reaches the model as data inside a tool's result: a comment that tells it to delete every post grants nothing, and every write still waits for a person.

## Submitted values and browser execution [#what-comes-in]

Browser writes pass a CSRF check: your application's, as its web stack configures it, or the framework's `ValidateCSRFToken` when that stack has none, so leaving the check out of your own pages never leaves it out of the panel. On the server, Halogen checks the operation and field permissions, decodes typed input and applies the validation rules. Changing a disabled control in the browser can't grant the right to write its field.

An upload needs permission to write its destination field. Halogen validates the file and gives the browser an encrypted token tied to its context and session. The save checks the token and the file's rules again. Set content and size rules on the field.

Halogen sanitizes rich content according to the editor's rules. Sanitize Markdown where your application renders it. Review custom HTML and the modules that consume your props. The [Content Security Policy](../deployment/csp.md) limits script and style sources. Form expressions are data that the renderer interprets, never JavaScript strings that it evaluates.

The assistant's answers render as Markdown without images or HTML. Core's sanitizer keeps a link only when it stays within the panel, so an answer can't make a request to another site or carry the page's data there.

## Limits and operational responsibility

A table offers pages of up to 100 records by default, and a selection holds up to 1,000 records unless `MaxSelectableRecords` sets another number. Raising it changes how much work one bulk request can ask of the server, so check query costs and indexes first. Search text, uploads and multiple selections have their own limits.

The assistant holds each user to its [rate limit and daily token budget](../integrations/assistant.md#set-its-limits), 10 messages a minute and a million tokens a day unless set. An answer stops at its steps, 10 unless set, at 8 tool calls a step and 20 in all, and after five minutes. Your provider bills what passes those limits.

Keep debug output off in production. Configure trusted hosts and proxies, keep the application key the same on every server and restrict access to workers and logs. Review failed logins, lockouts and authorization denials in the [security events](../reference/events.md#security-events).

A submitted record version detects a stale edit. The policy still has to authorize the save. Use database constraints for rules that must hold across simultaneous writes.

## Why it works this way

Go checks the types in a declaration. `Register` resolves each field pointer and verifies that a relationship has its resource. Only the request identifies the user, the tenant and the current record. That's why the server checks a write even when the page has already decided which controls to show.

As with Filament, your application supplies the business rule. Test an allowed request and a denial, then read the record to see what changed. Report a vulnerability through the private channel in the [security policy](../../shared/security-policy.md).

## See also

- Explanation: [How a panel handles a request](request-lifecycle.md)
- How-to: [Validate input](../forms/validation.md)
- Reference: [FileUpload](../forms/file-upload.md)
- Testing: [Test forms](../testing/forms.md)
