---
title: Security boundaries and responsibilities
description: See how a Go panel checks browser writes, personal access tokens and assistant calls, and where your policies and deployment settings apply.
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

A staff member in Shop can ship an order. Only an admin can delete it. Giving the staff member's personal access token a delete scope leaves that decision with `policies.DeleteOrder`. The same rule applies when the assistant proposes the deletion.

## Identity and operation boundaries

Each panel checks its own [access ability](../../users-and-access/index.md#panel-access), even if the user signed in through another panel. The `viewPanel` that `halogen:install` generates admits signed-in users only during local development and tests. Supply your own rule before deployment. Configure [email verification](../../users-and-access/registration.md#email-verification) if you require it.

The login form reports the same failure for an unknown user, a wrong password and a panel denial. Halogen throttles failed attempts by login and network. Check that trusted proxy settings let the panel distinguish client addresses.

On a [tenant panel](../../users-and-access/tenancy.md), Halogen checks membership and scopes owned resources to the tenant before calling `QueryFunc`. It sets the tenant key on create. Requests for records outside the scope get `404`. The [policy](../../users-and-access/authorization.md#policies-and-scopes) decides which operations the user can perform on a record in scope.

Actions check access at execution, including for each record in a bulk action. When a route or job of your own queries a model directly, supply the tenant scope and authorization checks there too.

## Personal access tokens and tenants

Clients of the [MCP server](../../integrations/mcp-server.md) and [HTTP API](../../integrations/http-api.md) send a bearer credential. A browser session alone can't authenticate them. MCP also checks a browser's origin. Each operation needs the resource's exposure, the credential's grant and the user's permission in that panel.

A [personal access token](../../integrations/access.md#token-panel) belongs to the panel that issued it. Its `panel` value is the path, as in `/admin`, or the configured domain followed by the path, as in `staff.example.com/admin`. If you call `ai.AccessTokens` directly, pass that value after `ctx` to `Create`, `List`, `Revoke` and `Authenticate`.

| Lookup                                     | Result                                                                                                                                       |
| ------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------- |
| List or revoke on the account page         | The query selects the user's tokens in this panel. Revoking another panel's token returns `404`.                                             |
| Authenticate a token from another panel    | After looking up the ID and verifying the secret, the server returns the same `401` as for an unknown token, even on a shared table.         |
| Authenticate a token with an empty `panel` | `Authenticate` returns `ai.ErrTokenWithoutPanel`. The server returns `401` with an `error_description` asking the user to replace the token. |

Follow the [0.5 token migration](../upgrade/0-5.md#token-panel) before serving requests. Add the migration for `halogen_access_tokens.panel` to `migrations.All`. Assign each token you intend to keep to its known issuer. Leave uncertain rows empty and have users replace those tokens. Moving a panel also changes the value to match.

### The tenant in the URL

By default a token works in every tenant its owner belongs to in that panel, including tenants they join later. Use `ai.Grant.OnlyTenants` to limit the grant. It identifies each tenant by model and key. Reusing a slug gives the replacement tenant no claim to the grant.

Connect to the tenant's MCP URL shown alongside the token, such as `/admin/north/mcp`. The tenant determines which permissions apply. An authenticated call to `/admin/mcp` on a panel with tenants gets `403`. A tenant outside the grant gets `404`, as does North once the user leaves it.

## Data leaving the server

Inspect a page response as a staff member. Shop uses `policies.ViewProductCost` to keep a product's cost entry out of that response. Check [form field access](../../users-and-access/authorization.md#field-authorization), table columns and your custom props separately.

Projection selects the record's identity and the values a page declares. `Resource.WithoutProjection` sends the serialized record, including columns a page may never display. Exclude passwords from the model's JSON. A password input starts empty.

Use HTTPS for Inertia's encrypted browser history. The panel enables encryption unless you call `Panel.WithoutHistoryEncryption` and clears the history key on logout.

Authorize file delivery and keep working files on [private storage](../deployment/files.md). `Register` rejects a visibly public disk unless you call `Panel.AllowPublicFilesDisk`. Check the bucket's own policy too. A temporary link can't protect a file that the bucket serves directly.

### The assistant and its provider

The [assistant](../../integrations/assistant.md) works as the signed-in user and stays off during impersonation. A [provider](../../integrations/assistant.md#providers) selected by `AI_PROVIDER`, `Provider` or `ProviderFunc` receives the conversation, shared context and tool results. Review each resource's `AI` declaration. Shop calls `WithoutFields(&o.Notes)` to keep order notes out of tool results and shared form values.

A record's text can't authorize a write. The server checks the proposed operation and freezes its arguments, target records and applicable versions. Each [approval](../../integrations/assistant.md#approve-its-writes) allows one execution with fresh authorization and version checks. A bulk action keeps the selection the user reviewed. If two requests try to resume the same round, the loser gets `409`. Proposals expire after an hour.

The owner alone reads a conversation. Its place includes the panel's domain, path and, where applicable, tenant key. The same boundary applies to [saved screens](../../integrations/screens.md). Pruning conversations for `/admin` skips a separate panel mounted at `/admin/desk`.

The application key encrypts conversation titles and messages along with saved screen titles and queries. Each viewer of a shared screen runs the queries with their own permissions. The built-in providers redact echoed API keys from errors before shortening the message. Logs and traces omit gateway credentials from provider URLs. Redact secrets in your own provider's errors too.

## Submitted values and browser execution [#what-comes-in]

The panel checks its own browser writes for CSRF. It uses the application's `middleware.ValidateCSRFToken` when present, including its `Except` rules. If the web stack omits that middleware, the panel runs Laravel Go's default `middleware.ValidateCSRFToken{}`. Review exceptions that could match a panel route. Send the token even when your browser supplies a same-origin signal.

Halogen checks field permissions, decodes typed input and validates it on the server. Editing a disabled control in the browser can't grant write access. Uploads require permission on the destination field. Set size and content rules there and submit the encrypted upload token bound to the session and target.

Halogen sanitizes rich editor content. Review custom HTML and sanitize Markdown you render yourself. Assistant replies exclude HTML and images and allow links only within the panel. The renderer interprets form expressions as data. Check each script and style source you allow in the [Content Security Policy](../deployment/csp.md).

## Limits and operational responsibility

Default page sizes go up to 100 records. A selection holds up to 1,000 unless you set `Table.MaxSelectableRecords`. Review query costs and indexes before raising these limits. A record version can detect a stale edit. Use database constraints and transactions to protect rules across concurrent writes.

The [assistant defaults](../../integrations/assistant.md#set-its-limits) allow 10 messages per minute per user and panel and 1,000,000 tokens a day per user. A run defaults to 10 steps, with up to eight calls per step and 20 per run. It has five minutes from its start or approval.

Keep debug output off in production and `APP_KEY` consistent across deployments. Restrict access to workers and logs. Monitor [security events](../../reference/events.md#security-events) and revoke exposed tokens.

## Why it works this way

Go checks a field pointer's type. `Register` resolves it against the model and checks related resource registrations. Membership and record state can change while a page is open, so Halogen checks the operation again on submission. As in [Filament 6](https://github.com/filamentphp/filament/blob/6.x/packages/panels/src/Resources/Resource/Concerns/HasAuthorization.php), your policies supply the business rules. Test a denial and check that the record stayed unchanged.

Send security reports through the [private reporting channel](../../shared/support-policy.md#security-policy).

## See also

- [Test authorization](../testing/authorization.md) in your application.
- [Configure Content Security Policy](../deployment/csp.md) for browser assets.
- [Review the deployment checklist](../deployment/checklist.md) before going live.
- [Look up configuration and environment settings](../../reference/configuration.md).
