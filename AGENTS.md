# Halogen

Halogen is an admin panel framework for the two Laravel editions, [Laravel for Rust](https://laravel.com/rust) (crate `laravel-rust`) and Laravel for Go (module `go.laravel.com`), in the spirit of Filament: "Filament, but type-safe and a real SPA". It is one product with one design (D62): resources are declared with fluent builders in each language, over a Rust model's typed columns or a Go model's field pointers, and the builders produce one versioned JSON schema, which goes to the client as Inertia props, where a renderer draws it. A renderer is an npm package whose prebuilt bundle each backend embeds, a Rust crate or a Go package. A Rust panel chooses it with `.renderer::<R>()`; a Go application lists it as a package beside its panels (`react.New()`), and each panel names it with `.Renderer(react.New())`. v1's only renderer is React (`@halogenhq/react`, with `halogen-react` and `halogenhq.dev/halogen/react`), and everything framework-free lives in `@halogenhq/core` (D57). The Rust edition is the one 1.0 ships; the Go edition began as a spike in P69, one resource on Go Shop, and reaches the Rust edition's level in P70, which runs beside the 1.0 gate.

What passes between a backend and a renderer is Halogen's contract: JSON Schema files in `contract/v1` that describe the schema, every page's props, the records, flash data, errors, the query string, uploads and broadcasts. Each language's types are tested against it, the frontend's types are generated from it, and a host's feature tests validate every page against it. What every backend must do with it is in `conformance/`, the neutral test data that each language runs: the frozen schema corpus, the cases that each language's builders must reproduce, the HTTP cases that each language's Forge must answer, and the browser suite.

## Layout

The repository holds one root per toolchain: `rust/` is the Cargo workspace, `go/` the Go module and `packages/` the npm packages, beside the contract in `contract/`, the neutral test data in `conformance/`, the documentation in `docs/` and the roadmap in `roadmap/`. The npm workspace's root is the repository's root. Neutral files are read where they live, by relative path; a backend's package that must carry one of them gets a copy, which CI writes or checks.

| Path | Contents |
|---|---|
| `contract` | The contract: one JSON Schema 2020-12 file per area in `v1/` (`schema`, `pages`, `shared`, `records`, `paginator`, `flash`, `errors`, `query`, `uploads`, `broadcast`, `catalog`, `icons`), with file-relative `$ref`s and no `$id`, and `README.md`, its rules |
| `conformance/corpus` | The schema corpus, one directory per schema version (`v1/`), each frozen by its `v1.sha256`: what the builders emit for every built-in and its states, which every renderer draws |
| `conformance/contract` | The presence cases of `contract/v1`: for each field that may be absent or `null`, a document and its absent, `null` and value states, which every language validates and round-trips |
| `conformance/vectors` | The expression, field-state and wire-name cases (`expr-cases.json`, `field-state-cases.json`, `names.json`), which each backend's evaluator and naming rule and core's agree on |
| `conformance/parity` | Builder parity: `cases.json` maps each corpus file to a declaration that every language builds in its tests, and `known-missing.json` lists, per language, the cases it doesn't build yet and the phase that will |
| `conformance/http` | The HTTP cases (`case.schema.json` describes them): requests that every language's Forge answers the same, by area, acting as a persona of the demo's `Role`, and Shop's smoke cases in `smoke/`, which each language's Shop answers |
| `conformance/browser` | The browser suite: Playwright scenarios, accessibility and visual checks against a Forge, whose backend `HALOGEN_BACKEND` chooses |
| `rust` | The Cargo workspace: the virtual manifest `Cargo.toml`, `Cargo.lock`, `rustfmt.toml`, `deny.toml` and the build's `target/`, with the crates and the Rust apps below |
| `rust/halogen-schema` | The schema's and the pages' serde types, tested against the contract (`tests/contract.rs`), which it embeds from `contract/`, a copy of the repository's committed with each contract change |
| `rust/halogen-macros` | `#[halogen::resource]` and other proc macros |
| `rust/halogen` | Panel provider, resources, form and table builders, HTTP layer, console commands, the test kit (`halogen::testing`, with the HTTP case runner `HttpCases`), the `Renderer` trait and the custom-element target, and Rust's half of builder parity (`tests/parity/`). It names no UI framework, and embeds the `en` catalog from `resources/lang/en.json`, CI's copy of core's |
| `rust/halogen-react` | The React renderer's crate: `React`, which implements `halogen::Renderer`, its generator stubs (`stubs/`), and `dist/`, CI's copy of the bundle that `packages/react` builds |
| `rust/examples/demo` | The reference host app, The Forge: one domain that uses every feature (P43), for its feature tests, the HTTP cases (`tests/conformance.rs`) and the browser suite, with its theme and asset module in `public/build` |
| `rust/examples/shop` | Shop, the guide's app: a small store (products, categories, orders, customers) that the Rust edition's samples compile against (`src/docs`, a module per section), their previews and the website's screenshots come from, and the tutorial builds. It holds only what the docs need, with a boot test, the smoke cases' runner and no feature tests |
| `go` | The Go module `halogenhq.dev/halogen` (`go.mod`: `go 1.27`, `go.laravel.com` at the minimum Halogen supports). Its root is the package `halogen`: the panel, a `laravel.Package` (`halogen.NewPanel`), the resource (`halogen.NewResource[M, U]`), the capability interfaces, the naming rule and the shared enums, with the panel's root view in `views/`. Each area is a package beside it, named as Rust's module is (`form`, `table`, and as Go parity ports them `entries`, `action`, `widgets`, `export`, `imports`), with shared machinery in `internal/`. It names no UI framework, and is untagged until Go parity, then tagged `go/vX.Y.Z` beside each `vX.Y.Z` (D8) |
| `go/schema` | The contract's Go types on `encoding/json/v2`, with `schema.Nullable[T]` for a field that may be absent or `null`, and the contract suite, which validates the corpus and the presence cases with santhosh-tekuri/jsonschema v6 against the contract it embeds from `schema/contract/v1`, a copy of the repository's committed with each contract change, and round-trips each |
| `go/react` | The React renderer's Go package: `react.New()`, a `laravel.Package` that serves the bundle under its asset namespace and that a panel names as its renderer, and `dist/`, CI's copy of the bundle that `packages/react` builds, embedded with `//go:embed all:dist` |
| `go/lang` | The `en` catalog, CI's copy of core's `lang/en.json`, embedded |
| `go/halogentest` | Go's test kit: the HTTP case runner over `conformance/http` (`ReadHTTPCases`), the builder parity runner (`ReadParity`) with Go's declarations in `parity/`, and the contract's validation of every page and JSON response a test reads |
| `go/examples/shop` | Go Shop: a nested module (`replace halogenhq.dev/halogen => ../..`, so it stays out of the module's zip) on Rust Shop's domain and seed, with the products resource, the smoke cases' runner on SQLite and PostgreSQL, and the Go edition's samples as files with `//#region` markers |
| `go/tools` | The tools module: golangci-lint and govulncheck, run with `go tool -modfile` |
| `packages/core` | `@halogenhq/core`, the framework-free half of the frontend: `contract.gen.ts`, the types generated from the contract, and the hand-written types beside them, the logic every renderer runs, the registry (`./registry`), the custom elements' contract, the colour map, the design tokens and patterns' CSS (`css/`), the `en` catalog (`lang/en.json`, exported as `@halogenhq/core/lang/en.json`, which CI copies into each backend) and the catalog's string lint (`scripts/lint-strings.mjs`) |
| `packages/react` | `@halogenhq/react`, the React renderer: `pages/`, `layouts/`, `components/` (`ui/` is shadcn's ui-sdk base), `hooks/`, and `lib/`'s bindings of core. It builds the panel's bundle into `dist/panel`, which CI copies into `rust/halogen-react/dist` and `go/react/dist` |
| `packages/conformance` | `@halogenhq/conformance`, the framework-free suites that say when a renderer is complete: `runCorpus` over the schema corpus, which its build bundles from `conformance/corpus`, and `runElements` over the element fixtures (`elements/`), and the contract's own test (`src/contract.test.ts`) |
| `docs` | The documentation that halogenhq.dev renders, as two editions and a shared section (D63): `rust/` and `go/`, one folder per section with its `meta.json`, with the same slugs and headings, and `shared/`, the pages both editions share, with no Rust or Go. The pages are the outline's (`writing-halogen-docs`); every Rust sample compiles in `rust/examples/shop`, every Go sample is a file of `go/examples/shop`, and `go/known-missing.json` lists each Rust page that has no Go page yet, with the phase that writes it |
| `roadmap` | Roadmap, phase specs (`phases/*.md`), decisions (`decisions.md`) and the research behind them (`research/`) |
| `roadmap/spike` | Spike records: S4 (typed writes, which the resource macro's write path is built on), S5 (typed relations, which `HasRelation` and the relationship columns are built on) and S6 (the Go edition, which Go parity builds on) |
| `.claude/references` | Local clones of the latest reference repos (gitignored) |

## Commands

Cargo runs in `rust/`, Go in `go/` (and in `go/examples/shop` for Go Shop), and npm at the repository's root.

| Area | Command |
|---|---|
| Rust | In `rust/`: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo machete` (which `cargo install cargo-machete` installs), `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps -p halogen -p halogen-schema -p halogen-macros --features laravel-rust/database-postgres` |
| Go | In `go/`: `gofmt -l .`, `go vet ./...`, `go tool -modfile=tools/go.mod golangci-lint run ./...`, `go tool -modfile=tools/go.mod govulncheck ./...`, `go test ./...`; in `go/examples/shop`, `go vet ./...` and `go test ./...` with `DATABASE_URL` pointing at SQLite or PostgreSQL. The packages embed the bundle and the catalog, so a local build needs their copies first (below). A local `go.work` that uses both modules is fine and never committed. CI runs the module and Go Shop against `go.laravel.com`'s minimum, its latest tag and its `0.x` branch |
| Contract | `npm test --workspace @halogenhq/conformance` runs Ajv over the contract, the corpus and the presence cases; `cargo test -p halogen-schema --test contract` in `rust/` validates and round-trips them in Rust, and `go test ./schema` in `go/` in Go; `npm run contract:types --workspace @halogenhq/core` regenerates `contract.gen.ts`. A change to `contract/v1` copies it into `rust/halogen-schema/contract/v1` and `go/schema/contract/v1` in the same commit (`for copy in rust/halogen-schema/contract/v1 go/schema/contract/v1; do rm -rf "$copy" && cp -R contract/v1 "$copy"; done`), since a published crate or Go module carries only its own directory; CI fails when a copy differs |
| Parity | `cargo test -p halogen --test parity` in `rust/` and `go test ./halogentest/parity` in `go/` build every declaration of `conformance/parity/cases.json` that the language implements and compare it with its frozen corpus file, and fail on a case with neither an implementation nor an entry for the language in `known-missing.json` |
| Frontend | `npm ci` at the root, which installs every workspace (`packages/*`, the demo and the browser suite) from the root lock file; then `npm run check` (the neutrality gate, knip, the demo's and Shop's props types regenerated from their `.schema.json` and compared, then each workspace's `check`, which in core regenerates `contract.gen.ts` and fails on a difference), `types:check`, `test` and `build` at the root, or one workspace's with `--workspace @halogenhq/react`; the demo's theme and asset module with `npm --prefix rust/examples/demo run build:theme` and `build:halogen`, and its components' prop types with `types:halogen` |
| Demo | `cargo test -p halogen-demo` in `rust/`, with `DATABASE_URL` pointing at Postgres, or another engine with its feature (`rust/examples/demo/README.md`). `refresh_database` gives each test its own database, and the `contract-checks` feature, which the demo enables in its dev-dependencies, validates every page, flash and JSON response that a test reads against the contract. `cargo test -p halogen-demo --test conformance` runs the HTTP cases, each on The Forge's seed |

CI alone commits the build output and the copies of the frontend's files that a backend's package carries: the panel's bundle in `rust/halogen-react/dist` and `go/react/dist` (copied from `packages/react/dist/panel`, as real files, since Go's module zips drop symbolic links), the catalog in `rust/halogen/resources/lang/en.json` and `go/lang/en.json` (copied from `packages/core/lang/en.json`), and the demo's `public/build` (its theme and asset module). After a merge to `main` that changes their sources, the `build` workflow builds, copies and commits them; the `tests` workflow builds and copies them afresh before any job reads them, and fails when a copy differs from its source, the contract's copies in `rust/halogen-schema/contract/v1` and `go/schema/contract/v1` included. Build and copy them locally to test a change, then put them back before committing (`git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/halogen/resources/lang/en.json rust/examples/demo/public/build go/react/dist go/lang/en.json && git clean -fdq -- rust/halogen-react/dist rust/examples/demo/public/build go/react/dist go/lang/en.json`); a pull request never contains build output or a CI copy.

## Rules

- **Facts come from primary sources, never memory.**
  - Verify every external version, API or feature against registries, GitHub, the Go module proxy and the latest official docs.
  - Read and grep `.claude/references/` before designing a feature: Filament 5.x and 6.x, Filament's closed `feat/inertia-pages` experiment (filamentphp/filament#20504, unmerged), laravel-rust-framework 0.x, Laravel for Go's framework (`laravel-go-framework`) and its application skeleton (`laravel-go`), the Laravel React starter kit, Inertia 3.x, shadcn/ui, TanStack Table, Refine and React-Admin. Refresh a clone with `git -C <dir> pull --depth 1`.
  - Laravel for Rust docs for the resolved version come from `node ../.agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`, run in `rust/` since it reads `cargo metadata`. Its source and rustdoc live under `~/.cargo/registry/src/index.crates.io-*/laravel-rust*/`.
  - Laravel for Go docs for the resolved version are in its module: `go list -m -f '{{.Dir}}' go.laravel.com`, run in `go/`, prints the directory, whose `docs/` holds the guides (`packages.md` among them) beside the source.
- **Standard over custom.** Solve a problem the way the framework or library documents it: its public APIs, its documented build options and established tooling. Never hand-roll build plugins, generated maps, homegrown scripts or other custom machinery where a standard way exists, even to save bytes. Performance and optimization come through those standard mechanisms (code splitting with dynamic `import()`/`React.lazy`, framework caching, indexes, partial reloads), and a standard solution beats a smaller custom one.
- **The contract is the wire.** A change to what a backend emits or a renderer reads changes `contract/v1` in the same commit, by its README's rules (D31); the frozen corpus keeps its checksums.
- **Expected values come from the contract and its rules,** never from one language's output: a parity case or an HTTP case says what the contract and Halogen's rules give, and a difference that one language has on purpose is a field of the case with a note.
- **Don't use framework internals.** No `#[doc(hidden)]` or `__`-prefixed laravel-rust items; no `go.laravel.com/internal/...` package, `//go:linkname` or reflection into Laravel for Go's unexported fields.
- **Each framework is a range, not a pin.** `laravel-rust` is a caret dependency, and `go.mod` requires `go.laravel.com` at the lowest version Halogen supports. CI tests each at its minimum, its latest release and its `0.x` branch.
- **Panel routes run Halogen's own middleware stack, never the host's web group:** `routing().routes()` in Rust and `app.Bare` in Go, never `web()` or `app.Web`. Two nested Inertia middlewares disagree on the asset version and answer every Inertia visit with a 409 (LG1).
- **No framework outside a renderer (D57).** The contract, the conformance data but the browser suite, `halogen`, `halogen-schema`, `halogen-macros`, the Go module but `go/react` and `go/examples`, `@halogenhq/core` and `@halogenhq/conformance` name no UI framework, framework adapter or framework-specific library, in code, comments, data, stubs or tests; React lives in `packages/react`, `rust/halogen-react` and `go/react` alone. The root `npm run check` enforces it with a `git grep` of those paths, oxlint's `no-restricted-imports` in core and the conformance package, and `npm ls`. Framework-free code moves to core and the renderer imports it from there, with no re-export or alias of an old path.
- **Halogen names no database driver.** The `halogen` crate enables laravel-rust's `database` feature, as the framework's packages guide documents, and the host's driver feature (`database-postgres`, `database-mysql` or `database-sqlite`) completes it; database code lives in macro-generated code in the host crate. The Go module imports no driver package: the host's `laravel.Options.Drivers` supplies them, and Halogen branches on the connection's dialect at run time. Go Shop and the tests choose their own.

## Conventions

`roadmap/decisions.md` is the source of truth (D6, D7, D10, D23, D62). In short:

- **Design:**
  - Take the best of each source and design for each language from the start, one design in each language's idiom.
  - Filament is a coverage and naming reference, not a spec to copy. When Rust, Go, the Laravel editions or the SPA allow a better design, use it and say why in the spec.
  - On the frontend, reach for Inertia 3 primitives (optimistic visits, cache tags, `optional` with `<WhenVisible>`, remembered forms, live props, Precognition) before hand-rolling an equivalent (D33).
- **Names:**
  - One concept, one word, in every language, on the wire and in the docs: `.agents/skills/halogen-components/references/vocabulary.md` lists Halogen's terms, the one meaning each has and the words never used for it, and states the setter grammar in full.
  - A concept's name comes from Filament 6.x (`Panel`, `Resource`, `TextInput`, `max_length`, `hidden_on`), never a name Filament deprecated; a Laravel concept's from the edition (`required_with`, `HandleInertiaRequests`, `index` to `destroy`); and the grammar around the name, its constructor, getter, predicate and callback forms, from the language's own guidelines (the Rust API Guidelines and laravel-rust; Effective Go and Laravel for Go). So the affixes differ between languages while the word doesn't, as laravel-rust's `paginate_with` is Laravel for Go's `PaginateFunc`.
  - In Rust, constructors are `new`, or a named one such as `TextColumn::computed` or `Infolist::with_relations`, and `with_` starts nothing but a constructor; arguments are typed (`TextInput::new(Post::title)`, `hidden_on(Operation::Edit)`); actions are types, not strings (`call_action::<Publish>()`, D26); a getter is named for what it returns, with no `get_`.
  - In Go, each area is a package named by a short lowercase word that mirrors Rust's module (`halogen`, `form`, `table`, `entries`, `action`, `widgets`, `export`, and `imports`, since `import` is a keyword). A constructor is `NewX` in its area's package and returns `*X`, whose type keeps the concept's name (`form.NewTextInput(&p.Name)`, `halogen.NewPanel`); a builder takes a pointer to a field of a probe value, which the panel resolves to its column at boot, and chains through pointer receivers that return the same pointer, with no functional options. Enum constants carry their type's name (`halogen.OperationEdit`, `halogen.StatusSuccess`), an initialism keeps one case (`URL`, `ID`, `OAuth`), and nothing starts with `Get`. A builder records its problems, and the panel's `Register` returns them joined with `errors.Join` where Rust panics at boot.
  - A setter is named by what it takes, and a setting that varies offers one family of setters, never one overloaded setter, with the same suffix for the same kind of argument in every builder: `x(value)` for a fixed value and `x()` for a flag, `without_x()` to turn off what is on by default, `x_on(Operation)`, `x_when(Expression)` (evaluated in the browser and on the server), `x_with(closure)` (run on the server, over the record, the user or the request, or over a builder that Halogen hands it, as `add_with` and `page_with` do), `x_for(ability)` for a policy ability, and `x_from(ContainerSize)`. No setter takes a `bool`. Go spells them `X`, `WithoutX`, `XOn`, `XWhen`, `XFunc`, `XFor` and `XFrom`.
  - A callback for a moment is `on_x`, `before_x` or `after_x` (`on_boot`, `before_create`, `after_state_updated`; Go's `OnBoot`, `BeforeCreate`), and Laravel's validation names (`required_if`, `required_with` and the rest) keep Laravel's spelling, with no callback variant. A Go callback that does I/O or reads the request takes `ctx context.Context` first and returns an `error`; a formatter over the record takes neither.
  - Predicates start with `is_`, `has_`, `can_` or `should_` (Go's `Is`, `Has`, `Can`, `Should`); boxed trait objects start with `Box`.
- **HTTP:**
  - Handler actions are `index`, `show`, `create`, `store`, `edit`, `update`, `destroy`; auth handlers are `show_login`, `login`, `logout`.
  - Middleware uses the framework's names (`HandleInertiaRequests`, `Authenticate`, `RedirectIfAuthenticated`).
  - URLs follow Laravel resource routes with kebab-case segments. Go's route names are dotted, `halogen.<panel>.<slug>.<verb>` with Laravel's resource verbs, since Go names routes by string where Rust names them by handler.
  - Package commands are `make:halogen-*` and `halogen:*`.
- **JSON:**
  - Schema and props are camelCase, with Filament property names.
  - Record attributes keep their column names, and framework JSON (the paginator) is left as is.
  - Query strings are snake_case: `search`, `sort=-col`, `filter[x]`, `page`, `per_page`.
  - A prop that may be absent or `null` keeps the two apart: the contract allows each where the wire has it; Rust reads it as `Option<Option<T>>` with serde_with's `double_option`, and Go as `schema.Nullable[T]`, whose zero value is absent.
  - Wire IDs (slugs, labels' keys, action and page names) come from declared names by the contract's naming rule, never from a language's type names, and pass `conformance/vectors/names.json` in every language.
- **Frontend:**
  - Inertia page names are the contract's page components (`halogen_schema::PageComponent`'s variants in Rust), and a renderer's page files are PascalCase (`Halogen/Resources/Index` → `pages/Resources/Index.tsx`).
  - Components, layouts, hooks and lib files are kebab-case with named exports; pages and layouts are default exports.
  - Wire types come from the contract: json-schema-to-typescript (`json2ts`) writes `contract/v1`'s definitions into `packages/core/src/contract.gen.ts`, beside core's hand-written types (`AnyComponent`, `isBuiltin`, the realtime names in `realtime.ts`); a renderer keeps only its framework's types. A host's or a plugin's component is typed the same way, from the `resources/js/halogen/<name>.schema.json` that the generators write with it, into `<name>.schema.d.ts`, which the root check keeps current for the demo and Shop.
  - Every text that a renderer shows is a key of core's `lang/en.json` (D17), which core's string lint checks the renderer's sources against.
  - Toasts are flashed together as the `toasts` array, which `Notification::send` adds to, never as a single `toast`.
- **User docs and skills:**
  - This covers `docs/**`, the READMEs, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `.github/CONTRIBUTING.md`, `.github/SUPPORT.md`, `.github/ISSUE_TEMPLATE/**`, `.github/pull_request_template.md`, the skills under `.agents/skills/**` and the bundled skill in `rust/halogen/resources/agents/**`.
  - A change that touches one of these pages rewrites the whole page. Re-read it and write it top to bottom as one coherent text that describes the current state, as if it were written for the first time.
  - Never patch: no appended sections or paragraphs bolted on beside the old text, no "Update:" or dated notes, and no "now", "new", "no longer" or "previously" wording.
  - This holds for every pass over a page: a review's findings, a sync with changed code and a merge conflict are each folded in by writing the page again from a blank file, never by editing lines in place.
  - History lives in git and `CHANGELOG.md`.
- **Demo:**
  - `rust/examples/demo` is the reference app, The Forge: a software magazine and its community (P43). A feature lands where the magazine needs it, never as a model, field, column or resource that exists only to show or test it. Go's Forge, on the same domain and seed, comes with Go parity (P70).
  - The coverage map in `rust/examples/demo/README.md` names each feature's place and why it belongs there. A change that adds, moves or removes a feature updates the map in the same commit, and a feature with no honest place goes in its "Not placed" list.
  - When the magazine needs something Halogen can't do yet, never fake it or work around it in the demo. In the same change, record it with its place in the demo, so the change that lands the feature also uses it there:
    - as a task in the spec of the phase that owns the area;
    - under Backlog in `roadmap/README.md` when no phase owns it;
    - as an upstream ask when laravel-rust or Laravel for Go is what's missing (the roadmap's Upstream sections).
  - Personas are the `Role` enum in the policies, never email addresses: an HTTP case names one, and each language's runner acts as the seeded staff member who first took it. The seed is deterministic and serves every HTTP case and browser scenario, with no SQL file.
- **Repo:**
  - Markdown file names are lowercase kebab-case, except `README`, `CHANGELOG`, `LICENSE*`, `AGENTS`, `CLAUDE`, `SKILL` and GitHub community health files (`CODE_OF_CONDUCT`, `CONTRIBUTING`, `SECURITY`, `SUPPORT`); `.github/ISSUE_TEMPLATE` and `.github/pull_request_template.md` keep GitHub's template names.
  - Branch names are lowercase.
  - Commit subjects are imperative.

## Code style

- Idiomatic, lean Rust at `max_width = 120` (`rust/rustfmt.toml`), and idiomatic Go as Effective Go writes it, formatted by `gofmt` and clean under `go vet` and golangci-lint. Write a comment only for a non-obvious *why*; a Go doc comment on every exported name starts with that name.
- No speculative abstractions. Files are cohesive and read top-down.
- Keep the tree clean (D36):
  - In the same change, delete code, tests, docs and dependencies that are dead, unused, redundant, incorrect or superseded.
  - Before 1.0 a minor release may change the public API (`upgrade.md`), so there are no compatibility aliases, shims, deprecated paths or "kept for now" leftovers.
  - Never leave commented-out code or TODO stubs.
- Tests:
  - What every language's panel must answer the same is an HTTP case in `conformance/http`, run against The Forge (and against each Shop for the smoke cases); what only one language shows is a feature test in that language, in the domain area where the feature lives; pure logic has unit tests.
  - A resource defined in a test is only a fixture of misuse, a hostile configuration, a race or a security opt-out. Don't test the framework itself.
  - Any async feature (write events, broadcasts, queued work) ships with its fake-based assertion in `halogen::testing`, and in `halogentest` once Go has it, in the same change (D35).

## Working on the repo

- Agents work on the branch their task names (`phase/<p>-<lane>`). They never commit to `main`, push, open PRs or publish. The orchestrator lands each phase through a pull request on the public `halogenhq/halogen` repository. It runs the full checks locally first, then merges the PR straight away.
- A change and the demo work that goes with it (code, tests, coverage map) are committed on the same branch and land in the same pull request.
- Never modify `~/Workspaces/laravel-rust`, run servers from it, or use port 8000 or the `laravel` database: the maintainer uses them. Reading or copying from it is fine. Browser suite servers run on a free port from 8001 up.
- An upstream ask is reproduced in a scratch module or clone outside the repository and filed only by the orchestrator, one at a time.
- One logical change per commit.

## Skills

Load the skill for an area from `.agents/skills/` before working in it. Claude Code finds them through the `.claude/skills` symlink.

Halogen's own skills and the vendored framework ones are committed files. A skill that a dependency ships is never copied or fetched from its repository: it comes from the installed package, so it always matches the version the code runs on.

- **How it's installed:** the root `prepare` script, which `npm ci` and `npm install` run, is `skills sync -r -a universal --include <packages> -y`, with the `skills` CLI pinned in the root `package.json`. It links each packaged skill into `.agents/skills/<name>` and records the package and its version in `skills-lock.json`.
- **How it's updated:** bump the package, run `npm install`, and commit `skills-lock.json` with the bump. CI's `npm ci` runs the same sync with a frozen lock and fails when the lock is stale.
- **How one is added:** only a skill its project's own maintainers publish, added to the `--include` list in the same change as its row below. Never edit a linked skill, and never install a community one.

| Skill | Area |
|---|---|
| `writing-laravel-rust-packages` | `rust/halogen` and `rust/halogen-react`: provider, renderer, routes, middleware, Inertia, assets, auth |
| `writing-halogen-go-packages` | `go/`: the module's packages on Laravel for Go: the panel as a `laravel.Package` with an idempotent `Register`, its own stack on `app.Bare`, one Inertia middleware per panel, route names, builders over field pointers resolved at boot, errors joined from `Register`, the renderer as a package of its own, the embedded bundle and catalog, and `halogentest`; written from Laravel for Go's packages guide and the spike's record (S6) |
| `halogen-components` | Fields, columns, filters, actions and resources end to end, and Halogen's vocabulary and setter grammar |
| `halogen-frontend` | `packages/core`, `packages/react`, `packages/conformance`, the contract's generated types, the catalog, the root npm workspace and the panel's bundle with its copies in `rust/halogen-react/dist` and `go/react/dist` |
| `ui-sdk` | Any new or changed primitive, keyboard behaviour or interactive control in `packages/react` or `packages/core` on `@ui-sdk/core` and `@ui-sdk/react`: choosing UI SDK's component, building what it doesn't ship from its behaviours, testing keys, focus and ARIA, and reporting a suspected UI SDK bug. Shipped by `@ui-sdk/core` (linked) |
| `table-state` | TanStack Table v9's state in React: reading it, subscribing, controlled slices and render boundaries, for the list's `DataTable` and its parts. Shipped by `@tanstack/react-table` (linked); `halogen-frontend` says where Halogen's rules override it |
| `cf-cli` | The demo's deploy to Cloudflare in `rust/examples/demo/deploy/cloudflare` (`cloudflare.config.ts`), with the `cf` that its `package.json` pins, run through `npx cf` after `npm ci` there rather than a global install. From cloudflare/skills, pinned to a commit in `skills-lock.json`; `npx skills@1.10.1 update cf-cli` moves it |
| `testing-halogen` | Unit, trybuild, contract, builder parity, HTTP cases, demo feature and browser tests, in Rust and in Go |
| `writing-halogen-docs` | The docs in `docs/`: the editions and the shared section, the outline, page templates, style, compiled samples in `rust/examples/shop/src/docs` and Go Shop, the docs test's checks, and extending Shop for a page |
| `writing-laravel-rust-apps` | Laravel for Rust docs lookup and application patterns (`rust/examples/demo`) |
| `database-and-models`, `validation-and-input`, `auth-and-authorization`, `inertia-frontend`, `queues-and-workflows`, `testing-laravel-rust-apps`, `upgrading-laravel-rust` | Framework topics, vendored from the Laravel for Rust skeleton (MIT) |
