# Halogen

Halogen is the admin panel framework for Laravel, in every language that Laravel ships: [Laravel Rust](https://laravel.com/rust) (crate `laravel-rust`) and [Laravel Go](https://laravel.com/go) (module `go.laravel.com`), with Laravel PHP next (P78). Its aim is "Filament, but type-safe and a real SPA". Every implementation shares one product design (D62, D85).

- Declare a resource with fluent builders. Bind it to a Rust model's typed columns or a Go model's field pointers.
- Both sets of builders produce the same versioned JSON schema. Inertia delivers it as props and a renderer draws the panel.
- `contract/v1` defines everything on the wire in JSON Schema. Test each backend's types against it and generate the frontend types from it.
- Every backend and renderer must pass the cases in `conformance/`. The data is independent of the language and renderer.
- Each backend embeds a renderer's prebuilt npm bundle so the host can serve the panel without Node. React is the only renderer shipped (`@halogenhq/react`, the crate `halogen-react` and the Go package `halogenhq.dev/halogen/react`). Select it with `.renderer::<React>()` in Rust or `.Renderer(react.New())` in Go. The panel registers it. Put framework-independent code in `@halogenhq/core` (D57).

Rust sets the schedule for 1.0. P70 brings Go to parity alongside the 1.0 gate. Each release tags the crates and npm packages with `vX.Y.Z` and the Go module with `go/vX.Y.Z` on the same commit, from 0.5.0 on (D8). Use `roadmap/decisions.md` as the authority for decisions (D-numbers) and `roadmap/README.md` for phases (P-numbers).

## Layout

Each toolchain has its own root. All three read the neutral files in place. A package that needs to ship one of those files carries a [copy](#copies).

| Path | Contents |
|---|---|
| `contract` | `v1/`, one JSON Schema 2020-12 file per area, joined by file-relative `$ref`s with no `$id`, and `README.md`, its rules: versions, the query string, wire names |
| `conformance/corpus` | What the builders emit for every built-in in its states, frozen by `v1.sha256`. Every renderer draws it |
| `conformance/contract` | The presence cases: each field that may be absent or `null`, in each state |
| `conformance/vectors` | The cases that every backend's logic answers the same: expressions (`expr-cases.json`) and field states (`field-state-cases.json`), which core runs too, wire names (`names.json`), the names of the abilities that a panel checks (`ability-names.json`), the names and keys that a backend stores in the framework's string columns (`stored-names.json`), a decimal column's average (`averages.json`) and the periods that a stat's range compares (`stat-ranges.json`). `codes.json` holds the countries, currencies, languages and time zones that a select of codes offers and a write accepts, and `code-cases.json` what such a select boots with, takes and refuses |
| `conformance/parity` | What builder parity allows: `known-missing.json`, the corpus files that a language doesn't build yet with the phase that will, and `accepted.json`, the differences kept on purpose with their reason |
| `conformance/http` | The HTTP cases by area, described by `case.schema.json`: each Forge answers them as a persona of its `Role`. `walks/` visits every page of each resource. `smoke/` and `samples/` are for both Shops: `smoke/` walks each resource, and `samples/` runs the docs' samples that need a database, such as a translatable field |
| `conformance/dev-mcp` | The development server's tools with what each takes and answers (`server.json`), the calls that both Forges answer the same (`cases.json`) and the docs search's rule with its cases (`search.json`) |
| `conformance/previews` | The scenes of the docs' live previews, frozen. Both Shops build each and compare; nothing writes them |
| `conformance/assistant` | The assistant's neutral data: `streams/`, what a run streams and the message that core builds of it; `providers/<wire>/`, what each provider sends and reads on its wire; and `script.json`, The Forge's scripted provider, which `script.schema.json` describes |
| `conformance/browser` | The browser suite: Playwright scenarios and accessibility, against the Forge that `HALOGEN_LANGUAGE` names |
| `rust` | The Cargo workspace |
| `rust/halogen` | Panel, resources, builders, HTTP layer, console commands, the assistant and its screens (`assistant`, `screens`), the development server (`dev_mcp`, behind the `dev-mcp` feature) and the test kit (`halogen::testing`) |
| `rust/halogen-schema` | The wire's serde types |
| `rust/halogen-macros` | `#[halogen::resource]`, `#[halogen::page]` and the derives |
| `rust/halogen-react` | The React renderer's crate, with its bundle in `dist/` and its generator stubs in `stubs/` |
| `rust/examples/demo` | The Forge, the reference application, with its Redirects plugin, the [coverage map](rust/examples/demo/README.md#coverage-map) of both implementations and the benchmark |
| `rust/examples/shop` | Shop, the guide's application. `docs/*` are crates of their own that hold the samples of the docs, one for each section |
| `go` | The module `halogenhq.dev/halogen`, whose root package is the panel and the resource. Beside it: `form`, `table`, `entries`, `action`, `widgets`, `export`, `imports` and `navigation`, the builders, with `export/xlsx` and `imports/xlsx`, the workbook's writer and reader, which keep its library out of an application that leaves them out; `accounts`, `tenancy`, `richcontent` and `i18n`, what a host configures and reads; `ability`, a policy's abilities with their names; `ai`, `api` and `mcp`, what AI clients and scripts reach; `assistant`, the panel's assistant; `activitylog`, `collaboration`, `databasenotifications`, `discussions` and `savedviews`, the stores that keep their rows in the host's database; `console`; and `views`, the root view |
| `go/schema` | The wire's Go types on `encoding/json/v2`, its enums and the generated `schema.Icon` constants |
| `go/react` | The React renderer's Go package, with its bundle in `dist/` and its generator stubs in `stubs/` |
| `go/internal` | What the packages share: the resolution of field pointers (`bind`), each page's props (`pages`), the account flows (`accountflows`), the naming rule (`names`), SQL by dialect (`dialect`), uploads (`files`, `upload`), the embedded catalog (`lang`), the root view's first paint (`layout`), the policy header (`csp`), the bundles (`bundle`, `assets`), the doctor's report (`doctor`), the development server's tools (`devmcp`, behind the `halogen_dev_mcp` build tag) and more, each with a package comment |
| `go/halogentest` | The test kit: the assertions of a list, a form, an action and more. `conformance/` runs the suites that test Halogen itself, such as the HTTP cases, and `parity/` holds builder parity's declarations |
| `go/examples/demo` | The Forge in Go, on the Rust Forge's domain and seed, a module of its own. Its plugin, `plugins/redirects`, is another |
| `go/examples/shop` | Shop in Go, a module of its own, with the Go pages' samples between `//#region` markers |
| `go/testdata` | Programs that the compiler must refuse, which the root package's tests build |
| `go/tools` | The module that pins golangci-lint and govulncheck |
| `packages/core` | `@halogenhq/core`: the types generated from the contract, the logic that every renderer runs, the registry, the custom elements' contract, the design tokens' CSS and the `en` catalog |
| `packages/react` | `@halogenhq/react`: pages, layouts, components, hooks, and the generators' stubs in `stubs/` |
| `packages/conformance` | `@halogenhq/conformance`: the suites that a renderer passes, over the corpus and the element fixtures |
| `docs` | Write each page once in `<section>/<page>.md` and render it for Rust and Go (D89). `meta.json` orders the sections and each section's `meta.json` orders its pages. `shared/` has its own sidebar and names no language. `known-missing.json` lists Rust pages without a Go rendering, except upgrade guides. |
| `.changes` | The [changelog](#changelog): an entry a file in `unreleased/`, a file for each release, and `header.md`. `.changie.yaml` holds the format |
| `roadmap` | The roadmap, the phases' specs, the decisions, the research and the spikes' records |
| `.agents/skills`, `rust/.agents/skills`, `go/.agents/skills` | The [skills](#skills): Halogen's at the root, each framework's in its implementation's directory |
| `.claude/references` | Clones of the reference repositories, ignored by git |

## Commands

Run Cargo in `rust/`, Go in the relevant module and npm at the repository root. The table lists the commands that reproduce CI. On the maintainer's machine, run the [checks before a push](#before-a-push) for your changes and one test that exercises them. Leave builds and suites to CI (D72).

| Area | Command |
|---|---|
| Rust's format and lints | `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc --no-deps -p halogen -p halogen-schema -p halogen-macros --features laravel-rust/database-postgres`, `cargo machete`, `cargo deny check` |
| Rust's tests | `cargo test -p halogen --test parity`, `cargo test -p halogen-schema --test contract`, or any crate's. CI runs them with cargo-nextest. The compile-fail cases expect the errors of the toolchain that `rust-toolchain.toml` pins |
| The Rust Forge | `DATABASE_URL=postgres://.. cargo test -p halogen-demo --test posts`, one test crate for each area, and `--test conformance` for the HTTP cases. Another engine takes its feature (`--no-default-features --features mysql` or `sqlite`) |
| Rust Shop and the docs' samples | `cargo test -p halogen-shop` and `cargo test --manifest-path examples/shop/docs/<section>/Cargo.toml` |
| The docs' pages | `npm run test:docs` at the repository root: each language's rendering against both Shops |
| Go's format and lints | `gofmt -l .`, `go tool -modfile=<path to go/tools/go.mod> golangci-lint run ./...` (`go/.golangci.yml`), the same with `govulncheck ./...`, and `go mod tidy -diff`, in each of the four modules |
| Go's tests | `go test ./...` in `go/`, with no database, and `go test -tags halogen_dev_mcp ./console` for `halogen:mcp`. A local `go.work` over the modules is fine and never committed |
| The Go Forge | `DATABASE_URL='sqlite::memory:' go test ./...` in `go/examples/demo`, then in `plugins/redirects`. A server engine takes its URL. `go test ./tests/conformance` runs the HTTP cases |
| Go Shop and its samples | `DATABASE_URL='sqlite::memory:' go test ./...` in `go/examples/shop` |
| Frontend | `npm ci`, then `npm run check` (the neutrality gate, knip, the props' types and each workspace's format, lints and generated files), `npm run types:check`, `npm test` and `npm run build`, or one workspace's with `--workspace @halogenhq/react` |
| Contract | `npm test --workspace @halogenhq/conformance`, `cargo test -p halogen-schema` and `go test ./schema` validate and round-trip it. `npm run contract:types --workspace @halogenhq/core` writes `contract.gen.ts`, and `go generate ./schema` in `go/` writes `icons.go`. `contract/README.md` has the steps of a change |

### Copies

Published packages contain only their own directories. Each backend therefore keeps a copy of every file it embeds from elsewhere in the repository. `scripts/copies.json` lists each copy's source, its target in each language and its writer, `ci` or `author`. `scripts/copies.mjs`, the workflows and `scripts/docs.mjs` read that list. Add a copy there, in the table and in `.gitattributes`.

| Source | Copies | Who writes them |
|---|---|---|
| `contract/v1` | `rust/halogen-schema/contract/v1`, `go/schema/contract/v1` | You, in the commit that changes the contract |
| `packages/react/dist/panel` | `rust/halogen-react/dist`, `go/react/dist` | CI |
| `packages/react/stubs` | `rust/halogen-react/stubs`, `go/react/stubs` | CI |
| `packages/core/lang/en.json`, `packages/core/lang/vi.json` | `rust/halogen/resources/lang/en.json`, `rust/halogen/resources/lang/vi.json`, `go/internal/lang/en.json`, `go/internal/lang/vi.json` | CI |
| `lucide-static`'s `icon-nodes.json`, at the root's pinned version | `rust/halogen/resources/icon-nodes.json`, `go/internal/icons/icon-nodes.json` | CI |
| `conformance/vectors/codes.json` | `rust/halogen/resources/codes.json`, `go/internal/codes/codes.json` | You, in the commit that changes it |
| `conformance/dev-mcp/server.json` | `rust/halogen/resources/dev-mcp/server.json`, `go/internal/devmcp/resources/server.json` | You, in the commit that changes it |
| `conformance/assistant/script.json`, The Forge's questions to its scripted assistant | `go/examples/demo/admin/script.json` | You, in the commit that changes it |
| `rust/halogen/src/console/stubs/plugin`, the generators' stubs of a plugin's repository that both implementations write | `go/console/stubs/plugin` | You, in the commit that changes them |
| `packages/core/css/contrast.json`, `packages/core/css/theme-contract.json` | `rust/halogen/resources/`, `go/internal/themecheck/` | You, in the commit that changes them |
| `docs`, each language's rendering of its pages with the shared ones as Markdown with their samples (`scripts/docs.mjs`) | `rust/halogen/resources/dev-mcp/docs.json`, `go/internal/devmcp/resources/docs.json` | CI |
| `rust/examples/demo/resources/lang`, The Forge's catalogs: its Vietnamese messages of Halogen's and its own words | `go/examples/demo/resources/lang` | CI |
| The Forge's theme and asset module | `rust/examples/demo/public/build`, which the Go Forge links | CI |

Run `npm run copies` to build the frontend and the docs and write CI's copies for local testing. Use `npm run copies:check` to compare every copied file with its source. After you edit a source whose copies are yours, `node scripts/copies.mjs copy <source>` writes them. Run `npm run copies:restore` before committing to restore the committed files. Keep build output and all CI-managed copies out of pull requests. `build.yml` commits them to `main` as Halogen Bot, [each night and by hand](#ci).

### Before a push

Check formatting, lints and types for the areas you touched. Catching a failure here saves a full CI run.

| Changed | Run |
|---|---|
| A crate | `cargo fmt --all`, and `cargo clippy -p <crate> --all-targets -- -D warnings` in place of `cargo check`, which costs the same |
| A Go package | `gofmt -l .` and golangci-lint on the package, as `go tool -modfile=<path to go/tools/go.mod> golangci-lint run ./form/...` |
| `packages/`, `conformance/`, `contract/` or a host's frontend code | `npm run check` and `npm run types:check` |
| `.changes/` or `.changie.yaml` | `npm run changelog:check` |
| `.github/` | `zizmor --config .github/zizmor.yml .github` |

### Changelog

- Add an entry for each change that a user notices, in the pull request that makes it: `npx changie new --kind Fixed --body '..' --interactive=false`. Commit the file it writes to `.changes/unreleased`. One pull request may add several.
- Pick the kind by its section: `Security`, `Added`, `Changed`, `Removed` or `Fixed`, whose body is one line. `Feature` takes a paragraph and its heading in `--custom Title='..'`. `Upgrade` is the sentence that links the upgrade guide.
- Never edit `CHANGELOG.md`. Changie writes it from `.changes`, and `npm run changelog:check` refuses anything else. Correct a past release in its file there, then run `npx changie merge`.
- A release gathers its entries with `npx changie batch X.Y.Z --allow-no-changes=false && npx changie merge` before `prepare` (`release.yml`). Preview them with `npx changie batch minor --dry-run`.
- On a release line, batch on the line's branch. When its files reach `main`, delete the entries that they release and run `npx changie merge`, which also settles a conflict in `CHANGELOG.md`. `release/0.5` keeps its changelog by hand, so save each patch's section on `main` as `.changes/0.5.N.md` first, with its link reference at the end.

### CI

The only required check is `ci`. Auto-merge lands the pull request when it passes (D72, D73).

- **Pull requests** run the jobs for the affected areas. The frontend job builds the copies used by every backend job. Rust runs lints and tests with The Forge on PostgreSQL. Go runs lints and tests with The Forge on SQLite and PostgreSQL. The docs job checks links and pages.
- **Pushes to `main`** run every job, one run at a time. Never cancel a run on `main`. Let it finish so its result tells us whether `main` is sound. The most recent push runs next.
- **The `e2e` label** adds the browser suite and a trace against both Forges on PostgreSQL.
- **The full round** runs `ci.yml` and `full.yml` on the same commit each night on `main` and on pushes to release branches. Trigger it by hand with `gh workflow run ci.yml --ref <branch> -f full=true`. It adds the other database engines, each framework's latest patch, the browser suite with WebKit, a first install on each language's skeleton, a generated plugin, checks of the crates on their oldest toolchain and as packages, and a report of the links on the web.
- **The copies** land on `main` each night, when `build.yml` commits what changed since its last run. CI, the benchmark and the deploy build their own, so only a clone, a git dependency and `go get @main` read the committed ones, a day behind at most. Before a release, run `gh workflow run build.yml` and wait for its commit, since the release refuses copies older than their sources.
- **Weekly**, `laravel.yml` tests both implementations on the frameworks' `0.x` branches. A failure signals work for the next minor's port and never blocks a release. `bench.yml` reports each Forge's benchmark beside its previous report, and fails only when a request fails.
- **Daily**, `deploy.yml` deploys The Forge.

## Rules

- **Verify facts at the source.** Never rely on memory for a version, API or feature. Check the registries, GitHub, the Go module proxy and the latest official docs.
  - In `rust/`, run `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` to locate the docs for the resolved Laravel Rust version. Read the source under `~/.cargo/registry/src/index.crates.io-*/laravel-rust*/`.
  - In `go/`, run `.agents/skills/writing-laravel-go-apps/scripts/docs-path.sh` to find the resolved Laravel Go docs beside the module source.
  - Before designing a feature, study the implementations in `.claude/references/`. Check Filament 5.x and 6.x, its closed `feat/inertia-pages` experiment, both Laravel frameworks and their skeletons, the Laravel React starter kit, Inertia 3.x, shadcn/ui, TanStack Table, Refine and React-Admin. Refresh a checkout with `git -C <dir> pull --depth 1`.
- **Use the standard tools.** Follow the framework's or library's documentation and use its public APIs, build options and tooling. Never write a custom build plugin, generated map or script where a standard solution exists, even to save bytes. Use code splitting, the framework's cache, indexes and partial reloads for performance.
- **The contract defines the wire.** When you change what a backend emits or a renderer reads, change `contract/v1` in the same commit (D31).
- **Derive expected values from the contract and its rules.** Never take them from one language's output. Record each intentional difference in the data with its reason.
- **Stay out of framework internals.** In Rust, never use a `#[doc(hidden)]` or `__`-prefixed item from laravel-rust. In Go, never use `go.laravel.com/internal/...`, `//go:linkname` or reflection into unexported fields.
- **Each Halogen minor names the Laravel minor it requires (D75, D83).** Support exactly one Laravel minor per Halogen minor and name it in the upgrade guide and compatibility pages. Halogen 0.4 and 0.5 run on Laravel 0.4. Halogen 0.5.0 ships from `release/0.5`, which builds on `laravel-rust = "0.4.0"` by caret and `go.laravel.com v0.4.0`. Halogen 0.6.0 moves to Laravel 0.5.
  - `main` builds on Laravel's `0.x` at the commits in `rust/Cargo.lock` and `go/go.mod`. Use Laravel's release tags for the version you ship. If `main` has moved ahead, pin those tags on the release branch and leave `main` on `0.x`. Pull requests test the minimum, the full matrix tests the latest patch and `laravel.yml` tests `0.x` weekly.
  - Moving to another Laravel minor starts a Halogen minor. Set its development version in the same commit (D81). Keep patches compatible. When Laravel adds a facility, remove Halogen's equivalent in the first minor that requires that Laravel release. Keep the user-facing parts Laravel lacks.
- **Use the newest stable release of everything else (D76)** once it's a week old. Never fall back to an older release.
- **Run the panel on Halogen's own middleware stack.** Use `routing().routes()` in Rust and `app.Bare` in Go. Never use the host's web group. Nested Inertia middlewares disagree on the asset version and return a 409 for every visit (LG1).
- **Keep UI frameworks inside renderers (D57).** Never name one in code, comments, data or tests in the contract, conformance data, `halogen`, `halogen-schema`, `halogen-macros`, the Go module, `@halogenhq/core` or `@halogenhq/conformance`. Oxlint's base config refuses a UI framework's import outside a renderer, and `npm run neutrality:check` checks that core and the conformance package depend on none. Move framework-independent code to core and leave no alias behind.
- **Never name a database driver in Halogen.** The host supplies one through a feature (`database-postgres`, `database-mysql` or `database-sqlite`) or `laravel.Options.Drivers`. In Rust, have the macros generate database code in the host crate. In Go, branch on the connection's dialect.

## Conventions

### Design

- Give every implementation one design and express it in each language's idiom. Use the best ideas from each source. Use Filament as a reference for coverage and names. Never copy it as a spec. Explain differences in the phase spec.
- Start frontend work with Inertia 3's primitives. Use optimistic visits, cache tags, `optional` props with `<WhenVisible>`, remembered forms, live props and Precognition (D33).

### Names

Consult `.agents/skills/halogen-components/references/vocabulary.md` for Halogen's terms, the words to avoid and the full setter grammar. Use one word per concept in both languages, on the wire and in the docs. Only the affixes vary by language.

- **Name sources.** Use Filament 6.x names for its concepts (`TextInput`, `max_length`, `hidden_on`). Never take a name it deprecated. Use the names that Laravel Rust or Laravel Go gives a Laravel concept (`required_with`, `HandleInertiaRequests`). Follow the language's guidelines for the surrounding syntax.
- **Languages (D85).** Say "Laravel Rust" and "Laravel Go". In text for users, one language's Halogen is "Halogen for Laravel Rust", or "in Rust" once the context is set. In text for contributors, it is "the Rust implementation". A data key or a control that picks one is `language`, with the values `rust`, `go` and `php`. Code that names each language reads one list. Never use "edition" for a language's code.
- **Setters.** Name each setter for the argument it takes. Use the same suffix across builders. Never overload a setter or give it a `bool` argument.

  | Takes | Rust | Go |
  |---|---|---|
  | A fixed value, or nothing for a flag | `x(value)`, `x()` | `X` |
  | Nothing, to turn off a default | `without_x()` | `WithoutX` |
  | An `Operation` | `x_on` | `XOn` |
  | An expression, evaluated in the browser and on the server | `x_when` | `XWhen` |
  | A closure, run on the server | `x_with` | `XFunc` |
  | A policy's ability | `x_for` | `XFor` |
  | A container's size | `x_from` | `XFrom` |

- **Callbacks.** Name a callback for when it runs with `on_x`, `before_x` or `after_x` (`OnX`, `BeforeX`, `AfterX`). Keep Laravel's validation names as spelled, without a callback form.
- **Predicates and getters.** Start a predicate with `is`, `has`, `can` or `should`. Name a getter for what it returns and omit `get`.
- **Rust.** Use `new` or a named constructor such as `TextColumn::computed`. Reserve `with_` for constructors. Take typed arguments as in `TextInput::new(Post::title)` and `hidden_on(Operation::Edit)`. Identify an action by type, as in a field's `suffix_action::<Publish>()` (D26). Prefix a boxed trait object's name with `Box`. Implement resource hooks as methods of `ResourceHooks`.
- **Go.** Give each area a package. A constructor `NewX` returns `*X`. Pass a pointer to a probe field, as in `form.NewTextInput(&p.Name)`. The panel resolves it to its column at boot. Specify the panel's user type once with `halogen.For[U]()`. When a function carries that type and can't infer it from an argument, define it as a method on the value `For` returns, as in `panels.NewResource[models.Product]()` (D77). Chain builders through pointer receivers without functional options. Define enum constants only in `schema` and prefix them with the type name, as in `schema.OperationEdit` and `schema.StatusSuccess` (D71). Keep each initialism in one case. Where Rust panics at boot, Go builders record problems and `Register` returns the joined errors. A callback that performs I/O or reads the request takes `ctx context.Context` first and returns an `error`.

### HTTP and JSON

- Name resource handlers `index`, `show`, `create`, `store`, `edit`, `update` and `destroy`. Use `show_login`, `login` and `logout` for accounts. Keep the framework's middleware names.
- Follow Laravel's resource routes and use kebab-case URLs. Name Go routes `halogen.<panel>.<slug>.<verb>`.
- Name package commands `make:halogen-*` and `halogen:*`.
- Use Filament's names in camelCase for the schema and props. Preserve column names on record attributes and leave the framework's JSON intact. Use snake_case in query strings, as in `search`, `sort=-col`, `filter[x]` and `per_page`.
- Distinguish a missing prop from an explicit `null`. Use `Option<Option<T>>` with `double_option` in Rust and `schema.Nullable[T]` in Go.
- Derive wire IDs from declared names using the contract's naming rule. Never derive them from a language's type system. Check them against `conformance/vectors/names.json`.

### Frontend

- Use the contract's Inertia name for a page (`Halogen/Resources/Index`). Give pages and layouts PascalCase filenames (`pages/Resources/Index.tsx`) and default exports. Use kebab-case filenames and named exports everywhere else.
- Generate wire types in core from the contract. Type a host component from the `<name>.schema.json` file the generators put beside it.
- Give every string the renderer displays a key in core's `lang/en.json` (D17). Oxlint enforces `i18next/no-literal-string` in core and the renderer.
- Send toasts together in the flash's `toasts` array.

### Docs and skills

Every pass starts with a blank file. Rewrite the whole page as one account of the current state, including during review, a code change or conflict resolution. Never patch or append. Keep release history in git and the [changelog](#changelog). Use the present tense. Never use "now", "new", "no longer" or "previously".

Apply this rule to `docs/**`, READMEs, GitHub community files and templates, this file, the root skills and the skills shipped in `rust/halogen/resources/agents` and `go/console/agents`.

Write common prose once. Use `:::rust` and `:::go` for separate procedures, inline spans for names and paired includes for samples from both Shops. Check both renderings with `npm run test:docs`.

### The Forge

- The Forge is a software magazine and its community. Both implementations share the domain and seed (P43, D59). Put each feature where the magazine needs it. Never invent a model, field or resource to demonstrate a feature.
- Maintain one [coverage map](rust/examples/demo/README.md#coverage-map) in the Rust Forge's README. Each row gives the feature's place and purpose and points to its declaration and tests in each implementation. Update the row in the same commit that places, moves or removes the feature. Use the "Not placed" list when a feature has no honest place.
- If the magazine needs something Halogen can't do, never fake it. Record the need and where it belongs in the owning phase's spec as a task, under Backlog in `roadmap/README.md` or as an upstream ask.
- Identify each persona by the `Role` its policies read. Never use an email address. Keep the seed deterministic and cover every HTTP case and browser scenario.
- The public demo resets when a visitor chooses "Reset the demo" from the user menu and when the daily deployment replaces it. Keep its login form free of text.

### Repository

- Use lowercase kebab-case for Markdown filenames except `README`, `CHANGELOG`, `LICENSE*`, `AGENTS`, `CLAUDE`, `SKILL` and GitHub's own files.
- Use lowercase branch names and imperative commit subjects.

## Code style

- Write lean, idiomatic Rust with `max_width = 120`. Follow Effective Go. Comment only to explain a reason the code doesn't show. In Go, give every exported name a doc comment that starts with that name.
- Avoid speculative abstractions. Keep each file cohesive and readable from top to bottom.
- In the same change, delete any code, tests, docs and dependencies it makes dead, redundant or wrong (D36). Before 1.0, a minor may change the public API. Leave no alias, shim or deprecated path. Never leave commented-out code or a TODO.

### Tests

- Write an HTTP case for behaviour all languages must share. For behaviour specific to one language, write a feature test in that language where the feature lives in The Forge. Unit test pure logic.
- Define a resource in a test only as a fixture for misuse, a hostile configuration, a race or a security opt-out. Don't test the framework.
- Ship each asynchronous feature with an assertion over the framework's fakes in `halogen::testing` and `halogentest` (D35).

## Working on the repository

- Use the branch the task names. Never commit to `main`, push, open a pull request or publish. The orchestrator lands each phase through pull requests (D72).
- Keep a change, its place in The Forge and its docs in one pull request. Make one logical change per commit.
- Leave `~/Workspaces/laravel-rust` to the maintainer. Never modify it or run servers from it. Never use port 8000 or the `laravel` database. Run the browser suite's server on a free port of 8001 or higher.
- Reproduce each upstream ask in a scratch module outside the repository. Only the orchestrator files asks, one at a time.

## Skills

Load the relevant skill before working in an area. Claude Code and Codex read the root skills throughout the repository and each implementation's skills within its directory. At the root and in `rust/` and `go/`, `.claude/skills` links to `.agents/skills`.

The root skills cover Halogen itself.

| Skill | Area |
|---|---|
| `writing-halogen-rust-packages` | `rust/halogen` and `rust/halogen-react`: provider, renderer, routes, middleware, Inertia, assets, accounts |
| `writing-halogen-go-packages` | `go/`: the panel, its stack, accounts, resources, builders, renderer and test kit |
| `halogen-components` | A field, column, filter, entry, widget, action or resource feature from end to end, with the vocabulary and the setter grammar |
| `halogen-frontend` | `packages/*`, the npm workspace, the bundle and its copies |
| `testing-halogen` | Every suite, in both languages, and the browser's |
| `writing-halogen-docs` | Pages and navigation in `docs/`, language blocks and spans, Shop samples, previews and checks for both renderings |
| `ui-sdk` | Any interactive control on `@ui-sdk/core` and `@ui-sdk/react`. Linked from the package |
| `table-state` | TanStack Table's state. Linked from `@tanstack/react-table`; `halogen-frontend` says where Halogen differs |
| `cf-cli` | The deploy in `rust/examples/demo/deploy/cloudflare`, with the `cf` that its `package.json` pins. From cloudflare/skills, at the commit in `skills-lock.json` |

Each implementation carries an unchanged copy of the skills from its Laravel application skeleton (MIT).

| | Laravel Rust | Laravel Go |
|---|---|---|
| Directory | `rust/.agents/skills` | `go/.agents/skills` |
| Source | `laravel/rust`'s `0.x`, `4b1b44a5a5912b26feeeeb3a190e9ad5b4896537` | `laravel/go`'s `0.x`, `595768d0fcb69bfdf842e04bc1d3ebd6c31f3297` |
| Skills | `writing-laravel-rust-apps`, `testing-laravel-rust-apps`, `upgrading-laravel-rust`, `ai-sdk` | `writing-laravel-go-apps`, `testing-laravel-go-apps`, `upgrading-laravel-go` |
| In both | `database-and-models`, `validation-and-input`, `auth-and-authorization`, `inertia-frontend`, `queues-and-workflows` | The same five, for Go |

- Match framework skills to the version resolved by `rust/Cargo.lock` or `go/go.mod`. When raising that version, copy the whole directory from the matching skeleton commit in the same change. Never take the skeleton's latest commit independently. While `main` builds on Laravel's `0.x`, use the skeleton's `0.x`.
- The root `prepare` script runs `skills sync` to link skills shipped by npm dependencies and record them in `skills-lock.json`. Bump the package, run `npm install` and commit the lock. Never edit a linked or copied skill. Add only skills published by the project's own maintainers.
