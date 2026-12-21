---
title: Security boundaries and responsibilities
description: Follow a Shop order through panel access, tenant queries, bearer authentication and assistant approvals to see which checks your application supplies.
type: explanation
related:
  - users-and-access/authorization
  - integrations/access
  - integrations/assistant
  - deployment/csp
  - deployment/checklist
prerequisites:
  - users-and-access/authorization
---

Shop lets staff read orders and ship them. Only an admin can delete one. Even a personal access token with permission to delete records can't let a staff member delete an order. To explain a refusal, start with the panel that received the request, then check the user, the record and the operation.

## Identity and operation boundaries

The [panel access rule](../../users-and-access/index.md#panel-access) decides who enters each panel, even when two panels share a login. The `AdminPolicy::view_panel` that `halogen:install` generates admits users only in local development and tests. If the model has `email_verified_at`, the generated rule also requires a verified address. Replace it with your team's rule before deployment.

An unknown account, a wrong password and a refusal at panel entry give the same login failure. Halogen limits failed attempts by login and network. Configure trusted proxies so the panel can tell clients apart.

For an owned resource, [tenant ownership](../../users-and-access/tenancy.md) narrows the query before the resource's `query` hook runs. Halogen supplies the tenant key on create. A lookup outside the scope returns `404`. For a record in scope, the [policy](../../users-and-access/authorization.md#policies-and-scopes) decides whether the user can perform the operation. An action checks access when it runs, including for each record in a bulk action.

Apply the same rules in your own routes and jobs. A direct model query has no panel to supply the current tenant or check a resource policy.

## Personal access tokens and tenants

The [MCP server](../../integrations/mcp-server.md) and [HTTP API](../../integrations/http-api.md) authenticate a bearer credential independently of the browser session. A request also needs panel access, an operation the resource exposes, a matching grant and the user's permission. MCP rejects a browser origin outside its allowed origins.

A [personal access token](../../integrations/access.md#token-panel) belongs to the issuing panel. The `panel` column holds its path, such as `/admin`, prefixed by its domain when configured, as in `staff.example.com/admin`. Two panels can share a user and a token table.

- The account page lists and revokes tokens by user and panel. Trying to revoke another panel's token returns `404`.
- Authentication looks up the token by ID, verifies the secret and checks the stored panel. Another panel's token gets the same `401` as an unknown token.
- A token with an empty `panel` also gets `401`. The challenge's `error_description` tells the user to replace it.

Before serving requests, follow the [0.5 token migration](../upgrade/0-5.md#token-panel). Add `panel: String` to `AccessToken` and migrate `halogen_access_tokens`. Assign only tokens whose issuing panel you can identify. If you move a panel, migrate its tokens to the intended domain and path or have users replace them.

### The tenant in the URL

Within its panel, a token covers the owner's current and future memberships by default. Use `Grant::only_tenants` to restrict it to particular tenants. The grant uses the tenant model and key, so reusing a slug doesn't transfer access.

On a panel with tenants, use the MCP URL shown when the user creates the token. For example, call `/admin/north/mcp` to run the tools under North's policies. With valid credentials, `/admin/mcp` returns `403` because there's no tenant. A tenant outside the grant or the user's memberships returns `404`. Leaving North ends the token's access to North.

## Data leaving the server

A page receives the record's identity and the values its projection selects. In Shop, `ProductPolicy::view_cost` limits the cost entry to admins. Use [field authorization](../../users-and-access/authorization.md#field-authorization) to withhold form values too. Check the response as a staff member, including custom page and component props that your code supplies.

Review each use of `without_projection` on `#[halogen::resource]`. It sends the serialized record, which can include columns the page never displays. Keep passwords out of serialization. A password input starts blank.

Serve the panel over HTTPS so Inertia can encrypt browser history. Encryption is on unless you call `Panel::without_history_encryption`. Logout clears the history key.

Use [private storage](../deployment/files.md) and authorize downloads. Boot rejects a visibly public working disk unless you opt in with `Panel::allow_public_files_disk`. Check the remote bucket's permissions yourself. A signed download link controls access through the panel alone.

### The assistant and its provider

The [assistant](../../integrations/assistant.md) acts as the signed-in user and is unavailable during impersonation. Choose a [provider](../../integrations/assistant.md#providers) with `AI_PROVIDER`, `Assistant::provider` or `Assistant::provider_with`. Review what the user shares and what tools return to that provider. Shop's `ResourceHooks::ai` for orders uses `without_fields([Order::notes])` to exclude notes, including from shared form values.

Text in a record can suggest a change. It grants no permission. The assistant must [propose each write](../../integrations/assistant.md#approve-its-writes). The server freezes the arguments, records and applicable versions, including the selection for a bulk action. Approval runs the call once, subject to fresh policy and version checks. If another request has already resumed that round, a competing approval gets `409`. A proposal expires after an hour.

Conversations belong to their owner. The panel's domain and path, plus the tenant key where applicable, separate conversations and [saved screens](../../integrations/screens.md). Pruning `/admin` leaves a panel at `/admin/desk` alone. The application key encrypts conversation titles and messages, and each saved screen's title and queries. A shared screen runs its queries with the viewer's permissions.

Halogen redacts known API keys from provider errors. The debug output for provider settings omits gateway credentials in the URL's user information, query and fragment. If your provider keeps its own key hidden from Halogen, redact it before returning errors.

## Submitted values and browser execution [#what-comes-in]

The panel runs Laravel Rust's `PreventRequestForgery` on browser requests. Send the CSRF token with writes so the check also works when the browser omits its same-origin signal. The server checks field access and validates typed input again on submission.

An upload requires permission to write the destination field. Set content and size rules there. Submit the encrypted upload token tied to the session and target. The browser doesn't choose a storage path.

Halogen sanitizes rich editor content. Sanitize Markdown that your own code renders and review custom HTML. Assistant replies allow neither HTML nor images and keep links within the panel. Form expressions are data the renderer interprets. Review every script or style source you add to the [Content Security Policy](../deployment/csp.md).

## Limits and operational responsibility

The largest default page size is 100 records. A selection holds up to 1,000 unless you change `Table::max_selectable_records`. Check indexes and request costs before raising either limit. A submitted version detects stale edits. Use transactions and database constraints for rules that span simultaneous writes.

The [assistant limits](../../integrations/assistant.md#set-its-limits) default to 10 messages per user per panel each minute and 1,000,000 tokens per user each day. A run defaults to 10 steps, with up to eight calls per step and 20 in total. The five-minute clock starts at the run or its approval.

Disable debug output in production. Keep `APP_KEY` stable across servers and deployments, protect worker credentials, revoke leaked tokens and monitor [security events](../../reference/events.md#security-events).

## Why it works this way

Rust checks that the required policy methods exist. Boot checks resource registrations and storage settings. Only a request can tell whether the user still belongs to North or may delete this order. Like [Filament 6](https://github.com/filamentphp/filament/blob/6.x/packages/panels/src/Resources/Resource/Concerns/HasAuthorization.php), Halogen delegates business rules to your policies. Test both the permitted operation and the denial, then check what changed in storage.

Use the [private reporting channel](../../shared/support-policy.md#security-policy) for security reports.

## See also

- [Test authorization](../testing/authorization.md) in your application.
- [Configure Content Security Policy](../deployment/csp.md) for browser assets.
- [Review the deployment checklist](../deployment/checklist.md) before going live.
- [Look up configuration and environment settings](../../reference/configuration.md).
