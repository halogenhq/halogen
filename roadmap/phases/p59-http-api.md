# P59: HTTP API and API-only panels

- **Status:** in progress
- **Effort:** about 12 d (estimate)
- **Source:** `roadmap/research/filament-spec-2026-12-05.md` (sections 3.1, 3.2, 3.5 and 3.6); Filament's `specification/` at `bc124d5`: `panels-and-resources.md` (§ Panels, § Authentication and panel access, § Tenancy, § Nested resources) and `actions.md` (§ Errors and input mapping, § Results and response mapping, § Ongoing work, § Boundaries to preserve); D55

- **Milestone:** M6 (D60), wave Y5
- **Depends on:** P54 (credentials and scopes), P55 (the JSON Schemas, the access check and T55.8's reads, which the API shares), P8 (T8.14's outcomes, data and read identifiers), P16 (tenancy), P49 (groups and selection), P50 (nested resources), P26 (summaries), P12 (search), P39 (queued actions and their batches), P46 (throttles and security events)
- **Upstream:** none. P54's credentials and challenges are Halogen's own (D38, D48).
- **Priority:** must-v1 (the maintainer's decision of 2026-12-12, D60): the specification's API interface and API-only panels (D55), in wave Y5 beside P55, whose JSON Schemas and access check it reuses; its tasks that read them (T59.3–T59.5) follow P55 T55.2–T55.3 inside the wave. It is stable at 1.0: it stands on the panel's own handlers and P54's credentials, which no upstream work replaces
- **Goal:** a panel can expose a JSON API beside or instead of its pages, and a panel with no pages at all serves only its API or its MCP server. The API is one more door into the panel's own handlers, as MCP is (D47): the same policies, projection, validation, transactions, events and log, with HTTP's own representation. Exposure is opt-in per resource and per action, so nothing reaches the API because it is in the UI or in MCP. Filament's specification requires an API interface and API-only panels (S-PR-01, S-PR-02); Filament today leaves the API to the host.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T59.1 | **The panel's API and API-only panels (S-PR-01, S-PR-02, S-PR-08).** See the notes below. | `rust/halogen/src/api/{mod,routes,auth}.rs` (new), `rust/halogen/src/{panel,routes,boot}.rs` | done |
| T59.2 | **Opt-in exposure and representation (S-PR-03, S-IX-03, S-IX-04).** See the notes below. | `rust/halogen/src/api/access.rs` (new), `rust/halogen/src/resource.rs`, `rust/halogen-macros/src/resource.rs` | done: a resource that declares neither a form nor a table has no pages, reads as its own representation in every interface and writes from its whole input, which checks itself by Laravel's rules and the resource's and fills the record, in both editions. The Forge's newsletter provider reports the deliveries through one, case `api/resource-without-pages` |
| T59.3 | **Reads (S-PR-17, S-PR-33, S-RD-07, S-RD-09, S-RD-14, S-RD-15).** See the notes below. | `rust/halogen/src/api/handlers/{index,show}.rs` (new) | done |
| T59.4 | **Writes and actions (S-IX-05, S-PR-37, S-AC-18, S-AC-23).** See the notes below. | `rust/halogen/src/api/handlers/{store,update,destroy,action_runs,relationships,runs}.rs` (new), `rust/halogen/src/api/problem.rs` (new) | done |
| T59.5 | **The OpenAPI 3.1 document (S-SC-07, S-IX-02).** See the notes below. | `rust/halogen/src/api/openapi.rs` (new), `rust/halogen/src/console/openapi.rs` (new), `rust/halogen/Cargo.toml` | done |
| T59.6 | **Search and panel actions (S-PR-24, S-AC-01).** `Api::search()` serves `GET {panel}/api/search?search=`, P12's query and authorization over the resources the credential reaches with `ApiAccess::read()`, configured apart from MCP's `search-records`. `Api::action::<A>()` serves a page or panel action that belongs to no resource at `POST {panel}/api/actions/{action}`, with its own authorization. | `rust/halogen/src/api/handlers/{search,panel_actions}.rs` (new) | done |
| T59.7 | **Test kit, docs and demo (D35).** See the notes below. | `rust/halogen/src/testing/api.rs` (new), `rust/halogen/src/testing.rs`, `docs/rust/integrations/http-api.md`, `docs/rust/testing/http-api.md`, `docs/shared/http-api.md`, `rust/examples/shop/samples/roadmap/{integrations,testing}/http-api.rs`, `rust/examples/demo/src/admin/{mod,resources/*}.rs`, `rust/examples/demo/tests/{comments,posts,panel}/api.rs` (new), `rust/examples/demo/README.md` | in progress: the test kit, the guide pages and The Forge's scripts are done, and Go Shop compiles its edition's samples. Left: Rust Shop compiles none of the guide's samples, which sit in `rust/examples/shop/samples/roadmap/{integrations,testing}/http-api.rs`, and `integrations/http-api`, `testing/http-api`, `shared/http-api` and `resources/definition` keep `roadmap: [P59]` (P19 T19.7); `definition` keeps `[P55]` while T55.1 is open |
| T59.8 | **What wave Y5 left open.** See the notes below. | `rust/halogen/src/panel/ai.rs`, `rust/halogen/src/api/{openapi,handlers/panel_actions}.rs`, `go/{ai_access,api_actions,api_document,exposed_schema}.go`, `contract/v1/api.schema.json`, `conformance/http/case.schema.json` | done |

**T59.1 notes**
- **Opt in per panel.** `Panel::api(Api::new())` serves `{panel}/api/..` under the panel's own middleware stack (AGENTS.md: never `web()`), without the session, CSRF or Inertia, and authenticates a bearer credential through P54's resource server: a personal access token or an OAuth access token, with P54 T54.1's scopes narrowing what the user may do. A request without one is a `401` with `WWW-Authenticate`, never a redirect to the login page.
- **API-only and agent-only panels.** `Panel::without_ui()` boots a panel with no pages, login, assets, root view or Inertia middleware: only its API, its MCP server (P55) or both. Boot fails for a panel without a UI that serves neither, and for a page, a widget or a navigation item registered on one.
- **Tenancy.** In a tenant panel (P16) the API is served under the tenant, `{panel}/{tenant}/api/..`, with the panel's membership check, and a credential limited to some tenants (P55 T55.8) is refused under another with the same `404`. The limit is in the credential's `Grant`, so a process or a store that knows no limit fails on the row rather than take it for a whole one.
- **Limits.** `Api::rate_limit(..)` per user, across their tokens (D49, 2026-12-17), through the framework's limiter, with a smaller write limit, as P55 T55.6; denials dispatch T46.4's `AuthorizationDenied` with the origin `Api`, and P53's log reads "via the API".

**T59.2 notes**
- **Opt-in, reads included.** `Resource::api() -> ApiAccess<Self>` is `ApiAccess::none()` by default; `.read()`, `.create()`, `.update()`, `.delete()`, `.action::<A>()`, `.bulk_action::<A>()`, `.relation_manager::<M>()` and `.without_fields([..])` over typed columns open it. MCP's default is read under the policies (D49), but an API route has no per-client consent, so the API opens nothing by default.
- **Representation.** A record's representation defaults to the View page's projection (D11) for one record and the table's for a list, narrowed by `visible_for` and `without_fields`. `.representation::<R>()` replaces it with a host type, `R: Serialize + JsonSchema` built from the record, and `.input::<I>()` replaces the form's input for writes with `I: Input` and `Into` the form's state, so the API takes a simpler or stabler shape than the form without changing it (S-IX-03).
- **No UI needed (S-IX-04).** A resource that declares neither a form nor a table has no pages, in a panel with pages or without: its page URLs are a `404`, and the navigation, the global search and the create menu leave it out. Its records read as its own representation, `representation = T` on `#[halogen::resource]` and `Representation` in Go, in the API, the MCP server and Rust's `AnyPanel::records`, which `ApiAccess::representation` still replaces for the API. A write takes the whole of its input, `input = I` and `Input`, which checks the body by its own rules (Laravel's `Validate` with `Fill` in Rust, a `Rules` method in Go) and the resource's `rules` or `RulesFunc`, as an input outside a request, then fills the record under the policy, the hooks, the transaction, the events and the log. An update takes the whole input. A write's event carries the changes of the representation's fields. Without an input, an access that opens a create or an update fails the boot, and a hook or a setter that builds a page is refused. Its policy and `scope` stay the resource's.

