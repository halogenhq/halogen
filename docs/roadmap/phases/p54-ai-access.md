# P54: AI access

- **Status:** todo
- **Effort:** about 14 d (estimate)
- **Source:** `docs/research/ai-and-mcp-2026-12-05.md` (sections 2, 4 and 5); D46, D48, D49

- **Milestone:** M6
- **Depends on:** P14 (T14.3's profile page holds the user's AI access), P51 (T51.3's step-up confirmation), P46 (T46.2's throttles, T46.4's security events), P53 (the origin in the activity log), P16 (the panel's routes under the tenant)
- **Upstream:** U35 (request-guard hooks), U36 (personal access tokens), U37 (the OAuth 2.1 authorization server, whose pull request Halogen writes first, D48). None gates the phase: each task uses the framework's API if its ask has merged when the task starts, and Halogen's own on the public API otherwise (D38's first case), records which in the ask's row, and moves to the framework's as each lands.
- **Priority:** must-v1 (the maintainer's decision of 2026-12-05, D46)
- **Goal:** an AI client signs in as a user of the panel, through a personal access token the user creates or through OAuth 2.1 as MCP's authorization spec profiles it, and its credential carries scopes that narrow, and never widen, what the user may do (D48, D49). Filament and Nova have nothing in core; their community MCP plugins hand-roll hashed tokens, and guava's says OAuth is "not supported yet". Avo sells OAuth with per-resource consent as a paid add-on.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T54.1 | **Scopes and the access check.** See the notes below. | `crates/halogen/src/ai/{mod,scope,access}.rs` (new), `crates/halogen-schema/src/ai.rs` (new) | todo |
| T54.2 | **Personal access tokens.** See the notes below. | `crates/halogen/src/ai/tokens.rs` (new), `crates/halogen-macros/src/access_token.rs` (new), `crates/halogen-macros/src/{lib,args}.rs`, `crates/halogen/src/console/install.rs` (`--ai`), `crates/halogen/src/console/prune.rs` | todo |
| T54.3 | **The account page's AI access.** The profile page (P14 T14.3) is a schema page, so AI access is a built-in component, `AiAccess::new()`, that its schema places and `make:halogen-page --profile` includes. It lists the user's tokens (name, scopes, resources, created, last used, expiry) and connected clients (T54.5), and offers New token and Revoke. New token opens a modal: a name; the scopes as checkboxes, Read ticked and the others unticked, offering only scopes that some resource the user reaches allows (a Viewer sees Read alone); the resources, all by default or a chosen set of those the user reaches; an expiry of 7, 30 or 90 days (`Mcp::max_token_lifetime(..)`, 90 days by default, and no token without one). It asks for a recent confirmation (P51 T51.3), then shows the token once with a copy button and the panel's MCP URL. An admin sees and revokes another user's tokens and clients from that user's View page, under the resource's `revoke_ai_access` policy method. Demo: see the notes below. | `crates/halogen/src/ai/account.rs` (new), `crates/halogen/src/http/handlers/access_tokens.rs` (new), `packages/react/src/components/ai-access.tsx` (new), `crates/halogen/src/console/make_page.rs` (the profile stub), `crates/halogen/resources/lang/en.json` (`ai.*`) | todo |
| T54.4 | **The resource server.** See the notes below. | `crates/halogen/src/ai/resource_server.rs` (new), `crates/halogen/src/http/handlers/protected_resource.rs` (new), `crates/halogen/src/routes.rs` | todo |
| T54.5 | **OAuth 2.1 and the consent screen (U37).** See the notes below. | `crates/halogen/src/ai/oauth/**` (new), `crates/halogen-macros/src/oauth_store.rs` (new, for Halogen's own server), `crates/halogen/src/console/install.rs` (`--ai`'s OAuth tables), `crates/halogen/src/http/handlers/{oauth_consents,oauth_tokens}.rs` (new), `packages/react/src/pages/OAuth/Authorize.tsx` (new), `.github/workflows/tests.yml` (the authorization-server conformance scenarios) | todo |
| T54.6 | **Events, test kit and docs (D35).** The security events `AccessTokenCreated`, `AccessTokenRevoked`, `AiClientAuthorized`, `AiClientRevoked` and `AiScopeElevated`, each with the actor and the token or client, asserted with T46.4's `assert_security_event`; `halogen::testing::AccessTokens`: `app.halogen().access_token(&user).scopes([Scope::Read]).only::<PostResource>().expires_in(30.days()).create()` returns the plain text for a test's `Authorization` header; `halogen:prune` deletes tokens expired for a day; the guide page `ai-access.md`. | `crates/halogen/src/testing/access_tokens.rs` (new), `crates/halogen/src/testing.rs`, `crates/halogen/docs/ai-access.md` (new), `examples/demo/src/models/access_token.rs` (new), `examples/demo/database/**`, `examples/demo/tests/staff/ai_access.rs` (new), `examples/demo/e2e/ai-access.spec.ts` (new), `examples/demo/README.md` | todo |

**T54.1 notes**
- **Scopes:** `halogen::ai::Scope` is `Read` (describe, list, read, search), `Write` (create and update), `Delete` and `Actions`. On the wire they are `read`, `write`, `delete` and `actions`; narrowed to one resource they are `read:posts`, by the resource's slug. There is no wildcard scope: a grant of every resource lists the four scopes alone.
- **A grant** is a set of scopes and the resources they cover, all of the panel's or a chosen set. A token stores its grant, and an OAuth access token carries it as its scopes.
- **One access check:** `halogen::ai::can(&user, &grant, McpAccess, operation, record)` is the intersection of D49: the resource's AI access (P55 T55.2), the grant, and the policy method the panel would call for the same operation, per record where the panel checks per record. The MCP tools (P55) and the assistant (P56, whose grant is all four scopes) call nothing else.
- **Least privilege first (MCP's scope minimization):** a client asks for `read` first; a write answers 403 `insufficient_scope` naming the one scope it needs, and the step-up is a new consent (T54.5) or a new token.

**T54.2 notes**
- **Store:** host-generated, as P13's notifications and P53's log keep `halogen` driver-free. `#[halogen::access_token(user = User)]` on the host's model implements the store with typed queries; `halogen:install --ai` writes the model and the `halogen_access_tokens` migration: a ULID `id`; `user_id` of the user's key type, deleted with the user; `name`; `token_hash` (SHA-256, hex); `scopes` JSON; `expires_at`; `last_used_at`, written at most once a minute and never failing the request; `revoked_at`; `created_at`; indexes on `token_hash` and `(user_id, created_at)`.
- **Format, as #268 designed it,** so that moving to the framework's tokens (U36) keeps issued tokens valid: `{prefix}{the row's ID}{40 random characters}{a CRC32 of both}`, one string that secret scanners match by prefix and check offline. `Mcp::token_prefix("forge_")` sets the prefix; the default is `halogen_`. The guard reads the ID, loads the row by key and compares the hash of the random part in constant time.
- **Never stored or logged in plain text:** the plain text exists only in the response that creates the token, which is `Cache-Control: no-store` and kept out of Inertia's history (encrypted history, D12, and `dontRemember`).
- **When U36 lands,** the store becomes the framework's `PersonalAccessToken` with the scopes as its abilities, and Halogen's model, migration and guard go (D36).

**T54.4 notes**
- **Challenges:** a request to `{panel}/mcp` without a valid credential gets `401` with `WWW-Authenticate: Bearer resource_metadata="{url}/.well-known/oauth-protected-resource{panel}/mcp", scope="read"`, never the login redirect. A credential that lacks a scope gets `403` with `error="insufficient_scope"` and the scope it needs.
- **Metadata (RFC 9728):** `/.well-known/oauth-protected-resource{panel}/mcp` serves `resource`, `authorization_servers` (T54.5), `scopes_supported` (the four scopes) and `bearer_methods_supported: ["header"]`. A panel without OAuth lists no authorization server, and a client then needs a personal access token.
- **Audience (RFC 8707):** an OAuth access token is accepted only when its audience is this panel's MCP URL. A token issued for another resource, or the panel's session cookie, is refused: no token passthrough.
- **Origin:** a request whose `Origin` isn't the panel's own or one of `Mcp::allowed_origins([..])` gets `403`, as MCP's transport requires against DNS rebinding.
- **Throttles:** per address before authentication (P46 T46.2's buckets), and per credential after (P55 T55.6).
- **On the framework's guards:** once U35's hooks land, the resource server is a `RequestGuard` behind `Authenticate::via`, whose `unauthenticated` answers these challenges. Until then the MCP route authenticates itself with the same store, which the public API allows: Halogen's tools take the user as a value, as its handlers already do.

**T54.5 notes**
- **Upstream first, then Halogen's own (D48).** Halogen opens U37's pull request ahead of wave S, from the draft `oauth-authorization-server.body.md`, with the design and tests below. When this task starts:
  - **U37 has merged:** the panel turns on the framework's server with `Mcp::oauth()`, and this task adds the consent screen and the MCP profile's settings on it.
  - **Upstream declined it or hasn't merged it:** Halogen builds the same server in `crates/halogen/src/ai/oauth/` on laravel-rust's public API (D38's first case), from the pull request's design and tests, and `Mcp::oauth()` turns it on. Its store is host-generated, as T54.2's is: `#[halogen::oauth_store(user = User)]` on the host's model, and `halogen:install --ai` writes the clients, consents, authorization codes and tokens tables, each secret stored as a SHA-256 hash. When U37 lands, Halogen moves to the framework's server and deletes its own (D36).
  - The task records which case holds in U37's row.
- **Its shape, either way,** as OAuth 2.1, MCP 2026-07-28's authorization spec and its security guidance require:
  - authorization code with PKCE (`S256`) only, no implicit or password grant;
  - client registration by Client ID Metadata Documents: an HTTPS `client_id` URL whose metadata the server fetches with a dedicated `laravel::http::client` client whose transport refuses private, loopback and link-local addresses and follows no redirect, with size and time caps and a cache, against SSRF; Dynamic Client Registration (RFC 7591) only when the host enables it, as a fallback;
  - RFC 8414 server metadata at `/.well-known/oauth-authorization-server{panel}`, the RFC 8707 `resource` parameter required and bound to the token's audience, and the RFC 9207 `iss` parameter on every authorization response;
  - endpoints under the panel: `{panel}/oauth/authorize`, `{panel}/oauth/token`, `{panel}/oauth/revoke` (RFC 7009) and, with DCR on, `{panel}/oauth/register`;
  - opaque access tokens, short-lived and stored as hashes like T54.2's, so the resource server has one lookup and a revocation holds on the next call; rotating refresh tokens; exact `redirect_uri` matching, single-use `state`, and no `offline_access`;
  - the token endpoint throttled per client and per address (P46 T46.2).
- **Conformance:** the MCP conformance suite's authorization-server scenarios (the metadata, the authorization code grant and CIMD) run in CI against the demo's server, beside P55 T55.1's server scenarios, with no expected failure that the task doesn't explain.
- **The consent screen is Halogen's:** `{panel}/oauth/authorize` (`oauth_consents::create`, `store`) is an Inertia page in the panel's auth layout. It names the client, its logo and host from its metadata document, the redirect URI and each scope requested, and the user can untick scopes and narrow the resources before Allow or Deny. It requires a logged-in user and, after P15, the second factor; it is CSRF-protected and served with `frame-ancestors 'none'`. A consent is remembered per user and client, so a client asks again only for a new scope (step-up), and the account page lists connected clients with their scopes and Revoke, which revokes their tokens.
- **Personal access tokens** serve every client that can't use OAuth, whichever server the panel runs.

**Demo**
- **Tokens:** Minh Nguyen (Editor) creates a read-only token, "Claude Code", narrowed to Posts and Comments, for 30 days, and sees its last use after the first call.
- **OAuth:** Linh Tran (Admin) connects Claude to The Forge; the consent lists Read and Write on Posts, and she unticks Delete. Claude's later Publish asks for Actions, and she allows that step-up.
- **Revocation:** Linh revokes Bao Le's (Contributor) forgotten token from his Staff View.
- **Viewers:** Dung Hoang (Viewer) can create read tokens only.

**Acceptance**
- A token's plain text is shown once, and the table holds only its hash (feature test).
- An expired or revoked token gets `401` with the `WWW-Authenticate` challenge naming the metadata URL, never a redirect (feature test).
- A read token's `update-record` gets `403 insufficient_scope` naming `write`, and writes nothing (feature test).
- A token narrowed to Posts can't describe, list or read Comments (feature test).
- A Viewer's New token offers Read only, and a forged request for Write is refused (feature test).
- An OAuth token whose audience is another resource is refused (feature test).
- The MCP conformance suite's authorization-server scenarios pass against the demo's server (CI).
- The consent page denies a request without its CSRF token, can't be framed, and passes axe (E2E).
- Creating a token without a recent confirmation redirects to the confirm page and resumes after it (E2E).

**Design notes**
- **Why both credentials (D48):** OAuth is how MCP hosts such as Claude and ChatGPT connect, with consent and revocation per client; personal access tokens serve CI, scripts and clients without OAuth. Both carry the same grant, checked by one function.
- **Why the user, never a service account:** every call runs under the user's policies and is recorded as theirs (P53), as every serious MCP integration does (the research's section 5).
- **Why upstream first, with Halogen's own as the fallback (D48):** the server is security-critical, MCP's profile of OAuth is recent (CIMD, RFC 9207), and no maintained Rust server library covers it. Writing it once, upstream, gives every laravel-rust application the same server, which is D38's purpose. Building Halogen's own when upstream hasn't taken it keeps v1 from waiting on another project's review, and the RFCs, MCP's authorization spec and its conformance suite hold either server to the same bar.
- **Shared wiring.** `panel.rs`, `routes.rs`, `install.rs`, `prune.rs`, `en.json` and the demo's `admin/mod.rs` also take P57's changes in wave S; the README's scheduling notes give each to one lane.
