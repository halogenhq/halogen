# One Halogen over Laravel for Rust and Laravel for Go (2026-12-11)

On 2026-12-11 the maintainer decided that Halogen becomes one product over several Laravel editions: Laravel for Rust and Laravel for Go first, with the contract and the design ready for any official Laravel edition after them, PHP included. Halogen is designed as if it were built today for two languages, keeps everything it has, and has one design in every language: the same concepts, names and guarantees, with only case and mechanism following the language. Nothing is "Rust one way, Go another", and nothing is patched on.

This document is the evidence for D62 and P69. Section 1 lists the sources. Section 2 holds the findings: how the two frameworks compare, what differs for a Halogen package, how Filament builds its own three-language family and where Halogen does better, and what in Halogen is bound to Rust. Section 3 compares the options for each choice and says why each one won. Section 4 is the Rust-bound inventory with what changes. Section 5 lists the risks, and section 6 the upstream asks for Laravel for Go.

## 1. Sources

- **Laravel for Go:** the framework `laravel/go-framework` at `c23033d` (2026-12-10, branch `0.x`, module `go.laravel.com`, `go 1.27`, version 0.3.0) and the skeleton `laravel/go` at `c1de98e` (2026-12-10), both fresh clones under `.claude/references/`; the docs at `https://laravel.com/go/docs/<page>`, byte-identical to the repository's `docs/*.md` apart from link style.
- **Laravel for Rust:** `laravel/rust-framework` at `70f55f5` (2026-12-10, workspace 0.3.0), the 0.3.0 crates in the cargo registry and their bundled docs.
- **Halogen:** `origin/main` at `d316402b4` (2026-12-11, after P67 and PR #102), and the private `halogenhq/website` read through `gh api`.
- **Filament:** `.claude/references/filament-5.x` at `f99c4abf1` (2026-12-10, "Fix Neo CI on MySQL, MariaDB, PostgreSQL and the Laravel PHP audit (#21376)"), deepened by 300 commits to read the history, and `filament-6.x` at `2e0a2aeca` (2026-12-08).
- **Go:** the Go 1.25 and 1.27 release notes (`https://go.dev/doc/go1.25`, `https://go.dev/doc/go1.27`), the module reference (`https://go.dev/ref/mod`), "Managing module source" (`https://go.dev/doc/modules/managing-source`), the `embed` package doc and `encoding/json/v2`'s doc (`https://go.dev/src/encoding/json/v2/doc.go`). go1.27.5 is the current stable release (`https://go.dev/dl/?mode=json`).
- **Contract tools, run on Halogen's wire shape** (a 2020-12 schema with tagged `$ref` variants, an open plugin variant, a recursive expression, a map, an int64, optional and nullable fields and a version const): cargo-typify 0.10.2, omissis/go-jsonschema 0.24.1, quicktype 26.0.0, json-schema-to-typescript 16.0.0, Ajv 8.20.0, TypeSpec 1.19.0, ts-json-schema-generator 2.10.0; plus the validators the `jsonschema` crate 0.65.0 and santhosh-tekuri/jsonschema v6.0.3.
- **Prior art:** OpenTelemetry, Temporal (`temporalio/features`), Pulumi, Connect's conformance suite v1.0.8, gRPC interop, Inertia, Sentry and Craft, Stripe, the JSON Schema Test Suite and Bowtie, MCP's schema and SDKs (the Go SDK's commit `9305d69`, which deleted its generator), LSP's meta model.
- **Release tools:** release-please v17.12.0, Craft 3.17.0, changesets 3.1.0, release-plz 0.5.0, cargo-release 1.1.7, GoReleaser v2.20.6.
- **Docs mechanics:** Fumadocs' code-block tabs and `<include>` of a file region (`https://fumadocs.dev/docs/markdown`, `https://fumadocs.dev/docs/mdx/include`), read on 2026-12-11.

Anything below marked *(inference)* is reasoning from these sources, not a quoted fact.

## 2. Findings

### 2.1 Laravel for Go and Laravel for Rust are one design in two languages

- **The same docs.** 66 of the editions' roughly 68 doc pages share a file name, and most share their headings: `inertia.md` shares all 33 of Go's headings, `schema.md` 23 of 23, `deployment.md` 15 of 15, `installation.md` 12 of 12. The queues, events, broadcasting, notifications, filesystem, cache, scheduling and workflows pages are often word for word the same.
- **The same release train.** Both shipped 0.2.0 on 2026-12-04 and 0.3.0 on 2026-12-08, and both 0.3.0 releases make the same breaking change: a CSRF failure becomes a 403 with an `X-CSRF-Error: token-mismatch` header (`docs/upgrade.md` of each).
- **The same package story.** Each has a packages guide that tells the same example section by section, with the same Vite 8 configuration for a package's embedded bundle. Go's names "a full admin panel with its own routes, views, and database tables" as a target use, and documents committing a prebuilt build and embedding it with `//go:embed`, so that "applications that install your package don't need Node or Vite".
- **The same wire.** Inertia is built into both (`inertia/` in Go, `crates/http/src/inertia` in Rust), with the same props modes (deferred, optional, lazy, always, merge, once, scroll, live), flash in the page object, history encryption and asset versioning. The paginator JSON is identical (`notes-db.md` §14). Sessions, CSRF (`Sec-Fetch-Site`, then the token) and cookies have the same shape.
- **What differs is the mechanism, and it follows from the language.** Rust uses proc macros and the type system: `#[model]` gives typed `Column<M, T>` constants, `#[laravel::input]`, extractors, discovery and an async container. Go uses struct tags, reflection, generics (Go 1.27's generic methods among them), field pointers, explicit registration lists and `context.Context` threading.

So Halogen can follow the frameworks' own split: one design, with an implementation per language written in that language's idiom. The schema, `@halogenhq/core`, the React renderer and its bundle, the renderer conformance and the docs outline already serve any backend.

### 2.2 What differs for a Halogen package

Closeness: **same** is the same concept and nearly the same API; **close** the same concept with other mechanics; **different** a model that Halogen designs for; **missing** absent on one side or both.

| Area | Laravel for Go | Laravel for Rust | Closeness | What it means for Halogen |
|---|---|---|---|---|
| Package entry | `laravel.Package` with one synchronous `Register(app *laravel.Registrar) error`, which may run more than once on the same value (`package.go:40-51`) | `ServiceProvider` with `config`, `register` and an async `boot` that runs once | close | Go's checks run in `Register` and must be idempotent; no async boot |
| Panel routes outside `web` | `app.Bare(func(*routing.Router, *config.Config))`, the root router with no group middleware (`package.go:133-141`) | `app.routing().routes(..)` (Halogen's `panel.rs`, `routes.rs`) | close | The same design: the panel composes its own stack, never the host's `web` group |
| Session in the panel's own group | `middleware.StartSession{Store}` carries the store as a field, which the app builds privately and puts only in `m.Web` (`middleware/session.go:20-28`, `laravel.go:1087`) | `StartSession` finds the store itself | **Go gap** | Ask upstream (LG1); meanwhile capture the value from the `web` stack through `app.Middleware`, which relies on registration order *(inference)* |
| `Without` | removes every middleware of that type from the final stack, later ones included (`routing/router.go:430-436`) | removes from the inherited stack | different | Going through `Bare` avoids it, as Halogen's Rust rule already does |
| Handlers | one signature, `func(r *web.Request) *web.Response`; `*web.Request` is a `context.Context` | async functions with extractors | different | Handlers are written per language; their routes and responses are the contract |
| Route identity | string names (`.Name("x.y")`, `urls.Route`) | handlers (`route!(handler, ..)`), generic instantiations distinct per panel | different | Go needs a naming scheme per panel and resource, such as `halogen.<panel>.<resource>.<page>` |
| Inertia | `inertia.Middleware{RootView, Share, Version, ErrorPage, ..}`, a struct of function fields (`inertia/inertia.go:45-83`) | `impl inertia::Middleware` | close | A Go panel holds one middleware value per panel, filled with closures over the panel |
| Inertia page assertions | `AssertInertia` fails on a component with no host page file (`webtest/inertia.go:91-101`) | the same (`src/testing/response.rs:1266`) | same | Halogen keeps its own page assertion in both |
| Props to TypeScript | none; `inertia:types` (#482) was closed | none; Halogen uses ts-rs | missing | The contract, not either backend, gives the TypeScript types (section 3.1) |
| Models | plain structs with `json`, `db` and `model` tags, read by reflection and cached (`model/model.go:195-212`) | `#[model]` with typed columns and `Model::META` | different | Same data, other mechanism |
| Typed columns | **strings**: `WhereEq(column string, value any)`; an unknown column panics at query build with the list of valid ones (`model/query.go:121`, `model/model.go:448-457`) | `Post::votes.gt(100)`, checked by the compiler | **different** | Go builders take field pointers on a probe value (section 3.9), checked by the compiler, and resolve them to columns at boot |
| Package access to host models | generic: `model.Query[T]()`, `Create[T]`, `Update[T]`, `FromRoute[T]`, generic methods `Sum[V]`, `WithQuery[R]` | through code the host crate's proc macro generates | **Go is simpler** | Go needs no macro and no code generated into the host |
| Database drivers | runtime values (`Options.Drivers`, `db.From(ctx).Dialect()`) | Cargo features; Halogen names none, and its database code is macro output in the host | **Go is simpler** | Go branches on the dialect at run time |
| Relation aggregates | need a tagged field on the host's model (`model:"count"`), else they panic (`model/aggregate.go:181,187`) | kept in the relation field | **different** | Ask upstream (LG10); meanwhile require the tagged field and check it at boot |
| Runtime, path-keyed rules | **missing**: `validation.Rules` has only unexported fields, and the only constructor is `For(target, rule.Field(&ptr, ..))` (`validation/validation.go:66-74`) | `Rules::field("name", [..])`, which Halogen's form engine builds on (`form/rules`) | **missing in Go** | Ask upstream (LG2); meanwhile Halogen's own rule runner over the public `validation.Rule` interface |
| Policies | `type Ability[U any] func(ctx, *U) error`; no registry, no `before` (`auth/policy.go:28`) | `#[policy] impl PostPolicy` with `before` | different | A Go resource takes ability constructors as typed fields *(inference)*; `ResourceAbility` and `RecordAbility` keep their values |
| Auth pages | global route names: `login`, `password.reset`, `verification.notice`, `verification.verify` | handlers marked `#[auth::page(..)]` | different | A panel can't take Go's global names; U14 and U20 exist in Go too (LG4, LG5) |
| Config | packages read `app.Env()` into their own struct, with `New(configure ...func(*Config))` for code overrides | `#[derive(Section)]` with `#[env(..)]` | **different** | A plugin's config is that language's mechanism; its environment names are shared |
| Services | eager values by type, `laravel.ServicesOf[T](ctx)`; two packages registering one type refuse to start | a lazy async container | **different** | Halogen's services are values in Go |
| Context | immutable: `log.WithHidden(ctx, k, v)` returns another ctx | `context::add_hidden` mutates a task-local | **different** | Toasts collected per request need a pointer that middleware puts on the context *(inference)*; panel, tenant and locale ride into jobs the same way in both |
| Transactions | carried by ctx; a call that passes the handler's `r` runs outside the transaction | implicit | close | Write events inside the transaction (D25) get the transaction's ctx |
| Jobs | structs registered with `app.Jobs(T{})`, options per instance; an unregistered type fails at dispatch | `#[job]`, discovered | close | Every generic instantiation (`ExportChunk[models.Post]`) is listed in `Register` with a stable `JobName()` |
| Events, broadcasting | plain structs, interface listeners, `app.Channels` merged into the app's `/broadcasting/auth` | `#[derive(Event)]`, `#[listener]` | close | One interface listener can feed the activity log; channel names and payloads are the contract |
| Notifications, mail | `Messages(n)` without ctx; `html/template` mail | `#[notification]`, `#[derive(Mailable)]` | close | Precompute URLs and translations; the mail views are written again |
| Assets | `//go:embed` plus `app.Assets(ns, fs)`, served at `/vendor/<ns>/` with the same `?id=` rule (`routing/assets.go:37-46`) | `routing().assets(ns, embed!(..))` | **same, U27 included** | The renderer's bundle is embedded the documented way in both (LG6 mirrors U27) |
| Vite for a package build | reads only the app's manifest | the same | same gap | LG7 mirrors U45 |
| Precognition, localization, soft deletes, global scopes, MFA | none; #431, #462, #475, #213, #442 and #373 were closed | none | missing in both | Halogen's own in both, as in Rust (D38) |
| Package fakes | the fake installer is `go.laravel.com/internal/fake`, which a third-party module can't import | packages build on the framework's fakes | different | Halogen's D35 fakes go through its own services; the framework's typed getters (`Dispatched[E]`, `Pushed[T]`) are exported |
| Test databases | one numbered copy per test package, a never-committed transaction per client | one copy per test | close | Same suites, other isolation unit |
| Generators | `make:command`, `make:job`, `make:migration`; helpers unexported; `make:command` edits `commands.All` | `make:migration` only | missing as a package API in both | `make:halogen-*` stays Halogen's; in Go it also edits a registration list, since Go has no discovery |
| Toolchain floor | Go 1.27, for generic methods | `rust-version` | — | Halogen's Go floor is 1.27 |

The per-area notes behind this table (routing, middleware, validation, config, console, models, queries, auth, testing, queues, broadcasting, notifications, storage, context, localization) cite file and line in both frameworks.

**Maturity.** Laravel for Go's repository was created on 2026-11-10 and tagged v0.1.0 on 2026-12-02, v0.1.1 and v0.1.2 on 2026-12-03, v0.2.0 on 2026-12-04 and v0.3.0 on 2026-12-08, with no GitHub Releases. Its commits are mostly `ampagent` (1,481) and `taylorotwell` (228). Issues are disabled on `go-framework` and `go`. Of its last 600 pull requests, 62 were merged and 245 closed unmerged, 137 of them on 2026-12-05 and 58 on 2026-12-08, mostly without a comment. Its breaking changes so far include `auth.Ability` taking a context (0.2.0), maintenance mode removed and the user type implementing `auth.Authenticatable` (0.3.0), and validation moving from string keys to field pointers (PR #161, before 0.1). The community has pushed for typed columns and upstream has kept strings: #623 (field-pointer column references) is open with no comment, #587 was closed on 2026-12-10, and #595's author closed it, writing that "Go has no way to refer to a field as a value, so the selectors … are too heavy to use everywhere".

### 2.3 How Filament builds one admin across PHP, Rust and Go

Filament's Inertia family, "Filament Neo", lives on the 5.x branch in `laravel-php/`, `laravel-rust/` and `laravel-go/`, beside a shared `ui/`, a `conformance/` directory and the draft `specification/`. Its root `AGENTS.md`: "All three implement the current panel, schema, form and persistence baseline and run the shared conformance suite … The whole-Neo performance gate remains open; conformance does not establish production readiness." The Rust and Go APIs were aligned on 2026-12-06 and 07 (`c68ebc343`, "Add shared Rust and Go conformance tests"), the directories were renamed and PHP added on 2026-12-08 (`6c5a0be50`), and a run of "Align Neo … across implementations" commits followed. 6.x still has the older `rust/` and `go/` layout.

**What it does:**
- **A contract from TypeScript.** `ui/core/contract.ts` (346 lines) is "the one source of the props the backends send". `ts-json-schema-generator` 2.10.0 turns it into `conformance/contract.schema.json` (1,423 lines), with a script that patches a `not: { enum: builtIns }` rule into the custom component and an alias file because the generator can't start from a generic type. `npm run schema:check` fails CI when the file is stale.
- **Hand-written backend types.** Go's page types are unexported structs, and its component props are `map[string]any`; Rust's props are a runtime JSON map built through a `Props` builder. Each conformance runner validates every 200 response against the schema (the `jsonschema` crate in Rust, santhosh-tekuri v6 in Go). Drift is caught at test time, only on what a case reaches.
- **HTTP cases as data.** `conformance/cases/<area>/*.json` (83 files in 20 areas): steps of a request and an expected response, matched exactly except `"$etc": true` and `"$any"`. An accepted difference puts Rust's or Go's own response under `"rust"` or `"go"` with a `note`. No case at HEAD uses one; the list of accepted differences lives in a skill's prose.
- **One fixture written three times.** The cases run against panel `admin` with page `conformance`, built by hand in each language: about 3,000 lines in Rust, 2,400 in Go and 1,100 in PHP, under the rule "Change the fixture in all three languages together", with cases that depend on index positions in the fixture.
- **One vocabulary, native idioms.** "One concept, one word, across Neo implementations, the wire and the docs" (`designing-neo-apis`). Rust `TextInput::new(Post::title)` with typed columns; Go `NewTextInput("title")` with strings; PHP attribute names. Go setters are generic methods constrained to `T | func(*Context) (T, error) | Expression[T]`.
- **Parallel docs, unchecked.** `laravel-rust/docs/` and `laravel-go/docs/` have the same 19 page paths and headings, `ui/docs/` stays backend-neutral, and the example checkers skip blocks that use app modules; "backend docs are not compiled by CI".
- **The UI as source.** No prebuilt bundle: each host's Vite builds Filament's frontend through `@filament-hq/ui-vite-plugin`, which finds it with `cargo metadata` or `go list -m`. Every host needs Node, Vite and Tailwind, and the crate's `include` omits the `ui/` directory the plugin expects.
- **Nothing released.** `@filament-hq/ui` is private at 0.0.0; the Go module path `github.com/filamentphp/filament-laravel-go` doesn't match its monorepo directory; no split workflow, tags or vanity import exist ("Go may move to a `filament.dev` vanity import before launch").

**Its gaps:** a misspelled prop on a component no case renders goes unnoticed; the fixture is the costliest part to maintain; the expression evaluator is written four times; the APIs break their own naming rules (Rust `context.get_string(..)` against "no `Get` prefixes", Go `ctx.String(..)` returning `""` where Rust returns `Option`); the demos are aligned but not identical (Rust `TextInput::new(Post::title)` where Go writes `NewTextInput("headline").Attribute("title")`); the scope is a panel, pages, sections, text, forms, three fields, a repeater, expressions and model persistence, with no resources, tables, infolists, actions, widgets or notifications; the toolchain is pinned to Rust 1.100.1 and Go 1.27 with UI SDK at a beta; and the process depends on one maintainer ("Ask Dan before …") and Amp threads.

**Where Halogen does better:**
- **A neutral contract that is the source, with no generator in the authoring loop.** Filament's TypeScript source privileges the renderer's language and needs a patch script; Halogen's JSON Schema is the source that every language reads (section 3.1).
- **The contract covers the whole wire**, not only page props and method responses: the paginator, flash and toasts, errors, the query string, uploads, broadcast events and catalogs.
- **Fixtures that are real apps.** Halogen's HTTP cases run against The Forge in each language, the reference app that already uses every feature, plus a narrow fixture for misuse, hostile configuration and races. There is no fourth app written three times to keep in step.
- **Builder parity as a suite.** The same declaration must emit the same JSON in each language, case by case, with a reviewed known-missing list; Filament checks only what an HTTP case reaches.
- **Accepted differences are data**, each with its note, checked by the runners, not a skill's prose.
- **Typed in each language.** Rust keeps its typed columns; Go takes field pointers checked by the compiler and resolved at boot, where Filament's Go uses strings.
- **A prebuilt bundle, no Node in the host,** as both frameworks' packages guides document, where Filament asks every host for Node and Vite.
- **Compiled samples in both languages** on the one docs site, and a published Go module with a clean path and tags from the start.
- **Breadth.** Halogen's Rust edition is far past the specification's initial scope, and the Go edition is held to the same suites.

### 2.4 What Halogen has, and what is bound to Rust

The inventory at `d316402b4` classes every part of the repository: **(a)** neutral already, **(b)** a concept every backend implements with the same design, **(c)** Rust-specific, **(d)** tooling.

- **Neutral already (a):** `@halogenhq/core` (framework-free logic, CSS tokens and patterns, the registry, the custom-element contract), `@halogenhq/react`, `@halogenhq/conformance` with its 79-file frozen v1 corpus, the 18 Inertia page names, 49 built-in components and 8 columns, the CSS hooks, the expression and field-state test vectors (`crates/halogen-schema/fixtures/*-cases.json`), the `en` catalog's content, the preview scenes, and the 69 Playwright specs, which select by role, label and text.
- **One design in every backend (b):** every runtime concern of `crates/halogen` (the panel's builder vocabulary, the resource capabilities, forms, tables, actions, widgets, auth, tenancy, notifications, realtime, import and export, the activity log, boot checks, CSP, the testing assertions), the route table and its protocols, the host tables that `halogen:install` writes, and The Forge's domain and seed.
- **Rust-specific (c):** `halogen-macros` (22,037 lines, 46 feature emitters after P67), serde and ts-rs mechanics, the laravel-rust integration (provider, container, `embed!`, config sections, queues, workflows, events, context), the generators that write Rust, trybuild, the Shop doctest and preview pipeline, the `halogen-react` crate wrapper, and the bundled skill's text.
- **The seam for Go.** P67 split `Resource<U>` into capability traits (`resource/capabilities.rs`): `ResourceIdentity`, `ResourceNavigation`, `ResourceSchema`, `ResourceReads`, `ResourceAuthorization`, `ResourceActions`, and the optional `ResourceWrites`, `ResourceExports`, `ResourceImports`, `ResourceGlobalSearch`, `ResourceTenancy`, `ResourceActivityLog` and `ResourceDiscussions`. Each maps one to one to a Go interface; a resource without a capability doesn't register it, in both.

**Rust is the contract's authority today.** The wire types are serde structs in `halogen-schema`; ts-rs (a dev-dependency) writes `packages/core/src/schema.gen.ts` (13,611 lines, 320 types) in a test. Parts of the contract are hand-written in TypeScript (the paginator, `AnyComponent`, the Inertia augmentation, the registry), and the realtime event names live in the React renderer (`packages/react/src/lib/realtime.ts:13-23`). D57 rules out a JSON Schema. Runtime shape checks exist only in Rust's test stack, which deserializes every page into its props type.

**Core reaches into Rust for three things:**
- `en.json` (979 keys) lives in `crates/halogen/resources/lang/` and is imported by core (`i18n.ts`, `vite.lib.config.ts`), the conformance harness and React tests;
- `packages/react` builds straight into `crates/halogen-react/dist` (`vite.config.ts:87`);
- `lint-strings.mjs` reads `crates/halogen/src/**/*.rs` with a regex for the keys the server looks up, and `npm run check` runs `cargo machete`.

**Wire identifiers are derived through Rust's identifiers and string helpers.** An action's ID is its type's name in kebab case (`crates/halogen-macros/src/action.rs:5-15`, D26), a widget's name and its `widget:{name}` prop likewise (`crates/halogen/src/widgets/widget.rs:571-574`), a schema page's and a cluster's default slug are their type's name in kebab case without `Page` or `Cluster` (`crates/halogen-macros/src/page.rs:225-233`, `cluster.rs:115-121`), a resource's slug and labels come from its model's name through laravel-rust's `Str::kebab` and `Str::plural` (`crates/halogen/src/resource/mod.rs:727-731`), and a schema page's table takes its labels from the last segment of its row type's path (`crates/halogen/src/page.rs:389`). The editions' helpers disagree: laravel-rust's `Str::kebab` puts a dash before every capital (`case::delimited`, so `HTTPClient` is `h-t-t-p-client`), Laravel for Go's `str.Kebab` keeps an acronym whole (`str/str.go:239-258`, `http-client`), and their plurals come from two ports of the `pluralize` npm package (`pluralizer` 0.6.0; `gertd/go-pluralize` v0.2.1). A Go host with the same names would get the same IDs only where the two happen to agree.

**The website** (`halogenhq/website`, Next.js and Fumadocs) checks this repository out as the submodule `halogen/` and reads `docs/**`, `CHANGELOG.md`, `roadmap/README.md`, `examples/shop/previews/**` and the React preview build. It aliases the rustdoc fence infos and strips their hidden lines, and it numbers preview scenes by fence position as `examples/shop/build.rs` does: both are Rust-specific.

### 2.5 The wire beyond the UI schema

What a second backend must emit or accept exactly, so that core, the renderer and the conformance suites work unchanged (inventory §5):
- **Pages and props:** 18 page components with their props types, the dynamically keyed `widget:{name}` and `relationManager:{relation}` props, records keyed by column names with unsigned values past 2^53 as strings.
- **Shared props** with their Inertia modes: `panel` (whose `navigation` and `userMenu` are `once` props), `translations` (lazy and `once`, keyed by locale and catalog version), `auth`, the optional `navigationBadges`, `renderHookProps` and `tenants`, the lazy and live `queuedRuns` and `unreadDatabaseNotificationsCount`, and the infinite-scroll `databaseNotifications`.
- **Flash:** `toasts` (an array, in send order), `conflict`, `openUrl`, `bulkOutcome`, `option`, `recoveryCodes`. AGENTS.md writes `inertia::flash("toast", ..)`; the code flashes the plural `toasts`.
- **Paginators:** the framework's three JSON shapes (snake_case), and three places where Halogen builds a simple paginator's JSON itself (U50).
- **The query string:** `search`, `search_columns[x]`, `sort=-a,b`, `group`, `page`, `per_page`, `cursor`, `total`, `tab`, `filter[..]` in its three forms with `filter[]=` for "cleared", the query builder's indexed constraints, and the namespacing of a relation manager's and a schema page's tables.
- **Uploads:** a multipart POST to `{panel}/uploads` answering `{ token }`, an encrypted token bound to the session's CSRF token or the record, and `422 { message, errors: { file } }`.
- **Precognition, CSRF and errors:** `Precognition` headers with `204`, `403` or `422`; a token mismatch on an Inertia visit becomes a `303` back with a toast; the `conflict` flash, never 409 or 423.
- **Broadcasting:** five channel patterns, seven event names and their payloads, and the channel-auth route under the panel.
- **The catalog:** a flat object of keys with `.one`/`.other` plural forms and `:name` placeholders.
- **Assets and the root view:** the renderer's fixed files, `/vendor/halogen-{id}/` with `?id=` hashes, the import map's neutral half, the cookies `appearance`, `prefers_color_scheme` and `sidebar_state`, and the CSP nonce meta.
- **What the framework defines and Halogen relies on:** the Inertia protocol, the paginator JSON, the validation error bag, CSRF headers, signed URLs, Reverb's channel conventions and Precognition's headers. Both editions emit them alike today; the contract states them, so a difference between editions fails a test rather than a page.

## 3. Options and choices

### 3.1 The contract

| Option | Inline tag | Absent ≠ null | Open plugin variant | int64 past 2^53 | Rust types | Go types | TS types and validation | Used by |
|---|---|---|---|---|---|---|---|---|
| **JSON Schema 2020-12, hand-written** | ✅ `oneOf` with `const` | ✅ `required` vs `type: [T, "null"]` | ✅ a custom branch with `not: { enum }` | ✅ by rule: strings | hand-written | hand-written | ✅ json-schema-to-typescript and Ajv | MCP, Filament (generated), Vega-Lite, CloudEvents, DAP |
| TypeScript as the source | ✅ | ✅ | ✅ with a patch | ⚠ `number` unless annotated | hand-written | hand-written | ✅ native | MCP's `schema.ts`, Filament's `contract.ts`, LSP |
| Rust as the source (ts-rs today, schemars) | ✅ | ✅ | ✅ | ✅ | ✅ | hand-written | generated | Halogen today |
| TypeSpec 1.19 | ⚠ the JSON Schema emitter drops an inline discriminated union's tag | ✅ | ⚠ | ✅ | ❌ (Azure-only emitters) | ❌ | via JSON Schema | Azure SDKs |
| Protobuf / ProtoJSON | ❌ a oneof is keyed by member name | ❌ `null` is unset | ⚠ `Struct` | ✅ | ✅ | ✅ | ✅ | OTLP, Connect, gRPC |
| Smithy 2.0 | ⚠ `@discriminated` unstable since 1.75.0 (2026-11-09) | ⚠ | ⚠ | ⚠ | ⚠ unstable | ⚠ early | ⚠ | AWS SDKs |
| quicktype 26, JTD, OpenAPI 3.1 | quicktype merges variants; JTD has no int64 or open unions and dead codegen; OpenAPI adds an API layer Halogen doesn't have | | | | | | | |

**The generators are the deciding fact.** On Halogen's shape, cargo-typify gives a tagged enum only for inline variants with a const tag, and `#[serde(untagged)]` for `$ref` or open variants (its parser is near draft 7, typify#579); go-jsonschema turns every `oneOf` into `interface{}` (its discriminator PR #566 is unmerged); quicktype merges every variant into one struct. Only json-schema-to-typescript gives good output (`A | B | Custom` with literal tags and exact `x?: T | null`). Nobody with tagged and open unions relies on generated Rust or Go types: MCP's Go SDK generated its types once and then deleted the generator ("From now on, we will modify protocol.go directly", `9305d69`, 2025-06-24); rmcp, Filament's Rust and Go, and `lsp-types` are hand-written and held to the contract by tests.

**Why a hand-written JSON Schema won over TypeScript as the source:**
- **It is neutral.** A `.ts` file belongs to the renderers' language; D57 keeps frameworks inside renderers, and the contract should belong to no implementation.
- **No generator in the authoring loop.** Every TypeScript-to-JSON-Schema path needs machinery: Filament's patch script, MCP's draft-07 to 2020-12 string replacement, ts-json-schema-generator's default `if/then` output, `@asType integer` on every integer. Standard over custom (AGENTS.md) rules that out where the standard artifact can be written directly.
- **All three languages validate 2020-12 natively,** with Bowtie-graded validators: Ajv 8.20 (`ajv/dist/2020`), the `jsonschema` crate 0.65.0 and santhosh-tekuri/jsonschema v6.0.3.
- **Rust as the source** is the cheapest migration, but a Go contributor would change the wire by editing Rust.

**How each language uses it.** TypeScript for `@halogenhq/core` is generated with json-schema-to-typescript 16, replacing ts-rs's `schema.gen.ts`, with core's hand-written narrowing helpers for the open component kept. Rust keeps hand-written serde types: built-ins as `#[serde(tag = "component")]` variants with a last `#[serde(untagged)] Custom(Component)` ("untagged variants must be ordered last", serde's docs), and a wrapper where absent and `null` differ. Go writes its types by hand on `encoding/json/v2`, GA in 1.27, whose `embed` field option promotes a field's content "as if it were specified in the parent struct" and accepts `map[~string]T` (`encoding/json/v2/doc.go`): `type Component struct { Component string; Props map[string]any \`json:",embed"\` }` is serde's `flatten` in the standard library, with no custom marshaller. Absent and `null` need more care: on decoding, `encoding/json/v2` leaves a pointer `nil` both when the member is missing and when it is `null` (`https://pkg.go.dev/encoding/json/v2#Unmarshal`), so a pointer with `omitzero` writes the two apart but can't read them apart. Where the contract allows both, Go's type records presence: a small generic type of three states (absent, null, a value) with `MarshalJSONTo` and `UnmarshalJSONFrom` and an `IsZero` that `omitzero` reads, or `jsontext.Value` where the value stays opaque. Rust does the same with `Option<Option<T>>` and serde_with's `rust::double_option`, and each language's contract suite round-trips all three states.

**Rules the contract states:** no JSON number past 2^53 (keys are already strings, as TypeSpec's and ProtoJSON's defaults do); `v` is a `const` per major schema; objects are closed except the documented extension points; the schema is split per area under `contract/v1/`, and the files refer to each other by file-relative `$ref`s with a JSON pointer (`./schema.schema.json#/$defs/Component`). json-schema-to-typescript resolves those through its file resolver, Ajv through each file added under its file name, and the `jsonschema` crate and santhosh-tekuri/jsonschema by loading the files from disk, all offline. An absolute `$id` such as `https://halogenhq.dev/contract/v1/schema.json` would make every tool resolve the relative references against that URL, which needs each one's registry configured or the network, so the files carry none.

**Accepted cost:** no compiler ties the Rust types to the TypeScript ones; drift is caught by validation and round-trip tests, as MCP, Filament and rmcp catch it. The schema is more verbose than a TypeScript interface.

### 3.2 Layout

| Option | For | Against |
|---|---|---|
| **Symmetric roots: `contract/`, `conformance/`, `packages/`, `rust/`, `go/`, `docs/`, `roadmap/`** | Each toolchain has its own root and CI fans out by path, as Filament's and Pulumi's do; the neutral artifacts sit beside the languages, inside none of them | Moving the Cargo workspace touches CI, caches, `rustfmt.toml`, `deny.toml`, scripts and every path in the docs and skills |
| Cargo workspace left at the root, `go/` added | Cheapest | Rust looks primary, against a design made as if from scratch |
| One repository per language | Independent cadence | A contract change can't land atomically with both implementations and their fixtures; D59's reasons for one repository hold again |

The symmetric layout won. Cargo supports it as documented: a virtual manifest at `rust/Cargo.toml` behaves as the root one does, with `Cargo.lock` and `target/` beside it; `cargo package` records `path_in_vcs` for a package in a subdirectory; `include` stays package-relative. `@halogenhq/conformance` stays an npm package whose data the Rust and Go tests read by relative path.

### 3.3 The Go module

- **Path `halogenhq.dev/halogen`, served from `go/`.** The go command reads `<meta name="go-import" content="root-path vcs repo-url [subdirectory]">`, and "subdirectory, if present, is the slash-separated subdirectory of the repository that the root-path corresponds to … only recognized by Go 1.25 and later" (`https://go.dev/ref/mod#vcs-find`, Go 1.25's release notes). halogenhq.dev serves `<meta name="go-import" content="halogenhq.dev/halogen git https://github.com/halogenhq/halogen go">` for `halogenhq.dev/halogen?go-get=1` and its subpaths. The import path's last element matches the package name `halogen`, as `go.laravel.com` matches the framework's, with no split repository. Without the vanity path the module would be `github.com/halogenhq/halogen/go`, whose root package can't be named `go`, a keyword.
- **Tags `go/vX.Y.Z`.** "If a module is defined in a subdirectory within the repository … each tag name must be prefixed with the module subdirectory" (`https://go.dev/ref/mod#vcs-version`); the go command's own test of a subdirectory module tags `foo/subdir/v1.2.3` (`mod_get_subdir.txt`). `vX.Y.Z` and `go/vX.Y.Z` sit on the same commit, as Pulumi's `v3.280.0` and `sdk/v3.280.0` do. The maintainer decided that the Go module is first tagged at the product release that completes Go parity, whatever its number (a module may start at any version, such as `go/v1.3.0`), and with every product release after it; until then it is used by pseudo-version, so no Go tag promises an API that Go parity hasn't reached. A tag is never moved: "Even after a tag is deleted, its content may remain available on module proxies", so Go tags are cut only on green CI, and a bad version is retracted.
- **Floor Go 1.27.** Laravel for Go requires it for generic methods, and so does Filament's Go port; "each major Go release is supported until there are two newer major releases".
- **Packages:** `halogen` (the root), `schema` (the hand-written wire types), `react` (the renderer's bundle), `halogentest` (fakes and assertions, `halogen::testing`'s counterpart). The examples are nested modules under `go/examples/{demo,shop}` with `replace halogenhq.dev/halogen => ../..`, never published and excluded from the library's zip. Tools (golangci-lint, govulncheck) live in `go/tools/go.mod`, run with `go tool -modfile`, as Filament does; `go.work` isn't committed ("generally inadvisable", the module reference).
- **At 2.0** the module path ends in `/v2` and the tags become `go/v2.0.0`; the code stays in `go/`.

### 3.4 The renderer's bundle in Go

Go's `embed` patterns "must not match files outside the package's module, such as … symbolic links", and module zips ignore symbolic links and nested modules' files. So the bundle is a real directory inside the embedding package: `go/react/dist`, embedded with `//go:embed all:dist` and registered through `Registrar.Assets`, exactly as Laravel for Go's packages guide documents, served at `/vendor/<ns>/` with `?id=` hashes. The renderer builds once into a neutral place, and CI writes the same bytes into `rust/halogen-react/dist` and `go/react/dist`, committing both after merge as it commits the dist today. The cost is a second committed copy of a 14 MB build. Cargo flattens symbolic links when it packages, so only Go forces a real copy.

### 3.5 Conformance

| Suite | Data | Run by | Proves |
|---|---|---|---|
| **Contract** | `contract/v{n}` and `conformance/corpus/v{n}` | Ajv in CI, the `jsonschema` crate, santhosh-tekuri v6 | Every corpus file is valid, and the Rust and Go types round-trip every file to equal JSON |
| **Renderer** | the corpus and `elements/` | `runCorpus` and `runElements` (as today) | A renderer draws schema N and N-1 |
| **Builder parity** | each corpus case names the declaration it comes from | a Rust test and a Go test per case | The same declaration emits the same JSON in each language; a coverage test fails on a case with no implementation in a language, unless a reviewed known-missing list names it, as Connect's `--known-failing` does |
| **HTTP** | `conformance/http/<area>/*.json`, Filament's format | `cargo test` and `go test` | Routes, query strings, validation errors, flash and toasts, partial reloads, the 409 asset version, uploads, auth pages and tenancy behave the same; every Inertia response's props validate against the contract |
| **Browser** | the Playwright suite | the same suite with `baseURL` and the server per backend | The shared frontend works end to end on each backend |

**Shared data with a native runner per language** is the dominant pattern (the JSON Schema Test Suite, Filament, Pulumi's `language_test.go`); a process protocol (Connect, Bowtie) pays only when third parties build implementations Halogen doesn't control. Temporal's `features` repository shows side-by-side per-language implementations of one case. Expected values are written from the contract and the rules, never from what one language returns (Filament's rule).

**The HTTP fixture.** Three options: a dedicated fixture panel built identically in each language (Filament's, the costliest part of its setup and an exception to AGENTS.md's rule against resources defined in tests); Shop in both languages (but Shop holds only what the docs need); or The Forge in each language. The maintainer chose The Forge, plus a narrow fixture only for misuse, hostile configuration and races, which the rules already allow; Shop stays the docs' app. Shop's boot and smoke tests are written as HTTP cases too, so the Go spike, which comes before a Go Forge, runs them on Go Shop. The Forge already uses every feature in its domain, so the cases describe a real app, and the Go Forge is built to the same domain and seed.

**Accepted differences** are data in the case: a step's response under `"rust"` or `"go"` with a `note` naming why and where it was decided. The runners refuse an override with no note.

### 3.6 Versions

**One product version** across npm, crates and the Go module, released together, as Halogen already does (`[workspace.package] version = "0.2.0"` and three npm packages at 0.2.0), and as Inertia's client, Pulumi and Sentry do where the pieces must match exactly. A renderer bundle and a backend must agree on schema and props, and users read one changelog and one upgrade guide. The cost: a fix in one language releases all, and 2.0 moves the Go path to `/v2`. Go joins this one version at Go parity (section 3.3). **The schema version `v` stays a separate integer** that changes only on an incompatible wire change, with N-1 renderer support (D31), as OTel's and Stripe's contracts version apart from their SDKs. Per-language versions (OTel, Temporal, Stripe) fit where a separately versioned spec alone defines compatibility.

### 3.7 Release tooling

| Tool | One version for npm, crates and Go | `go/vX.Y.Z` | How it decides a version | Fit |
|---|---|---|---|---|
| **Craft** 3.17.0 | native: one `.craft.yml` version for all targets | `github` targets with `tagPrefix: go/v` and `tagOnly: true`, as sentry-go does | explicit: `craft prepare X.Y.Z`, then `craft publish` after CI | Matches Halogen's explicit, approved releases and imperative commit subjects; mainly used across Sentry's repositories; its ordering of a workspace's crate publishes wasn't verified |
| **release-please** v17.12.0 | `linked-versions` with `cargo-workspace` and `node-workspace` | `"component": "go", "tag-separator": "/"` | inferred from Conventional Commits, or `release-as` per release | Widely used; needs Conventional Commits, which Halogen's subjects aren't |
| changesets 3.1.0 | `fixed` groups, npm-first | no | changeset files | Cargo and Go by hand |
| release-plz, cargo-release | Rust only | n/a | | |
| GoReleaser v2.20.6 | binaries | monorepo tag prefixes are Pro-only | | A Go library's release is its tag |

The choice is made on evidence inside P69, between Craft and release-please, without changing the commit style unless release-please wins on the evidence. Whether npm's trusted publishing can replace the maintainer's two-factor step wasn't verified.

### 3.8 Docs

| Product | Structure | How samples stay correct |
|---|---|---|
| Stripe | one site, a global language selector | a Markdoc validator; sample testing unverified |
| Temporal | a guide per SDK | snipsync splices `@@@SNIPSTART` regions from repositories that compile and test them |
| Pulumi | one site, a language chooser | complete programs per language, run by `pulumi preview` in CI |
| OpenTelemetry | per-language sections | submodules pinned to release tags |
| Filament | parallel per-language trees | none compiled |

**One docs tree and outline, a Rust and a Go tab per sample.** Fumadocs groups adjacent code blocks that carry `tab` into tabs, `tab-group` makes groups switch together and "the selected tab is remembered across visits", and `<include>` pulls a file's `//#region` (`https://fumadocs.dev/docs/markdown`, `/docs/mdx/include`). Each language compiles its samples with its own standard mechanism: Rust samples stay inline rustdoc doctests in Shop, `compile_fail` included; Go samples are files in Go Shop with region markers, built by `go build` and `go vet` and run by `go test`, the "compile where it lives" model of Temporal and Pulumi, since Go has no Markdown doctests. The API reference is docs.rs and pkg.go.dev. A deliberate language difference is stated on its page and in the conformance data.

**Costs:** raw Markdown shows an include directive in place of the Go code, so the site resolves includes in the Markdown it serves (its `.md` pages and `llms.txt`); whether an `::include` with a `tab` meta joins a code-block tab group wasn't verified, and `<Tabs groupId="lang" persist>` is the documented alternative. Inline Go fences extracted by a Go test would keep the Markdown symmetric, but as a homegrown harness. Every page needs Shop in both languages.

### 3.9 One vocabulary

The frameworks name the same concepts the same way and let the mechanism follow the language; Halogen does the same:
- **Rust:** `TextInput::new(Post::title)`, with the resource macro and typed columns.
- **Go:** `halogen.TextInput(&p.Title)` inside a form function over a probe value, `func(p *models.Post) halogen.Schema`. The compiler checks that the field exists and its Go type, and generic constraints keep each builder to its types (a toggle takes only `*bool`). At boot Halogen resolves each pointer to its column through the public `db.Fields`, reads relation kinds from `model:` tags, and fails `Register` on a field that isn't a column, a `db:"-"` field or a missing aggregate field. This is the framework's own typed-field idiom, from its validation (`rule.Field(&f.Title, ..)`, `validation/rule/rule.go:151`, resolved by address in `validation/for.go:242-265`).
- **Capabilities:** each post-P67 capability trait is a Go interface of the same name and methods.
- **Wire IDs never depend on a language's type system; defaults derive from declared names by a contract rule.** The contract defines the case transform and the plural, which are the ones Rust applies today, so no ID changes; Halogen implements them in each language rather than calling the edition's helpers; each ID can be declared explicitly; and a vectors file of names with their slugs and labels, acronyms and irregular plurals included, holds both languages to the rule.
- **Where Go's guarantee moves from the compiler to boot:** whether a field is a column, its relation kind, and D37's image alternative, which Rust holds as a typestate and Go checks at boot (D37 names the boot check as the alternative).

### 3.10 Timing

The restructure (the contract, the layout, the conformance suites, the docs infrastructure and a Go spike) runs right after P68 lands and before wave V, because every later phase writes paths and wire types, P65's plugin platform freezes the contract authors build on (D61), and P18 T18.6 freezes schema v1 with 1.0. The remaining Rust v1 phases build on it, and full Go parity follows Rust v1, so 1.0 isn't held for a second backend.

## 4. The Rust-bound inventory and what changes

| Item | Today | Change | Where |
|---|---|---|---|
| Wire types | serde structs in `halogen-schema`, the source of truth | `contract/v1/*.schema.json` is the source; Rust and Go types are hand-written and tested against it | P69 T69.3, T69.5 |
| TypeScript types | ts-rs writes `schema.gen.ts` | json-schema-to-typescript writes core's types from the contract; ts-rs goes | P69 T69.4 |
| Hand-written TS contract parts | paginator, realtime events in the renderer | stated in the contract, generated into core | P69 T69.3, T69.4 |
| Custom component props | `CustomField::Props: TS` through the `custom-components` feature (D15) | a JSON Schema beside the component, TypeScript generated from it, the backend's props validated against it by the plugin's conformance check | P69 T69.4 |
| Cargo workspace | the repository root | `rust/` with the crates and `rust/examples/{demo,shop}` | P69 T69.1 |
| `en.json` | in `crates/halogen/resources/lang/` | a neutral source; each backend's package carries the same bytes | P69 T69.2 |
| The renderer's dist | Vite writes `crates/halogen-react/dist` | built once to a neutral place; CI writes `rust/halogen-react/dist` and `go/react/dist` | P69 T69.2 |
| `lint-strings.mjs`, `cargo machete` in `npm run check` | read `.rs`; need a Rust toolchain | the frontend check reads TypeScript only; each backend's tests check the keys it looks up; `cargo machete` runs in the Rust job | P69 T69.2 |
| Neutrality gate | `crates/halogen`, `halogen-schema`, `halogen-macros`, core, conformance | the neutral library code and the contract's data: also `contract/`, `conformance/`'s data and runners, and Go's library packages; outside it by name: `rust/examples/**`, `go/examples/**`, the browser suite, `go/react` and the other renderer bindings | P69 T69.2 |
| Corpus | generated by the Rust builders (`crates/halogen/tests/corpus.rs`) | each case names its declaration; builder parity per language | P69 T69.6 |
| Backend conformance | none | the contract, builder-parity and HTTP suites | P69 T69.5, T69.6, T69.8 |
| Action IDs (D26), widget names, page, cluster and resource slugs, labels | Rust's identifiers through laravel-rust's string helpers | derived from declared names by the contract's rule, or declared explicitly | P69 T69.7 |
| Docs samples and previews | rustdoc fences; `build.rs` parses them with `syn`; the website aliases rustdoc fences | tab groups per sample; Go samples by include; the website resolves includes and renders tabs | P69 T69.9, T69.10 |
| Releases | manual, one version | one version, a release tool chosen on evidence, `vX.Y.Z` and `go/vX.Y.Z` | P69 T69.11 |
| AGENTS.md, skills, CI | Rust-only paths and rules | per-language roots, rules and jobs, each page rewritten whole by the task that changes it | every P69 task, for the pages it changes |
| Plugins (D32, D61) | a plugin is a crate | per-language packages under one contract, sharing one frontend bundle | P65, built on P69 |
| The Forge and Shop | Rust | in both languages, same domain and seed | Shop's minimal Go half in P69 T69.12; the rest in the Go parity wave |
| Every runtime concern | Rust | Go port, same suites | the Go parity wave |

## 5. Risks

- **Laravel for Go churns.** Minors so far land every few days and break things (section 2.2's maturity). Halogen runs its Go CI on the minimum `go.laravel.com` it supports, the latest tag and `0.x`, as it does for laravel-rust, and each Go release builds on the framework's current minor.
- **Outside contributions rarely land, and issues are disabled.** An ask can only be a pull request or a discussion, and most outside pull requests are closed in bulk. Halogen's own implementation of what the framework lacks stays until upstream ships (D38), and each ask, a bug fix or a small public API, is filed only after a dedupe of the open and closed pull requests and a verified reproduction, worded as any user's problem.
- **Boot-time column checks.** Go's builders can't prove at compile time that a field is a column, its relation kind or that an aggregate field exists; a mistake fails `Register` at boot, with the panel's named error, rather than the compiler. Every Go Forge test boots the panel, and `halogen:doctor` reports the same checks, so a mistake never reaches production unseen; the docs say which checks are the compiler's in Rust and the boot's in Go.
- **Two committed bundles.** The dist is copied twice; the copies are written by one CI step and checked identical.
- **The vanity path depends on the site.** halogenhq.dev must serve the meta tag for the module's life. proxy.golang.org keeps fetched versions, so an outage hurts only uncached fetches.
- **Drift is caught by tests, not types.** A field the corpus and the HTTP cases never reach can drift silently; builder parity's coverage test and the known-missing list keep the gap visible, and the corpus grows with every phase (D31).
- **Doubled work per feature.** Every feature after the Go parity wave lands in both languages or names its gap in the known-missing list, and The Forge doubles. This is the price of one product over two editions.
- **Filament's Neo is moving fast,** with PHP, Rust and Go under one specification. Its released state is behind Halogen's, and its specification remains Halogen's parity contract in every language (D55).

## 6. Upstream asks for Laravel for Go

Each is a bug fix or a small public API (D38), filed only after a search of the open and closed pull requests (issues are disabled) and a reproduction verified on the framework's `0.x`, shaped as a failing test wherever the ask allows, in neutral wording that never names admin panels, Halogen or Filament. Halogen's own implementation meets each need until upstream ships. "Mirror" names the laravel-rust ask with the same need.

| ID | Ask (neutral wording) | What it unblocks | Mirror | Evidence |
|---|---|---|---|---|
| LG1 | Let a package's `Bare` routes start the application's configured session: a public accessor for the configured `StartSession` or session store, or a `Registrar` method that groups routes under the web stack's session and CSRF middleware alone | A package's own stack outside `web` with the host's sessions | — | `middleware/session.go:20-28`, `laravel.go:1087` |
| LG2 | Rules keyed by input path at run time: a public builder over `validation.Rules` (such as `rules.Field("items.*.qty", rule.Max(n))`) that validates a `map[string]any`, with public message formatting | Forms whose fields are known only at run time | U2, in part | `validation/validation.go:66-74`, `for.go:48` |
| LG3 | A `Without` that removes only inherited middleware, so a group can replace a web-group middleware with another value of its type | Optional once LG1 lands | — | `routing/router.go:430-436` |
| LG4 | Send a password reset link from a context, not only a request, to a route the caller names | Invitations from jobs and commands | U20 | `auth/passwords.go:47-141` |
| LG5 | A verification link to a route the caller names, or an exported email hash | A verify page other than `verification.verify` | U14 | `auth/verification.go:30,160` |
| LG6 | Immutable caching for a package's hashed asset files requested without `?id` | A bundle's chunks revalidated on every load | U27 | `routing/assets.go:37-46` |
| LG7 | Vite tags for a package's embedded build manifest | `modulepreload` for an embedded bundle's chunks | U45 | `vite/`, `view/assets.go` |
| LG8 | NULLS FIRST/LAST ordering, emulated where an engine lacks it | One sort order on every engine (D41) | U22 | none in `db/` |
| LG9 | Escaped `WhereContains`, `WhereStartsWith` and `WhereEndsWith`, and case- and accent-insensitive matching on SQLite | Literal search of user text | U23, U32 | `db/query.go:865-915` |
| LG10 | Relation aggregates without a declared count field | Counts and sums over any relation without changing the host's model | U42, adjacent | `model/aggregate.go:181,187` |
| LG11 | Public failed-jobs and batch listing: list, retry, forget, list batches | The Operations plugin | U10, U11 | check `queue/` before filing |
| LG12 | A public hook for a package's own test fakes, or docs that bless the services route | D35's assertions | — | `internal/fake` |
| LG13 | An exported intended-URL setter | A package's own `Authenticate` | U4, adjacent | `auth/middleware.go:155` |

Others already ask for two of Halogen's needs, so Halogen watches them rather than filing: #511 ("Let packages read the routes and the validation rules", U2's counterpart) and #623 (field-pointer column references). Halogen doesn't ask for what upstream declined or what Halogen owns: global scopes, soft deletes, localization, Precognition, MFA, a model generator and `inertia:types`.

The decisions are recorded in D62, and the work in P69 and the Go parity wave of the roadmap.