**T59.3 notes**
- **Routes.** `GET {panel}/api/{resource}` and `GET {panel}/api/{resource}/{key}`, with kebab-case segments as the panel's routes. A nested resource (P50 T50.4) is served only under its parent, `{panel}/api/{parent}/{parent_key}/{resource}`, whose `view` is checked first; a record under another parent is a `404`.
- **Lists.** The query string follows the panel's conventions: `search`, `sort=-col`, `filter[x]`, `page` or `cursor`, `per_page`, plus `group`, `summaries` and `read` (a list tab or lens), each from the table's whitelists (D22). The body is the framework's paginator JSON, left as is, with the groups and summaries beside it (P26's and P49's D55 notes).
- **Versions.** A record carries its version token (D24) as an `ETag`, and `If-None-Match` answers `304`.

**T59.4 notes**
- **Writes.** `POST`, `PATCH` and `DELETE` run the resource's own `store`, `update` and `destroy` paths, with authorization per record, the form's or T59.2's input validation, the P22 transaction and hooks, the write events and the log.
- **Preconditions.** `PATCH`, `DELETE` and an action with `requires_version()` (P8 T8.14) need `If-Match` with the record's `ETag`: without it the answer is `428 Precondition Required` (RFC 6585), and with a stale one `412 Precondition Failed` (RFC 9110) with the current representation, so a client reads again rather than overwriting.
- **Actions.** `POST {panel}/api/{resource}/actions/{action}` takes `selection` (`{ keys }`, or `{ all, filters, search, except }` as P49 T49.4 resolves it) and `input`, and answers T8.14's per-record outcomes and the action's data. A queued action (P39) answers `202 Accepted` with a `Location` at `{panel}/api/runs/{id}`, which its starter reads for the batch's status and outcome (S-AC-23).
- **Relationships.** `POST` and `DELETE {panel}/api/{resource}/{key}/relationships/{relation}` attach, detach, associate and dissociate through a relation manager that `ApiAccess::relation_manager` exposes, with the pivot input of its typed attach form.
- **Errors.** Every error is `application/problem+json` (RFC 9457). A validation failure is a `422` whose `errors` list holds one entry per failed input, each with a JSON Pointer to it, or a general entry when no input fits (§ Errors and input mapping).

