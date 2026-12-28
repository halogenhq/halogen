# Decisions

This is the register of decisions in force. When a decision changes, its entry is rewritten; git history keeps earlier wording. IDs are stable, so docs and specs can cite them.

## Principles

### D23: Best of each, native to each language

Filament is the reference for feature coverage and a source of familiar names. It is not a spec to clone. Halogen takes the best idea from each source: Filament, React-Admin, Refine, Inertia 3, TanStack, shadcn, Laravel and each Laravel edition that Halogen runs on (D62).

Halogen designs each concept once, for every language: what it is, its name and what it guarantees are the same in Rust and in Go, and only how it is written follows the language (D7). Wherever a language, its Laravel edition or a real SPA allows a better design, Halogen uses it:
- **Rust:** compile-time guarantees through typed columns, relations and actions, the resource macro and its generated code.
- **Go:** typed field pointers that the compiler checks and Halogen resolves to columns at boot, generics, and the explicit registration that Laravel for Go uses.
- **Both:** a real SPA, performance, async and queued work, durable workflows, realtime and single-binary deploys.

A guarantee that one language gives at compile time and another at boot is the same guarantee, and the docs say where each language checks it. When Halogen's design departs from Filament's, the phase spec says why. Halogen wins by being better, not by being a port.

### D62: One Halogen over Laravel for Rust and Laravel for Go

On 2026-12-11 the maintainer decided that Halogen becomes one product over several Laravel editions, designed as if it had been built for all of them from the start: it keeps everything it has, and it has one design in every language, with nothing written one way for Rust and another for Go and nothing bolted on. The decisions are final:
- **Backends:** Laravel for Rust and Laravel for Go first, and PHP next, as the maintainer decided on 2026-12-20. P78 builds it, and no release waits for it. The contract and the design are ready for any official Laravel edition after them.
- **A neutral contract.** The wire is hand-written JSON Schema 2020-12 under `contract/v1/`, one file per area joined by file-relative `$ref`s, with no generator in the authoring loop and no language as its source (D1). It covers the UI schema, the page props and shared props, the paginator, flash and toasts, errors, the query-string grammar, uploads, broadcast events and the catalog. `@halogenhq/core`'s TypeScript is generated from it with json-schema-to-typescript; Rust's serde types and Go's `encoding/json/v2` types are hand-written, and each language's tests validate the corpus against the schema and round-trip every file.
- **A symmetric layout:** `contract/`, `conformance/`, `packages/` (npm), `rust/` (the Cargo workspace: the crates and `rust/examples/{demo,shop}`), `go/`, `docs/` and `roadmap/` at the top level. `go/` holds the packages `halogen` (its root: the panel, the resource, plugins and the shared enums), the builders' area packages that mirror Rust's modules (`form`, `table`, `entries`, `action`, `widgets`, `export`, and `imports`, since `import` is a keyword), `schema`, `react`, `vue` and `svelte` (each renderer's bundle, a real copy) and `halogentest`, and `go/examples/{demo,shop}` as nested modules. The neutrality boundary covers the neutral library code and the contract's data: `contract/`, `conformance/`'s data and the runners that read it, `packages/core`, `packages/conformance`, the crates `halogen`, `halogen-schema` and `halogen-macros`, and the Go module's library packages apart from `go/react`. Application code and renderer bindings sit outside it by name: `rust/examples/**`, `go/examples/**`, the browser suite's configuration and specs, and each renderer's packages, `packages/react`, `rust/halogen-react` and `go/react` and Vue's and Svelte's beside them (D57); and what core reads from a language's tree (the `en` catalog, the renderer's build output, the string lint) moves to neutral places.
- **The Go module** is `halogenhq.dev/halogen`, served from `go/` through a `go-import` meta tag on halogenhq.dev with the subdirectory field that Go 1.25 added. Its tags are `go/vX.Y.Z` on the same commit as `vX.Y.Z`, from 0.5.0 on, and its floor is Go 1.27, as Laravel for Go's is.
- **One product version, one release policy (D8):** npm, the crates and the Go module carry one version and are released together. The Go module joins the release train at 0.5.0, which tags `go/v0.5.0` beside `v0.5.0`, and every product release from then on tags Go with the same number. Until then the module is untagged and used by pseudo-version. A major version of 2 or more changes the Go module's path, as Go modules require (`halogenhq.dev/halogen/v2`), while npm and the crates only bump their number. Craft releases them from a manual workflow, gated by the release branch's CI; release-please, which needs Conventional Commits and can't write a Cargo workspace in `rust/`, was rejected. The schema version `v` stays a separate integer (D31).
- **Five conformance suites,** each neutral JSON data that each language's own test runner reads:
  - **contract:** validation and round-trip of the corpus and of presence cases (each optional field absent, `null` and set) in every language;
  - **renderer:** the corpus and the element cases, as `@halogenhq/conformance` runs them (D57);
  - **builder parity:** the same declaration emits the same JSON in each language, with a reviewed known-missing list (D31);
  - **HTTP:** request and response cases in the format of Filament's conformance cases, run against The Forge in each language, plus a narrow fixture only for misuse, hostile configuration and races;
  - **browser:** one Playwright suite, pointed at each backend.

  An accepted difference between languages is data in the case, with a note that says why. Shop stays the docs' app, with its boot and smoke tests alone; its smoke tests are written as HTTP cases, which the Go spike runs on Go Shop, while the full HTTP conformance runs on The Forge in each language.
- **One vocabulary:** the same concept names in every language; only case and mechanism differ (D6, D7). The affixes around a name are mechanism and follow each language, as laravel-rust's `paginate_with` is Laravel for Go's `PaginateFunc`: Rust's `TextInput::new` is Go's `form.NewTextInput`, a closure setter's `_with` is Go's `Func`, and `is_` is `Is`. Rust writes `TextInput::new(Post::title)` over the resource macro and typed columns; Go writes `form.NewTextInput(&p.Title)` over field pointers on a probe value, which the compiler checks and Halogen resolves to columns at boot. The resource capabilities map one to one to Go interfaces of the same names. Wire IDs never depend on a language's type system; defaults derive from declared names by a contract rule, and each can be declared explicitly (D26).
- **Docs and the apps:** the docs are two editions, Rust's and Go's, and one shared section, as Laravel's own docs are editions (D63). Each edition includes named regions from its own Shop (D69). The Forge and Shop exist in both languages, with the same domain and seed (D59).
- **Timing:** the restructure (the contract, the layout, the conformance suites, the docs infrastructure and a Go spike) is P69, right after P68 lands and before wave V. The remaining v1 phases build on it in Rust. Go parity (P70) runs beside the 1.0 gate (P21) in waves on the Rust edition's order, as the maintainer decided on 2026-12-11; 1.0 ships the Rust edition, and the Go edition joins the release train at the release that completes its parity (D16).
- **Releases and upstream:** the release tool is chosen on evidence inside P69, between Craft and release-please, and the commit style changes only if release-please wins. One upstream rule holds for both editions (D38): bugs, and the small features that Halogen can't build on the public API, are filed one at a time, each after a search of the open and closed pull requests and a verified reproduction, in neutral wording, and Halogen's own implementation stays until upstream ships. Halogen's asks of Laravel for Go are LG1–LG13 in the roadmap's Upstream section. The website, `halogenhq/website`, serves the `go-import` meta tag and the docs' editions (D63).

The research is `roadmap/research/multi-language-2026-12-11.md`.

Why:
- **The editions are one design.** Laravel for Rust and Laravel for Go share their docs page for page, their release train and their breaking changes, and Taylor Otwell's post that set off D46 named an admin "for Rust / Go". A Halogen that follows that split reaches both communities with one product, one docs site and one set of guarantees.
- **The frontend is neutral already.** The schema, core, the React renderer and its bundle, the renderer conformance and the docs outline serve any backend (D57); what ties Halogen to Rust is the contract's source, the layout, the build paths and wire IDs derived through Rust's identifiers and its edition's string helpers, and P69 removes each.
- **A neutral, hand-written contract.** Generators from JSON Schema to Rust and Go lose tagged and open unions, which Halogen's schema is made of, and the projects with such unions (MCP's SDKs, Filament's backends, `lsp-types`) hand-write their types and test them against the contract. JSON Schema is the one format that every language validates natively and that belongs to none of them.
- **Ahead of Filament's own family.** Filament builds PHP, Rust and Go from one repository since 2026-12-08, with a contract generated from TypeScript, a fixture written three times, strings for Go's columns, a frontend built in every host and one alpha by 2026-12-12, the crate `filament-laravel` 0.1.0-alpha.1, whose README calls it unreleased and experimental (D60). Halogen's contract is neutral and covers the whole wire, its HTTP cases run against real apps, builder parity is a suite, Go's fields are typed, the bundle needs no Node in the host, and both languages' samples compile.
- **Before the freeze.** Every later phase writes paths and wire types, P65 freezes what plugin authors build on (D61) and P18 T18.6 freezes schema v1, so the restructure costs least right after P68.

Amends:
- **D1:** the contract is JSON Schema; core's types are generated from it, and ts-rs goes.
- **D6, D7:** each convention and form has a Go row beside Rust's.
- **D8:** one version across npm, crates and Go; Go joins the release train with `go/vX.Y.Z` tags at 0.5.0.
- **D11, D13, D21, D37:** each states its mechanism in Go, where boot checks what Rust's compiler does.
- **D16:** the must-v1 set adds P69; Go parity (P70) runs beside the 1.0 gate and doesn't hold 1.0.
- **D17, D19, D29, D41:** each edition's gaps, met by Halogen's own in both.
- **D38:** one upstream rule for both editions: bugs, and the small features that Halogen can't build on the public API, deduped, reproduced and neutrally worded, with Halogen's own implementation until upstream ships.
- **D23:** native to each language rather than Rust-first.
- **D26:** wire IDs never depend on a language's type system; defaults derive from declared names by a contract rule.
- **D31:** the corpus holds for every language, with builder parity.
- **D32, D61:** a plugin is a package per language under one contract.
- **D35:** each language's fakes, `halogentest` in Go.
- **D57:** the contract replaces ts-rs as the types' one source, a renderer is an npm package with a package per backend, and the gate covers the neutral library code and the contract's data.
- **D59:** The Forge lives in `rust/examples/demo` and `go/examples/demo`.

### D63: The docs are two editions and a shared section

On 2026-12-11 the maintainer approved the docs' structure, from an audit of all 277 pages against Laravel for Rust's and Laravel for Go's docs, Filament 6's and Diátaxis, and decided its open questions. The decisions are final:
- **Two editions, as Laravel's.** The Rust edition is served at `/rust/docs/<version>/<section>/<page>` and the Go edition at `/go/docs/<version>/<section>/<page>`, as laravel.com serves `/rust/docs/0.x/…`. The version is `0.x` for the latest release and `main` for the development line. The old `/docs/<section>/<page>` URLs get no redirects.
- **One shared section.** What both editions share, the wire contract, the browser's contracts and guides, the client protocols and the project's policies, is written once at `/docs/<version>/shared/<page>`, one canonical URL that both editions' sidebars list. A shared page holds JSON, TypeScript, JavaScript, CSS, shell and protocol examples, never Rust or Go.
- **The source** is `docs/rust/<section>/<page>.md`, `docs/go/<section>/<page>.md` and `docs/shared/<page>.md`, each folder with its Fumadocs `meta.json`.
- **The outline:** 23 sections and 286 pages per edition and 36 shared pages, grouped in the sidebar by bands (Start, Build, Connect people and clients, Extend, Verify and operate, Look up and maintain). Every section has a landing page, and a feature section lists its explanations, then its tasks under Guides, then its lookups under Reference. Layout components, Pages, Tenancy and Plugins become sections, and the Project section dissolves into Getting started, the shared section and the Upgrade guides. The `writing-halogen-docs` skill's `outline.md` holds it, with each old page's destination; every page is written again from a blank file under it (P69 T69.20).
- **Go mirrors Rust.** The Go edition has Rust's slugs, titles, headings and sidebar order, and holds only the pages whose Go counterpart is written and verified, never a placeholder. Every other Rust page is in `docs/go/known-missing.json`, as builder parity's known-missing list does (D31). A page marked † in the outline, an installation, a test setup, a deployment or a package's integration, is written for Go on its own; the others translate the Rust page's samples and spellings. The historic upgrade guides are Rust's: a Go guide exists only for a release with a real Go migration. `reference/optional-features` documents each edition's own mechanism, Cargo features in Rust.
- **Neutral headings.** H2 and H3 headings name the subject in words ("Maximum length", never `max_length`) and are identical in a Rust page and its Go page, so anchors match and the switcher keeps the reader's place; method spellings live in option tables and prose.
- **Page types** are `tutorial`, `how-to`, `explanation` and `reference`, Diátaxis' names.
- **Availability stays as it is:** the docs describe the whole roadmap as available, and a sample of an unbuilt API names its phases in its `roadmap` front matter.
- **Samples (D69, 2026-12-14).** Each edition includes named regions of its own Shop files. P73 T73.2 freezes the existing sample IDs as region names and runs Rust test samples against seeded Shop.
- **The tutorial** finishes a defined store workflow; the comparison with the finished Shop lives in `getting-started/example-apps`, and the testing chapter tests what the chapters built.
- **Checks against drift,** in the docs test that exists or the standard tooling the repository uses: Go's slugs are a subset of Rust's, with every Rust page it lacks, the upgrade guides aside, in the known-missing list; a Go page's samples are those of its Rust page, each Go scene built through builder parity to the same schema; shared pages hold no Rust or Go; and the pages and each `meta.json` agree. The headings and the outline are the authors' to keep in step (D88).
- **The site** keeps the version, section, slug and heading when the reader switches editions, says when the other edition lacks the page and offers its section and the page it has, searches the chosen edition and the shared section, and serves `llms.txt` per edition.

Why:
- **Laravel splits its docs the same way.** Laravel for Rust and Laravel for Go are two editions with page-for-page docs; a Halogen reader arrives from one of them, and a page in one language reads as a whole, where tabs on every sample mix two procedures wherever installation, tests, deployment or packaging differ.
- **Honest before Go parity.** A Go tab on a page whose Go API doesn't exist yet would be a placeholder or an empty tab; a Go edition of verified pages, with its gaps named, shows exactly what Go does.
- **Written once where it is the same.** The contract, the browser and the project's policies are identical for both editions, and a copy in each would drift; the shared section is their one home.
- **The structure needed fixing anyway.** The audit found buried evaluation pages, nine overlapping clusters, pages that mix independently searched tasks, forms holding the layout components, and a tutorial whose testing chapter copied in unrelated features.

Rejected:
- **One tree with a Rust and a Go tab per sample,** D62's first form: Fumadocs' tab groups fit a sample, not a procedure, and the Go half of most pages wouldn't exist until Go parity.
- **A copy of the shared pages in each edition:** two URLs for one text, which search and agents would split.

Amends:
- **D62:** the docs are editions and a shared section, not one tree with language tabs.

### D46: Independent, complete and AI-forward

