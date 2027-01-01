# The middleware stack and the routes

Paths start at `rust/halogen/src/` unless they name another directory.

## The middleware stack

Register through `app.routing().routes(...)`. Putting the panel inside the host's web group can run Inertia twice. Two version checks against different assets produce a 409 on every visit. Trace `mount` in `http/routes/mod.rs` in request order. Look for the layers under `http/middleware/`.

| Layer                                                            | Work on the request or response                                                                                                                      |
| ---------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `compression()`                                                  | Compress eligible responses. Leave streamed CSV and compressed fonts alone.                                                                          |
| `csp::SendContentSecurityPolicy`                                 | Issue a request nonce. Include the policy on maintenance pages, expired requests and lock timeouts.                                                  |
| `EncryptCookies::except`                                         | Keep the theme, scheme and sidebar cookies readable by the browser.                                                                                  |
| `PreventRequestsDuringMaintenance`                               | Mark a request for maintenance before loading its user.                                                                                              |
| `WriteSession`, `ReadSession`, `StartSession`                    | Choose the write and lock behavior before Laravel loads the session.                                                                                 |
| `SessionLoaded`, `SessionEnded`                                  | Resolve the user, return a read to `ReadSession`, preserve flash on prefetch and catch an expired login before Inertia or CSRF can replace the page. |
| `RequestContext`                                                 | Choose panel, locale and appearance and record a remembered login.                                                                                   |
| `inertia::middleware(HandleInertiaRequests::new(panel.clone()))` | Set up the root view, asset version and shared props.                                                                                                |
| `PageResponse`                                                   | Handle held requests, run the forgery check and share navigation on the way out.                                                                     |
| `Panel::middleware`                                              | Run middleware supplied by the host within the panel's protections.                                                                                  |
| `LimitUploads::megabytes(2)`                                     | Limit ordinary multipart bodies. Imports and uploads set their own limits.                                                                           |

Place a layer that can end a request inside the policy layer so its response gets the header too. Laravel's `Next::run` returns a rendered response even when a downstream handler fails. Use `authenticate::rendered` to preserve that behavior when composing checks.

Watch the debug stack budget in `rust/halogen/tests/stack.rs`. Group checks that have the same position and exemptions, as `RequestContext`, `PageResponse` and `AccountGates` do. Build their futures in separate calls to `macro_support::boxed`. Keep a layer separate when a route needs to remove it independently, as with `WriteSession`.

### Session writes and concurrent requests

Decide whether a route writes the session before the handler runs. Laravel writes the whole session back. A background read that writes a stale snapshot can overwrite a concurrent save and extend the lifetime of an idle session.

- For JSON lookups, staged uploads and broadcast authorization, follow `.without_middleware::<WriteSession>()`. In `read_session.rs`, Precognition and an Inertia partial GET without `X-Halogen-Save-Session` also skip the write. A user-driven filter visit can request a save. A full visit normally writes and ages the flash.
- A read-only request sees neither flash nor errors. It sends back neither the session cookie nor `XSRF-TOKEN`. A write fails in tests and debug mode. Guard shared middleware with `halogen::is_session_read_only`. Check that polling can't keep the user signed in.
- In `block_session.rs`, `BlockSession` serializes writers with a cache lock keyed by the hashed session ID. The cookie driver skips locking. Both `session_lock` and `session_lock_wait` default to ten seconds. A host can opt out with `without_session_lock`. Preserve the 423 response with `Retry-After: 1` on timeout.
- In `tab_answers.rs`, `take` and `leave` keep what a write flashed for the tab that `X-Halogen-Tab` names, a minute at most, while another tab's request saves the session. Flash an answer as usual, and read none from the session yourself.
- When the user is gone, `SessionEnded` returns 401 for JSON requests, Inertia writes and read-only Inertia visits so the renderer can keep unsaved input. Remove that middleware on guest routes. Follow `intended.rs` when a gate must remember a URL or flash a toast during a read-only visit. The Inertia location response starts a full visit that can write.

### Maintenance

Follow the marker set by `halogen:down` into `maintenance.rs`. The early check accepts the bypass at `GET {panel}/{secret}` and issues a twelve-hour cookie. Changing the secret invalidates the cookie. Use `request_user` before `PageResponse`, including in Inertia's `share`. A held request must avoid a user lookup while the database is being migrated.

The later check can serve `Halogen/Error` with status 503 or a JSON response. Preserve the configured `Retry-After` and `Refresh` headers. Program endpoints and the readiness probe use `ReportMaintenance` without the browser bypass.

## Routes

Choose a group in `http/routes/mod.rs` by the state the handler needs and who may call it. Register fixed segments before parameters. Add each reserved name to the applicable list in `PANEL_SEGMENTS`, `RECORD_SEGMENTS` or `TENANT_ROOT_SEGMENTS`. Check what remains available when a host omits the UI.

### Outside the browser stack

