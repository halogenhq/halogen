# Halogen

Halogen is the admin panel framework for Laravel, in every language that Laravel ships: [Laravel Rust](https://laravel.com/rust) (crate `laravel-rust`) and [Laravel Go](https://laravel.com/go) (module `go.laravel.com`), with Laravel PHP next. It is "Filament, but type-safe and a real SPA", one product with one design in every implementation (D62):

- A resource is declared with fluent builders, over a Rust model's typed columns or a Go model's field pointers.
- The builders write one versioned JSON schema, which reaches the client as Inertia props. A renderer draws it.
- `contract/v1` describes everything on the wire, as JSON Schema. Each language's types are tested against it, and the frontend's are generated from it.
- `conformance/` is the neutral data that every backend and renderer must satisfy.
- A renderer is an npm package whose prebuilt bundle each backend embeds, so a host needs no Node. React is the only one (`@halogenhq/react`, the crate `halogen-react`, the Go package `halogenhq.dev/halogen/react`). A Rust panel names it with `.renderer::<React>()` and a Go panel with `.Renderer(react.New())`, and the panel registers it. What isn't tied to a framework lives in `@halogenhq/core` (D57).

Halogen 0.5.0 ships the Rust and Go implementations. The Go module's first tag, `go/v0.5.0`, points to the same commit as `v0.5.0` (P70 T70.44). `roadmap/decisions.md` is the source of truth for every decision (D-number), and `roadmap/README.md` for the phases (P-number).

## Layout

One root per toolchain, beside the neutral files that they all read where they live. A package that must carry a neutral file holds a [copy](#copies).

| Path | Contents |
|---|---|
| `contract` | `v1/`, one JSON Schema 2020-12 file per area, joined by file-relative `$ref`s with no `$id`, and `README.md`, its rules: versions, the query string, wire names |
| `conformance/corpus` | What the builders emit for every built-in in its states, frozen by `v1.sha256`. Every renderer draws it |
| `conformance/contract` | The presence cases: each field that may be absent or `null`, in each state |
| `conformance/vectors` | The cases that every backend's logic answers the same: expressions (`expr-cases.json`) and field states (`field-state-cases.json`), which core runs too, wire names (`names.json`), the names of the abilities that a panel checks (`ability-names.json`), the names and keys that a backend stores in the framework's string columns (`stored-names.json`) and a decimal column's average (`averages.json`) |
| `conformance/parity` | What builder parity allows: `known-missing.json`, the corpus files that a language doesn't build yet with the phase that will, and `accepted.json`, the differences kept on purpose with their reason |
| `conformance/http` | The HTTP cases by area, described by `case.schema.json`: each Forge answers them as a persona of its `Role`. `walks/` visits every page of each resource. `smoke/` and `samples/` are for both Shops: `smoke/` walks each resource, and `samples/` runs the docs' samples that need a database, such as a translatable field |
| `conformance/dev-mcp` | The development server's tools with what each takes and answers (`server.json`), the calls that both Forges answer the same (`cases.json`) and the docs search's rule with its cases (`search.json`) |
| `conformance/previews` | The scenes of the docs' live previews, frozen. Both Shops build each and compare; nothing writes them |
| `conformance/assistant` | The assistant's neutral data: `streams/`, what a run streams and the message that core builds of it; `providers/<wire>/`, what each provider sends and reads on its wire; and `script.json`, The Forge's scripted provider, which `script.schema.json` describes |
| `conformance/browser` | The browser suite: Playwright scenarios and accessibility, against the Forge that `HALOGEN_BACKEND` names |
| `rust` | The Cargo workspace |
| `rust/halogen` | Panel, resources, builders, HTTP layer, console commands, the assistant and its screens (`assistant`, `screens`), the development server (`dev_mcp`, behind the `dev-mcp` feature) and the test kit (`halogen::testing`) |
| `rust/halogen-schema` | The wire's serde types |
| `rust/halogen-macros` | `#[halogen::resource]`, `#[halogen::page]` and the derives |
| `rust/halogen-react` | The React renderer's crate, with its bundle in `dist/` and its generator stubs in `stubs/` |
| `rust/examples/demo` | The Forge, the reference application, with its Redirects plugin, the [coverage map](rust/examples/demo/README.md#coverage-map) of both implementations and the benchmark |
| `rust/examples/shop` | Shop, the guide's application. `docs/*` are crates of their own that hold the samples of the docs, one for each section |
| `go` | The module `halogenhq.dev/halogen`, whose root package is the panel and the resource. Beside it: `form`, `table`, `entries`, `action`, `widgets`, `export`, `imports` and `navigation`, the builders, with `export/xlsx` and `imports/xlsx`, the workbook's writer and reader, which keep its library out of an application that leaves them out; `accounts`, `tenancy`, `richcontent` and `i18n`, what a host configures and reads; `ai`, `api` and `mcp`, what AI clients and scripts reach; `assistant`, the panel's assistant; `activitylog`, `collaboration`, `databasenotifications`, `discussions` and `savedviews`, the stores that keep their rows in the host's database; `console`; and `views`, the root view |
| `go/schema` | The wire's Go types on `encoding/json/v2`, its enums and the generated `schema.Icon` constants |
| `go/react` | The React renderer's Go package, with its bundle in `dist/` and its generator stubs in `stubs/` |
| `go/internal` | What the packages share: the resolution of field pointers (`bind`), each page's props (`pages`), the account flows (`accountflows`), the naming rule (`names`), SQL by dialect (`dialect`), uploads (`files`, `upload`), the embedded catalog (`lang`), the root view's first paint (`layout`), the policy header (`csp`), the bundles (`bundle`, `assets`), the doctor's report (`doctor`), the development server's tools (`devmcp`, behind the `halogen_dev_mcp` build tag) and more, each with a package comment |
| `go/halogentest` | The test kit: the assertions of a list, a form, an action and more. `conformance/` runs the suites that test Halogen itself, such as the HTTP cases, and `parity/` holds builder parity's declarations |
| `go/examples/demo` | The Forge in Go, on the Rust Forge's domain and seed, a module of its own. Its plugin, `plugins/redirects`, is another |
| `go/examples/shop` | Shop in Go, a module of its own, with the Go docs' samples between `//#region` markers |
| `go/tools` | The module that pins golangci-lint and govulncheck |
| `packages/core` | `@halogenhq/core`: the types generated from the contract, the logic that every renderer runs, the registry, the custom elements' contract, the design tokens' CSS and the `en` catalog |
| `packages/react` | `@halogenhq/react`: pages, layouts, components, hooks, and the generators' stubs in `stubs/` |
| `packages/conformance` | `@halogenhq/conformance`: the suites that a renderer passes, over the corpus and the element fixtures |
| `docs` | Pages in `docs/<section>` render for both languages through `scripts/docs-pages.mjs`. `docs/shared` covers renderer contracts. `docs/known-missing.json` tracks language coverage. |
| `roadmap` | The roadmap, the phases' specs, the decisions, the research and the spikes' records |
| `.agents/skills`, `rust/.agents/skills`, `go/.agents/skills` | The [skills](#skills): Halogen's at the root, each framework's in its language's directory |
| `.claude/references` | Clones of the reference repositories, ignored by git |

## Commands

Cargo runs in `rust/`, Go in each module's directory, npm at the root. These reproduce CI's jobs. On the maintainer's machine an agent runs [the checks before a push](#before-a-push) and one test of what it changed, and leaves builds and suites to CI (D72).

| Area | Command |
|---|---|
| Rust's format and lints | `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc --no-deps -p halogen -p halogen-schema -p halogen-macros --features laravel-rust/database-postgres`, `cargo machete`, `cargo deny check` |
| Rust's tests | `cargo test -p halogen --test parity`, `cargo test -p halogen-schema --test contract`, or any crate's. CI runs them with cargo-nextest. The compile-fail cases expect the errors of the toolchain that `rust-toolchain.toml` pins |
| The Rust Forge | `DATABASE_URL=postgres://.. cargo test -p halogen-demo --test posts`, one test crate for each area, and `--test conformance` for the HTTP cases. Another engine takes its feature (`--no-default-features --features mysql` or `sqlite`) |
| Rust Shop and the docs' samples | `cargo test -p halogen-shop` and `cargo test --manifest-path examples/shop/docs/<group>/Cargo.toml` |
| Docs pages | `npm run test:docs` at the repository root checks both renderings against both Shops |
| Go's format and lints | `gofmt -l .`, `go tool -modfile=<path to go/tools/go.mod> golangci-lint run ./...` (`go/.golangci.yml`), the same with `govulncheck ./...`, and `go mod tidy -diff`, in each of the four modules |
| Go's tests | `go test ./...` in `go/`, with no database, and `go test -tags halogen_dev_mcp ./console` for `halogen:mcp`. A local `go.work` over the modules is fine and never committed |
| The Go Forge | `DATABASE_URL='sqlite::memory:' go test ./...` in `go/examples/demo`, then in `plugins/redirects`. A server engine takes its URL. `go test ./tests/conformance` runs the HTTP cases |
| Go Shop and its samples | `DATABASE_URL='sqlite::memory:' go test ./...` in `go/examples/shop` |
| Frontend | `npm ci`, then `npm run check` (the neutrality gate, knip, the props' types and each workspace's format, lints and generated files), `npm run types:check`, `npm test` and `npm run build`, or one workspace's with `--workspace @halogenhq/react` |
| Contract | `npm test --workspace @halogenhq/conformance`, `cargo test -p halogen-schema` and `go test ./schema` validate and round-trip it. `npm run contract:types --workspace @halogenhq/core` writes `contract.gen.ts`, and `go generate ./schema` in `go/` writes `icons.go`. `contract/README.md` has the steps of a change |

### Copies

A published package carries only its own directory, so each backend holds copies of the files that it embeds.

| Source | Copies | Who writes them |
|---|---|---|
| `contract/v1` | `rust/halogen-schema/contract/v1`, `go/schema/contract/v1` | You, in the commit that changes the contract |
| `packages/react/dist/panel` | `rust/halogen-react/dist`, `go/react/dist` | CI |
| `packages/react/stubs` | `rust/halogen-react/stubs`, `go/react/stubs` | CI |
| `packages/core/lang/en.json`, `packages/core/lang/vi.json` | `rust/halogen/resources/lang/en.json`, `rust/halogen/resources/lang/vi.json`, `go/internal/lang/en.json`, `go/internal/lang/vi.json` | CI |
| `lucide-static`'s `icon-nodes.json`, at the root's pinned version | `rust/halogen/resources/icon-nodes.json`, `go/internal/icons/icon-nodes.json` | CI |
| `conformance/dev-mcp/server.json` | `rust/halogen/resources/dev-mcp/server.json`, `go/internal/devmcp/resources/server.json` | You, in the commit that changes it |
| `conformance/assistant/script.json`, The Forge's questions to its scripted assistant | `go/examples/demo/admin/script.json` | You, in the commit that changes it |
| `rust/halogen/src/console/stubs/plugin`, the generators' stubs of a plugin's repository that both implementations write | `go/console/stubs/plugin` | You, in the commit that changes them |
| `packages/core/css/contrast.json`, `packages/core/css/theme-contract.json` | `rust/halogen/resources/`, `go/internal/themecheck/` | You, in the commit that changes them |
| `docs`, each language's pages with the shared ones as Markdown with their samples | `rust/halogen/resources/dev-mcp/docs.json`, `go/internal/devmcp/resources/docs.json` | CI |
| `rust/examples/demo/resources/lang`, The Forge's catalogs: its Vietnamese messages of Halogen's and its own words | `go/examples/demo/resources/lang` | CI |
| The Forge's theme and asset module | `rust/examples/demo/public/build`, which the Go Forge links | CI |

`npm run copies` builds the frontend and the docs and writes CI's copies, `npm run copies:check` compares each with its source, and `npm run copies:restore` puts the committed ones back. Build them to try a change, and restore them before you commit: a pull request contains no build output and none of CI's copies. After a merge that changes their sources, `build.yml` commits them to `main` as Halogen Bot.

### Before a push

Formats, lints and types are cheap here and cost a whole run in CI, so check what you changed first:

| Changed | Run |
|---|---|
| A crate | `cargo fmt --all`, and `cargo clippy -p <crate> --all-targets -- -D warnings` in place of `cargo check`, which costs the same |
| A Go package | `gofmt -l .` and golangci-lint on the package, as `go tool -modfile=<path to go/tools/go.mod> golangci-lint run ./form/...` |
| `packages/`, `conformance/`, `contract/` or a host's frontend code | `npm run check` and `npm run types:check` |
| `.github/` | `zizmor --config .github/zizmor.yml .github` |

### CI

One check, `ci`, is required, and a pull request merges by auto-merge once it passes (D72, D73).

- **A pull request** runs the jobs of the areas that it changes: the frontend, which builds the copies that every backend job uses; Rust's lints and tests, with The Forge on PostgreSQL; Go's lints and tests, with The Forge on SQLite and PostgreSQL; the docs' links and pages.
- **A push to `main`** runs every job, one run at a time: the one in progress goes to its end, and the newest push runs next. Never cancel a run on `main`, since only a finished one tells whether `main` is sound.
- **The `e2e` label** adds the browser suite and the trace, against both Forges on PostgreSQL.
- **The full round** is `ci.yml` with `full.yml`, on one commit: each night on `main`, on a release branch, and by hand with `gh workflow run ci.yml --ref <branch> -f full=true`. It adds the other engines, each framework's latest patch, the browser suite with WebKit, a first install on each language's skeleton, a generated plugin, the crates on their oldest toolchain and as packages, and a report of the web's links.
- **Each week**, `laravel.yml` runs both implementations on the frameworks' `0.x` branches, where red means that the next minor's port can start and holds no release, and `bench.yml` compares each implementation's benchmark with its last passing report.
- **Each day**, `deploy.yml` deploys The Forge.

## Rules

- **Facts come from primary sources, never memory.** Check every version, API and feature in the registries, GitHub, the Go module proxy and the latest official docs.
  - Laravel Rust's docs for the resolved version: `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` in `rust/`. Its source is under `~/.cargo/registry/src/index.crates.io-*/laravel-rust*/`.
  - Laravel Go's: `.agents/skills/writing-laravel-go-apps/scripts/docs-path.sh` in `go/`, beside the module's source.
  - Before designing a feature, read how others do it in `.claude/references/`: Filament 5.x and 6.x, its closed `feat/inertia-pages` experiment, both Laravel frameworks and their skeletons, the Laravel React starter kit, Inertia 3.x, shadcn/ui, TanStack Table, Refine and React-Admin. `git -C <dir> pull --depth 1` refreshes one.
- **Standard over custom.** Solve a problem as the framework or library documents it, with its public APIs, build options and tooling. No hand-rolled build plugin, generated map or script where a standard way exists, even to save bytes. Performance comes from the same mechanisms: code splitting, the framework's cache, indexes, partial reloads.
- **The contract is the wire.** A change to what a backend emits or a renderer reads changes `contract/v1` in the same commit (D31).
- **Expected values come from the contract and its rules,** never from one language's output. A difference kept on purpose is data, with its reason.
- **No framework internals.** In Rust, no `#[doc(hidden)]` or `__`-prefixed item of laravel-rust. In Go, no `go.laravel.com/internal/...`, `//go:linkname` or reflection into unexported fields.
- **Each Halogen minor names one Laravel minor (D75, D83).** Halogen 0.5 requires `laravel-rust = "0.4.0"` by caret and `go.laravel.com v0.4.0`, and `release/0.5` builds on those releases, with no patch to Laravel's `0.x`. `main` builds on `0.x`, at the commit that its lock files hold. A pull request tests the minimum, the full matrix the latest patch and `laravel.yml` the `0.x` branch each week. Halogen 0.6.0 takes Laravel 0.5. When Halogen adopts a Laravel minor, it drops the code that the framework covers.
- **The newest release of everything else (D76),** once it is a week old, with no fallback to an older one.
- **A panel runs Halogen's own middleware stack, never the host's web group:** `routing().routes()` in Rust and `app.Bare` in Go. Two nested Inertia middlewares disagree on the asset version and answer every visit with a 409 (LG1).
- **No UI framework outside a renderer (D57).** The contract, the conformance data, `halogen`, `halogen-schema`, `halogen-macros`, the Go module, `@halogenhq/core` and `@halogenhq/conformance` name none, in code, comments, data or tests. `npm run neutrality:check` greps them. Outside its paths are the renderers' own packages, the examples, the browser suite, the vendored skills, the READMEs of `halogen` and the Go module, and the docs that `halogen:mcp` serves (`rust/halogen/resources/dev-mcp/docs.json`, `go/internal/devmcp/resources/docs.json`), which hold the Rust and Go pages and so name the React renderer. Code with no framework in it moves to core, with no alias left behind.
- **Halogen names no database driver.** The host's feature (`database-postgres`, `database-mysql` or `database-sqlite`) or its `laravel.Options.Drivers` supplies one. In Rust, database code lives in what the macros generate in the host's crate; in Go, Halogen branches on the connection's dialect.

## Conventions

### Design

- One design, in each language's idiom. Take the best of each source, and say in the phase's spec why it differs from Filament, which is a reference for coverage and names and not a spec to copy.
- On the frontend, reach for Inertia 3's primitives first: optimistic visits, cache tags, `optional` props with `<WhenVisible>`, remembered forms, live props and Precognition (D33).

### Names

`.agents/skills/halogen-components/references/vocabulary.md` lists Halogen's terms, the words never used for them, and the setter grammar in full. One concept has one word in both languages, on the wire and in the docs; only the affixes follow the language.

- **Languages.** Say "Laravel Rust" and "Laravel Go". In text for users, one language's Halogen is "Halogen for Laravel Rust", or "in Rust" once the context is set. In text for contributors, it is "the Rust implementation". A data key or a control that picks one is `language`, with the values `rust`, `go` and `php`. Code that names each language reads one list. Never use "edition" for a language's code.
- **Where a name comes from.** Filament 6.x for its concepts (`TextInput`, `max_length`, `hidden_on`), never a name that it deprecated. Laravel Rust's or Laravel Go's for Laravel's (`required_with`, `HandleInertiaRequests`). The language's guidelines for the form around it.
- **Setters.** A setter is named by what it takes, with the same suffix in every builder. None takes a `bool`, and no setter is overloaded.

  | Takes | Rust | Go |
  |---|---|---|
  | A fixed value, or nothing for a flag | `x(value)`, `x()` | `X` |
  | Nothing, to turn off a default | `without_x()` | `WithoutX` |
  | An `Operation` | `x_on` | `XOn` |
  | An expression, evaluated in the browser and on the server | `x_when` | `XWhen` |
  | A closure, run on the server | `x_with` | `XFunc` |
  | A policy's ability | `x_for` | `XFor` |
  | A container's size | `x_from` | `XFrom` |

- **Callbacks** for a moment are `on_x`, `before_x` or `after_x` (`OnX`, `BeforeX`, `AfterX`). Laravel's validation names keep their spelling, with no callback form.
- **Predicates** start with `is`, `has`, `can` or `should`. A getter is named for what it returns, with no `get`.
- **Rust.** A constructor is `new` or a named one (`TextColumn::computed`), and `with_` starts nothing else. Arguments are typed: `TextInput::new(Post::title)`, `hidden_on(Operation::Edit)`, and an action by its type, as in a field's `suffix_action::<Publish>()` (D26). A boxed trait object's name starts with `Box`. A resource's hooks are methods of `ResourceHooks`.
- **Go.** An area is a package, and its constructor `NewX` returns `*X`: `form.NewTextInput(&p.Name)`, over a field of a probe that the panel resolves to its column at boot. `halogen.For[U]()` writes a panel's user type once: what carries it and can't infer it from an argument is a method of the value that `For` returns, `panels.NewResource[models.Product]()` (D77). A builder chains through pointer receivers, with no functional options. An enum's constant carries its type's name and lives in `schema` alone: `schema.OperationEdit`, `schema.StatusSuccess` (D71). An initialism keeps one case. A builder records its problems, and `Register` returns them joined where Rust panics at boot. A callback that does I/O or reads the request takes `ctx context.Context` first and returns an `error`.

### HTTP and JSON

- Handlers are `index`, `show`, `create`, `store`, `edit`, `update`, `destroy`, and for accounts `show_login`, `login`, `logout`. Middleware keeps the framework's names.
- URLs follow Laravel's resource routes, in kebab-case. Go's route names are `halogen.<panel>.<slug>.<verb>`.
- Package commands are `make:halogen-*` and `halogen:*`.
- The schema and the props are camelCase, with Filament's names. A record's attributes keep their columns' names, and the framework's JSON stays as it is. Query strings are snake_case: `search`, `sort=-col`, `filter[x]`, `per_page`.
- A prop that may be absent or `null` keeps the two apart: `Option<Option<T>>` with `double_option` in Rust, `schema.Nullable[T]` in Go.
- A wire ID derives from the declared name by the contract's naming rule, never from a language's type system, and passes `conformance/vectors/names.json`.

### Frontend

- A page's Inertia name is the contract's (`Halogen/Resources/Index`), and its file is PascalCase (`pages/Resources/Index.tsx`) with a default export, as a layout's. Every other file is kebab-case with named exports.
- Wire types are generated from the contract into core. A host's component is typed from the `<name>.schema.json` that the generators write beside it.
- Every text that a renderer shows is a key of core's `lang/en.json` (D17), which oxlint checks: `i18next/no-literal-string` in core and the renderer, and `react/jsx-no-literals` in the renderer.
- Toasts travel together, as the flash's `toasts` array.

### Docs and skills

This covers `docs/**`, the READMEs, GitHub's community files and templates, this file, the skills under `.agents/skills/**` and the one that Halogen ships in `rust/halogen/resources/agents/**`.

- A change that touches one of these pages rewrites the whole page, from a blank file, as one text that describes the current state. That holds for a review's findings, a sync with changed code and a merge conflict too.
- No appended paragraph, no "Update:" and no "now", "new", "no longer" or "previously". History lives in git and `CHANGELOG.md`.

Write as Laravel's docs do: a short, plain sentence that names the method, then the code, then a demo where the method changes what the user sees. Explain every method that an application calls. `writing-halogen-docs` has the voice and the shape of each page.

Write common prose once. Use a block such as `:::rust` for a language's own procedure, inline spans for names and paired includes for samples from every Shop. Check each rendering with `npm run test:docs`.

### The Forge

- It is a software magazine and its community, in both implementations on one domain and one seed (P43, D59). A feature lands where the magazine needs it, never as a model, field or resource that exists to show it.
- One coverage map, in [the Rust Forge's README](rust/examples/demo/README.md#coverage-map), gives each feature's place, the reason and its declaration and tests in each implementation. A change that places, moves or removes a feature updates its row in the same commit. A feature with no honest place goes in its "Not placed" list.
- When the magazine needs something that Halogen can't do, don't fake it. Record it with its place, as a task in the spec of the phase that owns the area, under Backlog in `roadmap/README.md`, or as an upstream ask.
- A persona is a `Role`, which the policies read, never an email address. The seed is deterministic and serves every HTTP case and browser scenario.
- The public demo resets when a visitor runs "Reset the demo" from the user menu and when the day's deploy replaces it, and its login form carries no text.

### Repository

- Markdown files are lowercase kebab-case, apart from `README`, `CHANGELOG`, `LICENSE*`, `AGENTS`, `CLAUDE`, `SKILL` and GitHub's own.
- Branches are lowercase. Commit subjects are imperative.

## Code style

- Idiomatic, lean Rust at `max_width = 120`, and Go as Effective Go writes it. A comment only for a *why* that the code doesn't show. In Go, each exported name has a doc comment that starts with it.
- No speculative abstraction. A file is cohesive and reads from the top down.
- Delete in the same change what it makes dead, redundant or wrong: code, tests, docs and dependencies (D36). Before 1.0 a minor release may change the public API, so there is no alias, shim or deprecated path. No commented-out code and no TODO.

### Tests

- What every language must answer the same is an HTTP case. What one language shows is a feature test in that language, in the area of The Forge where the feature lives. Pure logic has unit tests.
- A resource defined in a test is a fixture of misuse, a hostile configuration, a race or a security opt-out. Don't test the framework.
- An asynchronous feature ships with its assertion over the framework's fakes, in `halogen::testing` and `halogentest` (D35).

## Working on the repository

- Work on the branch that the task names. Never commit to `main`, push, open a pull request or publish: the orchestrator lands each phase through pull requests (D72).
- A change, its place in The Forge and its docs land in one pull request. One logical change per commit.
- Never modify `~/Workspaces/laravel-rust`, run servers from it, or use port 8000 or the `laravel` database: the maintainer uses them. A browser suite's server takes a free port from 8001 up.
- An upstream ask is reproduced in a scratch module outside the repository, and filed by the orchestrator alone, one at a time.

## Skills

Load the skill of an area before working in it. Claude Code and Codex read the root's skills everywhere, and a language's when they work in its directory. `.claude/skills` is a link to `.agents/skills` in each of the three places.

At the root, for Halogen itself:

| Skill | Area |
|---|---|
| `writing-laravel-rust-packages` | `rust/halogen` and `rust/halogen-react`: provider, renderer, routes, middleware, Inertia, assets, accounts |
| `writing-halogen-go-packages` | `go/`: the panel, its stack, accounts, resources, builders, renderer and test kit |
| `halogen-components` | A field, column, filter, entry, widget, action or resource feature from end to end, with the vocabulary and the setter grammar |
| `halogen-frontend` | `packages/*`, the npm workspace, the bundle and its copies |
| `testing-halogen` | Every suite, in both languages, and the browser's |
| `writing-halogen-docs` | `docs/` and the samples in both Shops |
| `ui-sdk` | Any interactive control on `@ui-sdk/core` and `@ui-sdk/react`. Linked from the package |
| `table-state` | TanStack Table's state. Linked from `@tanstack/react-table`; `halogen-frontend` says where Halogen differs |
| `cf-cli` | The deploy in `rust/examples/demo/deploy/cloudflare`, with the `cf` that its `package.json` pins. From cloudflare/skills, at the commit in `skills-lock.json` |

For each framework, the skills of its application skeleton, copied without a change (MIT):

| | Laravel Rust | Laravel Go |
|---|---|---|
| Directory | `rust/.agents/skills` | `go/.agents/skills` |
| Source | `laravel/rust`'s `v0.4.0`, `7ea488936809e5f708c9a137fec987337a674cbc` | `laravel/go`'s `0.x`, `595768d0fcb69bfdf842e04bc1d3ebd6c31f3297` |
| Skills | `writing-laravel-rust-apps`, `testing-laravel-rust-apps`, `upgrading-laravel-rust` | `writing-laravel-go-apps`, `testing-laravel-go-apps`, `upgrading-laravel-go` |
| In both | `database-and-models`, `validation-and-input`, `auth-and-authorization`, `inertia-frontend`, `queues-and-workflows` | The same five, for Go |

- A framework's skills match the version that `rust/Cargo.lock` or `go/go.mod` resolves, not the skeleton's latest commit. Copy the directory again, from the skeleton's commit on that version, in the change that raises it. While `main` builds on Laravel's `0.x`, that is the skeleton's `0.x`.
- A skill that an npm dependency ships is linked by the root's `prepare` script, `skills sync`, which records it in `skills-lock.json`. Bump the package, run `npm install` and commit the lock. Never edit a linked or copied skill, and add only one that its project's own maintainers publish.