**T59.5 notes**
- **One source.** `GET {panel}/api/openapi.json` serves an OpenAPI 3.1 document of what the panel exposes, built at boot from the same JSON Schemas 2020-12 that P55 T55.3 generates from the typed builders, so the API and MCP describe one shape. `halogen:openapi` writes it to a file for CI and client generators.
- **The library, decided when the task starts.** utoipa 6.0.0 targets OpenAPI 3.1 and oas3 0.22.0 models it; the task keeps the one that carries schemars' schemas without a second derive, and records why (`roadmap/research/filament-spec-2026-12-05.md`, section 7).

**T59.7 notes**
- **Test kit:** `app.halogen().api(&user).scopes([Scope::Read, Scope::Write])` returns a client over the panel's API with `.get::<PostResource>(..)`, `.patch(..)`, `.action::<Approve>(..)`, and `assert_problem(422, "/title")`, `assert_precondition_failed()` and `assert_accepted()`.
- **Docs:** a guide page: turning the API on, `ApiAccess`, the routes, preconditions, errors, the document, and API-only panels.
- **Demo,** on the magazine's needs:
  - **Comments:** `ApiAccess::read().bulk_action::<Approve>().bulk_action::<MarkAsSpam>()`. Chi Vo's (Moderator) script runs hourly with her personal access token and approves the pending comments of trusted readers, all but those it flags, in one call.
  - **Posts:** `ApiAccess::read().without_fields([Post::fee])`. The newsroom's weekly digest script lists the week's published posts grouped by category.
  - **Issues:** `.action::<SendIssue>()`, queued (P39), answered `202` and followed at its run URL.
  - **Subscribers:** `ApiAccess::none()`, the default.
  - **Not placed:** API-only and agent-only panels (`without_ui`). The Forge's staff work in `/admin` and its contributors in `/write`, and no client of the magazine needs a panel without pages, so the crate's tests cover it.