| Setting                                   | Routes                                                                                                              |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `Panel::mcp`                              | MCP POST and protected resource metadata under `/.well-known/oauth-protected-resource`, including the tenant routes |
| `Panel::oauth`                            | Authorization server metadata, token exchange, revocation and optional client registration                          |
| `Panel::api`                              | The API and OpenAPI document in `api/routes.rs`, including tenant paths                                             |
| `Panel::readiness_route`                  | The availability probe at `GET {panel}/ready`                                                                       |
| UI catalogs                               | `GET {panel}/lang/{locale}.js` including the content hash in the query, also on tenant domains                      |
| `content_security_policy_report_to_panel` | Reports at `POST {panel}/csp-reports` without cookies or CSRF tokens                                                |

Apply body limits and throttles to these endpoints directly. `without_ui()` returns after the program endpoints and the probe, before catalogs, reports and browser routes. Keep OAuth consent in the authenticated browser group.

**Personal access tokens belong to the issuing panel.** Use `AnyPanel::channel_path` for the stored identity, such as `/admin` or `staff.example.com/admin`. In `ai/tokens.rs`, pass the panel first to `AccessTokens::create`, `tokens`, `revoke` and `authenticate`. Creation reads the panel's token settings. Keep the actor and token owner distinct during revocation.

- `docs/ai-and-api/access-tokens.md#token-panel` tells an application how a token gets its panel. A custom `AccessTokenStore` saves `AccessTokenRow.panel` and returns it in `PersonalAccessToken`. Scope `tokens(user, panel)` and `revoke(user, panel, id)` to the owner and panel. Treat another panel's token as missing. Compare the queries in `rust/halogen-macros/src/access_token.rs` with the model and migration stubs.
- `find(id)` loads the credential. Verify the secret and active state, then compare the issuer before touching last use. Preserve both levels of `laravel::Result<Result<(U, PersonalAccessToken), TokenRefusal>>`. Another issuer gives `TokenRefusal::Invalid`, an empty issuer `TokenRefusal::WithoutPanel`. Both get 401. Only the latter explains in `error_description` that the user must replace the token. Check `ai/resource_server.rs` and `api/auth.rs` together.
- Keep the tenant out of the issuer key. Check membership and the grant on each call. A personal token can reach the owner's present and future memberships unless restricted by `Grant::only_tenants`. On a tenant panel, route MCP calls through the tenant URL shown when issuing a token. In `enter_tenant`, an authenticated call at the panel URL gets 403. A tenant outside membership or grant gets 404. Keep each URL's metadata consistent with the URL the client called.

### Inside the browser stack

Use the brand for the group's head, with the title template `%s · Brand` and robots set to `noindex, nofollow`. Keep each remedy reachable by a user who failed its gate.

1. Guests can reach the manifest, locale switch and `Panel::routes`. The host's routes keep the application's upload limit. Use `RedirectIfAuthenticated` for login, registration, password resets and social login. The old address's revert link works with or without a login. A pending login can reach its second-factor challenge.
2. Require admission for logout, verification and stopping impersonation. Leave out the later account gates on these routes. Logout also omits `SessionEnded`.
3. Group password confirmation with factor management. Use `AccountGates::without_set_up` so the user can configure a required factor. Check recent confirmation again for sensitive changes.
4. If the host enables `guest_access()`, put readable resource routes behind `AllowGuests` and the applicable gates. Keep the guest policy and cluster prefix.
5. Protect the remaining routes with admission and account checks. These include home, OAuth consent, broadcast authorization, `authenticated_routes`, account pages, the assistant, screens, activity, global search, pages and resources. Identify the tenant before serving its pages. Apply subscription checks where required and leave the account routes reachable. Keep the fallback within the panel.

When configured, `admitted` runs `auth_middleware` between authentication and the gates. Otherwise `AccountGates` can admit the caller through `Authenticate::admit` or `AllowGuests::admit`. Preserve the order of email verification, second-factor challenge, required setup and recent password confirmation.

### Resource and page paths

Name handlers so `route:list` can identify them. A handler used to generate URLs needs a unique route. Specialize it by panel. Extract page parameters as `Params<Segments<T>>` to keep the tenant segment out of the page input.

- Resolve a slug with `AnyPanel::find`. Follow `collection_routes`, `record_routes` and `record_page_routes` under a parent and key too. Reuse route parameter names when a nested path has the shape of a record page. See `store_nested` and the slug that `Segments` reconstructs. Resolve and authorize the scoped parent. Use `bind_parent` and `nested_parent` in `resource/parent.rs` to retain it in links.
- Register each cluster under its prefix with `InCluster`. Limit its resources to that prefix. Protect export streams and action downloads with `ValidateSignature`.
- Apply page access checks to the uncached JSON for expanded rows, View modals and action modals at `expansion`, `record-view` and `action-modal` under the record.
- Register a schema page's GET and header actions. Add PATCH and the form endpoints for a submit. A named POST to a custom page reaches its `PageHandler` after authorization in the panel transaction. Mount dashboard filters and actions at the dashboard slug. The empty slug represents home.
- Put `HandlePrecognitiveRequests` on saves and actions that validate as the user types. Laravel's route-level `.precognitive()` can answer before the write path checks access. In `http/precognition.rs`, the middleware consumes the header. Use `request.is_attempting_precognition()` outside it and take the check inside the handler as described under [Requests and validation](pages.md#requests-and-validation). Share `precognition::throttle()` with live form state.
