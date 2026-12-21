---
title: Security
description: Decide who can enter the panel, which records and fields can leave it and which origins the browser can load.
type: explanation
related:
  - users-and-access/authorization
  - users-and-access/tenancy
  - integrations/access
  - test-and-deploy/test-resources
  - test-and-deploy/deployment
---

Shop lets staff read products while only admins see their cost or change the catalog. Those decisions happen at different points. Admission grants access to the panel. A query determines which products a user can reach. A policy decides what the user can do with one. Field rules decide which values cross the boundary.

## Admission and authorization

Replace the installer's local access rule with your [panel policy](../users-and-access/index.md#panel-access) before deployment. Decide whether to require verified email and [multi-factor authentication](../users-and-access/mfa.md). A signed-in user can still fail admission.

On a [tenant panel](../users-and-access/tenancy.md), Halogen checks membership and scopes owned resources before :rust[`query`]:go[`QueryFunc`] runs. It sets the owner on create. A record outside the scope returns `404`. Review every use of :rust[`without_tenant_scope`]:go[`WithoutTenantScope`] and apply the same restrictions to custom queries, dashboard totals and search results.

As in [Filament](https://github.com/filamentphp/filament/blob/6.x/packages/panels/src/Resources/Resource/Concerns/HasAuthorization.php), the application supplies the business rules. Halogen sends a description of the page to the browser. That description can outlive a membership or a change in the order's status. The server checks access again on submission. [Test the refusal](test-resources.md#authorization) and read the stored record afterward.

## Data a page can disclose

Inspect the response as each role. A value in page props is available to the recipient even if the renderer hides its column. Use [field authorization](../users-and-access/authorization.md) to exclude costs from staff responses. Check exports, option labels and custom component props separately.

Keep record projection enabled. :rust[`without_projection`]:go[`WithoutProjection`] can send attributes the page doesn't display. Serve the panel over HTTPS and keep history encryption enabled. :rust[`without_history_encryption`]:go[`WithoutHistoryEncryption`] removes that protection for stored browser history.

Keep [pending uploads and generated files](workers.md#keep-the-files-disk-private) on private storage. An object available at a public URL can be read outside the panel. Use public storage only for files intended for publication.

## Access tokens and tenants

A [personal access token](../integrations/access.md) belongs to a panel. Panels sharing a user table still check the panel ID. A credential from another panel returns `401`. A token with an empty `panel` also fails. [Assign it to the correct panel or replace it](../rust/upgrade/0-5.md#token-panel).

A token can cover tenants the owner joins later. Restrict the grant with :rust[`Grant::only_tenants`]:go[`ai.Grant.OnlyTenants`] for a single store. The grant identifies a tenant by model and key. Reusing a slug doesn't transfer access.

Use the tenant's MCP address, such as `/admin/north/mcp`. An authenticated request to `/admin/mcp` without a required tenant returns `403`. A tenant outside the grant or the user's membership returns `404`.

## The assistant and its provider

Choose the provider with :rust[`provider` or `provider_with`]:go[`Provider` or `ProviderFunc`]. Review what it receives from prompts, shared page context and tool results. Restrict [resource access](../integrations/resource-access.md) with :rust[`without_fields`]:go[`WithoutFields`] for sensitive values such as order notes.

A proposal fixes the operation, arguments, targets and applicable record versions. Approval permits one execution. Halogen checks permissions and versions again. If two requests resume the same round, one receives `409`. [Script the provider](test-extensions.md#assistant) to check both the outgoing data and a declined write.

## Submitted values

Keep the panel's session and request forgery middleware in place. Validate hidden inputs, selected keys and related records on the server. Assign ownership and other trusted values there. Apply the same checks inside custom handlers.

A bulk selection defaults to a maximum of 1,000 records. Change the limit with :rust[`Table::max_selectable_records`]:go[`Table.MaxSelectableRecords`]. Use [record versions](../resources/lifecycle-hooks.md) to detect stale edits and database constraints for rules that must hold across simultaneous transactions.

## Content security policy [#csp]

Each document gets a nonce. The default policy uses `'strict-dynamic'` for scripts. Style elements need the nonce. Inline style attributes allow the renderer to position controls. Images can come from the same origin, `data:` and `blob:`. The policy blocks objects and base URLs and restricts form submissions and framing to the same origin.

Add an image origin with :rust[`content_security_policy`]:go[`ContentSecurityPolicy`]. Choose the directive for the resource the browser needs.

::include[../../rust/examples/shop/docs/test-and-deploy/src/security.rs#test-and-deploy/security/csp-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/security/admin/panel.go#test-and-deploy/security/csp-1]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Scripts | `ScriptSrc` | `DirectiveScriptSrc` | Adds script sources. Browsers supporting [strict dynamic](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/script-src) rely on the nonce and trusted loaders. |
| Styles | `StyleSrc` | `DirectiveStyleSrc` | Extends `style-src` and `style-src-elem`. |
| Images | `ImgSrc` | `DirectiveImgSrc` | Allows images from another origin. |
| Fonts | `FontSrc` | `DirectiveFontSrc` | Allows font downloads. |
| Connections | `ConnectSrc` | `DirectiveConnectSrc` | Allows requests and sockets. Broadcasting adds its Reverb origin. |
| Media | `MediaSrc` | `DirectiveMediaSrc` | Allows audio and video. |
| Embedded pages | `FrameSrc` | `DirectiveFrameSrc` | Allows the panel to embed another page. |
| Workers | `WorkerSrc` | `DirectiveWorkerSrc` | Allows web workers. |
| Embedding sites | `FrameAncestors` | `DirectiveFrameAncestors` | Allows another site to embed the panel. |

Halogen refuses `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` and `*` for scripts and `'unsafe-inline'` for style elements. Read the nonce in panel middleware with :rust[`laravel::view::csp_nonce()`]:go[`vite.CSPNonce(ctx)`]. For a style created in the browser, copy the `nonce` property of `meta[property="csp-nonce"]` before inserting it.

### Collect violation reports

Use :rust[`content_security_policy_report_to_panel`]:go[`ContentSecurityPolicyReportToPanel`] for `POST /admin/csp-reports`. The endpoint accepts reports without a session. Treat reports as untrusted input. It limits bodies to 64 KiB and accepts 60 requests per minute per network. It logs at most 20 violations from each request.

::include[../../rust/examples/shop/docs/test-and-deploy/src/security.rs#test-and-deploy/security/csp-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/security/reports/panel.go#test-and-deploy/security/csp-4]{meta='title="admin/panel.go"'}

For an external collector, use :rust[`content_security_policy_report_to`]:go[`ContentSecurityPolicyReportTo`] with its URL. The last destination wins. The browser receives both `report-uri` and `report-to`. Keep the destination under the host application’s control.

Use :rust[`content_security_policy_report_only`]:go[`ContentSecurityPolicyReportOnly`] to [observe violations without enforcing the policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy-Report-Only).

::include[../../rust/examples/shop/docs/test-and-deploy/src/security.rs#test-and-deploy/security/csp-5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/security/rollout/panel.go#test-and-deploy/security/csp-5]{meta='title="admin/panel.go"'}

Exercise custom controls and uploads. Fix missing nonces and allow only the required origins. Remove report-only mode, leave reporting on and check again under enforcement. Check any additional policy sent by your proxy too.