**T59.8 notes**
- **A panel action of no page (done):** `PanelAction` runs for the user on no record. The user menu shows one, and `Panel::action::<A>()` in Rust or `Panel.Actions` in Go adds one that nothing shows, so a panel without UI has an action for `Api::action::<A>()` and `Mcp::action::<A>()` to open. The boot refuses one that neither interface opens.
- **The OpenAPI document's records (done):** `{resource}.row` and `{resource}.record` describe what the list and the View page show, by the types of the model's columns. No property is required, since the document is built once per panel and a policy may hide any of them. An action's input is an open object for the same reason.
- **The success bodies in the contract (done):** `contract/v1/api.schema.json` holds the page of records, an action's result, a panel action's, an accepted run and a run's status. Both backends build their answers from its types, the OpenAPI document copies its definitions, and both test kits validate against it.
- **HTTP cases with a credential (done):** a case creates a token as a persona and sends it with `$capture`. `api/` has a list and a bulk action with a scope refused, a write with `If-Match`, a queued run at its URL, a nested resource and a record without a View page. No resource of The Forge opens a relation manager to scripts, so the feature tests of both editions cover that alone.

**Acceptance**
- A resource without `api()` has no route, and one with `.read()` refuses `POST` (feature test).
- `fee` appears in no API response for any user, an admin's included (feature test).
- `PATCH` without `If-Match` is a `428`, and with a stale `ETag` a `412` with the current representation (feature test).
- A `422` names each failed input with a JSON Pointer in `application/problem+json` (feature test).
- Approve with `{ all: true, filters: { status: pending }, except: [a, b] }` approves exactly the others and reports one outcome per comment (feature test).
- `SendIssue` answers `202` with a run URL that reports the batch's outcome, and another user's run URL is a `404` (feature test).
- An agenda item under another meetup is a `404`, and a post of The Anvil under The Forge's API is a `404` (feature tests).
- A panel with `without_ui()` and `api(..)` boots with no page, login or asset route; one with neither fails at boot (crate tests).
- The OpenAPI document validates as 3.1 and its schemas match P55's for the same resources (crate test).

**Design notes**
- **Why the panel's handlers:** a second implementation would drift from the panel's policies, projection and validation; the API, MCP and the UI are three doors into the same code (D47), and no UI or agent call needs the API to exist (S-AC-26).
- **Why HTTP's own standards:** preconditions are RFC 9110's `If-Match` and `412`, errors RFC 9457's problem details, and the description OpenAPI 3.1, so any HTTP client and generator understands them without a Halogen convention.
- **Why opt-in reads:** see T59.2's notes; exposure through one interface never implies another (S-PR-03).
- **Shared wiring.** P59 runs beside P55 in wave Y5. `panel.rs`, `routes.rs`, `rust/halogen-macros/src/{lib,args,resource}.rs`, `en.json` and the demo's `admin/mod.rs` and `README.md` are shared there, and the README's scheduling notes give each to one lane; `rust/halogen/src/api/**` is P59's alone.