On 2026-12-04 Taylor Otwell posted that he is "very interested in the next-gen Nova / admin for Rust / Go", that "it will be very AI forward, possibly a mix of generative UI and fixed, and have MCP", and that he would "like it to be free and open source" (https://x.com/taylorotwell/status/2128905845635428441). It is an intent; no product exists. A free first-party admin would compete with Halogen for the same users.

The maintainer decided on 2026-12-05 that Halogen keeps going independently, under the MIT licence, and competes on four things at once:
- **Type-safe:** builders bound to typed columns, relations and actions, so misuse fails the compiler, or in Go the panel's boot where the compiler can't see it (D7, D21, D23, D26).
- **Complete:** full Filament 6.x parity and what Nova, React-Admin and Refine do better, in v1 (D16).
- **Fast:** a real SPA on Inertia 3 (D33) and a compiled server measured by the bench (P38 T38.2).
- **AI-forward in core:** an MCP server (D47), AI access through tokens and OAuth (D48) under the policies (D49), generative UI (D50), an in-panel chat on the host's own provider (D51) and dev-time MCP for coding agents (D52), all free (D34), in v1 (D53, D60).

Two rules follow:
- **Standards, not Halogen-only protocols:** MCP 2026-07-28, MCP Apps, OAuth 2.1 as MCP's authorization spec profiles it, and the AI SDK's UI message stream, so any MCP host and client works with a Halogen panel.
- **Use the official MCP SDKs** for both servers (D68). The assistant's provider layer follows the framework's AI SDK when it ships (D38, D51). Halogen supplies tokens and OAuth (D48).

The research behind D46–D52 is `roadmap/research/ai-and-mcp-2026-12-05.md`.

Later on 2026-12-05, "complete" came to include Filament's cross-language specification (D55). On 2026-12-09 the maintainer put a credible 1.0 first, with v1 competing on the first three and the AI after 1.0; on 2026-12-12 the AI came back into v1 whole (D60), so v1 competes on all four.

On 2026-12-11 the maintainer took the post's "Rust / Go" at its word: Halogen is one product over both editions (D62).

### D55: Filament's cross-language specification is v1's parity contract

On 2026-12-05 Dan Harrin committed a draft cross-language Filament specification to the 5.x branch of `filamentphp/filament` ([`specification/`](https://github.com/filamentphp/filament/tree/5.x/specification), commit `bc124d5`). It describes "the concepts and behavior shared by PHP, Rust, and future implementations", so an official Filament for Rust is coming and will compete with Halogen for the same users. The maintainer decided the same day:
- **Parity contract:** every requirement of the specification's initial scope is covered or planned before the gate (D8, D16). The review, `roadmap/research/filament-spec-2026-12-05.md`, checks 188 requirements against `main` and wave J: 83 covered, 56 planned and 49 gaps. Each gap is a task in the phase that owns it (P8 T8.14, P16 T16.9, P35 T35.6–T35.7, P38 T38.7, P55 T55.8, P56's chat tasks, and scope notes on P12, P26, P49 and P50) or a phase of its own: P59 (an HTTP API and API-only panels), P60 (page discussions), P61 (collaborative rich text) and P62 (resources beyond one ORM).
- **A capability contract, not an API:** the specification leaves each language's API to its implementation (its future-scope, "Open decisions"). Halogen meets each capability its own way, in every language it runs on (D62): typed builders and typed actions (D23), one contract that every language is tested against (D1), its naming rules (D6), and Filament 6.x's names where a concept is shared (D10). It copies neither the specification's terms nor PHP's methods.
- **Its later scope stays later:** the specification's approved later features and open ideas aren't v1 requirements. Where Halogen ships one already, it keeps it: the activity log (P53), which the specification defers as "history", and soft deletes (P37), which it lists as an idea.
- **Its agent and API interfaces are in v1 (D60):** the MCP server and the agent chat of "Collaboration and agents" (P55 with T55.8, P56) and the API interface with API-only panels (P59) come before the gate, so 1.0 covers the whole initial scope, record collaboration (P60, P61) and resources beyond one ORM (P62) included. The MCP server is stable at 1.0 (D68). Only the assistant's provider layer waits for the framework's AI SDK (D51). The assistant's part in a discussion follows P56 in a phase of its own.
- **Later revisions are read for ideas:** the review of 2026-12-05 stands, and a revision opens no task by itself.
- **One contract in every language:** the Rust edition meets it at 1.0, and the Go edition at Go parity, through the same conformance suites (D62).

Why: the specification is the yardstick against which users will measure any admin on a Laravel edition, and Filament builds its PHP, Rust and Go panels to it. Halogen already meets most of it and goes further in places (stale-write protection by default, typed actions, one wire contract tested in every language, the activity log in v1), so closing the rest before the launch leaves no capability of the contract that only the official port has.

Amends:
- **D16:** the must-v1 set adds the specification's parity, about 56 lane-days by the estimates of the tasks and phases it added.
- **D17:** Halogen maintains English and Vietnamese (D82). Its layouts support right-to-left languages (P35 T35.7) and its numbers, money, dates and times follow a configurable locale (P35 T35.6), as the specification's localization requires.
- **D46:** "complete" means full Filament 6.x parity and the specification's contract.

### D33: Inertia 3 primitives before hand-rolled code

D23 applied to the frontend. Before writing a custom equivalent, use what Inertia 3 already ships and tests: native optimistic visits, cache tags and invalidation, `optional` props with `<WhenVisible>`, instant visits, `rememberKey`/`dontRemember`, live props and Precognition. Specs cite the Inertia source they build on (`IN/packages/core/src/router.ts`, `response.ts:136-141`).

### D10: Vocabulary comes from Filament 6.x

Where Halogen reuses a Filament concept, it uses the Filament 6.x name. It never ships a name that 5.x deprecated, so `BadgeColumn`, `BooleanColumn`, `Placeholder`, `actions`/`bulkActions` and Action `form` are all out. Phase specs are checked against `.claude/references/filament-6.x/docs/14-upgrade-guide.md`. Renaming after v1 would break schema v1.

### D7: Form comes from each language and its Laravel edition

Filament supplies what things are called. Each language and its Laravel edition decide how they are written, and a concept carries the same name in every language, in that language's case (D62):

- **Constructors:** Rust's are `new`, or a named one such as `TextColumn::computed` or `Infolist::with_relations`, `TextInput::new(Post::title)`, as the Rust API Guidelines and laravel-rust use; the laravel-rust docs never use `make`. Go's are `NewX` in the builder's area package, `form.NewTextInput(&p.Title)` returning a `*form.TextInput`, or `New` where the package names the type: Go can't give a function and a type one name in one package, Effective Go names `NewRing` as the constructor of `ring.Ring`, and Laravel for Go uses `New*` 85 times (its `rule.Field` and `rule.Max` return values of a kind type and aren't builders). So `X::new` is `NewX`, and the type keeps the concept's name in both.
- **Arguments are typed, not strings:** typed enums and constants such as `hidden_on(Operation::Edit)` and `HiddenOn(halogen.OperationEdit)`; columns as Rust's `Model::field` constants and as Go's pointers to a probe value's fields, which Halogen resolves to columns at boot; typed relationships (D21).
- **Methods:** Rust's snake_case `max_length`, Go's MixedCaps `MaxLength`; no `get_` or `Get` prefix. Rust builders take and return `self`; Go builders take and return the same pointer, as Laravel for Go's `Route`, `Column` and `Query` do.
- **Setters are named by what they take,** one family per varying setting and one suffix per kind of argument, never one overloaded setter: `x(value)` and `x()`, `without_x()`, `x_on(Operation)`, `x_when(expression)`, `x_with(closure)`, `x_for(ability)` and `x_from(ContainerSize)` in Rust; `X`, `WithoutX`, `XOn`, `XWhen`, `XFunc`, `XFor` and `XFrom` in Go. The callback suffix is each language's own: Rust's standard library, serde and laravel-rust write `or_insert_with`, `serialize_with` and `paginate_with`, and Go's standard library and Laravel for Go write `IndexFunc`, `AfterFunc` and `PaginateFunc`. A moment's callback is `on_x`, `before_x` or `after_x`; `with_` starts only a constructor; Laravel's validation names keep Laravel's spelling. `.agents/skills/halogen-components/references/vocabulary.md` states the grammar in full.
- **Package commands carry the package name:** `make:halogen-*` generators and `halogen:*` tasks in every language, following the convention of Laravel packages.

### D6: Naming conventions

When conventions disagree, this order wins: the language's own guidelines (the Rust API Guidelines; Effective Go and Go's code review comments), then its Laravel edition's docs and skeleton, then the Laravel React starter kit and shadcn for frontend files, then Filament for concepts (D10). A concept has one name in every language, written in that language's case (D7, D62).

| Area | Convention | Example |
|---|---|---|
| Crates, packages, modules | kebab-case crates and npm packages with the `halogen` prefix; one Go module, `halogenhq.dev/halogen`, with short lowercase package names; a renderer is an npm package with a package per backend, all of its framework's name (D57) | `halogen-schema`, `@halogenhq/core`; `halogen-react`, `@halogenhq/react` and `halogenhq.dev/halogen/react` |
| Rust | snake_case modules and functions; UpperCamelCase types, an acronym as one word; SCREAMING_SNAKE_CASE constants; constructors `new`; predicates `is_`, `has_`, `can_`, `should_`; opt-outs `without_`; setters by argument, `x_on`, `x_when`, `x_with`, `x_for`, `x_from` (D7) | `can_view_any`, `without_login`, `UrlAction`, `label_with`, `LOGIN_LIMIT` |
| Go | MixedCaps, exported for the public API, an initialism in one case; constructors `NewX`; no `Get` prefix; predicates `Is`, `Has`, `Can`, `Should`; opt-outs `Without`; setters by argument, `XOn`, `XWhen`, `XFunc`, `XFor`, `XFrom` (D7); enum constants prefixed by their type; sentinel errors `Err…`, error types `…Error` | `CanViewAny`, `WithoutLogin`, `URLAction`, `LabelFunc`, `OperationEdit`, `ErrUnknownColumn` |
| Handlers and middleware | Laravel resource verbs; framework middleware names | `index` … `destroy`, `show_login`; `HandleInertiaRequests` |
| Views, assets, session | Lowercase namespace | `halogen::app`, `/vendor/halogen/*` |
| URLs | Laravel resource routes, kebab-case segments, plural slugs | `/admin/posts/{key}/edit`, `/admin/posts/bulk-actions/delete` |
| Query string | snake_case | `search`, `sort=-name`, `filter[verified]=1`, `page`, `per_page` |
| Halogen JSON | camelCase, Filament property names | `modelLabel`, `recordTitleAttribute`, `recordRouteKeyName` |
| Wire identifiers | kebab-case, derived from a declared name by the contract's rule or declared explicitly; never from a type path (D26) | action `publish-selected`, resource `blog-posts` |
| Record attributes, framework JSON | Left as stored or as the framework emits them | `created_at`; paginator `current_page` |
| Contract | one JSON Schema file per area under `contract/v{n}/` | `contract/v1/table.schema.json` |
| Inertia components, renderer pages | PascalCase under `Halogen/`, typed as `PageComponent`, as both editions' Inertia docs name pages; the Laravel React starter kit's lowercase pages (`auth/login`) rank below them | `Halogen/Resources/Index` → `pages/Resources/Index.tsx` in the React renderer |
| React components, layouts, hooks, lib | kebab-case files with named exports; pages and layouts default-export | `app-sidebar.tsx` → `AppSidebar` |
| TS types | `@halogenhq/core`'s types generated from the contract and its hand-written `types/*.ts`; a renderer's own in its `types/` | `SharedData`, `LayoutProps` |
| Env vars, databases | `HALOGEN_` prefix; snake_case | `HALOGEN_DATABASE_URL`, `halogen_demo` |
| Markdown files | Lowercase kebab-case, except `README`, `CHANGELOG`, `LICENSE*`, `AGENTS`, `CLAUDE`, `SKILL` | `phases/p1-schema-builders.md` |
| Roadmap IDs, branches, commits, tags | Uppercase IDs; lowercase branches; imperative commit subjects; `vX.Y.Z`, and `go/vX.Y.Z` on the same commit (D8) | `P1`, `T1.2`; `phase/p1-l1`; `Add the Select field`; `v1.0.0`, `go/v1.0.0` |

The laravel-rust docs write `auth/Login` with a lowercase directory. Halogen keeps PascalCase for every segment, following the skeleton skill's rule.

## Architecture and contract

### D1: A hand-written JSON Schema contract, with TypeScript generated from it

The wire contract is JSON Schema 2020-12, written by hand under `contract/v{n}/`, one file per area joined by file-relative `$ref`s with JSON pointers, which every tool resolves offline (D62). It is the one source of every type that crosses the wire, and no language is its source:
- **TypeScript:** `@halogenhq/core`'s types are generated from it with json-schema-to-typescript, which every renderer imports (D57), and the frontend's check fails when the generated file drifts from the schema.
- **Rust and Go:** each backend's types are written by hand, serde in Rust and `encoding/json/v2` in Go, whose `embed` option carries an open component's props as serde's `flatten` does. Each language's tests validate every corpus file and every payload its feature tests emit against the contract, and round-trip every corpus file to equal JSON.
- **Rules:** objects are closed except the documented extension points; `v` is a constant per major; no JSON number exceeds 2^53; absent and `null` are distinct, and where a field allows both, each language's type records which: `Option<Option<T>>` in Rust, a three-state generic type in Go, since a Go pointer decodes both as `nil`.

Alternatives considered:
- **Types generated from Rust (ts-rs):** the cheapest path from Halogen's first contract, but Rust stays the contract's authority, and a Go contributor would change the wire by editing Rust.
- **TypeScript as the source,** as MCP and Filament write theirs: it belongs to the renderers' language, and every path from it to JSON Schema needs machinery (a patch script, a draft rewrite, integer annotations).
- **Rust and Go generated from the schema:** cargo-typify turns `$ref` and open variants into untagged enums, go-jsonschema turns every `oneOf` into `interface{}`, and quicktype merges variants. MCP's Go SDK generated its types once and deleted its generator; the projects with tagged and open unions hand-write their types and test them.
- **TypeSpec, Protobuf, Smithy, JTD:** each loses an inline tag, the difference between absent and `null`, the open variant or 64-bit integers.

The union of built-in and plugin components is the schema's: closed built-in variants and an open branch whose `component` is none of theirs (D2). Core keeps `AnyComponent` and an `isBuiltin` guard by hand over the generated types, since an open branch with a string tag doesn't narrow in TypeScript.

Record values are not schema types. On 2026-12-04 the maintainer decided that an unsigned value above 2^53, a key above all, goes over the wire as a string, since a JSON number past JavaScript's `Number.MAX_SAFE_INTEGER` loses digits in the browser (the v1 audit's DX-01, P52 T52.1). Smaller values stay numbers, and Halogen's decoders take both forms.

The maintainer decided the contract on 2026-12-11 (D62). It replaces ts-rs, which exported the Rust types into core from 2026-12-02 until P69.

### D2: Open component model

Components are open `{ component, ...props }` objects, so plugins can add components without changing the contract. The built-ins are closed variants of the contract's component union, tagged by `component`, and any other name takes the open branch, whose props the plugin's own schema describes (D15, D32).

### D3: Resource user type

A resource is generic over the panel's user type, which defaults to the skeleton's user model. In Rust: `#[halogen::resource(model, policy, user = User)]`, where `user` defaults to `crate::models::User`. In Go: a type parameter of the resource, which a host writes once for its panel (D77).

### D77: A Go panel's user type is written once

On 2026-12-16 the maintainer decided that a Go host names the type of its panel's users once in each panel's package, from 0.4.0, where every constructor named it:

```go
var panels = halogen.For[models.User]()
```

- **`For[U]()` returns an empty `Typed[U]`,** whose methods are the constructors that carry `U` and can't infer it: `panels.NewResource[models.Product]()`, `panels.NewDashboard[Filters]("sales")`. Go can't fix one type argument of a function and leave the others, and a generic method can (Go 1.27).
- **A constructor that infers `U` stays a function,** as `NewPanel` and `NewPage`, which take the panel's ability.
- **The package's aliases** `Resource[M]` and `Policy[M]` stand beside `panels`. `halogen:install` writes the three, and the other generators use them.
- **One way only (D36).** `halogen.NewResource[M, U]` and the others went in the same change.

**One check moved from compile time to boot.** A navigation or menu item, a resource's URL action and the second factor's settings carried `U` for their functions alone. They have no type parameter, so the compiler no longer refuses an item of another panel's users. The panel compares the type that each function takes with its own:
- at boot for what the panel lists, with a message that names the item, the panel and both types;
- in the request for an item that `NavigationFunc` builds, which fails with the same message.

It never fails open: a function handed a user of another type returns an error, never "visible" or "allowed".

Why: the parameter said nothing that the panel didn't know, on every item of every panel. What opens records keeps its check at compile time: a resource, a page, a dashboard or a render hook of another user type doesn't compile (D74).

### D92: A PHP declaration names its columns through `Columns`

On 2026-12-23 the maintainer decided:
- **`form()` and `table()` take a `Columns` of the resource's model.** `$post->title` names a column and `$post->author->name` a column of the related model, in place of the strings that P78 proposed. It's the only spelling, and a builder takes no string for a column.
- **PHPStan checks it in the host's analysis,** through the extension that the package ships, and Halogen checks it again at boot and against the migrated tables.
- **A host needs PHPStan at level 5 or higher with Larastan and `parseModelCastsMethod: true`,** and an `@extends \Halogen\Resource<Post>` line on each resource. `halogen:doctor` reports a lower level and the missing setting.

Why: a string carries no model, so a rule has to guess it from where the call stands. The guess fails in shared fields, nested schemas and a plugin's own fields, where `Columns` carries the model along. Of eleven planted mistakes, analysis catches ten, and the boot check with the tables all eleven. The evidence is [S7](spike/s7-php.md).

### D93: The PHP package is `halogen/halogen`

On 2026-12-23 the maintainer decided:
- **`composer require halogen/halogen`.** The official plugins take the same vendor, as in `halogen/tags`. GitHub and npm stay `halogenhq`.
- **Packagist lists it** from `halogenhq/halogen-php`, the read-only split of `php/`, to which each release adds a commit and its tag (D99).

Why: a package's name can't change, and Packagist protects a vendor once it has a package. Its guide [recommends](https://packagist.org/about) the same vendor and package name for a project with a name of its own. `filament/filament` and `moonshine/moonshine` do so from organizations with longer names, and the crate is `halogen`.

### D11: Browser payload projection

Records reach the browser projected to the declared columns and fields, the route key and the title, keyed by their column names, so an undeclared column can't be serialized. Opt out with `without_projection` (`WithoutProjection` in Go). The shared user is a typed `PanelUser`.

Each language holds the rule its own way:
- **Rust:** a generated row struct per page (index, edit, View), not a runtime map. Its `Serialize` impl is generated too rather than derived, because its keys are the model's column and route key names, and a derive would need Halogen to re-export all of `serde`, which degrades the host's compiler errors.
- **Go:** a writer that reads only the declared fields of the model, resolved to their `db` column names at boot, and never marshals the model, so neither its `json` tags nor a field added later reach the browser.

This is stricter than Filament's whole-model exposure, which matters because an SPA keeps props in page JSON and in history.

### D13: Typed icons

An icon is a typed lucide icon name. The contract lists the 2,169 names of a lucide release, checked against `lucide-static`'s `icon-nodes.json`, and core's TypeScript string-literal union is generated from it (D1); every renderer pins its framework's lucide package at that release, since lucide versions all its packages together (D57). Each backend types the names in its language:
- **Rust:** `halogen::Icon` with one associated const per icon (`Icon::Users`). It isn't an enum: variants such as `Option` and `Box` would be importable items, and rustc would then print `std::option::Option` in every compile error.
- **Go:** the `schema.Icon` string type of the contract's Go types, with one constant per icon (`schema.IconUsers`), which `go generate` writes from `icons.schema.json`. The `Icon` prefix keeps them apart from the package's other names, and they stay out of `halogen`'s.

**An icon's drawing travels with its name** (P74 T74.8). Each backend embeds `lucide-static`'s `icon-nodes.json`, 0.9 MB and 108 kB of gzip, which CI copies as it does the catalog, and sends the nodes of the icons that a response names. They sit in an `iconNodes` map beside the names, in the prop that carries them, so a drawing is there once per prop and lives as long as the names do: a once prop keeps its own, and a deferred or partial one brings its own. A map for the whole page would miss a drawing that a kept prop needs. Records' closures name icons too, which `recordIconNodes` covers beside `records`: the columns and the actions that can name one say so, and no row is scanned for the rest.

The renderer draws them with its framework's lucide package (AGENTS.md, standard over custom). In the React renderer:
- **An icon that a response names** renders through lucide-react's `<Icon>` with its nodes, as a host's `custom:` icon does, in the first render and with no request.
- **An icon that only the browser names**, such as a host's component, is the component's own import from its framework's Lucide package. `Icon` keeps the place of a name without a drawing and reports it once. Lucide advises against `DynamicIcon` for general use, and its map took a chunk for each icon: 18,255 files over the three renderers' bundles in the three languages.
- **The renderer's own icons** are lucide-react static named imports. Those that a form draws go with the primitives that every page loads, and the bundler puts the rest in one chunk, `icons`, that the panel's pages share (P74 T74.6). A guest page loads none of the rest: the login gave back 8.3 kB of Brotli when `icons` stopped coming with it, and the other pages paid 0.4 kB each for the icons that moved.

A page of The Forge fetched 47 to 50 icon files before its icons were complete, after the map that names them. A sprite of every icon would be a request of 99 kB or more for the few that a page shows. A generated map of the renderer's own would be build machinery for Halogen to keep.

### D14: Controlled form state

A form's state is one session of `@halogenhq/core`'s `createFormSession`, over Inertia's core router, its `http` client and Precognition. It holds the form's JSON values, an upload's token in place of its file, and runs the live fields' requests, the merge of a save that another save overtook and the form's actions. Every field takes `{ value, onChange, onBlur, id, ariaDescribedBy, error, disabled }`, and this is also the contract for plugin fields. The values' rules and the props' types are core's, and each renderer binds the session through its `subscribe` and `getSnapshot`, as React's `useSyncExternalStore` does (D57).

The previous approach read values back from the DOM, which blocks repeaters, uploads, dirty tracking and plugin fields.

### D15: Extension contract before the schema freeze

P34 ships before P18. It covers custom pages (schema pages that need no Node, and host pages loaded as a registered ES module) and custom field, column and entry components. A component's props are a JSON Schema beside it: the renderer's TypeScript for them is generated from it as core's is (D1), and each backend's props are validated against it by the plugin's conformance check (D32). The host writes the components for the panel's renderer, React in v1 (D57), or as custom elements for every renderer. No Node remains the default in every language.

This is the ground Filament's `feat/inertia-pages` contests, and that branch can neither render resource pages nor generate types.

### D21: Relationship form

Reads use the relation-typed form, which names the relation and the related model's field, never a string path. In Rust: `TextColumn::count(Post::comments)`, `TextColumn::relationship(Post::user, User::name)`, `RelationManager::new(User::posts)`, `SelectFilter::relationship(Post::user, User::name)` and `Repeater::has_many(Post::comments)`. They are bounded on the public `laravel::model::Relation<M>` and `R::Related` (`REG/laravel-rust-database-0.1.4/src/model/relation.rs:121-123`), as verified by the S5 spike (`roadmap/spike/s5-typed-relations.md`). In Go the same builders take a pointer to the relation's field on the model's probe and to the related field on a probe of the related model; Halogen reads the relation's kind from its `model:` tag at boot and fails `Register` on a field that isn't a relation (D62).

Written columns keep the foreign-key form, `Select::relationship(Post::user_id, User::name)` in Rust, because the foreign-key name of a relation is internal to laravel-rust (`__relation`). Go takes the same form, so a form reads the same in both.

### D22: Table state

Shareable state lives in the URL: search, sort, filters, page and tab. Per-viewer conveniences live in `localStorage`: the column layout (visibility, order, pinning, sizing and density) and the last list query. Named saved views live on the server (P49 T49.6): a view is a named table state, private to its owner or shared with the team, and applying one writes its query to the URL, so the URL stays the one source of shareable state.

On 2026-12-04 the maintainer put saved views in core, free, both per-user named views and views shared with a team through the server (the v1 audit's TBL-64; React-Admin ships them free, `RA/docs/SavedQueriesList.md`). Until then this entry kept no server-side state in v1 and left named views to a paid plugin (D34).

### D41: One search and sort semantics on every engine

A table searches and sorts the same way on Postgres, MySQL, MariaDB and SQLite (D16):
- **Search is case- and accent-insensitive by default,** so "pho" and "PHỞ" both find "Phở". Each engine gets there with its own tool: `unaccent` on Postgres, an accent- and case-insensitive collation on MySQL and MariaDB, and on SQLite a Unicode folding of case and accents (U23). A column opts out for exact matching with `without_search_folding()`.
- **SQLite's large-table search is FTS5,** with the `unicode61` tokenizer and `remove_diacritics`, so P40's full-text mode works on every engine (U30).
- **NULLs sort last in both directions** on every engine, emulated where an engine has no `NULLS LAST` (U22), and a column overrides it with `sort_nulls(Nulls::First)`.

Users of a production target see one behaviour, and a test on one engine means the same on the others (P45). What an edition's public builder lacks for this, Halogen builds with it where it can (D38): the NULL order, FTS5 on SQLite and exact search are Halogen's own, and SQLite's Unicode folding waits on U23 in laravel-rust and LG9 in Laravel for Go, whose public APIs can't register it.

The maintainer decided this on 2026-12-04 (the v1 audit's open decisions 8 and 9, the NULL order delegated to Halogen).

### D42: Exact counts by default

A paginated table counts its records exactly, as Filament and Laravel do: the count is correct, and on most tables it is cheap. A large table opts in explicitly, per table, to one of three modes (P40 T40.3):
- `simple_paginate()`: previous and next, with no count;
- `cursor_paginate()`: previous and next after a cursor, with no count and no offset;
- `count_limit(n)`: a bounded `SELECT count(*) FROM (SELECT 1 … LIMIT n+1)` subquery, which shows "n+" past n and works on every engine.

Halogen never shows an estimate from engine statistics: each engine keeps them its own way, and they are inexact. The docs say when to choose each mode.

The maintainer decided this on 2026-12-04 (the v1 audit's PF-10 and open decision 10).

### D24: Stale-write protection is on by default

Every edit carries a version token: an integer `version` column, else `updated_at`, else a hash of the projected form columns. `update` re-reads the row with `lock_for_update` inside the P22 transaction. On a mismatch nothing is written, and the response is `Redirect::back()` with a typed `conflict` flash limited to projected, policy-visible fields; the renderer merges per field. Opt out with `without_version_check`.

The response is never 409 or 423: Inertia reserves 409 for version and location conflicts, and any other non-Inertia status opens its error modal. Filament keeps the last write silently.

### D25: Write events are a core contract

`RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan` are dispatched inside the P22 transaction, so the listeners that run at dispatch commit or roll back with the write: `#[listener(at_dispatch)]` in Rust (`LR/docs/events.md:376-396`), and in Go the listeners called with the transaction's context, which carries it. They have the same fields in every language. They carry a projected diff, with `PasswordHash` and `Encrypted<T>` values masked by type, the actor from the request's hidden context, and the origin: the panel, an MCP token or OAuth client, or the panel's assistant (D49, P55 T55.6).

Panel writes stay instance writes, because bulk query writes fire no events in either edition (`LR/docs/models.md:1638-1642`). The event shape is plugin API and is frozen by P18. On 2026-12-04 the maintainer put the audit trail in core (D34): P53's activity log stores the events, with a timeline and diffs on View pages and a filterable panel page; until then audit storage and the timeline UI were left to a paid plugin.

### D40: Undo through inverse patches

Deletes and action updates, bulk ones included, are undoable as in React-Admin (`RA/docs/Edit.md:391-392`): the change shows at once, and a toast offers Undo. React-Admin's undoable mode holds the request back until the toast closes; Halogen writes at once, so a closed tab loses nothing, and Undo sends an inverse patch that the server issued (P37):
- **A delete is undone by restoring it,** so its undo needs soft deletes. A resource without them keeps its confirmation modal, since re-inserting a row can't bring back what was deleted with it.
- **An update is undone by an inverse patch:** per record, the previous values of the columns that changed, taken from the write events' diff (D25) and kept on the server under an ID that the toast carries. The client never sends the values.
- **Stale-write protection guards the undo (D24).** Each record's patch carries its version after the write; a record changed since is kept as it is and reported as a conflict, so an undo never overwrites a later save. Each record is authorized again.

The maintainer decided this on 2026-12-04 (the v1 audit's NTF-03 and open decision 13).

### D26: Actions are typed items

An action is a type in every language, with a typed input, `authorize` and `handle`. In Rust it implements `halogen::Action<R>`, with `type Input: Serialize + DeserializeOwned`; in Go it implements `halogen.Action[R]`, whose input is a struct type parameter. URL-only actions use `UrlAction`, so nothing that reaches the server is identified by a free string, and tests name the action by its type: `call_action::<Publish>()` in Rust, `halogentest.CallAction[Publish](..)` in Go.

**Wire IDs never depend on a language's type system; defaults derive from declared names by a contract rule.** An action's ID is derived from its declared name by the rule that the contract defines, kebab case with a dash before each capital but the first, so `PublishSelected` is `publish-selected`, or declared explicitly with the action. The same holds for every identifier that reaches the wire: a widget's name, a schema page's and a cluster's slug (from their declared names, minus `Page` or `Cluster`), and a resource's slug and labels, derived from its model's declared name, with the slug in the plural of the contract's English rules and each label overridable. In Rust the declared name is the item's identifier; in Go it is the name the declaration states. Neither a type path nor an edition's string helpers enter, since laravel-rust's and Laravel for Go's differ on acronyms and plurals, so the same declaration gives the same IDs in every language, which `conformance/vectors/names.json` and a builder-parity case check. Boot fails on an ID that isn't kebab-case or repeats within its scope. Every existing ID is kept (P69 T69.7).

Action IDs become wire contract at P18. A mistyped action or input fails the compiler in either language; Filament uses strings (`F5/packages/actions/src/Testing/TestsActions.php:84`). A serializable input keeps queued actions (P39) and later approval flows possible.

### D27: Export streams by default

CSV export streams the policy-scoped cursor as a download (`Download::try_stream` in Rust, the edition's streamed response in Go), with a row cap and a timeout, so it works on a fresh install with no worker, batch table or notification. Queued exports (`.queued()`, `.Queued()`: XLSX, through rust_xlsxwriter in Rust and a library chosen at Go parity in Go, or very large exports) and imports use queue batches. Durable workflow imports come in 1.x (P39). Filament needs batches, notifications and its own tables before export works (`F6/packages/actions/docs/12-export.md:7-10`).

### D28: Realtime transport

Panel writes broadcast a Halogen-owned, IDs-only `RecordsChanged` after commit, with `to_others()`. The `records` prop is a throttled live prop on that channel, so every user's data is re-queried under their own policy scope and projection (D11). The transport is Inertia's `pusher.ts` with lazily loaded `pusher-js`, with no Echo. Channel auth is a Halogen-owned `Channels` POST route under the panel middleware in every language, because each edition mounts its own channel auth on the application's `web` stack: laravel-rust's `Routing::channels` (`REG/laravel-rust-http-0.1.4/src/broadcast/channels.rs:463-477`) and Laravel for Go's `app.Channels`, which joins the application's `/broadcasting/auth`. The channel names, event names and payloads are the contract's (D1). The default UI is a manual "N updated · Refresh" pill, because rows moving under the cursor hurt usability.

### D29: Halogen speaks the Precognition protocol

The `store` and `update` routes answer Precognition requests: authorize, validate, then stop before writing. Wizard steps use it in v1, and per-field live validation later. Halogen owns its validation pipeline, whose rules, dependent options and hooks are known only at run time, so it answers the protocol itself where Laravel 0.4's own can't reach them (D75), with its headers and statuses in the contract:
- **Rust:** the framework's `.precognitive()` answers without running the handler. The panel's middleware reads the header, takes it out of the request and runs Halogen's validation.
- **Go:** the panel's routes are marked `.Precognitive()`, and a form that passes the framework's validation goes on to Halogen's.

The client ships with Inertia.

### D31: Schema compatibility is a CI fact

A fixture corpus per schema version, `conformance/corpus/v{n}`, is frozen at release and holds for every language:
- **Valid:** every file validates against the contract (D1).
- **Built:** each case names the builder declaration it comes from, and each backend's builders emit exactly that file from that declaration (builder parity, D62). A case a language doesn't build yet sits in a reviewed known-missing list, and a coverage test fails on any other gap.
- **Rendered:** every renderer renders it with axe on every change through `@halogenhq/conformance` (D57), and accepts schema N-1.

Rust's builders wrote v1's files; from P69 a file changes only through a reviewed change to its case, which every language then reproduces, and expected values follow the contract and its rules, never one language's output. It keeps D2's open component model compatible across versions, and the expression and field-state vectors (`conformance/vectors/`) are part of it.

### D32: Plugins are typed, configured in code and checked at boot

A plugin is one package per language Halogen runs on, under one contract: a crate and a Go module of the same name, with the same ID, schema version, configuration names, components and wire, and one frontend bundle built once and embedded by each (D62). Official plugins ship in every language (D61); a community plugin may ship one edition first, and its directory listing names the editions and renderers it supports (D65, D67).

The plugin's interface has the same concepts in every language, each in its language's idiom (D67):
- **Rust:** `halogen::Plugin<U, P>` has `const ID`, `type Config`, `const SCHEMA`, the optional `VERSION` and `MANIFEST_DIR`, `register(&self, panel, &config)`, `boot(&self, panel, &config)` and `providers(&self, providers)`. `providers` adds the service providers of the plugin's crate, as a package's provider adds those it brings along: their `config` discovers the plugin's config section, and their `register` adds its migrations, listeners, commands and services through the `Registrar`. `Config` is a struct that derives `laravel::config::Section`; laravel-rust has no `Section` trait to bound it by (U21), so the bound is `Default + Send + Sync + 'static`.
- **Go:** `halogen.Plugin[U]` is an interface with `ID`, `Schema` and `Register`. A plugin that reaches past its panels implements `PluginInstaller`, whose `Install(app *laravel.Registrar)` reads its settings from the environment and adds its migrations, listeners, jobs, commands and services. `PluginBooter`'s `Boot(app, panel PanelInfo)` runs for each panel that adds it, and `PluginSettings`' `CheckSettings` reports an invalid value among the panel's boot problems. A panel adds the plugin as a value built by the plugin's own constructor and chained setters, through `Plugins(..)`, so a host installs it with `go get` and that one call, as in Rust (P70 T70.40).

Two kinds of setting, two places:
- **The application's choices are the plugin's value,** built with the plugin's own setters, one value per panel: `.plugin_with(Redirects::default().navigation_group(&Desk::Administration))`, as Filament's `$panel->plugin(Plugin::make()->...)`. `.plugin::<Redirects>()` adds the default value. The plugin's pages, handlers, render hooks and jobs read the value of the request's panel with `halogen::plugin::<P>()`, or `halogen.PluginOf` in Go, as Filament's `Plugin::get()`, and a host's settings reach a plugin's resources and pages through `configured_resource` and `page_with` with the host's `PageOptions`.
- **The deployment's settings are the plugin's config section,** read from the environment (P52 T52.4, the v1 audit's DX-25). In Rust, `register` and `boot` receive it and the plugin's code reads it as any section. In Go, `Install` and `Boot` read it from the registrar's `Env`, so every panel's value sees the same settings.

A host installs a plugin with `cargo add` and `.plugin_with(..)`, and lists no provider of the plugin's: the panel brings the providers that `providers` adds, and Laravel registers one of each type, whichever of the application's panels add the plugin, with the value of the first. In Go, the first panel that adds the plugin calls its `Install` once per application. Either way two panels never run a migration or a listener twice. The panel fails to boot, naming the plugin, when a plugin that another adds has a provider that isn't registered.

A plugin's boot reads the panel as its builder and its plugins made it, through `AnyPanel`'s getters in Rust (its ID, path, domain, renderer, locales, tenancy, resources and plugins, with `has_plugin::<P>()`) and `PanelInfo`'s fields in Go, and refuses what the panel makes unsafe, such as a path that the panel answers at.

Boot fails, naming the plugin, on a schema version mismatch, a duplicate ID, a slug collision, an unset configuration section, a component with no renderer, a setting of one value that the host or another plugin set too, and a call to a setting that is the host's alone, such as `guest_access` or `without_session_lock` (P65 T65.30). `halogen::testing::assert_plugin_conforms` checks a plugin's value and `assert_plugin_conforms_in` the plugin as a panel adds it; `halogentest.AssertPluginConforms` does the same in Go. Each validates the plugin's components' props against their schemas (D15). A plugin that fails fast at boot, with a named error, makes D2's open component model safe to depend on across versions.

Since D57 (P63), an asset module is typed by its target, one renderer or `CustomElements`, which `AssetModule::new` and `embedded` take first, and boot also fails, naming the plugin, the component and the renderer, when a component that the plugin renders has neither a module for the panel's renderer nor a custom-element module. A plugin with no components of its own, or whose components are all custom elements, runs on any renderer. A plugin styles its own elements with the panel's utilities: its stylesheet imports `@halogenhq/core/plugin.css`, which references Halogen's Tailwind theme and preset without preflight or token values, compiles with the Tailwind CLI and puts the utilities in the `components` layer, below the panel's and the host theme's, and the page links each stylesheet URL once, whichever modules list it.

### D57: Renderer-neutral, with React, Vue and Svelte renderers

On 2026-12-06 the maintainer asked whether a later Vue or Svelte renderer would be easy, extensible and clean and, answered with recommendations, decided that Halogen is fully prepared for other frontend stacks in v1, in the maintainer's words "ko khuyen nghi gi het, can chuan bi san sang het toan bo" (no recommendations, prepare everything fully). Adding a stack takes a renderer and nothing else: nothing in the backends, the contract, the plugin contract, the theme, the generators or the tests is redesigned for it, and a plugin's component can already be written once for every renderer. v1 ships three renderers: React, which P58 and P63 built, and Vue and Svelte, which P71 ports from it, since the maintainer brought them into v1 on 2026-12-12 (D60). The research is `roadmap/research/renderer-neutral-2026-12-06.md`, and the phases are P63 and P71.

The contract:
- **A framework-free core.** `@halogenhq/core` holds what two renderers would otherwise each write: the generated types, the page names, the evaluator and field states, value decoding, URLs, cache tags, the writes queue on `@inertiajs/core`'s router, the translator and formatting, the registry, the props that custom components receive, and the design system's tokens, preset and fonts (D45). It depends on no UI framework and no framework adapter, as `@inertiajs/core` doesn't.
- **Types from one source.** The shared props and each page's props are in the wire contract beside the schema's (D1, D62), core's types are generated from it, and the Inertia page names are a typed `PageComponent`, so a renderer that misses a page or a renamed key fails `tsc`, as Filament's specification asks of a shared frontend. The contract is JSON Schema, which every language reads, so neither a renderer's language nor a backend's is its source.
- **A renderer is an npm package with a package per backend:** the npm package renders the schema on one framework and builds its bundle once; each backend's package embeds that bundle and the renderer's generator stubs and implements the backend's `Renderer`. In v1 they are `@halogenhq/react`, the crate `halogen-react` and the Go package `halogenhq.dev/halogen/react`, with Vue's and Svelte's named the same way (`@halogenhq/vue`, `halogen-vue`, `halogenhq.dev/halogen/vue`, and `svelte` for each), and neither `halogen` names a framework. A panel chooses by type, `.renderer::<React>()` in Rust, and fails to boot without one unless it serves no UI; `HalogenServiceProvider::<React>` gives the installer and the generators the renderer before a panel exists, and Go's panel and package take the renderer as a value. The renderer selects the bundle, served at `/vendor/halogen-{id}/`, the framework half of the import map, the theme's stylesheet and the stubs. Halogen owns the neutral half of the import map (`@halogenhq/core`, its registry and `@inertiajs/core`).
- **Plugins** without components of their own run on any renderer; components come in asset modules typed by their renderer (D32). Components and pages register by loaders and custom icons as lucide icon nodes, so a module's registrations read the same on every renderer.
- **Framework-free components on Custom Elements,** Filament's `JsField` counterpart on the platform's standard: a field, column, entry, widget, render hook or page written as a custom element, in a module typed `CustomElements`, runs on every renderer, which hosts it with properties in and a `halogen-change` event out, in its light DOM. It goes through the plugin boot check and the conformance suite like a renderer's component, and the generators write it with `--element`. A custom page of either kind declares its header actions in Rust with P8's typed page actions, under the same authorization as a schema page's. Each backend keeps one type per kind; the module decides the technology.
- **The theme contract** is Tailwind 4 with core's preset, D96's tokens and the frozen `data-halogen-*` hooks (P44 T44.5). A host theme targets nothing else, never `data-slot` or a renderer's classes.
- **Conformance:** every renderer renders the schema corpus and hosts the suite's custom elements through `@halogenhq/conformance`, runs the demo's E2E scenarios as its own Playwright project, with selectors by role, label and text only and axe, and passes `halogen::testing::assert_renderer_conforms::<R>()`.
- **A boundary** keeps framework names and imports out of the neutral library code and the contract's data: `contract/`, `conformance/`'s data and the runners that read it, `packages/core`, `packages/conformance`, the crates `halogen`, `halogen-schema` and `halogen-macros`, and the Go module's library packages apart from `go/react`. Application code and renderer bindings sit outside it by name: `rust/examples/**`, `go/examples/**`, the browser suite's configuration and specs, and each renderer's packages, `packages/<renderer>`, `rust/halogen-<renderer>` and `go/<renderer>`. Authors keep the names out, oxlint's `no-restricted-imports` keeps the imports out, and `npm run check` proves that core and the conformance package depend on no UI framework.
- **Complete renderers only.** The contract is proved by core's tests, which run with no framework installed, by a fixture renderer in each backend's own tests, by those checks, and by the Vue and Svelte renderers of P71, each complete and held to the same suites as React's. No renderer ships half-built.

Why: Inertia, which Halogen stands on, is a framework-free core with an adapter per framework, and laravel-rust documents Inertia with React, Vue and Svelte (`LR/docs/documentation.md:28`). Refine shares its logic and a UI test suite across its UI packages the same way (`@refinedev/core`, `@refinedev/ui-tests`). Filament's `JsField` shows that plugin authors want one component for every framework; Custom Elements give it a platform contract that every framework renders and produces, where `JsField`'s `mount` function is Filament's own. Making the split later would move package paths and change the plugin contract after the schema's v1 freeze and after waves K–U had written their frontend code against the old paths, so it runs before them, alone, as wave J3, right after P58.

Amends:
- **D1:** the types are generated into core.
- **D6:** the crates and packages, the page files and the TS types rows name core and the renderer.
- **D13:** the icon names follow a lucide release, not lucide-react's map, and each renderer draws them.
- **D14, D15:** the form session and the custom components' props are core's; each renderer binds them.
- **D16:** the must-v1 set adds P63, about 21.5 lane-days.
- **D18:** each renderer draws its charts with its framework's registry (D96).
- **D31:** every renderer renders the corpus.
- **D32:** asset modules are typed by renderer or as custom elements, and the boot check covers both.

### D44: Tenant billing is hooks only

Halogen ships the billing hooks of a tenant panel, as Filament does, and no billing integration of its own: a `BillingProvider` trait, a billing route in the tenant menu, and a middleware that requires the current tenant's subscription, for the whole panel or per resource and page (P16 T16.8). The provider decides what billing means; Halogen bundles no Stripe or other payment client. Filament's own integration is a separate Spark package (`F6/docs/07-users/03-tenancy.md:244-350`).

The maintainer decided this on 2026-12-04 (the v1 audit's AUTH-20 and open decision 4).

## Security

### D12: Secure defaults, stricter than Filament

These defaults are on in v1, with no opt-out:
- authorization per record for bulk actions;
- inline edits check `update`;
- encrypted history;
- an install policy that fails closed outside `local`;
- file-path and attachment tamper protection;
- formula-injection protection on exports;
- processing caps (500/500/1,000);
- pagination enforcement;
- a TOTP window of ±1 period;
- validated dashboard filters;
- a strict script CSP: a per-request nonce, `'strict-dynamic'` and no `'unsafe-eval'` (D30).

They match or exceed Filament 6.x, and typed builders let Halogen enforce them at compile time or at boot.

### D30: Strict script CSP and a theme set on the server

The default policy is `script-src 'nonce-…' 'strict-dynamic'` with no `'unsafe-eval'`, and a Playwright test fails on any violation. A strict `style-src` is claimed only after it is measured. The theme comes from an `appearance` cookie that Halogen middleware renders into `<html>`. That replaces next-themes and its inline script, which would otherwise need a nonce. With no SSR, the server is the only place to set the theme before first paint. Filament can't drop `'unsafe-eval'` (`F6/docs/09-advanced/06-security.md:516`).

## AI and MCP

### D47: An MCP server in core

Each panel can serve a Model Context Protocol server at `{panel}/mcp`, in core and free (P55). The host turns it on with `Panel::mcp(..)`, and `halogen:install` turns it on in the application it installs into. It speaks MCP 2026-07-28 over Streamable HTTP, and the initialize-based versions that its SDK still serves, since which clients speak 2026-07-28 is unverified.

- **A few generic tools, not one per resource:** `describe-resources`, `list-records`, `get-record`, `search-records`, `create-record`, `update-record`, `delete-record` and `run-action`. A model chooses tools worse past 30–50 of them (`roadmap/research/ai-and-mcp-2026-12-05.md`, section 5), and a tool per resource and operation grows with the panel. `describe-resources` returns each reachable resource's fields, filters, sorts and actions, with the JSON Schemas of their inputs generated from the typed forms and action inputs (D26).
- **Listed per caller:** `tools/list` holds only the tools the credential's scopes and the user's policies allow, which the spec permits (it may vary by credentials, never by connection).
- **The panel's own code path:** a tool runs the resource's query scope, projection, validation, transaction, write events and action handlers. It is another door into the same handlers, not a second implementation, so a fix or a policy applies to both.
- **Streamable HTTP through the official SDK** (D68). In Rust, the panel forwards authenticated requests to `rmcp::transport::StreamableHttpService`. Its `ServerHandler` runs each call in `Context::scope` so the panel's models and helpers see the request. Go uses `github.com/modelcontextprotocol/go-sdk` on the panel's own middleware stack.

The credential belongs to a panel user. D48 defines its scopes and D49 limits the records and operations the client can reach, even when a record contains instructions.

The maintainer decided the server in core on 2026-12-05, and the same day that it is opt-in per panel with `Panel::mcp(..)`, which `halogen:install` turns on in the application it installs into, while a panel that predates it opts in.

### D48: AI clients sign in as the user

An AI client always acts as a user of the panel, never as a service account, through one of two credentials. Both carry scopes (D49), and neither ever reaches further than the user can in the panel.

- **Personal access tokens:** a user creates them on their account page (P54): a name, read-only or read-and-write scopes, optionally narrowed to some resources, and an expiry. The token is shown once, stored as a hash, revocable, and records its last use; creating one asks for a recent confirmation (P51 T51.3). For CI and clients without OAuth.
- **OAuth 2.1, as MCP's authorization spec profiles it:**
  - Halogen is the resource server: RFC 9728 protected-resource metadata, RFC 8707 audience validation, `WWW-Authenticate` challenges with `resource_metadata` and `scope`, 403 `insufficient_scope` for step-up, `Origin` validation, and no token issued for anything else accepted or passed on.
  - The authorization server registers clients by Client ID Metadata Documents, and by Dynamic Client Registration only as a fallback, since 2026-07-28 deprecates it. It checks the RFC 9207 issuer and asks the user's consent on a panel page that names the client, its redirect URI and the scopes, where the user can narrow them; the user revokes a client on the same account page.
  - **Enterprise-managed authorization:** the authorization server also takes MCP's Enterprise-Managed Authorization extension (`io.modelcontextprotocol/enterprise-managed-authorization`, Stable, revision 2026-07-28). An organization's identity provider issues an Identity Assertion JWT Authorization Grant, which the client exchanges through the RFC 7523 JWT bearer grant with no consent screen, since the IdP's policy grants the access. Halogen trusts only the issuer the deploy configures, links the assertion's subject to an existing user and never creates one, issues no refresh token, and caps the grant with the user's policies (D49), as for any credential (P54 T54.7).
- **Halogen's own (D38).** laravel-rust has neither, only `RequestGuard`:
  - Personal access tokens are Halogen's: a host-generated token store and its own guard, all public API, in the token format of Taylor Otwell's #268, which upstream closed with its base branch (U36).
  - The authorization server is Halogen's, built on laravel-rust's public API; nothing upstream offers one (U37). It is written from the specifications, since no maintained Rust OAuth server library covers MCP's profile (oxide-auth's last release is 0.6.1, of 2024-06-02): OAuth 2.1 with PKCE, RFC 8414 metadata, RFC 9728, RFC 8707 audiences, RFC 9207's `iss`, Client ID Metadata Documents with Dynamic Client Registration only as a fallback, and the consent screen in the panel. The MCP conformance suite's authorization-server scenarios run against it in CI.
  - The resource server answers its own challenges, which the public API allows; the request-guard hooks that would shape them are other contributors' open pull requests (U35).

- **A password reset ends both, and an ordinary change keeps them** (2026-12-24), in every panel of the user's type, with one event for each and a sentence to the user:
  - A reset is recovery: nobody proved the old password, and a token or a consent that an intruder made outlives the sessions that the reset ends. An ordinary change follows the current password. OWASP's Forgot Password cheat sheet says that a reset alone may not restore control of a compromised account, and RFC 9700 (4.14.2) lets a server revoke refresh tokens at a password change.
  - Practice differs. Sanctum, Passport, GitHub and GitLab keep tokens on both, with a separate revocation, and Google ends those with Gmail's scopes. Halogen takes the safe side, since its user has no other step that ends everything.
  - No setter. None of those offers its hosts the choice. A script that must outlive a colleague's password has a user of its own.

The maintainer decided the two credentials on 2026-12-05, with enterprise-managed authorization among them, and on 2026-12-09 that the token store and the authorization server are Halogen's own for good (D38).

### D49: What an AI client may do

- **The policies are the ceiling.** What a call may do is the intersection of the user's policies, the credential's scopes and the resource's AI access. A token can narrow what the user may do, and nothing widens it.
- **One declaration for every AI:** a resource's `fn ai() -> AiAccess<Self>`, `AI` in Go, rules the MCP server and the assistant alike (P56 T56.1). The host turns each interface on for the panel.
- **Closed by default** (2026-12-26, 0.8.0): a resource opens nothing to AI until its `ai` says so. `AiAccess::read()` opens describing, listing, reading and searching under its policies. It was read by default from 2026-12-05.
  - The HTTP API opened nothing from the start, and a resource that a team or a plugin adds later reaches a model provider only when somebody writes that it may.
  - **The host may open many in one line:** `additions.open_to_ai()` in its `resources_with` opens what each resource's own `ai` declares, or its reads without one. `AiAccess::none()` stays closed even then.
  - **A plugin offers and the host opens.** A plugin's resource opens nothing, whatever its `ai` declares, until the host's `open_to_ai()`, which then opens all that it declares, its writes among them. A plugin that calls `open_to_ai()` fails the boot.
  - **A relation manager's records follow the related resource's access.**
  - **A closed resource shares nothing with the assistant.** The schema says `openToAi` where the reads are open, so the renderers offer no chip on other pages, and the server drops the rest of a message's context before it keeps the message: the page's record, the list with its search, filters and sort, a selection and a form.
  - **The upgrade is closed.** The doctor advises a panel with an assistant or an MCP server that opens no resource and no action, and the 0.8 guide has the one line that opens them all.
- **Writes are opt-in per resource:** `AiAccess::read().create().update().delete()`, and actions one by one by type, `.action::<Publish>()` (D26).
- **Fields are what the panel shows that user:** lists carry the table's projection and reads the View page's (D11), narrowed by `visible_for` (P27). `PasswordHash` and `Encrypted<T>` values, hidden fields and undeclared columns never leave the server, and `.without_fields([Post::fee])` keeps a field that the user may see away from AI clients.
- **Destructive work is confirmed by the user:** a delete, and an action that requires confirmation or is marked destructive, answers `input_required` with a form elicitation that names what will change, its state signed and bound to the user (MCP's multi-round-trip requests). A client without form elicitation gets a URL elicitation to the panel's own confirmation modal (P8 T8.11's deep links); a client with neither is refused. A consent or a token's scope is not a confirmation. In the assistant, where Halogen is the client, every write waits for the user's approval (D51).
- **Annotations tell the truth:** `readOnlyHint`, `destructiveHint` and `idempotentHint` per tool, and `openWorldHint: false`, since a tool never reaches outside the application.
- **Rate limits:** per user across their credentials, after authentication, and per address before it, through the framework's limiter; MCP's tools page requires them. The assistant has limits of its own (D51).
- **Every write keeps its origin:** write events carry the origin (the panel, an MCP token or OAuth client, or the panel's assistant with its conversation), and the activity log shows it, such as "Minh Nguyen via Claude" (P53). Creating a token, a consent, a step-up and a revocation are security events (P46 T46.4).
- **Record content is data, never instructions:**
  - an MCP result carries `structuredContent` and a text block that marks record values as untrusted data from the application, and the assistant's is JSON in a tool result, with that rule in its instructions;
  - tool and server descriptions come only from code and the host's labels, never from records;
  - results are bounded (at most 50 rows a page, long text truncated with the way to read it whole);
  - no tool runs SQL, code or a URL that the model supplies;
  - state between calls is a signed handle bound to the user, never a credential.

The maintainer decided opt-in writes, the elicitation, the origin and the rate limits on 2026-12-05, the closed default in place of an open one on 2026-12-26, and on 2026-12-17 that the limits count per user, where each credential had a count as well: an OAuth client that a team shares had one budget for all of them. The 120 calls a minute stay. The field rules and the untrusted-data handling follow from D11 and MCP's security guidance.

### D50: Generative UI is Halogen's schema, emitted by the model

The AI composes interfaces from Halogen's own component catalog (D2): it emits Halogen schema, and the prebuilt renderer draws it. It never writes code, HTML, CSS or styles, and nothing it writes is executed.

- **Described, then checked.** A generated screen is a list of parts, each with a width: stats, charts, tables, record views, the host's widgets and Markdown text. The contract's JSON Schema of a screen is the input of the assistant's `show-screen` tool, and the server checks what comes back: every resource, column, filter and aggregate it names must be declared, reachable and visible to the viewer. A provider's strict mode isn't relied on, since each has limits of its own.
- **Queries, not data.** A chart or a table names a resource, its filters, a typed aggregate and a grouping (P11's typed aggregates), and the server runs it under the viewer's query scope and projection. The model can't invent a number or read past a policy, and a saved screen shows today's data.
- **Mixed with the declared UI.** A generated screen opens beside the declared pages. The user can save it, share it with the team and pin it to the navigation, in a table of the host's. It never replaces or changes a declared page. Each part resolves to the data of a widget that the renderer already draws.
- **In MCP hosts, through MCP Apps,** after P56 and in a phase of its own. One `ui://` resource holds Halogen's prebuilt catalog, the tools point at it, and paging, saving and actions inside it are app-only tools, authorized as every tool is (D49). Claude, ChatGPT, VS Code and Microsoft 365 Copilot render it.
- **Versioned with the schema.** A screen is part of contract v1.

Alternatives:
- **A2UI 1.0** is the same pattern as a generic standard: a flat component list bound to a data model, with a catalog per renderer. Halogen's catalog carries the resource, column, field and policy semantics that the server checks; A2UI would add a second format and a data-binding model, and it has no Rust SDK.
- **Model-written code or HTML,** as an artifact, would run model output on the panel's privileged origin.

The maintainer decided full generative UI, both surfaces, on 2026-12-05; it is in v1 (D53, D60). The research (section 6) chose the mechanism: A2UI and json-render standardise it, and MCP Apps is the one cross-host standard.

### D51: An in-panel assistant on the host's provider

The panel ships an assistant in core, free, off until the host configures a provider (P56). The host chooses the provider and the model and supplies its own key, as Laravel's `config/ai.php` does. Halogen ships no key, no proxy, no hosted service and no telemetry.

- **A third interface, not a second path:** the assistant calls the MCP server's tools in the process, as the signed-in user, under D49: the policies, the resources' AI access, the field rules and the origin ("via the assistant"). Three tools are its own: it shows a screen (D50), reads what the user shared, and suggests edits to a form.
- **Every write is approved.** The user sees a card in the conversation with the records and the fields, in the server's words. The proposal is kept on the server with its arguments, keys and versions frozen, its approval counts once, and every gate runs again before it writes. A changed proposal asks again, and an approval overrides no policy or stale-version check. No setting turns it off.
- **Context is the user's to share,** through visible controls: the page's own reference, which they can take off, and the selection and a form's unsaved input, which they turn on. A message carries references, and the tools read them as the user.
- **On behalf of the requester:** it never borrows another person's permissions, and every call is authorized when it runs. An admin who acts as someone else has no assistant.
- **Views belong to the application:** a table or a chart in the conversation pages, sorts and filters with no further step of the model, and resolves for each viewer.
- **The server holds the conversation,** in the host's tables, encrypted, for its user alone, pruned by `halogen:prune`. The browser sends the new message. A run writes to its message's row as it works, so it outlives a lost connection, and any server can follow or stop it.
- **A standard stream, and a client of our own:** the AI SDK's UI message stream, which is documented for any server and which Laravel's own SDK writes, read by a small client in `@halogenhq/core` that every renderer shares (D57). `useChat` weighs 73 kB gzipped without React itself, has a release most days, and its defaults are what a server-held conversation replaces. AG-UI was the alternative protocol; its React layer is CopilotKit's.
- **Cost:** a rate limit, a daily token budget and a step limit for each user, with defaults that the host changes.

**The provider layer is the framework's AI SDK where the edition's Laravel has one without a bug that reaches a user, and Halogen's own elsewhere.** Rust's is `laravel::ai` ([#909](https://github.com/laravel/rust-framework/pull/909), in laravel-rust 0.5.0). Each implementation keeps one method that streams one step of a model, under the SDK's names, with adapters for Anthropic, OpenAI and every OpenAI-compatible endpoint. The evidence for Halogen's own while an edition waits, read on 2026-12-17:

| | Halogen's own | rig-core, and the official SDKs in Go | Waiting for Laravel's |
|---|---|---|---|
| One design (D62) | The same interface, adapters and recorded cases in both | Two libraries, each with its own loop, messages and errors | Rust alone: go-framework has no branch, pull request or release for it |
| Publishing | No dependency: each framework's HTTP client streams server-sent events | rig-core 0.46, 0.47 and 0.48.0-rc.2 between 2026-10-31 and 2026-12-13; Anthropic's Rust SDK is a public beta, first published on 2026-12-16; OpenAI lists no Rust SDK of its own; openai-go began a new major on 2026-12-02 | crates.io takes no git dependency, and #909 is open, in conflict with `0.x` and 136 commits behind it |
| Tests | The frameworks' HTTP fakes see every request | Each library brings an HTTP client of its own | Its own fakes |
| Cost | Three adapters a language. #909's three are about 2,500 lines of Rust | An adapter for each library all the same | None in Rust, and no Go |

In Rust, one adapter over the SDK replaced the three wires (P56 T56.17, D38). The wires came back on Laravel 0.5.0 for the SDK's bugs (P82 T82.4), and Go's stay for its own (P70 T70.60). Laravel 0.7.0 fixes the calls and the cut-off streams that Halogen reported. Rust's SDK still loses a refusal on Chat Completions, and Go's OpenAI's reasoning items, so the wires stay until a release passes every case (P56). A host's `.env` keeps its names in both editions, and a provider named in code takes the SDK's types once its implementation is on it. The run, the approvals, the stream and the storage stay Halogen's: the SDK asks for approval without reading the database, sends the browser what it sends the model, and ends with the connection. The SDK's limits that the assistant meets are upstream asks, listed in P56. Go's provider layer is experimental at 1.0 until #741 (D60).

The assistant meets the specification's "Agent interfaces" (D55) but for its part in a record's discussion, whose answer would have to hold what its least reader may see. That follows P56 in a phase of its own.

The maintainer decided the assistant in core on the host's provider on 2026-12-05, and on 2026-12-17 that it ships whole with the screens, in both editions (D80).

### D52: Dev-time MCP for coding agents

Coding agents get Halogen's context through MCP while a developer builds a panel (P57). It is local-only (stdio), read-only, and fails closed outside `local` and `testing`, as Laravel Boost does.

- **What it serves:** a search of Halogen's version-matched docs that the crate bundles (P19 T19.2); each resource's declaration (fields, columns, filters, actions and the policy matrix); the schema a page emits for a role (P41 T41.4); `halogen:doctor`'s report (P41 T41.1); and the bundled agent skill.
- **Local command.** `halogen:mcp` serves the tools over the official SDK's stdio transport in each edition (D68). `halogen:install --agents` writes the skill. The developer registers the command with the coding agent.
- **Never records:** the dev server reads code, schema and configuration. Records go only through the runtime server, under D48 and D49.

The maintainer chose dev-time MCP on 2026-12-05. The 1.0 compatibility promise covers its tools and command (D68).

### D53: AI is in v1

All of Halogen's AI is in v1, before the gate (D60): AI access (P54), the MCP server (P55), the in-panel assistant and its screens (P56) and dev-time MCP (P57). D46–D52 stand as the design: AI stays in core and free (D34), on the same access, safety and generative-UI rules, and Halogen's v1 competes on being type-safe, complete, fast and AI-forward (D46).

AI access, both MCP servers, the assistant, its tools and its screens are stable at 1.0. Only Go's provider layer is experimental until it moves onto Laravel for Go's AI SDK (U41, P70 T70.60). D60 defines the release terms.

P54 was built in wave S, ahead of the rest, and ships in the 0.x releases; its review closes in wave Y5, where P55's tools run the acceptance checks that need a tool call.

In Go, P70 ports the same tools, scopes and access rules in G11 and G12. G11 serves dev-time MCP and G12 serves the panel's MCP endpoint with `github.com/modelcontextprotocol/go-sdk` (D68). P56 builds the assistant in both editions at once (D80).

### D56: Core AI is back in v1, in part

Superseded by D60: all of Halogen's AI is in v1 (D53). The assistant's rules are in D51.

### D80: The assistant and its screens ship together, in both editions

On 2026-12-17 the maintainer decided:
- **P56 is next,** before the official plugins (P66) and the Vue and Svelte renderers (P71).
- **The assistant and its generated screens ship together** in Halogen 0.5.0 on Laravel 0.4, in both Rust and Go (D83). P56 reaches `main` whole from its own branch.
- **Its breaks land first.** A 0.5.x patch can't break a host (D75), so what P56 changes in existing public API is on `main` before 0.5.0 is cut (P56 T56.1, T56.2).
- **The Forge's assistant follows a script** over its real data and actions, with no provider key and no cost.
- **Quality over speed.** Existing code is refactored or rewritten where the assistant needs a better shape.

Why: the two halves share the tools, the screens' data and the renderer's parts, so a first release with one of them would ship seams that the second moves.

## Release

### D8: Releases and the gate

v1 is complete when the must-v1 set (D16) is done and verified: that is the gate. Its release takes the Laravel minor of the day, and Halogen's 1.0 comes with Laravel's 1.0 (D79). Before it, Halogen publishes 0.x previews from `main`: 0.1.0 on 2026-12-08, 0.2.0 on 2026-12-10 and 0.3.0 on 2026-12-15, then minors that each name the Laravel minor they require, and patches between them (D75, D83). Once work on a minor starts, `main` carries its development version, such as `0.5.0-dev.0` (D81). Before 1.0 a minor may change the public API, with an upgrade guide for each (D36).

**One product version, one release policy (D62).** The npm packages (`@halogenhq/core`, `@halogenhq/react`), the crates (`halogen`, `halogen-schema`, `halogen-macros`, `halogen-react`) and the Go module `halogenhq.dev/halogen` carry one version and are released together, from one changelog and one upgrade guide. A release is tagged `vX.Y.Z` on the release branch's commit, which is merged into `main`. The Go module joins the release train at 0.5.0, as the maintainer decided on 2026-12-17: that release tags `go/v0.5.0` on the commit of `v0.5.0`, since Go requires a module in a subdirectory to prefix its tags with it, and every product release from then on tags Go with the same number. The Go edition then has what Rust's release of that version has. Until then the module is untagged and used by pseudo-version, so no Go version promises an API that Go hasn't reached. A major version of 2 or more changes the Go module's path: Go requires a major version suffix from 2 on, so Halogen 2.0's module is `halogenhq.dev/halogen/v2` and every Go host's imports change with it, while the npm packages and the crates only bump their number; a `go/v2.0.0` tag on a path without `/v2` would make the module unusable. A tag is cut only on green CI and never moved, because Go's module proxy keeps what it fetched; a bad Go version is retracted with a `retract` directive in the next release's `go.mod`. Each release has a GitHub release whose notes are its changelog section; a version with a preview identifier (`-alpha.1`, `-rc.1`) is marked as a prerelease. `v0.1.0` marks the merge of PR #57. The schema version `v` is a separate integer that changes only with an incompatible wire change (D31). The roadmap's README lists the releases and what the next one needs.

**The tool: Craft (P69 T69.11, 2026-12-11).** `.craft.yml` and `.github/workflows/release.yml` release Halogen with Craft 3.17. The maintainer runs the workflow's `prepare` stage with a version once `CHANGELOG.md`'s section for it, which Changie writes (D86), is on `main`: `craft prepare` checks the section (the `simple` changelog policy), writes the version into the three npm packages, their dependencies on each other and the lock file, the Cargo workspace's `workspace.package.version`, the crates' requirements on each other and `Cargo.lock` (its pre-release command, through `npm version`, `npm pkg set` and cargo-edit's `cargo set-version`), commits it on `release/X.Y.Z` and pushes the branch, whose CI is the night's round (D97). The `publish` stage, dispatched from `main` in the `release` environment, has Cargo publish each crate that crates.io doesn't have yet, then runs `craft publish`, once that commit's `ci`, `pack` and `module` checks have passed (D73), publishes the npm packages by trusted publishing, tags the commit, writes the GitHub release and merges the branch into `main`. The Go module joins by configuration: a second `github` target with `tagPrefix: go/v` and `tagOnly: true`, the last in the same `craft publish`, gated by the same checks and by one of the module as the Go proxy will serve it (P70 T70.44).

The two tools were tried against the real repository on 2026-12-11, on the criteria the task set:

| Criterion | Craft 3.17.0 | release-please 17.12.0 |
|---|---|---|
| One version for the npm workspace and the Cargo workspace | Yes: `craft prepare 0.3.0 --no-push` on a clone wrote 0.3.0 into the three npm manifests, their internal requirements, `package-lock.json`, `rust/Cargo.toml`, the crates' requirements and `Cargo.lock`, and `cargo metadata --locked` accepted the result | Not for this layout: its `rust` strategy throws on a virtual manifest ("is not a package manifest (might be a cargo workspace)", `updaters/rust/cargo-toml.ts`), its `cargo-workspace` plugin needs the workspace at the repository's root, and it can't write `version.workspace` (googleapis/release-please#2111, open) |
| The Go tag on the same commit, by configuration | Yes: a second `github` target with its own `tagPrefix`, which Craft runs in the same `craft publish` | Yes: a `go` package with `linked-versions` and `tag-separator: "/"` |
| Crates published in dependency order | Its `crates` target orders a workspace, but reads it only at the repository's root (`targets/crates.ts`, `getCrateMetadata` on the clone's `Cargo.toml`); Cargo's own `cargo publish --workspace` orders `rust/`'s (macros, schema, `halogen`, `halogen-react` in the dry run) and the workflow runs it between Craft's npm and GitHub targets | Publishes nothing: the workflow would run the same `cargo publish --workspace` |
| npm's two-factor step or trusted publishing | Both: OIDC when the job may mint an ID token, and `CRAFT_NPM_USE_OTP=1` asks for the code in a local run | Publishes nothing: the workflow's own `npm publish` |
| A changelog that another tool or a person writes | Yes: the `simple` policy checks that the version's section exists, and the GitHub release takes its notes from it | `skip-changelog` keeps the file, but the release notes still come from Conventional Commits |
| Imperative commit subjects | Kept: the changelog policy reads no commit; Craft's own release commit is `release: X.Y.Z` | Not kept: a dry run of `release-please release-pr` on `main` parsed none of the last 500 commits and opened no pull request ("No commits for path: ., skipping"), even with `release-as`, so every subject would become a Conventional Commit |

Craft wins on five criteria and covers the sixth with Cargo's own command; release-please would change Halogen's commit style and still not write the Cargo workspace. Halogen's commit subjects stay imperative. The flow is the one this decision asks for: a manual prepare, CI on the release branch, then a publish that the status check gates. Craft's `crates` target reading only a root manifest is an upstream gap: when a Craft release takes the workspace's path, the workflow's `cargo publish` step becomes the target (D38's rule for a tool Halogen builds on).

The repository `halogenhq/halogen` is public. All work lands through pull requests to `main`, whose only required check is `ci` (D72, D73). The release branch passes the same check, with the night's round, before publication.

Why previews before 1.0: the Laravel editions move weekly, a host needs a Halogen that builds on its edition's current minor, which 0.1.0, on laravel-rust `^0.2`, stopped doing at laravel-rust 0.3.0, and a project that ships often earns the trust that a complete one only promises. The gate governs what v1 promises, not visibility. Until the maintainer published 0.1.0 on 2026-12-08 and opened the repository, this decision kept both the packages and the repository private until the gate.

Why one version: a renderer's bundle and a backend must agree on the contract exactly, and users read one changelog and one upgrade guide, as Inertia's client packages, Pulumi and Sentry's SDK families do where their pieces must match. A fix in one language releases all of them, which costs little since releases are frequent.

### D16: Must-v1 set

Every phase in the roadmap's table gates v1 (D8) apart from P21, the launch itself, and P70, Go parity. 1.0 is the Rust edition's, built on the multi-language foundation (P69, D62); the Go edition reaches parity in P70, which runs beside the 1.0 gate without holding it, held to the same conformance suites. v1 ships complete and production ready rather than as a minimum: full Filament 6.x parity (5.x where 6.x changed), the cross-language specification whole, its agent and API interfaces included (D55), what Nova, React-Admin and Refine do better, a design system of Halogen's own (P44, P64), a renderer-neutral core with React, Vue and Svelte renderers (P63, P71), the plugin platform (P65) and the official plugins (P66), the multi-language foundation (P69), AI in core (P54–P57, D53) and the HTTP API (P59), and Postgres, MySQL, MariaDB and SQLite as production targets. Core and every official plugin ship complete English and Vietnamese catalogs (D17, D82). Only the Go edition's assistant provider layer can ship experimental (D60). No hacks, workarounds or quick wins. The Backlog holds only gaps that no phase owns; a gap found later becomes a task in the phase that owns it.

How the set came to be:
- **2026-12-04:** the maintainer made v1 complete and production ready: the former should-v1 phases (P12, P15, P16, P26, P37–P42) moved into it (P20 was dropped the same day, D43), with the v1 audit's additions (`roadmap/research/v1-audit-2026-12-04.md`), about 380 lane-days by its estimate. MariaDB joined the production targets the same day (the audit's open decision 11), as a driver of its own in laravel-rust (`LR/docs/queries.md:36`) and in the CI matrix (P45). The parity research and the Rust-first research had defined and amended the first set.
- **2026-12-05:** the specification's parity (D55) added its gaps' tasks and the phases P59–P62, and the move to shadcn's UI SDK base added P58 (D54). AI joined the set (D46), left it (D53) and came back in part (D56) the same day.
- **2026-12-06:** P63, the renderer-neutral core (D57), about 21.5 lane-days.
- **2026-12-08:** P64, the design system rebuilt container-first (D45).
- **2026-12-09:** a credible 1.0 first (D60): P54–P57 and P59 left the set, and the plugin platform (P65) joined it (D61).
- **2026-12-11:** one Halogen over Laravel for Rust and Laravel for Go (D62): P69 joins the set. Once P69 closed the same day, the maintainer ran Go parity (P70) beside the 1.0 gate (P21) rather than after it.
- **2026-12-12:** everything the roadmap put after 1.0 joins the set (D60): P54–P57, P59, P66 and P71, the Vue and Svelte renderers, about 143.5 lane-days in Rust, with their Go halves in P70's waves G11 to G13.

### D60: Everything in 1.0

The maintainer chose the complete v1 scope on 2026-12-12. The release gate covers the product features below, with the same compatibility terms in both editions.

- **Into v1, before the gate:**
  - P54, AI access, built in wave S; its review closes in wave Y5, where P55's tools run the acceptance checks that need a tool call (D53);
  - P55, the MCP server, with T55.8's agent interface;
  - P56 whole: the in-panel assistant and its screens, in both editions (D80);
  - P57, dev-time MCP;
  - P59, the HTTP API and API-only panels;
  - P66, the official plugins (D61);
  - P71, the Vue and Svelte renderers, built from the roadmap's Backlog row, which leaves the Backlog (D57).
- **Stable at 1.0.** AI access (P54), the MCP server (P55), dev-time MCP (P57) and the HTTP API (P59) fall under the compatibility promise. Both MCP servers use the official SDKs (D68).
- **The assistant's providers.** Rust's provider layer is Laravel for Rust's AI SDK (P56 T56.17). Only Go's ships experimental until it moves onto Laravel for Go's (U41, P70 T70.60). Its public API follows the framework's in the first Halogen minor whose Laravel for Go has the SDK, before or after 1.0, and until then it can change in a minor release. P21 T21.6 states the exception.
- **The order** is in the roadmap's README: waves Y2 and Y3 finish the hardening and the open v1 tasks; Y4 builds P66 and P57, Y5 P55 and P59, Y6 P56, which runs before P66 (D80), and Y7 P71; Y8 verifies what Y4 to Y7 add (CI as the gate, a security review of their surface, and accessibility and visual baselines per renderer); then wave Z, with the schema freeze last, after P56's composition schema, P59's API and P71's renderers; then the gate and P21. In Go, P70's waves G11 to G13 port the same phases, and 1.0 tags Go only if P70 is done by then (D8).
- **Releases keep coming:** 0.3.0 as soon as the maintainer finishes the GitHub App and trusted publishing, then a 0.x minor whenever `main` is green and has something to show (D8).

Why:
- **Measured velocity.** The merge times of PRs #130–#142 put the Rust waves V, W, X and Y at 23:56, 02:42, 07:06 and 12:11, and the Go waves G1 to G5 at 20:13, 01:02, 05:14, 09:40 and 13:48: a wave of about 14–18 lane-days every 4 to 4.5 hours on each track, with the two tracks in parallel.
- **Cost.** The moved phases come to about 100 lane-days in Rust by their estimates (P66 30, P55 22, P56 29, P57 7, P59 12) and P71 to about 43.5, with their Go halves in G11 to G13, about 48. At the measured pace that is about 4 to 6 days. Verification is the real limit, not building: every wave runs code-only, and CI on `main` went red after G4, so Y8 and the gate carry the weight. Each of Y4 to Y7 is about two to three recent waves' worth of lane-days.
- **Filament Neo, checked on 2026-12-12.** Filament's cross-language panel lives on the 5.x branch of `filamentphp/filament`, in `laravel-rust/`, `laravel-go/` and `laravel-php/`, beside `specification/` and `conformance/`. It took about 57 to 59 commits per edition between 2026-12-08 and 2026-12-11. Its crate `filament-laravel` 0.1.0-alpha.1 was published on 2026-12-11, and its README calls it "unreleased and experimental". It covers panels, pages, themes, schemas, forms and authorization, with no tables, actions, widgets or notifications, in about 29k lines of Rust and 24k of Go, against Halogen's 201k and 77k. The lead is wide enough that a complete 1.0 doesn't risk arriving second.
- **Parity whole.** D55's parity becomes whole, its agent and API interfaces included, so no capability of Filament's specification is one that 1.0 lacks.

Supersedes D56, this entry's after-1.0 list of 2026-12-09 and D61's "official plugins after 1.0". Amends:
- **D16:** the must-v1 set adds P54–P57, P59, P66 and P71.
- **D34:** the AI and the official plugins are free and in v1.
- **D46:** v1 competes on all four, the AI included.
- **D53:** AI is in v1. Only Go's assistant provider layer can ship experimental.
- **D55:** its agent and API interfaces are in v1.
- **D57:** v1 ships the React, Vue and Svelte renderers.

### D61: A plugin platform and free official plugins in v1

On 2026-12-09 the maintainer decided how Halogen grows an ecosystem, and on 2026-12-12 brought the official plugins into v1 with the rest of what the roadmap put after 1.0 (D60):
- **The plugin platform is in v1 (P65).** It closes the gaps that the ecosystem review found in the extension API (G1–G17): plugins configured in code for each panel; a publishable package in each language, from `make:halogen-plugin` and a template repository; a test harness for plugin packages; Tailwind for plugin packages; themes as packages; frozen CSS hooks for every part a theme restyles and a written stability contract for everything plugins and themes rely on; plugins that add actions and columns to every resource; an inventory of the panel's abilities and a grant hook, which a permissions editor needs; `@halogenhq/conformance` published; and a plugin directory, `halogenhq/plugins`, whose design is D65. It builds on P69's contract and layout, and lands before the schema freeze (P18 T18.6), so the contract that authors build on is frozen with 1.0, and the call for authors comes after it.
- **Official plugins are in v1 (P66), all free:** Health, Media library, Roles and permissions, Settings, Translatable, Backup, Tags and Operations, each a `halogen-<name>` crate and a Go module of the same name under `halogenhq` (D32). The Rust package builds on Spatie's Rust crate where one exists and compiles on Halogen's laravel-rust minor; the Go package builds on Spatie's Go port where one exists (`spatie/laravel-permission-go`, `laravel-medialibrary-go`, `laravel-translatable-go`, `laravel-tags-go`, `laravel-health-go` and `laravel-backup-go`), else on Halogen's own over Laravel for Go's public API (D38). Each lands in Go in P70's wave G11. A plugin's components run on every renderer of v1 (D57). Core gains the language switcher that Translatable needs (P35 T35.8). Maps and Phone input are invited from community authors. Operations (queues, failed jobs, batches, the scheduler) reads the queue's tables through the public query builder, as laravel-rust's maintainers advised when they closed #689 (U10, U11), and only its workflow runs wait on an upstream ask (U9).

Why:
- **Demand is concentrated, and core covers most of it.** About 18 of Filament's 30 most-downloaded plugins are features Halogen ships in core; what remains is a short list led by the media library, roles and permissions, settings, translatable content and a language switcher.
- **Filament's top tier is official and free:** its Spatie integrations and Shield, on spatie/permission, are among its most installed plugins, and authorization plugins are nearly all free. Spatie publishes official Rust and Go ports of those packages, so Halogen's plugins are the panel's half over them.
- **A plugin is one package per language,** whose bundle is embedded, so a host installs it with `cargo add` or `go get` and no Node; what authors lack is a template, a harness, styling, themes and a contract that holds.

Amends:
- **D16:** the must-v1 set adds P65, and P66 with D60.
- **D32:** a plugin can also be configured in code (P65 T65.1).
- **D34:** the official plugins are free, and nothing is paid until Halogen has users.

### D65: The plugin directory: a curated index that CI gates, pages of the website, checked by its own runs

On 2026-12-13 the maintainer asked for a plugin and theme directory that people submit to, decided from evidence (`roadmap/research/plugin-ecosystem-2026-12-13.md`), with no budget, one maintainer and the website deployed by hand. On 2026-12-17, after three rounds of mockups, the maintainer approved its pages, its types, its media and its checks as this entry gives them. The directory opens to outside authors with Halogen 0.5.0, beside Halogen's own listings. It:
- **Is a curated index:** the public repository `halogenhq/plugins` holds a folder per listing, `listings/<id>/`, with `listing.toml`, its cover and its screenshots, and a folder per author, `authors/<login>/`, with `author.toml` and an optional avatar. Both files are checked against JSON Schemas that reject unknown keys. A listing declares only what no registry or check can answer: the ID, the type, the name, a description of at most 120 characters, a plugin's one to three categories, the repository, the docs, the authors' GitHub logins, the price, each edition's package (`[editions.rust] crate`, `[editions.go] module`, or a kit's `starter` repository) with an optional `level = "partial"` and notes, the disclosures (network calls, external services, telemetry), the alt text of its images, a theme's contract version and, when it stops, `abandoned` and its `successor`. An author declares a name, a bio of at most 160 characters and up to four links.
- **Lists four types:** a plugin, a theme (D66), an icon set, which draws every icon alias of the contract and is allowed from 0.5.0, and a kit, which is a starter application. Any of them is free or paid.
- **Shows each listing in its author's own images, to one spec:** a cover of exactly 1600 × 1000 and one to eight screenshots, desktop at 2880 × 1800 and phone at 1170 × 2532, each in a light and a dark variant, as WebP under a size limit, which the checks read from the files' bytes. Nothing shoots a listing for its author, Halogen's own included. Halogen's covers come from one template in `halogenhq/plugins`' `tools/cover`, the telling part of the plugin's page in The Forge framed on the site's ground, with the lit corner that marks an official listing; an author may use the same template without the corner, or any image that meets the spec and the guidelines.
- **Is checked by CI and merged by the maintainer.** Every pull request runs the blocking checks: the files match the schemas; every image meets the spec, in both variants, with nothing else in a folder; every package exists and isn't yanked, retracted or deprecated; the pull request's author owns every package or starter repository it names (crates.io's owners, the Go module's or the starter's repository), and an author's folder changes only by that login or a public member of that organization; the IDs and the major and minor versions agree across editions (D67); a free listing has an OSI-approved licence and a public repository; every listing has public docs; the naming rules (P65 T65.2); and the directory's check passes on the latest release in the listing's type. The maintainer merges each pull request whose checks pass after a quick look: the listing describes what it lists truthfully, it isn't spam or an impersonation, its images follow the guidelines and its docs are in order. The look doesn't read the code, and nothing on the listing says it did.
- **Reads facts from the registries, by their rules:** crates.io's sparse index (versions, dependencies, yanked) and its API at one request a second (owners, teams, licence, downloads in the last 90 days); the Go module proxy and the pkg.go.dev API (licence, retracted, deprecated, importers); GitHub's API (stars, archived, the changelog at a release's commit, a kit's README); and each edition's README from its released package, the `.crate` or the module's zip. Each number carries the day it was read, a source that fails keeps its last good value, and the page says when its numbers are from.
- **Proves compatibility with its own runs, never the plugin's CI:** a nightly job plans every combination it lacks, each listing's latest release on each Halogen release that its requirement allows, with the Laravel that the release requires and the newest patch of that minor, on SQLite, PostgreSQL, MySQL and MariaDB, and reruns each weekly. A plugin boots in a panel, runs its migrations, passes conformance on each renderer and serves its first page; a theme passes `assert_theme_conforms` against its contract; an icon set provides an icon for every alias; a kit's starter builds, migrates and serves its first page. Each result keeps its run's link and date. Authors run the same check in their own CI with the reusable workflow. A paid listing whose packages aren't public shows "Not checked", with no marks.
- **Has no health score and never delists for it.** A listing's page shows what the directory checked, the registries' numbers with their date, and labels: Possibly unmaintained (no release across two Halogen minors), Archived, Yanked, Advisory, and Abandoned with its successor. Popular sorts by GitHub's stars and Newest by the day a listing reached `main`. A listing is removed only for abuse, malice or its author's request, with an appeal by issue. A weekly job lists the packages that depend on Halogen and have no listing, so their authors can be invited; nothing is listed without its author's pull request.
- **States checked facts, never "safe":** the Official mark (every crate owned by a `halogenhq` team on crates.io, every module under `github.com/halogenhq/` or `halogenhq.dev/`) and the checks' results. The directory's guidelines say what a plugin should do (P65 T65.13's list), and a reported plugin that breaks them is labelled, or removed when it is malicious.
- **Lists paid listings as it lists free ones:** a price with its currency and period, a link to where it's sold and public docs, and the page says that its author sells it. Halogen sells nothing, takes no commission, runs no licence server and puts no store or installer in the panel; a host installs any plugin with `cargo add` or `go get`.
- **Publishes advisories instead of a kill switch:** `advisories.toml` in the index names a plugin, its affected and fixed versions and a link, and each edition's doctor reads it when asked to; vulnerabilities also go to RustSec and the Go vulnerability database. Nothing in a panel calls home.
- **Is pages of the website at `halogenhq.dev/plugins`,** built from a bundle that `halogenhq/plugins` publishes to its `directory` branch on each change of the index, each day and after each night's checks, which the website checks out as a submodule. The bundle holds `index.json` and the schema that describes it, the images, each edition's README from the released package, each changelog at the release's commit, the checks and the advisories. The website shows the directory, a page per listing with its gallery, install lines, compatibility, README and versions, and a page per author, and lists what core already ships beside a search, so authors don't rebuild it. A merged listing appears with the website's next deploy. The maintainer approved on 2026-12-13 creating `halogenhq/plugins` and `halogenhq/plugin-template` when the work starts.

Why:
- **The checks do the work, the merge stays curated.** HACS's one merging account has 1,141 open pull requests, Raycast's paid staff quote up to 15 business days, and Obsidian cleared a queue of 2,300 when it moved to automated checks on every release; JetBrains reviews every update by hand and still listed 15 key-stealing plugins in June 2026. Bevy's, gated by a validator, has two open pull requests at 523 listings. The research recommended merging automatically once the checks pass; the maintainer chose on 2026-12-13 to merge each listing by hand after them, a look of minutes that keeps the directory curated, and the same files can take automatic merging if the queue outgrows one person.
- **Keywords alone fill a directory with noise and stale entries:** 1,952 crates use `bevy` against 523 curated listings, and Directus's auto-indexed marketplace is "outdated / deprecated" by its own maintainers' account. Registries still answer what nobody can fake.
- **Compatibility that is only declared drifts:** 31 of 106 Backstage workspaces lag, and the stores that hold (JetBrains, Grafana, Sanity, Backstage) run the plugin against each host version. A plugin's own CI proves only what its author chose to run, so the directory's marks come from its runs alone.
- **The product is the image.** The craft study of 2026-12-17 (Vercel's templates, Linear's integrations, Framer's marketplace, Stripe's apps, Filament's plugins, Raycast's store) found that a listing sells by its own screen, framed, beside a narrow column of facts. One spec keeps every card in one grid, and screens that an author submits can't break, where screens that the directory draws from a package would need a renderer per type.
- **A score hides its inputs.** A number that weighs a docs build against a catalog's languages says less than the checks and the dated numbers it came from, and delisting or ranking by it punishes slow authors; shadcn ranks and never unpublishes, and most removals elsewhere are archived repositories, which labels already show.
- **Stores tie a project to payments:** Flarum's store went with the company that ran it, and Strapi removed its marketplace. Filament's model, a price and a link out with public docs, lets authors earn without Halogen holding money.
- **One site, no budget:** the directory takes the website's design and search, and the website's static export serves it with the rest. A public repository's Actions are free, so the index's checks, numbers and bundle cost nothing, and the website reads the bundle at its own deploys.

Amends:
- **D61:** the directory's design is this decision's, and P65 T65.13 is split into its tasks.
- **D34:** community listings may be paid; Halogen's own stay free.

### D66: A theme changes tokens and frozen hooks, against a versioned contract

A theme is a plugin of kind `theme`: a package that changes the design tokens (D96) and writes rules on the frozen `data-halogen-*` hooks, and nothing else, with no components, scripts or markup. Its contract has a version: a theme declares the contract version it targets, boot refuses one that the panel's Halogen doesn't support, and `assert_theme_conforms` checks it against that version (known tokens and hooks only, contrast in both modes and densities). A lint refuses hard-coded colors in a theme's and a plugin's stylesheets. Layout options are tokens frozen in the contract (the sidebar's width, the content's width, radius and density) or they don't exist. What needs more than this is a plugin with renderer modules or custom kinds, never a theme, and the registry keeps refusing a built-in's name. The directory shows a theme in the screens that its author submits to the directory's spec (D65), a dashboard, a list and a form in both modes, so themes compare side by side, and its own runs check the theme against its contract on each Halogen release that it allows, by `assert_theme_conforms`.

Why: themes limited to tokens survive upgrades (VS Code's, and Grafana's, where only hard-coded values broke in its visual refresh), while themes that reach into markup broke at Obsidian 1.0, Flarum 2.0 and Filament v4, and template themes need a checker per major (Ghost's gscan, WordPress's Theme Check and `theme.json` versions). A versioned contract gives the same guarantee to Halogen's tokens, and checking it needs no screen. Screens drawn from a package would need Shop's scenes and a browser per renderer in the directory's runs; an author's own screens of three fixed kinds show the same thing and keep the directory's checks to what they prove.

Amends:
- **D57:** the theme contract gains a version, and the vocabulary a "theme".

### D67: One plugin across editions and renderers

A plugin is one ID across the editions it ships:
- **One repository** with `rust/`, `go/` and `ui/`, whose frontend is built once in `ui/` and copied by its build into each edition's embedded `dist`. The author commits the copies and CI fails when they differ, so a plugin's CI needs no write access and no bot, where Halogen's own commits the copies of its packages (D57). The Go module lives in `go/` and is tagged `go/vX.Y.Z`. The template (P65 T65.24) has this layout, and an author may still ship one edition, or keep editions in separate repositories.
- **Versions in step:** the major and minor versions are equal across the editions a plugin ships, released from one tag, and an edition added later starts at the plugin's current version. The directory refuses a listing whose editions disagree (D65).
- **Renderer support is computed,** never claimed: a renderer module for the panel's renderer wins, the custom-element module covers every other renderer, and boot refuses a component with neither (D32). Only a plugin's own release adds a renderer; nobody ships a renderer module for someone else's plugin.
- **A renderer module names its renderer by its ID,** so a Rust plugin with a React module doesn't depend on the React renderer's crate, and a host on another renderer never compiles it.
- **The same concepts in each language's idiom:** each edition's plugin has its ID, schema version, value, configuration, install hooks, registration and boot, and a host installs it in one step, `cargo add` and `.plugin_with(..)` in Rust, `go get` and the panel's `Plugins(..)` in Go.
- **The word is "plugin"** for every package that extends Halogen, a theme included; "extension", "addon" and "package" never name one. The rich editor's `RichEditorPlugin` becomes `RichEditorExtension`, the term of the editor it extends.

Why: Tauri keeps a crate and its npm bindings in one directory at one version and fails a build on a mismatch; Pulumi tags each language's SDK at the provider's version; Flutter's independent versions (`url_launcher` at 6.3.3, 6.3.35, 6.4.2 and 2.4.3) and its shared interface packages are where its federated plugins break; Backstage lists one package per plugin and leaves the rest to prose. No Halogen application mixes editions and the UI is embedded, so versions in step cost little and read clearly. Custom elements pass Custom Elements Everywhere in every framework v1 renders with, so the fallback covers every renderer.

Amends:
- **D32:** the interface is the same concepts in each language's idiom, not the same members, and Go installs a plugin in one step.

### D68: Both MCP servers use the official SDKs

The maintainer decided on 2026-12-14 that the panel's MCP server (P55) and dev-time MCP (P57) run directly on the official SDKs. Both are stable at 1.0 and covered by its compatibility promise in both editions.

- **Rust** uses [`rmcp`](https://github.com/modelcontextprotocol/rust-sdk) for Streamable HTTP and stdio.
- **Go** uses [`github.com/modelcontextprotocol/go-sdk`](https://github.com/modelcontextprotocol/go-sdk) for stdio in G11 and Streamable HTTP in G12.

Laravel for Rust has no MCP server. The SDKs own the protocol and transports. Halogen owns the tools, policies and integration with each application. A framework MCP implementation would add a second API to follow, so neither edition migrates to one.

This is the MCP rule for D38, D46, D47 and D52. D53 and D60 apply the compatibility exception only to the assistant's provider layer.

### D69: Both editions include named regions from Shop

On 2026-12-14, P73 T73.2 applies the maintainer's 2026-12-13 directive to favour standard tooling and improve the developer experience. Rust samples live in Shop files with `//#region` markers, as Go samples do. Each existing sample ID stays fixed as its region name. Later samples take descriptive names.

Rustfmt and clippy check the same code the reader sees. Test samples run against seeded Shop. Previews call the named builders, so moving a fence can't change a scene's name. Go's regions and pages stay intact.

Amends:
- **D63:** both editions include their samples by region. A Rust preview uses the sample's ID instead of its position on the page.

### D70: Schema booleans take their setter's name

On 2026-12-14, P73 T73.6 applies the maintainer's 2026-12-13 directive to rename anything that gets in the way of a consistent API. A schema boolean uses its setter's word in camelCase, with `withoutX` for an opt-out. Omit the property for the default. Drop `is`, `has` and `should` prefixes. Page props that describe state keep their predicates, such as `canCreate`.

Before P18 T18.6 freezes v1, a rename changes the contract and both embedded copies, the two backends and the renderer together. Re-freeze the corpus and its checksums in the same commit (D31).

### D71: Go's wire enums live in schema

On 2026-12-14, P73 T73.5 applies the maintainer's 2026-12-13 directive to remove or reshape APIs for code quality and framework conventions. Go declares each wire enum in `schema` alone. Hosts use `schema.OperationEdit` directly. The root package exports no aliases of schema enums.

Within Halogen, `form`, `table`, `entries`, `action` and `widgets` import only `schema`, `i18n` and internal packages. A builder can name a wire value without pulling in the panel.

### D72: CI decides releases

On 2026-12-14 the maintainer decided that CI, and not a round of suites on his machine, says whether a change holds. On 2026-12-27 he decided that a finished pull request merges without waiting for it. A ruleset on `main` requires `ci`, the only required check (D73). The administrator may bypass it, and so may Halogen Bot, which commits the build output. The repository has auto-merge off. A red `main` is fixed before the next merge, since every pull request opened meanwhile fails with it. A release waits for `ci`.

The maintainer's machine runs no heavy process. Before a push, an agent runs what is cheap there and dear in CI: the formatter, `cargo clippy` on the changed crates in place of `cargo check`, golangci-lint on the changed Go packages, and `npm run check` with `npm run types:check`. Formats, lints and types made 89 of CI's jobs red in the 22 hours to 2026-12-17 01:44 UTC. One test of the change may follow. The builds, the suites and the browser are CI's (D97). A release branch passes `ci`, with the night's round, before `craft publish` releases it.

Amends:
- **D8:** CI decides when a release is published.

### D73: One check gathers CI

On 2026-12-14 the maintainer decided how CI is gated, and on 2026-12-17 asked for what doesn't earn its time to go. D97 has the workflows.
- **One check.** `ci.yml`'s `ci` job needs every other job and fails when one fails or is cancelled (re-actors/alls-green). A job that the changed paths leave out is an allowed skip. No path filter skips the workflow, since a skipped workflow leaves its required check pending: a `changes` job compares the paths (dorny/paths-filter), and each job runs under `if:` on its own filter.
- **A release passes the night's round** on its own commit, so a night on `main` tests what a release waits for. One leg per framework release, with no product of engines and frameworks.
- **The browser suite runs on PostgreSQL.** The feature tests hold the other engines.
- **Runs on `main`** go one at a time, each to its end, and nobody cancels one.
- **Caches** are for the jobs that each push runs, and one job writes each, on `main` alone.

Why: the first workflows ran 53 legs and about 1,921 job-minutes on every push, and on the Free plan's 20 concurrent jobs a run queued for up to five hours. Their required checks were the jobs' own names, which a path filter would have left pending. The browser suite's 24 shards on MySQL, MariaDB and SQLite found no failure that a database caused, 46 of the 79 runs that started on `main` were cancelled by hand, and `ci.yml` had finished on the commit of two nightly runs in nine, so a night didn't prove a release.

Amends:
- **D8:** the release branch's CI is the night's round, and the release publishes on its `ci`, `pack` and `module` checks.

### D97: CI is three workflows of tests, decided by paths

On 2026-12-24 the maintainer asked for a standard CI/CD without bloat: analyse, clean up, remove. On 2026-12-26 the night was split into what a release waits for and a report. On 2026-12-28 the ordinary night dropped what other runs test already.
- **`ci.yml`** holds the jobs of a pull request, of a push to `main` and of a push to a line such as `release/0.6`. Changed paths decide them on a pull request and on `main`. On `main` they count from its last green run, not from the push: a push that replaces a waiting one tests both, and an area that failed stays in the runs until it passes. A line runs them all but the browser suite.
- **`nightly.yml`** runs each night on `main`, by hand on any branch, and on a push to `release/X.Y.Z`. It has two parts:
  - **What a release waits for:** `ci.yml`'s jobs, the other engines, the frameworks' oldest and latest versions, the browser suite in Chromium against every Forge with the trace, the first installs, the breaking changes within a major, the packages and a generated plugin. The last job joins them. It is named `ci` too, so a release reads one check whichever workflows its line has.
  - **An ordinary night leaves out** `ci.yml`'s jobs, which each push to `main` runs, the newest MySQL and MariaDB, the Go and PHP Forges with Vue and Svelte, and both in WebKit. A renderer's fault doesn't depend on the language, nor a language's on the renderer. The `packages` job checks the dependencies' advisories in its place, since those come with no push. `release/X.Y.Z` runs everything, and so does a run by hand with `full`.
  - **A report,** which that job leaves out: WebKit, the frameworks' `0.x` and the links on the web. WebKit joins the first part once it passes three nights in a row, since its failures were real faults that Safari's users meet.
- **`browser.yml`** is the suite that both call, in one browser, with a matrix of languages, renderers and shards. It runs on the runner, where installing the browsers takes less than pulling Playwright's image.
- **The browser suite on a pull request** runs against the Rust Forge, in Chromium. Changed paths pick its renderers: a renderer's package runs that one, core, the contract and the suite itself run all three, and a backend or The Forge runs React. A push to `main` doesn't run it, and the night covers what two merges break together.
- **The layout's walk is a test for each page,** which names the page that fails and lets the shards share the pages out. One test of the whole panel had a limit of 30 minutes, and a page that hung took it all.
- **PostgreSQL on a pull request,** in every language. SQLite ran the same suites a second time, so the night has it with the other engines, and the race detector with it.
- **The database images come from Docker Hub,** whose limit GitHub's docs exempt hosted runners from for public images.
- **No bench in CI.** The benchmarks stay in the Forges, whose READMEs give their commands.

Why: over 300 runs, 58 of the 164 on pull requests did nothing and 51 were cancelled, many by the `labeled` event, and each pull request listed 34 skipped jobs, from the input that switched each language's jobs. A pull request with the browser suite took 311 machine minutes and 83 of wall time, much of it waiting for one of 20 runners, and its nine browser jobs ran again on `main` after the merge. A push to `release/0.6` ran a release's whole round, which `release/X.Y.Z` then ran again. The Go cache alone held 4.7 GB of the repository's 10. One check for all of the night never passed, so releases went out without it. Filament, Laravel, Inertia, Vite, axum and SQLx have none of the mirror, the self-made issue, the event for a closed pull request or the switched jobs.

Amends:
- **D72:** the browser suite starts by the paths that a pull request changes, with no label.
- **D73:** the workflows, and what each event runs. The push of a release tests all that it waits for.
- **D75:** `nightly.yml` tests the frameworks' `0.x`, each night.
- **D86:** no reusable workflow for each language.
- **D87 and D88:** the trace is in the night's round, and the bench is run by hand.

### D74: Performance is measured, then rebuilt where it is slow

On 2026-12-16 the maintainer asked for Halogen to be measured against similar panels and made as light and fast as it can be, and allowed any depth of change, a rewrite or a new architecture included, for the correct design: no hacks, no custom machinery, no quick wins. P74 carries it out, the browser first, then the server on large tables, then build time, in that order. All five waves ship in 0.4.0 (D75).

The maintainer chose:
- **Counts stay exact by default.** `count_limit` remains a table's opt-in, so every list has its total and its last page.
- **Server rendering is an opt-in.** A panel never needs Node; one that wants its rows in the first paint turns it on.
- **A session ends on time.** A request that only reads the session doesn't extend it, so a live table left open logs out when its session expires.
- **The comparison is published after the work,** measured again, with its method and what Halogen loses. Its first results and its kit stay outside the repository until then.

Settled on the evidence of the two analyses:
- **No framework is replaced.** Inertia, React, TanStack Table, UI SDK, the contract and the HTTP layer stay.
- **An icon travels as its drawing,** read from the data that Lucide publishes. This amends D13, whose names stay in the builders and the contract.
- **The catalog is a hashed asset** rather than a page prop. This amends D17's transport, not its keys.
- **Lists sort the same on every engine,** so an ascending sort keeps nulls last on MariaDB too, which can't index it.
- **Go checks a panel's user type when it compiles:** `Panel[U]` stays generic over an engine that isn't.
- **Not built:** a bulk delete that skips a model's hooks, and lists whose policies see part of a record.

Why: each slow path has one root cause in how Halogen declares its data, cuts its bundle or places its generic code, and the analyses found none in the frameworks under it.

### D75: Each Halogen minor names the Laravel minor it requires

The maintainer tied Halogen's minor to Laravel's on 2026-12-16, the day Laravel announced 0.4.0 for both editions, and untied the numbers on 2026-12-20 (D83):
- **Each Halogen minor names one Laravel minor,** which its upgrade guide and the compatibility pages state: Halogen 0.4 and 0.5 run on Laravel 0.4, Halogen 0.6 and 0.7 on Laravel 0.5 (D98), and Halogen 0.8 and 0.9 on Laravel 0.7. Halogen's number doesn't follow Laravel's.
- **Each Laravel minor starts a Halogen minor,** since it can break a host. The commit that moves `main` onto it writes the next minor's development version (D81).
- **Between two minors, patches.** Halogen's own work ships without breaks. A change that breaks a host waits for the next minor, and no feature reserves a number.
- **One Laravel minor per Halogen minor:** `laravel-rust = "0.4.0"` and `go.laravel.com v0.4.0` for 0.5. A range over two minors can resolve two copies of Laravel whose types don't match, and one source can't compile on both.
- **Laravel's own, and ours for the rest.** What a Laravel release covers goes from Halogen in the first minor that requires it. Halogen keeps the part that Laravel's lacks and a person sees.
- **Work waits for no tag.** Before a Laravel minor is tagged, `main` builds on its `0.x`, at a commit that the lock files hold. From the tag on, `main` builds on the release, as it has since 0.5.0, so that a package and a first install resolve as a host's do. `nightly.yml` keeps testing `0.x`. A minor on a Laravel minor that `main` has left is cut from a release branch on that minor's tag, as 0.5.0 is from `release/0.5` (D83).
- **0.4.0 was cut from `main`** on 2026-12-17 with P74 and P75. 0.5.0 is the Go edition's first release, one commit with two tags (D8, P70 T70.44). An emergency 0.4 patch is cut from `v0.4.1`, whose `.craft.yml` has no Go target, so it tags no Go module.

D8, D20 and D29 carry it, and D79 adds 1.0.

### D83: Halogen 0.5.0 ships on Laravel 0.4

On 2026-12-20 the maintainer decided:
- **0.5.0 ships on Laravel 0.4:** laravel-rust 0.4.0 from crates.io and `go.laravel.com v0.4.0`.
- **It is cut from a `release/0.5` branch.** `main` stays on Laravel's `0.x`, with its AI SDK.
- **Rust's assistant in 0.5 calls its providers through Halogen's own AI clients,** for Anthropic, OpenAI and Groq, because laravel-rust 0.4.0 has no AI SDK. `main` kept P56 T56.17's adapter over `laravel::ai` until 2026-12-22, and has Halogen's own clients since (D51).
- **Halogen 0.6.0 moves to Laravel 0.5.**

Why: the maintainer wants the features out without waiting for an unscheduled Laravel 0.5. A build on 0.4.0 fails only on `laravel::ai` in Rust, and on one IPv6 helper in Go.

Amends:
- **D75:** each Halogen minor names the Laravel minor it requires, and Halogen's number doesn't follow Laravel's.
- **D8:** the minors before 1.0 name their Laravel minor rather than take its number.

### D76: The newest release of everything

On 2026-12-16 the maintainer decided that Halogen builds on the newest stable release of each language, library, tool and database, with no fallback to an older one:
- A tool that doesn't support the newest release of another is replaced, not waited for.
- Code that only serves an older release goes with the upgrade.
- A release is a week old before it is taken, as a guard against a compromised one. Laravel's own are taken at once.
- `rust-version` stays Laravel's own minimum, and a host's database may be any release that its vendor supports (D41).

### D81: While a minor is in work, `main` is its development version

On 2026-12-17, so that the official plugins (P66) build on what `main` holds before 0.5.0, the maintainer's lane decided:
- **`main` carries the next minor's version with `-dev.0`** from the commit that starts that minor, such as the one that moves `main` to a new Laravel minor: `0.5.0-dev.0` until 0.5.0. Until that commit it keeps the last release's version. The official plugins take it with the workspace (D99). The Go module has no version in a file: a commit of `main` is a pseudo-version, `v0.0.0-…` before its first tag and above the last tag after it.
- **Another repository's plugin on `main` requires that version** (`halogen = "0.5.0-dev.0"`), which crates.io never has, and patches Halogen's crates from git, pinned to a commit with `rev`, with its `Cargo.lock` committed, so that every build and CI run builds the commit that its tests passed on. In Go it requires that commit's pseudo-version. `make:halogen-plugin` and `make:halogen-theme` write the patch from the commit that the application's lock holds.
- **What needs crates.io waits for the release.** A package and a dependency leave `[patch]` out, so a plugin's `package` and `semver` jobs and the directory's Rust compatibility check skip while its manifest patches crates.io, and its release refuses a patched manifest. Once the release is out, the plugin requires it and drops the patch.

Why:
- **An honest version.** A crate built from `main` that says `0.4.1` tells `halogen:doctor`, an advisory and Cargo that it is a release it isn't, and Cargo would take crates.io's 0.4.1 for it once a patch goes. SemVer's pre-release says that the version may not satisfy its release's promises.
- **Cargo's own rules.** A requirement matches a pre-release only when it names one, and one that names `0.5.0-dev.0` moves on to `0.5.0` and later 0.5 releases, so a plugin's requirement survives the release ([Specifying dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#pre-releases)). `cargo package` removes `[patch]` and builds the archive alone ([cargo package](https://doc.rust-lang.org/cargo/commands/cargo-package.html)), so its checks can't pass before the release, and skipping them is the truth rather than a red build that hides real failures.

Amends:
- **D8:** `main` carries the next minor's development version once that minor starts.

### D34: Open-core boundary

Core ships complete contracts and the features users reach for daily, free: write events (D25) and the activity log built on them (P53), `Resource<U>`, per-viewer table layout and saved views, private or shared through the server (D22), the plugin platform (P65), and Halogen's AI, in v1: the MCP server, AI access, generative UI, the in-panel assistant and dev-time MCP (D46–D53, D60). The official plugins are free and in v1 too (P66, D61).

Everything is free first: on 2026-12-09 the maintainer decided that no paid product is built until Halogen has users. A paid product, if one ever comes, builds on core's contracts and never takes a feature that core users reach for daily; the private `commercial.md` keeps the ideas. Community authors may sell their plugins, which the directory lists with a price and a link to where they're sold, and Halogen takes no part in the sale (D65).

On 2026-12-04 the maintainer moved two planned paid plugins into core: named saved views and per-user layouts (D22, P49 T49.6), and the audit trail: recording who did what to which record, its timeline and diff UI, and its filters (D25, P53).

The MCP server belongs in core (D46, D47, D68). D48 covers how clients sign in. D49 limits what they can read and change on the user's behalf.

### D5: v0.1.0 date

Withdrawn: D8 and D16 replace a date-driven release.

## Process

### D9: Redo before features

R1–R4 run before further feature phases, because shipped code had security and contract defects that every later phase builds on.

R4 supersedes the planned `NumberInput`, `Password` and `Placeholder`:
- `NumberInput` becomes `TextInput` on numeric columns;
- `Password` becomes `TextInput::password().revealable()`;
- `Placeholder` becomes `TextEntry`.

P7 T7.3 waits for R4's form store.

### D35: Every async feature ships its test assertion

Each async feature (write events, broadcasts, queued actions, workflows) adds an assertion to `halogen::testing` in Rust and `halogentest` in Go, with the same name and meaning, in the same change. Each is built on its edition's fakes; where a package can't install Laravel for Go's fakes, whose installer is internal, Halogen's assertion goes through Halogen's own services (LG12). Hosts then test async behaviour deterministically in CI, without Reverb, workers or sleeps.

### D36: No legacy before 1.0

The tree only holds code that is correct and in use. Before 1.0 a minor release may change the public API, with a section of `upgrade.md` for each (D8), so:
- a change deletes whatever it supersedes;
- there are no compatibility aliases, shims or deprecated paths;
- dead, unused, redundant or incorrect code, tests, docs and dependencies are removed as soon as they are found.

Each phase's review checks for leftovers, and R5 sweeps the whole repository once.

### D58: The Forge in its own repository, checked out as a submodule

Superseded by D59: The Forge is back in Halogen's repository.

### D59: The Forge lives in Halogen's repository

On 2026-12-09 the maintainer moved The Forge back from its own repository, `halogenhq/demo`, into Halogen's, as a plain directory with its history (`git subtree add`). This supersedes D58, which had checked it out as a submodule since 2026-12-08. The Forge exists in each language, with the same domain and seed (D62): `rust/examples/demo` and `go/examples/demo`, the latter built in the Go parity wave.

Why:
- **One pull request per change.** Under the submodule a demo change took two pull requests, the demo's and then Halogen's to move its pointer, and an API change could not land atomically with the demo tests that cover it.
- **No work outside the repository.** Agents committed demo work in clones of the demo that lived outside Halogen's branches, and some of it was lost.
- **The split's benefit never held.** The demo builds only inside a Halogen checkout, through its path and workspace dependencies, so a repository of its own gave it no independence.

How work lands: a change commits Halogen's code and the demo's code, tests, coverage map and built assets on one branch, and lands as one pull request. CI checks out one repository, and the deploy builds from `rust/examples/demo`. `halogenhq/demo` is archived.

### D84: The competitor gaps before release work

On 2026-12-20 the maintainer decided:
- **The competitor gaps come next.** The fifteen gaps that the competitor review ranks first (`roadmap/research/full-audit-2026-12-20.md`) are tasks in the phases that own them, and they run as waves F1 to F3 before wave Y8's verification, wave Z and the gate.
- **Value over effort, cheap ones first,** as the review ranks them. Passkey sign-in, the relation managers' other kinds, restore from the activity log, the calendar and the kanban carry the most demand, so a lane that weighs demand over cost takes them first.
- **Each task lands in both editions at once,** with its contract change, its HTTP cases and its place in The Forge.
- **The roadmap is updated straight from the reviews,** with no approval round.

Why: what holds the release is decisions and the plugins' release, not work that a lane can do, while the gaps are what a team that compares Halogen with Filament, Nova or React-Admin finds missing first.

### D85: Halogen is the admin panel for Laravel, in every language Laravel ships

On 2026-12-21 the maintainer decided:
- **Laravel, not a list of languages.** Halogen is an admin panel framework for Laravel, in each language that Laravel ships: Laravel Rust and Laravel Go, Laravel PHP next (P78), and any language that Laravel adds later. A backend outside Laravel is out of scope.
- **One line, with no language in it:** "Open-source admin panels for Laravel." It is the GitHub description of the repository and of the organization, the README's first line, the site's meta description and the registry description of the crate `halogen` and of the Go module. Every other package ends its own description with "for Halogen, open-source admin panels for Laravel", and a plugin describes what it adds.
- **Where the languages are named.** A page that says what Halogen runs on names the shipped languages in its text, never in a title or a registry description. PHP appears as next, on the roadmap, until it ships. The site's language switch, its install commands and the docs list shipped languages alone.
- **A language's code.** Text for users says "Halogen for Laravel Rust", or "in Rust" once the context is set, as laravel.com names Laravel Rust and Filament names Filament for Laravel Rust. Text for contributors (AGENTS.md, the skills, the roadmap, code comments, CI) says "the Rust implementation". A data key or a control that picks one says `language`, with the values `rust`, `go` and `php`, as `laravel new` asks which language to use. The word "edition" goes from the docs, the site, the code, the data and the generators: no product that spans languages uses it for one, and a Rust reader takes it for the `edition` of `Cargo.toml`.
- **Languages are a list.** Code that names each language (the site's switch and docs tree, the plugin index, the generators, CI's jobs that repeat per language) reads one list, so that a language is added as an entry rather than by rewriting a two-way branch.
- **Each official plugin covers every shipped language** (D67), PHP included once it ships.

Why: Laravel calls its languages an implementation detail of one philosophy and adds them over time, so an identity that names Rust and Go would be rewritten at each addition. Of the products in the research that span languages, from Filament and Inertia to Temporal, OpenTelemetry and Playwright, none names a language in its headline or calls one language's code an edition. The research is `roadmap/research/identity-2026-12-21.md`.

Amends:
- **D62:** Halogen is for Laravel in every language it ships, PHP has a phase (P78) and still no date, and its words follow this decision.
- **D63:** the docs are one section per language and a shared section, at the same URLs.
- **D67:** one plugin across languages and renderers.

### D86: The repository's structure, in rounds

On 2026-12-21 the maintainer asked for the whole repository to be restructured, read the audit and decided:
- **In rounds around the open work.** What no open pull request touches lands at once. The moves of folders and CI follow once 0.5.0 is published and the competitor waves' queue is empty, and the moves inside `rust/halogen` and the Go root package go with 0.6.0. A move never shares a commit with a copy commit, since git stops finding renames past 4,622 files, and a move that touches only examples, CI or tooling lands on `main` and the release branch as a pair.
- **The examples' shared half at the top.** `examples/forge` and `examples/shop` hold what every language's Forge and Shop share: the frontend workspace, the catalogs, the seed's media, the public assets, the plugin's elements, the theme's CSS source, the README's shared sections and the coverage map. Each language's app stays in `<language>/examples/demo` and `<language>/examples/shop`.
- **A file for each changelog entry.** After 0.5.0, a pull request adds a file to `.changes/unreleased` for each entry, with its section, and Changie gathers them into `CHANGELOG.md`'s dated section for the release. No other pull request edits `CHANGELOG.md`. Craft's `changelog.policy` stays `simple`, since its `auto` gives a pull request one section and links it on every line (P79 T79.4). `release/0.5` keeps writing `CHANGELOG.md` by hand.
- **The language folders keep their names,** `rust/`, `go/` and `php/`, D85's values of `language`. Go's tag prefix is its folder, so the name is final with `go/v0.5.0`.

On the audit's evidence, the rest:
- **One list of copies,** `scripts/copies.json`, which `scripts/copies.mjs` reads to copy, clean, check and restore, in place of the copies written out in ten places. The browser suite and its actions say `language` for the Forge they run against, and the HTTP cases' schema takes its languages from one list.
- **The docs' checks in Node,** on Fumadocs' own parser and the list of languages. Rust Shop keeps the checks of its compiled samples.
- **Copy commits nightly and by hand** until 1.0, rather than after every merge. CI builds its own copies on every run, so only `go get @main` and git dependencies wait, a day at most.
- **An AGENTS.md in each language's folder** for its commands, names and rules, and the root's for what every language shares.
- **PHP's package in `php/`,** split to a read-only repository on each tag for Packagist (P78).
- **Rust's account area becomes `halogen::accounts`** in 0.6.0, the name Go's package has.
- **Kept:** one `halogen` crate until its modules stop depending on each other both ways; the Go engine in the root package, since it depends on 97 exported names, with a package in `go/internal` for a topic that reaches none (P79 T79.10); `demo` as the Forge's folder, the name of its crate, its module and its host; the roadmap in the repository.

Why: each language's tree held what all of them share, the copies and CI named each language by hand, and one file took every pull request's changes, so each added language and each pull request cost more than it had to. The audit is `roadmap/research/structure-2026-12-21.md`, and P79 holds the tasks.

Amends:
- **D73:** `build.yml` commits the copies nightly and by hand.
- **D62:** the examples' shared half is at the top, beside the languages' folders.

### D87: Sizes and load counts are measured, never gated

On 2026-12-21 the maintainer dropped the size and load budgets from CI: "bỏ, cleanup mấy cái strict đó đi, ko ai làm vậy hết". A page's JavaScript and The Forge's trace stay as measurements: the performance pages' table and the trace's summary in the night's round. Only server rendering's promise, content that paints with the document, still fails the trace, since it is behaviour, not a number.

Why: each limit sat a fraction of a kilobyte above the last measurement, so most merges of `main` pushed an open pull request over one and cost another CI round. Filament, Refine, React-Admin, shadcn/ui and Inertia gate no size in their CI.

Amends:
- **D74:** the trace and the bundle are measured, with no budget.
- **P38 T38.4:** size-limit and its gate are gone.

### D88: CI gates correctness and behaviour, never style, wording, pixels or numbers

On 2026-12-21 the maintainer asked for every strict gate that D87 left to go: "còn strict gì nữa không, dọn hết luôn". CI fails on what breaks a user or a contract: a request, a behaviour, a type, a vulnerability, or a lint that catches a bug. It never fails on style, wording, pixels or a number that Filament, Refine, React-Admin, shadcn/ui, Inertia and the Laravel frameworks don't gate. A gate that still tells something runs as a report.

Removed:
- **Screenshots:** `visual.spec.ts`, its 158 baselines and `visual.css`, WebKit's shots on a pull request, `snapshots.yml`, `update-snapshots.yml` and the `update snapshots` label.
- **Target sizes in the browser suite:** the 44 px checks on a coarse pointer and the walk that measured every control. axe's WCAG 2.2 AA run, with its `target-size` rule, stays, and so does the tooltip's 24 px test, whose hit area axe can't measure.
- **Exact widths:** the post form's 320 px aside, the posts list's 240 px column and its 896 px filters modal. The tests keep what they show of the layout.
- **The export's statement timeout** test, in both languages.
- **The docs test's style checks:** the rejected words, which stay in `writing-halogen-docs` as guidance, the headings' order across languages, the phase on each known-missing entry, the outline, the coverage map's rows and the frozen samples' phases. Page parity, `meta.json`, front matter, includes and links stay.
- **The neutrality check's word search.** Its `npm ls` half, which proves that core and the conformance package depend on no UI framework, stays, and D57's boundary of names stays a rule for authors.
- **Lints on style:** `react/jsx-no-literals`, the token patterns of `better-tailwindcss/no-restricted-classes` and `playwright/no-raw-locators`. `i18next/no-literal-string` and the `data-selected:` pattern, which finds a selector that never matches, stay.
- **`ui:check`,** which compared the vendored primitives with shadcn's live registry over the network.
- **The comparison of `halogenhq/plugin-template`** with what the generators write. The two generators' output is still compared with each other, built and tested.

Reports:
- **The bench,** run by hand, fails only when a request fails. Its comparison with a baseline and its query plans are in its report.
- **The links on the web,** in the night's round, are a report, whose job is red for a dead one and leaves the run green. The offline check of the docs' links stays a gate.

Loosened:
- **Query counts** hold that a page's queries don't grow with its rows, as Filament's `RecordTest` does, in place of an exact list or number. The policy's calls once per record stay exact.

Why: these gates can fail on a change that breaks nothing a user sees, such as a word, a heading's order, a registry's new release or a query added on purpose. The full round of `release/0.5` was red on two of them alone: WebKit's screenshots, and links to halogenhq.dev pages that deploy after the release. An audit of the comparable projects found none of these gates in them.

Amends:
- **D45:** the layout walk and axe verify the design system, with no screenshots and no target checks, and `components/ui/**` stays as shadcn writes it with no check against its registry.
- **D57 and D62:** the import lint and the dependency check hold the boundary; the framework names are a rule for authors.
- **D63:** the docs test checks page parity, `meta.json`, front matter, includes and links; the headings and the outline are the authors' to keep.
- **D73:** no baselines and no `update snapshots` label; the bench and the web's links report.
- **P36 T36.12:** accessibility per renderer, with no baselines.

### D89: One source for each docs page, rendered in each language, and a third of the words

On 2026-12-21 the maintainer asked to "simplify full docs": restructure them, rewrite them shorter, and ship both to `0.x` and `main`. The style and the level of detail are what serve Halogen best, on evidence. The evidence is two reports in `roadmap/research/`: `docs-2026-12-21-external.md` measures Filament, Laravel, Laravel Rust, Inertia, shadcn, TanStack, Refine, React-Admin, Svelte and Tokio, and `docs-2026-12-21-audit.md` measures Halogen's 627 pages.

- **One source, two renderings.** Each page is written once, with language blocks where Rust and Go differ, and the site renders it whole at `/rust/docs/<version>/...` and `/go/docs/<version>/...`. A reader sees only their language, with D63's URLs, headings and switcher. A procedure that differs end to end, such as an installation, a test setup, a deployment or a package's integration, keeps a whole block per language. Pages that name no language stay in the shared area.
- **Thirteen sections, about 130 pages.** Get started, Panels, Resources, Forms, Tables, Infolists, Actions, Widgets, Users and access, AI and APIs, Extend, Test and deploy, and Reference. A family of small components shares a page. Each component keeps its own heading, which search scores. Pages for renderer and protocol authors move to an area of their own outside the user sidebar.
- **A budget of prose words** per page type, samples aside:
  - a feature or reference page: at most 500 at the median and 1,200 at most;
  - a how-to: 800;
  - an explanation: 1,200;
  - a tutorial chapter: 1,500;
  - an upgrade guide: 2,000.

  The docs aim at about 220,000 prose words, from 675,000.

- **One feature-page template.** It has these parts, in this order:
  - one sentence;
  - the smallest Shop sample with its preview;
  - the options table, which is the only list of options;
  - a section named for a task in words, only where a row isn't enough.

  A setter's grammar variants share one row, and one page explains the grammar. The common field and column options live once, on their basics pages. Testing goes to the Test and deploy section. A page's front matter is its title and description, since nothing reads more.

- **Each kind of detail has one home.** Security reasoning goes on one page, with a warning only where an option can expose or lose data. Wire detail goes on the shared contract pages. Rationale goes on one explanation page per section. Edge cases go in collapsed blocks. Benchmarks go to the bench report.
- **Signatures stay in docs.rs and pkg.go.dev.** The hand-written API listings go: the testing reference, the server API and the plugin reference. The docs keep only what an API page can't show: what an option does in the panel, which combinations compile, the Filament name and a live preview.
- **One upgrade guide per minor, for both languages.** Each opens with an impact index and an estimated time. Renames that the compiler or the boot reports go in one Before and After table. Prose is only for silent changes, each with its impact and what to search for. The sidebar keeps the current minor and the one before it.
- **No redirects.** The docs start over at their new paths, as the maintainer chose on 2026-12-21. An old URL ends at the site's 404 page, which offers search. Links in code, READMEs, plugins, `CHANGELOG.md` and the site point at each page's new home. The upgrade guides keep their URLs, which the doctor and the boot errors link.
- **0.x and main both.** The docs are written on `main` and ported to `release/0.5`. The site reads `0.x` from the release branch rather than its tag, so readers get the docs before 0.5.1.

Why:

- **The words are copies, not long pages.** Halogen's field pages are already shorter than Filament's: Select is 2,834 words against 6,466. Several other things inflate the total:
  - 47% to 60% of each Rust page's prose repeats in its Go page, about 135,000 to 190,000 words.
  - 79% of the 878 per-option sections restate a row of their table.
  - The same subject is spread over several pages: performance over 3, authorization over 5, testing 3 times over.
- **Inertia serves the same languages from one page.** Inertia 3 documents Laravel Rust, Go and PHP in 53 pages with 388 code groups. Laravel PHP is next (P78), and two copies would become three.
- **D63's reasons for two editions have lapsed.** Go has every page but two old upgrade guides, so a Go block would never be a placeholder. And a page rendered per language still reads whole, which was D63's main point.
- **Peers keep their totals small.** Filament documents one language in 217,000 prose words. Laravel Rust uses 166,000, in 69 pages. Laravel uses 106 pages and Inertia 53.

Rejected:

- **A tab per sample on one rendered page,** D63's rejected form. A reader would see both languages at once, and procedures would mix.
- **Keeping two sources and shortening each.** It halves no work, and the copies keep drifting. Merging pages into 335 files would still leave 414,000 words.
- **Filament's layout,** with a heading, sample and screenshot per setter. That is what makes its pages 6,000 to 10,000 words.

Amends:

- **D63:** the source is one tree, rendered as two languages. The URLs, the neutral headings, the shared area, the page types, the language switch and `llms.txt` per language stay.

### D90: The docs explain each method in Laravel's voice, with a demo beside it

On 2026-12-22 the maintainer read D89's pages and found them hard to read: short, but dense, with most options in a table alone. They asked for sentences as plain as Laravel's and for docs detailed enough to use without the source, approved the menu, the layout and Select as the model page, and had every page rewritten on them.

- **Each method an application calls has a sentence and a sample.** What it does, its default and what the user sees. Methods that work alike share a section. The table of every method ends the page and repeats nothing that only it says.
- **A demo under each method that changes what the user sees.** A frame that can't draw it, such as one that needs a server or a host's component, leaves the sample alone.
- **The menu follows the reader's words:** Getting started, Tutorial, Panels, Resources, Forms, Tables, Infolists, Actions, Widgets, Users, AI and API, Customization, Plugins, Testing, Production and Reference, with a page for each field and column.
- **A page has one subject.** Past about 2,500 words, look for a second one. Nothing counts words.

`writing-halogen-docs` holds the voice, the page shapes and the rules for demos.

Amends:

- **D89:** its budgets, its feature-page template, its thirteen sections, its collapsed blocks for edge cases and its refusal of a heading and a demo per setter go. One source per page, no redirects, one upgrade guide per minor, and both branches stay. The upgrade guides move to `prologue/upgrade`.

### D91: Halogen 0.7 on Laravel 1.0, and 1.0 after outside use

Its first point is replaced by [D98](#d98-halogen-070-ships-on-laravel-05-with-php-vue-and-svelte).

On 2026-12-22 the maintainer decided:
- **Halogen 0.7.0 is the release on Laravel 1.0.** It ships as soon as Laravel tags 1.0. If more Laravel minors come first, each takes a Halogen minor (D83), and the number moves.
- **Halogen 1.0 has its own date.** It follows a release candidate held for four weeks and an application by somebody else in each language.
- **Laravel PHP is next.** P78 starts once 0.6.0 is out, beside the port to Laravel 1.0 and the work on features.

Why: Laravel targets its stable release for January 2027, before Halogen has users who could show that its API holds. Reviewers name haste as their first doubt, and a 1.0 on the same day would confirm it. A host on Laravel 1.0 still needs a Halogen at once, which a 0.x can give.

Amends D79, whose first point tied Halogen's 1.0 to Laravel's, and D85's order for PHP, which had no date.

### D98: Halogen 0.7.0 ships on Laravel 0.5 with PHP, Vue and Svelte

On 2026-12-25 the maintainer decided:
- **Halogen 0.7.0 runs on Laravel Rust 0.5, Laravel Go 0.5 and Laravel PHP 13.47 or later 13 releases.** It is the first release for Laravel PHP and the first with the Vue and Svelte renderers.
- **The next Laravel release goes to the next minor,** 0.8.0, as soon as Laravel tags it. It was 0.6.0, on 2026-12-26. 0.9.0 stays on 0.7 with features of its own, so Laravel 1.0 goes to the minor after it.
- **A Halogen minor names one major of Laravel PHP,** with the oldest minor it runs on, since a minor of Laravel PHP doesn't break a host.

Why: the PHP package and both renderers are written, and Laravel 1.0 has a target and no tag. Waiting would hold finished work for a date that Halogen doesn't set.

Amends D91's first point, and D75: a Laravel minor still starts a Halogen minor, and a Halogen minor may also stay on the Laravel of the one before it.

### D99: The official plugins live in Halogen's repository, at its version

On 2026-12-26, after two reviews of how Halogen is built and run, the maintainer decided:
- **`plugins/<name>` holds each of the eight,** with its history, and their tests run with Halogen's in one pull request. A change to a builder goes in with the change that a plugin needs.
- **They have Halogen's version,** from the release after 0.7.0, whose plugins are 0.3.0. One changelog says what changes.
- **No address changes.** The crates' names, `halogen/<name>` on Packagist, `github.com/halogenhq/halogen-<name>/go` and its `go/vX.Y.Z` tags stay. `halogenhq/halogen-<name>` is a read-only copy.
- **Each ecosystem's own means join them.** The crates are members of the workspace in `rust/`, whose `path` and `version` requirement Cargo publishes as the version. A plugin's `go.mod` replaces Halogen with the directory, which only the main module's build reads. Composer's path repositories are in `plugins/composer.json`, the project that tests the eight, so that each package's own `composer.json` holds what a host reads. The elements are npm workspaces.
- **A release adds one commit to each split,** the files of the directory at the tag, on the split's `main`, and pushes it with its tags at once. `php/` goes the same way.

Why one repository: a Halogen minor broke `main` until eight repositories had released, since The Forge took the plugins from crates.io, and each repository had six workflows, a lint configuration and a Dependabot file of its own. Filament, Laravel and OpenTelemetry Go keep their packages in one repository and serve them from splits or from tags with the directory's name.

Why a commit for each release, measured on 2026-12-26 on this repository's 14,487 commits:

| Way | One split | What it does here |
|---|---|---|
| `git subtree split` right after `git subtree add` | 5 s | Continues the plugin's history |
| The same, once a branch cut before the plugins has merged | Unfinished after 6 minutes | Walks the history that it leaves out one commit at a time |
| `git subtree split --ignore-joins --onto=<main>` | 263 s on a busy laptop | Continues the plugin's history |
| `git subtree split --prefix=php` | 42 s in 0.7.0's release | Takes in each plugin's own `php/` too, through the history that `git subtree add` joined, and would push it to `halogen-php` |
| splitsh-lite, Laravel's binary | 1 s for a plugin, 6 s for `php/` | Ignores what `git subtree add` joined, so a plugin's split starts anew and can't follow its `main`. Its version 2 has no binaries |
| `git commit-tree` at the release, as Filament's split does | 2 s for all nine | Follows `main` in every case, with a commit for each release |

The history of a line stays in this repository, which the split's commit names.

Amends:
- **D8:** one version covers the plugins. `go/vX.Y.Z` is also a tag of each plugin's split.
- **D32 and D61:** an official plugin is still a package per language, developed here. Another author's plugin keeps a repository of its own, as `make:halogen-plugin` writes it.
- **D81:** the official plugins take `main`'s development version with the workspace, and patch nothing from git.
- **D97:** the plugins' jobs are steps of each language's, picked by the paths under `plugins/`, and `nightly.yml` runs them on the other engines.

### D100: 0.8.0 takes the breaking changes that a review of every language found

On 2026-12-26 the maintainer had all of Halogen reviewed against each language's own conventions, and decided that what breaks a host lands together in 0.8.0, beside the next Laravel minor:
- **A related column in Go is a pointer,** `&o.Customer.Name`, and a function where the relationship leads to several records. The compiler checks both. A string checked nothing.
- **A function that narrows a query has two forms** in Rust and Go. `scope` and `Scope` take the query alone, so a model's scope fits as it is. `query_with` and `QueryFunc` also take the user, and Go's returns an error. A builder that has both applies both, since a narrowing must not go missing. PHP's `queryUsing` takes the parameters that the closure names.
- **A Rust action names its model and its user,** and not a resource, so every resource of the model may use it.
- **A PHP action's `handle` declares its own types,** which the panel checks at boot, and a field takes Laravel's rules as one list.
- **PHP attributes hold fixed facts only,** such as `#[Navigation]` and `#[Slug]`. What depends on the request or the user stays a method.
- **Host components read `props` everywhere,** and a component imports its own icons.
- **A list is asked for by `tab` or `lens`,** in place of `read`, which held either.

Not taken: one closure for a resource's form and table in Go, since named functions do the same without a second way to write it.

Why together: each change alone is small, and each release that breaks a host costs its author an evening.

It adds `scope` to the setter grammar of the vocabulary in `.agents/skills/halogen-components`.

### D101: The first page of a panel goes by the panel's state

On 2026-12-26 the maintainer chose what a panel without a dashboard of the host's shows on its home:

- **With no resource and no page registered, a guide** to the first resource, in every environment. A panel of the host's own pages alone is finished, so its users never read a command. The profile and a tenant's own pages don't count. It goes by the panel and never by the reader's menu, so a user who may open nothing gets no guide either. It can't be dismissed, stores nothing and has no setting.
- **With either, what the reader may open:** the records opened last, from the command palette's store in the browser, then the menu's pages. It counts no records and runs no query of its own.
- **In the framework's debug mode, the resources hidden from the reader,** each with the policy's method to check. It names only what the panel's own menu would list, never a resource that the host left out. The server decides, and sends nothing otherwise.
- **Nothing advertises Halogen** in a panel, neither its version nor a link to its repository.

Why: a guide that goes by state is right on every visit and has nothing to switch off. A count is a query for each resource on the page that opens most, and a figure that nobody asked for. The panel belongs to the host and its team.

### D102: Halogen has an aim of its own beside Filament

On 2026-12-18 Filament announced [Neo](https://filamentphp.com/neo), its next generation for Laravel PHP, Rust and Go on React and Inertia. The two overlap in most of what they offer, so on 2026-12-27 the maintainer settled what Halogen is for:

- **A panel to rely on from the first install.** Stable releases, upgrade guides, docs and applications that run on it come before the next feature.
- **No frontend to build.** The panel ships its own, and the host needs no Node.
- **React, Vue or Svelte.** The three draw the same panel (D57), and a feature is done when all three have it.
- **No race with Neo.** A feature goes in because the people who run a panel need it, never because Filament has it or lacks it.
- **Filament is credited.** Many names and ideas come from it, and the README says so. Halogen claims neither to be first nor to have thought of them alone, and doesn't compare itself to an unfinished Neo.

### D103: A background run has one toast

On 2026-12-28 the maintainer replaced the bar under the top bar, which moved the page, with one toast for each queued action, import and export:

- **One message from start to end.** The toast shows the run and then its notification, the one that the bell stores. No message says that the work has started.
- **A run is over when it has its notification,** never when its jobs have run, so a run that failed never reads as done. It stays on the wire for a minute, for every page that asks.
- **A percentage is measured or absent.** A run of one job says that it is running.
- **Closing the toast leaves the run going.** The bell's panel lists it with its Cancel, and its end is told in a toast again.

Why: a user who starts long work wants to go on, and to hear once how it went. A page that moves twice for it, and a "0%" that nothing measures, get in the way.

## Frontend and tooling

### D4: Lint and format with Oxc

`packages/react` uses `oxlint` and `oxfmt` through the npm scripts `lint`, `format` and `check`. This matches the framework's own tooling.

### D18: Charts

Each renderer draws its charts through the `chart` component of shadcn's registry for its framework, on the library that the registry chose (D96). React's is `ChartContainer` on Recharts. P71 plans Vue's and Svelte's.

- **One reading of the data.** Core's `@halogenhq/core/chart` holds what a chart says, such as its buckets, its empty state and its colours, so that a chart reads the same under each renderer.
- **Accessible.** Each chart has a name, and its "Show the data" table holds its values (D37).

Chart.js drew every renderer's charts from 2026-12-19 to 2026-12-24. It has one drawing for three frameworks and a smaller bundle, and it takes a canvas, a tooltip and a legend of Halogen's own beside a registry that has them.

### D20: Version floors

- **Laravel:** the minor whose number Halogen carries (D75): `laravel-rust` by a caret on its first release, `go.laravel.com` at its first release. CI tests each at that minimum, at its latest patch and on its `0.x` branch.
- **Languages:** `rust-version = "1.99"` and `go 1.27`, the floors that the two frameworks set.
- **npm:** `@inertiajs/react ^3.11.0`, because 3.9.1 fixed same-origin XSRF and the history-encryption IV.

### D37: WCAG 2.2 AA, enforced by the builders

The panel targets WCAG 2.2 level AA in light and dark mode. axe-core gates it in E2E: no serious or critical violation on the login, list, create, edit and View pages.

Accessible names and alternatives are required where they are declared, not left to audits:
- **Empty labels fail at boot.** `Panel::resource` rejects an empty navigation, field, entry, column, filter or action label, naming the resource and the control. Labels are runtime strings, so no type can rule them out.
- **Image alternatives are required before an image is used.** In Rust, `ImageColumn` (P24) and `ImageEntry` (P33) are a typestate: they implement their column or entry trait only after `alt(..)` or `decorative()`, so an image without either fails to compile, earlier than a boot check and with no schema inspection, as `TextInput::revealable` already does. Go has no typestate that reads well, so the panel's boot rejects an image with neither, naming the resource and the control, as it rejects an empty label (D23, D62).
- **Icon buttons** (P8) are named by their action's label, which can't be empty, so they need no typestate.

### D39: Layout in its phase, style with the design system

A visual fix outside P44 lands in two parts:
- **Layout and semantics land in the phase that owns them:** breakpoints, widths, structure and hierarchy, such as the shell's reflow (P23 T23.4), form width and `Flex` (P29 T29.4) and the infolist's label and value hierarchy (P33 T33.4).
- **Colors, spacing and style wait for P44's tokens** (T44.3). Until then a phase uses today's tokens and adds no color, spacing or style value of its own, and T44.3–T44.4 restyle every page once.

The defaults that shape every page belong to the design system and are set by D45: the content width (PNL-02), the default form columns and width (LAY-01), and the breakpoint below which the sidebar goes off-canvas (PNL-03). They are schema values or core tokens, never a renderer's constants, so every renderer reads the same ones (D57).

The maintainer decided this on 2026-12-04 (the v1 audit's open decisions 1, 5 and 6). Nothing is styled on interim values and then styled again, and no default is chosen twice.

### D43: No eject registry

Halogen ships no shadcn eject registry, and the planned P20 is dropped. Hosts change how the panel looks through P44's host theming (T44.5: the exported primitives, the Tailwind preset, the `data-halogen-*` hooks and `make:halogen-theme`), and add what it lacks through custom pages and components (P34) and plugins (P18). An ejected component is a fork that the host owns: it doesn't take Halogen's fixes, accessibility work or schema changes, so each upgrade becomes a merge by hand.

The maintainer decided this on 2026-12-04 (the v1 audit's open decision 15).

### D45: The design system: shadcn's registry, Halogen's tokens and patterns, container-first layout

On 2026-12-08 the maintainer found the panel's UI, UX and responsive behaviour not good enough and asked for a design system and a layout that never breaks, chosen on the evidence as the best for Halogen, with no hacks and no custom machinery, following neither Filament where it is only one option nor the maintainer's own preference. The audit, the inventory, the comparison with Filament and the reasons for each choice are in `roadmap/research/ui-audit-2026-12-08.md`. P64 builds it, alone, after wave O.

It replaces the Precision direction (P44 T44.1–T44.2, chosen on 2026-12-04). D96 replaces this entry's own tokens, its patterns in core's CSS, its type sizes and the look of a list, a page and the shell. What stands below is what D96 keeps.

**The layers.**
- **Primitives:** shadcn's `ui-sdk-nova` components on UI SDK (D54), as the pinned shadcn CLI writes them. A state that is wrong wherever a primitive stands is a class on the primitive, in the three renderers at once; its structure and its props stay the registry's.
- **Tokens:** shadcn's names, in `packages/core/css` (D96).
- **Patterns:** one of each in the renderer, composed of the primitives: page header, section, toolbar with priority-plus overflow, filter trigger with chips, selection bar, empty state, banner, description list, sticky action bar, status badge. Core has the one colour map.
- **Page templates:** list, form, View, dashboard, auth, error and custom pages, each made of the patterns.

**The values.**
- **Colour:** neutrals and the primary as D78 sets them; info in cyan; success, warning, danger and gray as semantic tokens. Every pair is checked for contrast in both themes.
- **Type:** Inter with tabular figures and JetBrains Mono, self-hosted, behind `Panel::font(..)`. The sizes are D96's.
- **Shape and motion:** the registry's `--radius` and its scale; hairlines separate content and shadows mark floating surfaces; 100–220 ms, off under `prefers-reduced-motion`.
- **Density:** `Panel::density(..)`, `Density::Comfortable` by default and `Density::Compact` as the option, through `--spacing`. On a coarse pointer every control and hit area is at least 44 px whatever the density, and nothing is under 24 px.

**Layout.**
- **Container first.** Every content region is a container, and what it holds responds to its width through container queries. Window breakpoints are for the shell alone: the sidebar, the top bar and the page's padding. No JavaScript copy of a breakpoint.
- **Columns in the schema by container size:** `Responsive<T>` keyed by `ContainerSize` (Tailwind's container sizes) replaces `Breakpoints<T>`. A bare `columns(n)` gives `n` columns once each keeps 14 rem, resolved on the server into steps.
- **The shell:** a full top bar (the sidebar toggle, breadcrumbs, search with its `⌘K` hint, notifications and the user menu), and a sidebar for navigation only, whose open or icon-rail state is shadcn's `sidebar_state` cookie, read on the server for the first paint.
- **Defaults (D39):** content width 1280 px (PNL-02); forms as sections in a main column and a 320 px aside, which sits beside the main column only when the form's own region holds both (LAY-01); the sidebar off-canvas below `lg` (PNL-03). They are schema values or tokens.
- **Lists:** cards on a phone, by priority (title, description, badge, meta); a one-row toolbar; filters behind a trigger that opens a popover, or a bottom sheet on a phone, with chips for the active ones, and the inline and aside layouts as opt-ins; bulk actions in a selection bar only while records are selected.
- **Overlays:** a modal is a centred dialog from `sm` and a bottom sheet below.

**Verification:** layout assertions on every page at 390, 768, 1024, 1280, 1440 and 1920 px: no overflow, no overlapping controls, no clipped text and aligned form rows; and axe's WCAG 2.2 AA rules in both themes.

### D64: The panel keeps its look and gets a detail polish

On 2026-12-12 the maintainer found parts of the panel old-fashioned and had a full redesign researched: Linear, Vercel and Geist, Stripe's Dashboard and Filament 4 to 6 were measured, the panel's 18 dated details were audited, and three new directions were built as mockups (`roadmap/research/panel-redesign-2026-12-12.md`). Having seen them, the maintainer kept the current design (D45) and asked for its details to be improved and polished instead. P72 does that.

- **The look stays.** Inter and JetBrains Mono, section cards and the layout stay. D78 changed the identity, its colours and the shell's sheet on 2026-12-16, and D96 the look itself on 2026-12-24.
- **The details get fixed** where the audit (research, section 2.2) found them dated, each within D45's look: the primary used as paint where it carries no meaning, mixed control heights, cards inside cards, the table's heavy header band, coloured row actions, pill badges, the sidebar's repeated brand and uneven hierarchy, the edit page's three navigations, scattered header actions, controls that read as rows of buttons, full-width fields whatever they hold, two tab styles, icons on every button, the plain auth page, uneven dashboard tiles, generic overlays, and a dark mode that is the light theme inverted.
- **Accessibility holds.** A selected tab or segment shows its state by more than a fill. A row's action is always visible, never revealed on hover alone. D96 sets the boundary of a field.

### D94: The panel's look stays and its parts are reworked by an audit

D96 replaces the look that this entry kept, how loud a control is, the backdrop and the shape of a View page. The infolist's spans, the widths, the toolbar and the choice of a switch or a checkbox stand. On 2026-12-26 the maintainer gave a View page its form's width.

On 2026-12-23 the maintainer had the whole panel audited against its own rules and the sources behind them, and asked for all of it to be fixed inside the present look (D64, D78). The audit found 91 separate faults, most of them silence at the wrong moment, parts drawn by hand and space spent badly. Five of its answers change what a host or a user sees, and the maintainer took the recommended option of each:

- **A View page:** a short fact, such as a text, an image or a progress bar, takes one column of its infolist by default. Long text, code, lists and sections take the row.
- **A form's width:** a form without an aside is at most 48rem wide, through `--form-width`, and a plain select at most 24rem, which fills a column of two. A page that is only that form takes its width too, header included, and stands in the middle. `max_width` still wins, and sections of repeaters or editors fill the page.
- **A View page's width** is its form's, so the title keeps its place between View and Edit, and the activity and the AI access under the facts take it too. An aside, a list that stands alone, related records, widgets or a record's tabs take the page, and there the facts' card fills the row.
- **A list's toolbar:** a chip opens its filter, the saved views have a menu that names the view in use, and a table may promote up to three filters to buttons of their own. The board and the calendar switch in the toolbar, and what is left of View is called Display.
- **A locked field** has a hairline and no fill, and a dashed edge means a drop target alone.
- **Switch or checkbox:** the generators write a checkbox for a boolean column. A switch is for what applies at once, and a form may still use one.

One component draws each repeated part: `patterns/button.tsx` for every button, `patterns/select.tsx` for a select's trigger and popup, `EmptyState`, one segmented control and one card. The lint refuses the registry's own button and select trigger elsewhere.

Why: a rule that callers repeat by hand drifts, and the audit counted 200 buttons that each wrote theirs.

Amends:
- **D45:** motion is `--duration-fast` and what the registry's overlays set. The filters' one trigger may have promoted ones beside it. The infolist's default span changes.
- **D57 and D66:** the theme contract is at version 3, whose tokens D96 names.
- **P77 T77.2:** the dashed look of a locked field goes.

### D95: The selection bar covers the table's header

On 2026-12-23 the maintainer chose this from four drawn options, after a comparison of how other design systems and products show a selection:

- **Place:** the bar lies over the table's header at its height, after the header's checkbox, with no box of its own. Cards, a board and a calendar have a row above them for it, which shows the page's checkbox before anything is selected.
- **Content:** the count and "Select all" at the start, then the bulk actions as text, the destructive ones last and in red, and the button that clears at the end. An action reads "Delete", since the bar says what it runs on, and the confirmation names the number of records and has the only filled red button.
- **The toolbar stays,** with its search, filters and own actions.
- **Keyboard:** Escape clears the selection from within the list. The columns' names stay for assistive technology, and their buttons leave the tab order.

Why: the bar in the toolbar's row took the search and the filters away, stood in a box of its own between two others and was far from the checkboxes. The cost is that the columns' names and sorting are out of sight while records are selected.

Amends:
- **D45:** the selection bar's place and look.

### D96: The panel is drawn with the shadcn registry's components

On 2026-12-24 the maintainer compared directions drawn over the live panel, chose one, approved its nine pieces page by page and had it built in core, for every panel in every language. The colours are today's (D78).

- **Stock components on UI SDK.** Each part is the registry's `ui-sdk-nova` component (D54). `components/ui/**` is never edited, a missing part comes from the registry, and Halogen's own components compose them, with classes for the layout. Where a drawing and a stock component differ by a few pixels, the component wins.
- **The registry's token names.** Halogen adds only what the registry has no name for: `success`, `warning`, `info`, `gray`, `--primary-text`, `--control` for the edge of an unchecked control, and `--header-height`. Heights, gaps and density follow `--spacing`. The theme contract's version 3 lists them.
- **Ground, frame and card.** The page is a raised frame on a darker sidebar, whose current item is a raised tile with no bar. Content sits on cards, and a card never holds a card.
- **A page's header** has one filled button, and the rest are outlined. A title is 30/36 px, and 28/34 on a phone.
- **A list is one card:** tabs, toolbar, column names, rows and pages. Where every tab has a badge and a chart stands above the list, the tabs' counts show large beside the chart, and only there.
- **Colour says a state.** A badge is its colour's tint. A person's avatar without a picture has a tone that core picks from the name, the same everywhere.
- **A phone** has a dock with the page's main action, targets of 44 px, inputs of 16 px and a list of rows on one card.
- **Contrast.** A field's edge is soft, an unchecked checkbox, radio or switch keeps 3:1, and every edge does under `prefers-contrast: more`.
- **Charts** use the registry's `chart` (D18).
- **An application's own:** its primary, its density, the `data-halogen-*` hooks and the render hooks keep their names and places. What only it can decide, such as the order of its fields, is declared in The Forge and never in core.

Why: Halogen's own tokens and classes were a second system beside the registry's. Each part drawn by hand had to follow it, and a second renderer would have had to copy both. The registry's names and parts are ones that P71 can port as they are.

Amends:
- **D18:** the registry's chart in each renderer, in place of Chart.js in all.
- **D45:** its tokens, its patterns in core's CSS, its type sizes, its surfaces and the look of a list and the shell.
- **D64:** a field's boundary.
- **D78:** the current item's bar, the title's size and the radius.
- **D94:** its look, how loud a control is, the backdrop and a View page's stack of cards.

### D78: The brand is a lit corner, in ink and chlorine

D96 replaces the current item's bar, the title's size and `--radius`, which is the registry's 0.625rem.

On 2026-12-16 the maintainer found the logo and the colours dated and asked for a rebrand: the logo, the colours and the website, with the panel's look changed only where the result is better. Of three directions drawn over the live panel and site, the maintainer chose this one.

- **The symbol** is a panel whose top corner is lit. It isn't an H, since an H beside the name reads as "H Halogen". The corner joins the panel on a light ground and stands apart by a gap on a dark one and in one colour.
- **The word** is Mona Sans at 600, as outlines, with the symbol as tall as its capitals. The mark has no gradient and no glow.
- **The colour** is chlorine, `#c9f31d`, for the halogen it's named after. Of 60 developer tools' colours in simple-icons, 14 sit between blue and violet and one is yellow-green. It stays clear of Filament's amber and Laravel's red.
- **The primary is ink in light mode,** `#181a15`, and chlorine in dark mode, since chlorine on white holds neither text nor a boundary. The neutrals lean to the same hue. Every pair keeps `contrast.json`'s ratios.
- **A link that stands alone is underlined,** as ink alone doesn't tell it from text.
- **A host's own primary is untouched.** The Forge keeps its brand and its blue, and Shop shows the default.
- **The page is a sheet** on a darker chrome, through the registry's `inset` sidebar.

### D54: The renderer on shadcn's UI SDK base

On 2026-12-05 the maintainer decided to move the renderer's primitives from shadcn on Base UI (`@base-ui/react`, style `base-nova`) to shadcn's UI SDK base: Vercel's UI SDK (`@ui-sdk/react` and `@ui-sdk/core`, [ui-sdk.dev](https://ui-sdk.dev), [vercel-labs/ui](https://github.com/vercel-labs/ui)), which shadcn CLI 4.24.0 ships as `--base ui-sdk` with the `ui-sdk-nova` style ([shadcn-ui/ui#12942](https://github.com/shadcn-ui/ui/pull/12942)). In the maintainer's words, "diem ko hop co the chap nhan duoc" (the downsides are acceptable).

The trade-offs accepted:
- **A beta:** `0.1.0-beta.24` on 2026-12-05, under Vercel's beta terms, whose APIs may change. Halogen pins the exact version and upgrades on purpose (P58 T58.1).
- **Heavier components:** select is about 47.6 kB gzip and combobox 50.7 kB in UI SDK's own budget, each with its core, against the shell's 130 kB budget. The budgets are measured again and rise only by the measured amount, with the reason (P58 T58.4).
- **CSS added at run time:** UI SDK takes the nonce from the `<meta property="csp-nonce">` that the panel's page already renders, and needs `style-src-attr 'unsafe-inline'` only for server-rendered pages, which Halogen doesn't have. The policy keeps its directives (P46), with no added `'unsafe-inline'` (P58 T58.2).
- **Toasts redone:** wave I had just moved them to Base UI (P44 T44.7); they move again.

Why: one library of tested behaviors under every primitive, in the top layer without portals or providers, which also covers what later phases would otherwise take from other libraries or build by hand (a command palette, keyboard shortcuts, a date picker, time input, color picker, tree, OTP input, image cropper and resizable panes), and an agent bridge on the same components for the AI phases. The research is `roadmap/research/ui-sdk-2026-12-05.md`.

The switch is one clean rewrite, and these rules bind P58:
- **One base only.** Every primitive comes from shadcn's ui-sdk base and UI SDK: no mix of Base UI and UI SDK, no compatibility wrapper, no adapter that keeps an old component API alive, and no fallback to Base UI where UI SDK lacks something.
- **Rewrite, don't patch.** The shadcn CLI regenerates every `components/ui/**` file on the ui-sdk base, and each Halogen component that uses them (fields, tables, actions, toasts, the command palette, the layouts) is rewritten to UI SDK's documented API, with no shimmed props.
- **Superseded code goes in the same phase (D36):** `@base-ui/react`, `cmdk`, `tinykeys` and any other library UI SDK replaces, with their code, CSS selectors, tests, docs and dependencies.
- **A genuine gap is decided, never hidden.** Where UI SDK lacks something Halogen needs, P58's spec names the gap and decides it: the standard way to fill it, or an issue on vercel-labs/ui. The old library never stays silently.
- **CSP the documented way:** UI SDK's `csp-nonce` meta, or its constructed style sheets, with every changed directive written down and why, and no blanket `'unsafe-inline'`.
- **No feature flag and no dual path:** P58 lands the switch whole.

It supersedes the choice of Base UI for the primitives (the base under P44's components, and its T44.7 toasts) and cmdk under P42's command palette. The design system (D45) is applied on UI SDK's components. The phase is P58, after wave J and before wave K, so waves K–S build on UI SDK's base.

UI SDK's agent bridge (`createAgent`, `agentTools`, WebMCP's `registerTools`, `allow`, and the `data-agent-confirm`, `data-agent-hidden` and `data-agent-secret` marks) has no phase. The assistant reaches everything through P55's tools and the server's gates (D49, D51), and a model that presses the page's controls would need a second set of them. `bundle:check` keeps it out of the bundle.

## Framework gaps

### D38: Halogen owns what the framework lacks

One rule holds for every Laravel edition Halogen runs on, laravel-rust and Laravel for Go alike:
- **Halogen meets the need with the edition's public API,** with no internals (laravel-rust's `#[doc(hidden)]` or `__`-prefixed items, Laravel for Go's `internal` packages) and no hacks. Its implementation is designed, documented and tested as Halogen's own, and it stays until upstream ships what it stands in for; moving onto upstream's is then an ordinary change, decided on its merits, after which D36 removes Halogen's.
- **Bugs go upstream, and features that Halogen can't build on the public API.** What it can build isn't asked for. Each ask is filed one at a time, after a search of the open and closed issues and pull requests and a check on the edition's `0.x`, and worded as any user's problem, never naming admin panels, Halogen or Filament. An ask is an issue in both editions, with the problem first and then the code to write: laravel-rust's `CONTRIBUTING.md` asks for one, and Laravel for Go takes issues and no outside pull request since 2026-12-18 (laravel/go-framework#757), where an approved issue gets the team's own pull request. A larger feature isn't asked for, and a security matter goes to the security team in private.
- **What can't be done cleanly waits on its ask:** the work that needs it is `blocked`, and the gate waits with it unless the maintainer accepts the gap as a documented limitation.
- **The framework's maintainers' own work is used once it ships.** Where they build a facility themselves (the AI SDK in #909 and translations in #309), the phase that needs it checks its state when the phase starts and builds on it if it has shipped.

The phase that needs something applies the rule when its task starts, against the edition versions CI tests, and records the case and the ask's state in the ask's row of the roadmap's Upstream tables: U-numbered for laravel-rust, LG-numbered for Laravel for Go. D17 (localization), D19 (soft deletes) and D29 (Precognition) follow it.

Why: laravel-rust takes issues and no outside pull requests since 2026-12-15, and Laravel for Go since 2026-12-18, after its maintainers closed 137 outside pull requests on 2026-12-05 and 58 on 2026-12-08. Halogen's own implementation keeps every phase moving, and a short list of asks that nothing else can meet is the kind that gets read.

The maintainer set this rule for both editions on 2026-12-11 (D62), and limited the asks to bugs and to what Halogen can't build itself on 2026-12-16.

### D17: Localization

Halogen owns the message keys and resolves the locale per request. Core maintains English and Vietnamese (D82). Both backends embed the same English fallback, `packages/core/lang/en.json` (P69 T69.2). The catalog's shape is the contract's (D1). The browser gets a locale's merged messages as one ES module at `{panel}/lang/{locale}.js`, immutable at its content's hash, which `panel.catalogUrl` names, the document preloads and the renderer awaits before it draws the page (P74 T74.9). As a prop, the catalog was 54 kB of each first document. Halogen's layouts support right-to-left languages, and its numbers, money, dates and times follow a configurable locale, as Filament's cross-language specification requires (D55, P35 T35.6–T35.7). Hosts add locales and override messages with `translations` (P35 T35.4). Both frameworks have translations since 2026-12-21, keyed by the English text, and an application's and a plugin's own words live in those `lang` files (P35 T35.12–T35.15, D36).

### D82: English and Vietnamese are Halogen's official locales

On 2026-12-19 the maintainer decided:
- **Halogen maintains English (`en`) and Vietnamese (`vi`).** Core and every official plugin ship complete catalogs in both locales. A change to a message includes both translations.
- **The boot check and CI keep both complete.** CI checks Vietnamese against core's English keys, allowing each language its own plural forms. `halogen:doctor` lists the words of an application or a plugin that a panel's locale leaves in English.

Why: the maintainer made Vietnamese a supported locale for every host. The translations already cover core's messages, including validation (#816), and the official plugins (#826). The Forge uses them alongside its own Vietnamese labels and messages (#842, #850).

Amends:
- **D16:** the v1 scope expands from English to English and Vietnamese.
- **D17:** English remains the fallback. Hosts add other locales with `translations` or Laravel's `lang` files.

### D19: Soft deletes

Halogen's soft deletes are an opt-in of its own (`soft_deletes = Post::deleted_at`, P37), built on the model's typed update and an `is_null` filter, all public API. Neither edition's models have them, and upstream closed the pull requests that added them (laravel-rust's #387, #399 and #578, U6; Laravel for Go's #213 and #442), so Halogen's are permanent in both (D38). Go declares the column with a field pointer, as every Go builder does (D7).

### D79: v1 complete, and 1.0 with Laravel's

Its first point is replaced by [D91](#d91-halogen-07-on-laravel-10-and-10-after-outside-use).

On 2026-12-16 the maintainer decided:
- **Halogen 1.0 ships with Laravel 1.0.** The gate (D8) marks v1 complete when the must-v1 set is done and verified. The Halogen release at the gate names the Laravel minor of the day as its requirement (D75, D83).
- **v1 waits for the official plugins and the Vue and Svelte renderers.** P66 with G11's plugins and P71 with G13's renderers, which the maintainer held on 2026-12-13, run in Y4 after P65 and in Y7 last.
- **A break lands before its minor is cut.** 0.4's patches can't break a host (D75), so 0.4.0 waits for P74 T74.21's capability restructure and P65's breaking tasks (T65.30, T65.34–T65.37) rather than holding them until 0.5.

Why: a host reads one number that tells it which Laravel it fits, and a 1.0 on a framework at 0.x would promise more than the framework does. The plugins and the second and third renderers prove the plugin platform and the contract before the schema freezes at the gate (T18.6). A host that upgrades to 0.4.0 changes its code once.
