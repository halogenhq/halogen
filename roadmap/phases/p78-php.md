# P78: Halogen for Laravel PHP

- **Status:** in progress. PHP came out in 0.7.0 on 2026-12-25: the package, its docs, and The Forge and Shop in PHP. No builder is on the known-missing list. The Permissions plugin has no place in the PHP Forge yet (T78.45). Also left is what T78.1, T78.40 and T78.42 name.
- **Effort:** about 178 lane-days (estimate): PH0 8, PH1 16, PH2 14, PH3 12, PH4 14, PH5 13, PH6 13, PH7 13, PH8 12, PH9 12, PH10 14, PH11 12, PH12 18, PH13 4, PH14 3. P70 estimates 203 for the same scope in Go. PHP saves where Laravel PHP has the facility (Precognition, session blocking, maintenance mode, Passport, Socialite, the AI SDK, MCP, Spatie's packages) and pays for its declarations' checks (T78.3) and its per-request boot (T78.27).
- **Source:** D85, D86 and D62; `roadmap/research/php-2026-12-21.md`; P69's suites; P70's spec, whose notes record each place where a port departs from Rust; the spec of each Rust phase that a wave ports; Laravel PHP's docs (`https://laravel.com/php/docs/<page>/full.md`) and the source in `vendor/` at the versions that `php/composer.json` resolves.
- **Milestone:** Halogen for Laravel PHP
- **Depends on:** P69 (done), and P70's G1 to G12, since PHP ports what Rust and Go both have. P79's T79.3, T79.5, T79.7 and T79.8 (done) make PHP one entry in each list of languages (D86). It waits for neither P21 nor 1.0. PH14 lands with P71.
- **Upstream:** none yet. An ask to `laravel/framework`, `inertiajs/inertia-laravel`, `laravel/ai` or `laravel/mcp` takes an LP number in the roadmap's upstream tables. It follows AGENTS.md's rule: a reproduction in a scratch app, filed by the orchestrator, one at a time (D38).
- **Priority:** the roadmap's first step.
- **Goal:** Halogen for Laravel PHP at the level of Rust and Go. Every v1 phase is in `halogen/halogen`, in PHP's idiom, over Laravel PHP's public API. Every builder-parity case builds in PHP. Every HTTP case passes against The Forge in PHP, and Shop's smoke cases pass against PHP Shop. The docs render every page in PHP that isn't another language's alone. The browser suite passes with `HALOGEN_LANGUAGE=php`. The package is ready for Packagist at the product's version.

**Binding rules.**
- **One design, in PHP's idiom (D62, D7).** A PHP name is the concept's name in PHP's form, by `.agents/skills/halogen-components/references/vocabulary.md` and the setter row below. A PHP spelling that differs from the vocabulary is recorded there, with its reason, in the same change.
- **Rust's order.** PH1 to PH12 port what G1 to G12 ported, in that order, each wave on the last. A frontend-only phase needs no port, since the bundle is the same.
- **Expected values come from the contract and its rules,** never from Rust's or Go's output. A difference kept on purpose is a `php` entry with its `replace` and its `note`.
- **Each wave lands whole,** by P70's rule: its parity cases built, its HTTP cases passing, its pages written with PHP Shop's regions, and the `Halogen\Testing` fake and assertion of each queued or broadcast feature (D35). Each removes its rows from `conformance/parity/known-missing.json` (language `php`), `docs/known-missing.json` and the lists of The Forge and Shop in `php/examples`.
- **The Forge is honest in PHP.** It has the domain, seed and personas of the other two, and each feature sits where the coverage map places it. What PHP can't do yet is left out and listed with P78, never faked.
- **Rust and Go keep PHP green.** Once PH0 lands, a change that alters what PHP has changes PHP in the same change. A change that adds a corpus case, an HTTP case or a page adds its PHP entry, with P78, to the list that the suite reads.
- **Whole pages.** A page, a README, a skill or AGENTS.md that a task changes is rewritten whole by that task.
- **Standard over custom, no internals.** Use Laravel PHP's documented APIs and first-party packages, and Composer's and PHPStan's documented mechanisms. Never use a class or method that `laravel/framework` marks `@internal`, never reach into a framework object's private or protected state through reflection or `Closure::bind`, and never copy a framework class.
- **Shared files** belong to one lane in each wave: the known-missing lists, The Forge's panel provider and the coverage map's PHP column, `php/src/Panel.php` and `.github/workflows/ci.yml`. No lane edits CI's copies under `php/`.

## What PHP reuses and what it builds

**Unchanged.**
- `contract/v1` and every suite in `conformance/`: the corpus, the presence cases, the vectors, the parity lists, the HTTP, development server, preview and assistant cases, and the browser suite.
- `@halogenhq/core`, `@halogenhq/react` and the bundle. A PHP host draws the same `dist/` as a Rust or Go host.
- The catalogs (`en`, `vi`), the icons' drawings, the theme's contrast and contract files, the renderer's generator stubs, the plugin stubs and the docs' JSON for the development server: all copies (below).
- The Forge's domain, seed, personas, theme, asset module and coverage map, and Shop's domain.
- `docs/shared`.

**Built.**
- The package `halogen/halogen`, with the React renderer in it.
- The wire types, the builders, the panel's routes, pages, accounts and console commands, and the test kit, `Halogen\Testing`.
- The three checks of a declaration (below), with a PHPStan extension.
- The Forge and Shop as Laravel 13 applications.
- PHP's blocks, spans and samples in the docs' pages.
- `php.yml`, the release's split, `php/AGENTS.md` and the skill `writing-halogen-php-packages`.

## Layout

D86 puts PHP's package in `php/`, beside `rust/` and `go/`, as Go's module is `go/`. The paths below it are proposed.

| Path | Contents |
|---|---|
| `php/` | `halogen/halogen`: `composer.json`, `src/` by namespace, `resources/` (the copies and the root view), `stubs/` (the generators'), `extension.neon` (the PHPStan extension), `tests/` (under Orchestra Testbench) and `AGENTS.md` (D86) |
| `php/react` | The React renderer, `Halogen\React`, with its `dist/` and `stubs/` as CI's copies, in the package as Go's `react` is in its module |
| `php/examples/demo` | The Forge in PHP, a Laravel 13 application, with its Redirects plugin in `plugins/redirects`. It reads The Forge's shared half from `examples/forge` (D86) |
| `php/examples/shop` | Shop in PHP, with its samples between `//#region` markers, beside `examples/shop` |

- **One package.** Composer has no workspaces and no package inside a package, so the renderers are namespaces of `halogen/halogen`, as they are packages of Go's module, and a host selects one with `->renderer(React::class)`.
- **What ships:** `php/.gitattributes` marks `examples/` and `tests/` `export-ignore`, so the archive that Packagist serves holds the package alone.
- **The applications** require the package through a path repository to `../..`, which symlinks it, as Filament Neo's demo does. They commit `composer.lock`, and so does the package, for its own CI (`roadmap/spike/s7-php.md`).
- **Tools:** Pint, PHPStan and Larastan, as development dependencies of the package and each application.
- **The neutrality boundary (D57)** covers `php/` but `php/react`, `php/README.md` and `php/examples`.
- **The copies** are entries of `scripts/copies.json` (T79.3): `contract/v1`, the catalogs, the icons' drawings, the development server's `server.json` and `docs.json`, the theme's contrast and contract files and the plugin stubs into `php/resources/` and `php/stubs/`, the bundle and stubs into `php/react/`, and The Forge's script into `php/examples/demo`, each written by whoever writes the Rust and Go copies of the same source.
- **The skills:** `writing-halogen-php-packages` at the root, beside the Go one. Laravel PHP's skeleton ships no skills, only `AGENTS.md` and Boost's guidelines. T78.1 reads what `boost:install` writes and records whether `php/` carries Boost's skills as `rust/` and `go/` carry their skeletons'.

## Declarations

Eloquent declares no columns: they live in the database and its migrations. PHP has no reference to a property. So `form()` and `table()` take a `Columns` of the model, and a field names its column by reading it, as `$post->title` or `$post->author->name` (D92, [S7](../spike/s7-php.md)). Halogen checks that name three times.

| Check | When | Against |
|---|---|---|
| **Analysis** | In the host's PHPStan run | The types that Halogen's PHPStan extension gives `$post->title`, from Larastan's model properties, which it reads from the migrations, against each builder's `@param`. A resource names its model through a generic (`@extends \Halogen\Resource<Post>`), a relation's model comes from Larastan's relation generics, and actions, pages and enums are class-strings (`suffixAction(Publish::class)`, D26) |
| **Boot** | In debug mode, on the boot that builds a resource, and in `halogen:cache`, which `php artisan optimize` runs through `optimizes()` and which refuses to cache a panel with problems | What the model declares in PHP: its casts, its relation methods (one called builds a `Relation` and runs no query), accessors, enums, and the abilities of its policy (`visibleFor('viewFee')` against `PostPolicy`) |
| **Schema** | In the host's tests (`Halogen\Testing`'s `assertPanelBoots()`) and in `halogen:doctor` | The migrated database's columns and types, through `Schema::getColumns()` |

- **Problems are collected,** as Go's builders do: the panel throws one exception that lists them all, rather than stopping at the first.
- **The extension ships in `halogen/halogen`,** loaded by `phpstan/extension-installer` from `extra.phpstan.includes`, as Carbon ships its own inside `nesbot/carbon`. PHPStan stays out of Halogen's runtime requirements.
- **A host needs** PHPStan at level 5 or higher and `parseModelCastsMethod: true`, which `halogen:install` writes and `halogen:doctor` checks.
- **Rejected:** strings, with a rule or without (S7 has the comparison), typed or hooked properties on each model (they hide Eloquent's attributes), `#[Column]` attributes (a second schema that drifts from the migrations) and generated column classes (a generated map, which AGENTS.md rules out).
- **The docs say it plainly.** Rust checks a column at compile time, Go at boot, and PHP in analysis, at boot and in tests. `reference/compile-errors` gives the PHP messages of each check verbatim.

## Names

| Takes | Rust | Go | PHP |
|---|---|---|---|
| A fixed value, or nothing for a flag | `x(value)`, `x()` | `X` | `x($value)`, `x()` |
| Nothing, to turn off a default | `without_x()` | `WithoutX` | `withoutX()` |
| An `Operation` | `x_on` | `XOn` | `xOn(Operation::Edit)` |
| An expression | `x_when` | `XWhen` | `xWhen($expression)` |
| A closure, run on the server | `x_with` | `XFunc` | `xUsing(Closure)` |
| Dialog options last | `x_with_options` | `XOptionsFunc` | `xWithOptionsUsing(Closure)` |
| A policy's ability | `x_for` | `XFor` | `xFor('ability')` |
| A container's size | `x_from` | `XFrom` | `xFrom(ContainerSize::Lg)` |

- **`Using`** is Laravel PHP's suffix for a closure: 114 public `*Using(` methods in `laravel/framework` 13.46's `src`, against one `*With(` that takes a callable.
- **`make()`** constructs, as Laravel's `Validator::make` and `laravel/ai`'s agents do. A named constructor keeps Rust's name (`TextColumn::computed`, `relationship`).
- **No overloads.** `label('…')` and `labelUsing(fn …)` are two setters where Filament takes `string|Closure`.
- **No getters on builders.** PHP can't tell `label()` from `label('…')` by arity, and a `getLabel()` breaks "omit `get`". A builder yields its wire type, whose readonly properties carry the values.
- **Namespaces follow Rust's modules:** `Halogen\Form`, `Halogen\Table`, `Halogen\Entries`, `Halogen\Action`, `Halogen\Widgets`, `Halogen\Export`, `Halogen\Imports`, `Halogen\Navigation`, `Halogen\Schema` and `Halogen\Testing`. A reserved word (`list`, `match`, `default`, `empty`, `readonly`) can't name a class, so such a concept takes a longer name, recorded in the vocabulary.
- **Enum cases** are StudlyCase on backed enums in `Halogen\Schema` (`Operation::Edit`), where Go prefixes the type (`schema.OperationEdit`).
- **A resource is a class.** Its hooks are its methods (`beforeSave`, `afterCreate`), as Rust's are `ResourceHooks`' methods, and its policy is the host's Laravel policy.
- **Parameter names are API,** since PHP callers may pass arguments by name.
- **`vocabulary.md`** gains a PHP column in the setter table and a section "Where PHP's shape differs", written by T78.1.

## Wire types

- **`final readonly class`** for each of the contract's `$defs` and backed enums for its enums, written by hand as Rust's serde types and Go's are, each with `jsonSerialize()` and, where a request sends one, a named constructor from decoded JSON. `Halogen\Schema\Icon` is written from `icons.schema.json` by the package's generator, as `go generate` writes `icons.go`, and CI checks it.
- **Absent and `null`:** a field that may be absent or `null` is `T|null|Absent`, with a one-case enum `Absent` that `jsonSerialize()` leaves out.
- **JSON traps,** each caught by a round trip of the corpus:
  - an empty PHP array encodes as `[]` where the contract wants `{}`;
  - `json_encode(1.0)` writes `1` unless `JSON_PRESERVE_ZERO_FRACTION` is set, and `json_decode` gives `1` as an int and `1.0` as a float, so the suites compare numbers as numbers;
  - `json_encode` escapes `/` unless `JSON_UNESCAPED_SLASHES` is set;
  - PHP's 64-bit integers encode whole, so one past 2^53 goes out as text, as the contract says;
  - Carbon's JSON for a date carries microseconds (`2026-12-21T10:00:00.000000Z`), so the fields that the contract gives in RFC 3339 take one formatter in PHP.
- **The validator is `opis/json-schema` 2.6.** It passes 1,261 of Bowtie's 1,362 draft 2020-12 tests. Its misses don't touch the contract's keywords, except three `unevaluatedProperties` cases on instance locations. T78.2 validates every corpus file and presence case under Opis and under Ajv, and fails on any verdict where they disagree.

## The bundle and the panel's stack

- **A route by default.** The panel serves `dist/` from the package at the path that Rust and Go use, hashed and immutable, as Livewire serves its script. A host needs no Node, no publish step and no Vite.
- **Publishing for a web server or a CDN:** `vendor:publish --tag=laravel-assets` copies the bundle to `public/vendor/halogen-react`, the path that the route answers at, and the skeleton's `post-update-cmd` republishes it on each `composer update`. `halogen:doctor` reports a published copy whose hash isn't the package's.
- **The root view** is the package's Blade view. It writes the `modulepreload` links from the bundle's manifest, with the request's nonce, as Rust's and Go's root views do, and the import map on a panel with asset modules (T78.19 for the host's, T78.23 for a plugin's).
- **The nonce** comes from Halogen's CSP middleware, which hands it to `Vite::useCspNonce()`, so a host's own tags on a custom page carry it.
- **Halogen's own stack.** The panel's routes run its own middleware group: Laravel's cookie, session, error-sharing, request-forgery and binding middleware, then Halogen's. They never run the host's `web` group, whose `HandleInertiaRequests` would set another root view and asset version (LG1's 409).
- **Inertia:** Halogen's middleware extends `Inertia\Middleware`, with its root view and a `version()` that hashes the bundle and the host's theme. Its props use inertia-laravel 3's `optional`, `defer`, `merge`, `once`, `scroll` and `live`.
- **Server rendering** stays an opt-in, as in P74, on inertia-laravel's SSR settings, with `halogen:ssr` writing into `bootstrap/ssr`.

## Laravel PHP's own

What Laravel PHP covers, Halogen for Laravel PHP doesn't rebuild (D75's "Laravel's own, and ours for the rest").

| Phase | Laravel PHP |
|---|---|
| P7, P27 (Precognition) | `HandlePrecognitiveRequests` and Laravel's validator |
| P46 (the session lock) | `->block()` on the panel's write routes, on a cache with atomic locks |
| P41 (maintenance) | `php artisan down` with its secret |
| P13, P60 | Notifications, with the database channel |
| P38 | Broadcasting, Reverb in The Forge |
| P39 | Queues and job batches, with `queue:retry-batch`. Laravel PHP has no durable workflows, so an import runs as a batch, and a case that shows a workflow takes a `php` entry |
| P51 | Socialite |
| P54 | Passport where it passes the shared HTTP cases, Halogen's own where it can't |
| P56 | `laravel/ai` |
| P55, P57 | `laravel/mcp` |
| P66 | Spatie's packages: `laravel-health`, `laravel-medialibrary`, `laravel-permission`, `laravel-settings`, `laravel-translatable`, `laravel-backup` and `laravel-tags` |

Libraries outside Laravel, chosen on evidence by the wave that needs them: `league/commonmark` (Laravel's `Str::markdown`), `symfony/html-sanitizer`, `openspout/openspout`, `pragmarx/google2fa` and `web-auth/webauthn-lib`.

## AI and MCP

- **The assistant (P56)** runs on `laravel/ai` 1.x. It streams the AI SDK's UI message stream, the protocol of `conformance/assistant/streams`, through a writer of its own: the package's `usingVercelDataProtocol()` writes another set of chunks. Its provider cases replay through `Http::fake()`, since the SDK sends through Laravel's `Http`. As in Rust on Laravel's SDK, `sends` is read only for whether a request goes out. It is stable from its first release, since D53 lets only Go's provider layer ship experimental.
- **The panel's MCP server (P55)** runs on `laravel/mcp` with `Mcp::web` on the panel's middleware and P54's credentials, not `Mcp::oauthRoutes()`, whose single `mcp:use` scope can't carry Halogen's.
- **The development server (P57)** is `halogen:mcp` on `Mcp::local`, with the tools of `conformance/dev-mcp/server.json`.
- **The skill** ships for Boost in `resources/boost/skills/halogen-development/SKILL.md`, with Boost's guidelines in `resources/boost/guidelines/core.blade.php`. `halogen:install --agents` writes it for a host without Boost.
- **D68's amendment:** D68 chose each language's official SDK because it is stable at 1.0. PHP's, `mcp/sdk` 0.10, calls itself experimental until its first major. `laravel/mcp` is stable, Laravel's own and targets MCP 2026-07-28, as Go's server does.

## Packaging and release

- **Packagist reads `composer.json` at a repository's root** and has no subdirectory option, so `php/` is split to a read-only repository on each tag (D86), as Laravel splits `illuminate/*` and Filament its packages.
- **The split:**
  - `git subtree split`, which GitHub's runners have, splits `php/` at the release's commit in about two minutes. It keeps the folder's history, and a commit splits to the same commit every time.
  - After `craft publish` tags `vX.Y.Z`, the `split` job of `release.yml` pushes the split's commit as `vX.Y.Z` to `halogenhq/halogen-php`, with Halogen Bot's token, and as `main` when the release is from `main`. Craft has no Composer target.
  - A ruleset on the split repository refuses to move or delete a tag.
- **The version** lives in the tag alone. `Composer\InstalledVersions` gives it to `halogen:doctor` at runtime, and `extra.branch-alias` names `main`'s line (`0.N.x-dev`), written by the commit that writes D81's `-dev.0` version.
- **Between tags,** an application or a plugin that needs Halogen at a commit checks out the monorepo there and requires `php/` through a path repository. If the maintainer adds a split of `main` to D86 (Decisions), it requires `dev-main#<commit>` through a VCS repository instead.
- **Packagist lists the package** from 2026-12-23 without a version, which protects the vendor name `halogen` (D93). The site and the docs name PHP from the release that ships it (D85).
- **The release check,** beside Go's `module` job:
  - `composer validate --strict`;
  - `extra.branch-alias` names the release's line;
  - `git archive` of the split, as GitHub makes Packagist's, which holds no tests or examples, with its size in the log (D87);
  - a scratch application outside the checkout that requires the archive at the release's version, runs `halogen:install` and opens the login page.
- **The maintainer's steps:**
  - creating `halogenhq/halogen-php`;
  - installing Halogen Bot on it;
  - its ruleset;
  - submitting it to Packagist and connecting Packagist's GitHub hook.

## Versions

- **D75 for PHP.** Each Halogen minor names one Laravel Rust minor, one Laravel Go minor and one Laravel PHP major with a floor minor, as `laravel/framework` `^13.48`.
- **Laravel PHP breaks only at a major,** so a Laravel PHP major starts a Halogen minor, as a Laravel 0.x minor does, and Laravel 13's later minors start none.
- **Laravel 14** is due by Laravel's cadence around Q1 2027 and requires PHP 8.4. The Halogen minor that moves to it leaves Laravel 13 hosts on the minor before, which keeps its patches by the support policy.
- **PHP 8.4 is the floor.** D76's newest releases need it (Pest 5, PHPUnit 13, `symfony/html-sanitizer` 8.2 and `openspout/openspout` 5.16), Laravel 14 requires it, and Filament Neo's PHP package requires it. D20 amended: the floor is the higher of the framework's and the newest dependencies'. CI tests 8.4 and 8.6.
- **CI's matrix:**
  - pull requests test the floor with `composer update --prefer-lowest`;
  - the full round tests the latest release;
  - `nightly.yml`'s `laravel-next` job tests Laravel PHP's current branch and its next major.
- **Engines:** PostgreSQL, MySQL, MariaDB and SQLite, as D41. SQL Server stays out, as in Rust and Go.

## Docs

- **A page is written once,** in `docs/<section>/<page>.md`, and PHP is a language in it beside Rust and Go (D89, D90): a block `:::php`, a span `:php[…]` and the include of a region of PHP Shop, under the Rust sample's ID (D69).
- **`docs/known-missing.json`** lists what the docs don't render in PHP yet: a page, or one section of a page by its heading's ID, each with the task that writes it. A listed page or section isn't in PHP's rendering, and a link to it keeps its text. Each wave takes off what it writes.
- **The docs' checks** in Node read the list of languages (D86, T79.5), with `php`.
- **PHP's own text** in the shared pages:
  - `getting-started/installation` (`composer require`, `halogen:install`);
  - `reference/error-messages` (the three checks' messages);
  - `getting-started/coming-from-filament`, which maps Filament's PHP API to Halogen's: `make()` in both, `$post->title` against Filament's strings, `xUsing` against Filament's overloads, abilities by name, an Inertia SPA with a prebuilt bundle against Livewire.
- **The site** lists PHP once it ships (D85), in its language switch, install commands and docs. The site's repository is the maintainer's.

## The Forge and Shop in PHP

- **`php/examples/demo`** is a Laravel 13 application on the domain, seed and personas of the other two (P43, D59).
  - The migrations give the schema of the Rust Forge's.
  - The seeders give its rows and keys, so each HTTP case reads the same records.
  - The policies read `Role`, a backed enum cast on the user.
  - The panel lives in `app/Admin`, as `admin/` in the other two.
- **The coverage map** gains a PHP column. Each wave fills its rows.
- **The HTTP cases** run from a Pest dataset over `conformance/http`, validated by Opis as Halogen's test kit validates every page, as Filament Neo's `ConformanceTest.php` runs its cases.
- **Octane.** The full round runs the HTTP cases once more under Octane with FrankenPHP, which boots the application once per worker and catches state that outlives a request.
- **`php/examples/shop`** is Shop with the samples' regions. Its smoke cases are its HTTP cases.
- **The browser suite** gains a `php` backend in `conformance/browser/forge.ts`, which starts The Forge on a free port of 8001 or higher.

## Plugins in PHP

- **D67's one repository** gains `php/`, with the plugin's package, beside `rust/`, `go/` and `ui/`, at the plugin's version.
- **A plugin repository has one PHP package,** so its root `composer.json` points into `php/`: autoload from `php/src`, `config.vendor-dir` under `php/`, and `export-ignore` for `rust/`, `go/` and `ui/`. Packagist reads it with no split, and the plugin's CI needs no token (D67).
- **A plugin on `main`** requires Halogen at a commit, as D81 pins a crate's: by a path repository into a checkout of the monorepo, or by `dev-main#<commit>` if `main` is split too (Packaging and release). `make:halogen-plugin` writes the commit that the host holds.
- **The template (P65)** and the official plugins (P66) gain their PHP halves in PH10 and PH11, each over the Spatie package that the other two port.

## CI

- **CI:** `php-lint` and `php-test` in `ci.yml`, and PHP's legs of the engines, the framework's versions, the browser suite and the plugin in `nightly.yml` (D97).
- **`changes`** filters `php/**`, besides the neutral paths that every language reads.
- **Lint:** Pint with `--test`, PHPStan with Larastan at its highest level over the package and both applications, `composer validate --strict` and `composer audit`.
- **Tests:** the package's suites under Testbench, the parity, contract and vector suites, and The Forge and Shop on SQLite and PostgreSQL, at PHP 8.4, with the copies that CI builds on every run.
- **The full round:**
  - PHP 8.4 and 8.6 on every engine;
  - the latest releases;
  - The Forge under Octane;
  - the browser suite with `HALOGEN_LANGUAGE=php`;
  - a first install on `laravel new`'s skeleton;
  - a generated plugin.
- **The bench** adds PHP under PHP-FPM and Octane to P74's.

## Waves

| Wave | Ports | As | Tasks | Lane-days |
|---|---|---|---|---|
| PH0 | The foundation: the layout, the tools, the wire types' first part, the contract's suites, the declarations' spike and the bundle on one page | P69, S6 | T78.1–T78.4 | 8 |
| PH1 | The panel and the resource: P0–P5, R1–R5, S5 and P22, with P16's tenant in the URL, P50's simple resources and P14 T14.6's login throttle | G1 | T78.5–T78.8 | 16 |
| PH2 | Fields and forms: P6, P7, P27, P28, P29 and P35's server half | G2 | T78.9–T78.12 | 14 |
| PH3 | Actions, columns, filters and relation managers: P8, P24, P25, P9 and P10 | G3 | T78.13–T78.16 | 12 |
| PH4 | Files, rich text, repeaters, infolists, navigation and pages: P30–P34 and P23 | G4 | T78.17–T78.20 | 14 |
| PH5 | Widgets, notifications, account pages, imports, exports, hardening and the plugin API: P11, P13, P14, P17, P36 and P18 T18.1–T18.3 | G5 | T78.21–T78.24 | 13 |
| PH6 | Production: P45, P46, P47, P52, P41, P38 T38.2 and T38.4, and P63's and P42's server halves | G6 | T78.25–T78.28 | 13 |
| PH7 | Lists and records: P48, P49, P26, P40, P37 and P50 | G7 | T78.29–T78.32 | 13 |
| PH8 | Realtime, queued work, global search, the activity log, MFA and extension points: P38's realtime tasks, P39, P12, P53, P15 and P18 T18.4–T18.5 | G8 | T78.33–T78.36 | 12 |
| PH9 | Accounts, discussions, collaborative text, record stores, panels and tenancy, locales: P51, P60, P61, P62, P16 and P35 T35.6–T35.8 | G9 | T78.37–T78.40 | 12 |
| PH10 | The plugin platform, the later waves' server work, The Forge whole and the last pages: P65, P72–P77's server parts, P43 | G10 | T78.41–T78.44 | 14 |
| PH11 | The official plugins and the development server: P66, P57 | G11 | T78.45–T78.47 | 12 |
| PH12 | AI access, the MCP server, the HTTP API and the assistant: P54, P55, P59, P56 | G12 and P56 | T78.48–T78.52 | 18 |
| PH13 | The release: the split's tag, Packagist and the texts | T70.44 | T78.53–T78.54 | 4 |
| PH14 | The Vue and Svelte renderers in PHP, `Halogen\Vue` and `Halogen\Svelte`, with P71 | G13 | T78.55 | 3 |

## Tasks

| Task | Scope | Owns | Status |
|---|---|---|---|
| T78.1 | **The layout, the tools and CI.** See the notes below. | `php/**` (created), `.github/workflows/php.yml` (created) and its callers, `scripts/copies.json`'s PHP entries, AGENTS.md, `php/AGENTS.md` (created), `.agents/skills/writing-halogen-php-packages/**` (created), `vocabulary.md` | in part, see the notes |
| T78.2 | **The contract's suites in PHP.** See the notes below. | `php/src/Schema/**` (PH1's page props), `php/tests/Contract/**`, the vectors' runners, `php` in the lists of languages of `conformance/http/case.schema.json` and `conformance/dev-mcp/cases.schema.json` | done |
| T78.3 | **The declarations' spike.** See the notes below. | `roadmap/spike/s7-php.md` (created), `php/extension.neon`, `php/src/PHPStan/**` | done |
| T78.4 | **The bundle, the root view and the panel's stack.** See the notes below. | `php/src/Http/**`, `php/resources/views/**`, `php/react/src/**` | done |
| T78.5 | **The panel, its pages and the security defaults (G1's scope).** As T70.1, over Laravel PHP's routing, sessions, guards and policies. | `php/src/**` (the panel, the resource, the pages), `php/src/Testing/**` (the page and HTTP case assertions) | done |
| T78.6 | **Core fields, columns, filters and lists, and the first generators.** As T70.2: `halogen:install`, `make:halogen-resource` and `make:halogen-user`. | `php/src/{Form,Table,Console}/**`, `php/stubs/**`, the parity tests | done but for what the notes leave to other tasks |
| T78.7 | **The Forge in PHP: its domain, its seed and its runner.** See the notes below. | `php/examples/demo/**` (created), `conformance/browser/forge.ts` | done but for what the notes leave to other tasks |
| T78.8 | **The first pages and Shop.** PHP in the pages whose features PHP has; `docs/known-missing.json` with every other page and section; PHP Shop with its resources, regions and tests; `php` in `scripts/docs-pages.mjs` and its test. The select's page says that Debian's and Ubuntu's PHP need `tzdata-legacy` for a time zone's former name. | `docs/**`'s PHP text, `php/examples/shop/**` (created), `scripts/docs-pages*.mjs` | done |
| T78.9 | **Fields and choices (P6, P28).** | `php/src/Form/**` (the fields), `src/Schema/**` (their types) | done but for what the notes leave to other tasks |
| T78.10 | **Expressions, field behaviour, validation and Precognition (P7, P27).** See the notes below. | `php/src/Form/**` (state, rules), `conformance/http/{protected-state,precognition}/**` as they run in PHP | done but for what the notes leave to other tasks |
| T78.11 | **Layouts, languages and time zones (P29, P6 T6.7 and T6.10, P35's server half).** See the notes below. | `php/src/Form/**` (the layouts), `src/I18n/**` | done but for what the notes leave to other tasks |
| T78.12 | **PH2's pages and Shop's forms,** as T70.8. | `docs/**`'s PHP text, `php/examples/shop/**` | done but for what the notes leave to other tasks |
| T78.13 | **Actions (P8),** with `make:halogen-action`. | `php/src/Action/**` | done |
| T78.14 | **Columns, filters and list states (P24, P25).** | `php/src/Table/**` | done but for what the notes leave to other tasks |
| T78.15 | **Relation managers and the test kit (P9, P10).** | `php/src/Relation*`, `src/Testing/**` | done but for what the notes leave to other tasks |
| T78.16 | **PH3's pages and Shop's orders,** as T70.12, with Shop's smoke list emptied. | `docs/**`'s PHP text, `php/examples/shop/**` | done but for what the notes leave to other tasks |
| T78.17 | **Uploads and files (P30),** on Laravel's filesystem and temporary signed URLs. See the notes below. | `php/src/Files/**`, `src/Form/FileUpload.php`, `src/Table/ImageColumn.php`, `src/Entries/**` | done but for what the notes leave to other tasks |
| T78.18 | **Rich text, Markdown, repeaters and builders (P31, P32).** | `php/src/RichContent/**`, `src/Form/{RichEditor,MarkdownEditor,Repeater,Builder}*` | done |
| T78.19 | **Infolists, navigation and pages (P33, P23, P34),** with `make:halogen-page` and `make:halogen-component`. | `php/src/{Entries,Navigation}/**`, `src/Page*` | done but for what the notes leave to other tasks |
| T78.20 | **PH4's pages and Shop's content,** as T70.16. | `docs/**`'s PHP text, `php/examples/shop/**` | done but for what the notes leave to other tasks |
| T78.21 | **Widgets and notifications (P11, P13),** on Laravel's notifications and the database channel. | `php/src/{Widgets,Notifications}/**` | done but for what the notes leave to other tasks |
| T78.22 | **Account pages, imports and exports (P14, P17).** See the notes below. | `php/src/{Accounts,Imports,Export,Transfers}/**` | done but for what the notes leave to other tasks |
| T78.23 | **Hardening and the plugin API (P36, P18 T18.1–T18.3).** | `php/src/{Plugin*,BootChecks*}` | done but for what the notes leave to other tasks |
| T78.24 | **PH5's pages.** | `docs/**`'s PHP text, `php/examples/shop/**` | done but for what the notes leave to other tasks |
| T78.25 | **Every engine (P45),** with D41's search and sort on PostgreSQL, MySQL, MariaDB and SQLite. See the notes below. | `php/src/Eloquent/**`, CI's engines for PHP | done |
| T78.26 | **Security and reliability (P46).** See the notes below. | `php/src/Http/Middleware/**`, `src/Security/**` | done |
| T78.27 | **Request efficiency, diagnostics, operability and the per-request boot (P47, P52, P41, P38 T38.2 and T38.4, P63's and P42's server halves).** See the notes below. | `php/src/Console/{Cache,Doctor}*`, `src/Renderer*`, `bench.yml`'s PHP legs | done |
| T78.28 | **PH6's pages.** | `docs/**`'s PHP text | done but for what the notes leave to other tasks |
| T78.29 | **Table layouts and query power (P48, P49).** | `php/src/Table/**`, `src/SavedViews/**` | done but for what the notes leave to other tasks |
| T78.30 | **Custom data and large tables (P26, P40).** | `php/src/Table/**`, `src/Eloquent/Dialect.php`, `src/Http/List*` | done but for what the notes leave to other tasks |
| T78.31 | **Soft deletes and resource structure (P37, P50).** | `php/src/**` (resource structure) | done |
| T78.32 | **PH7's pages.** See the notes below. | `docs/**`'s PHP text, `php/examples/shop/**` | done |
| T78.33 | **Realtime (P38's realtime tasks),** on Laravel's broadcasting, with Reverb in The Forge. See the notes below. | `php/src/Broadcasting/**` | done |
| T78.34 | **Queued work (P39).** See the notes below. | `php/src/{Action,Imports}/**` (queued runs) | done |
| T78.35 | **Global search, the activity log, MFA and extension points (P12, P53, P15, P18 T18.4–T18.5).** | `php/src/{GlobalSearch,ActivityLog,Accounts}/**` | done but for what the notes leave to other tasks |
| T78.36 | **PH8's pages.** See the notes below. | `docs/**`'s PHP text | done |
| T78.37 | **Accounts (P51),** with Socialite. See the notes below. | `php/src/Accounts/**` | done |
| T78.38 | **Discussions and collaborative text (P60, P61).** See the notes below. | `php/src/{Discussions,Collaboration}/**` | done |
| T78.39 | **Record stores, panels and tenancy, locales (P62, P16, P35 T35.6–T35.8).** See the notes below. | `php/src/{Stores,Tenancy,I18n}/**` | done |
| T78.40 | **PH9's pages.** | `docs/**`'s PHP text | done |
| T78.41 | **The plugin platform (P65).** See the notes below. | `php/src/Plugin*`, `stubs/plugin`, the template's `php/` half | done but for what the notes leave to other tasks |
| T78.42 | **The later waves' server work:** what P72 to P77 and the competitor gaps' tasks added on the server, ported as G10 ported W to Z. With them, what the docs of T78.24 found and no other task names: widgets and tables on a custom page, custom filters, a value kept in another table, `stripCharacters()` on tags, the test kit's helpers for exports, imports and a format of one's own, `Form::disabledWhen()`, a hidden top bar, a change of several lists at once, the list of the abilities that a panel checks, and a resource or an action outside the panel's transactions. See the notes below. | `php/src/**` | done |
| T78.43 | **The Forge whole and the browser suite.** Every row of the coverage map placed in PHP, and the browser suite with `HALOGEN_LANGUAGE=php`. | `php/examples/demo/**`, `conformance/browser/forge.ts`, `.github/workflows/browser.yml` | done but for what the notes leave to other tasks |
| T78.44 | **The last pages:** getting started, the tutorial over PHP Shop, the reference, the prologue, custom elements and coming from Filament. See the notes below. | `docs/**`'s PHP text, `php/examples/shop/**` | done |
| T78.45 | **The official plugins (P66).** See the notes below. | each plugin's `php/`, `php/examples/demo` | in progress: the Permissions plugin has no place in the PHP Forge yet |
| T78.46 | **The development server (P57)** on `laravel/mcp`'s `Mcp::local`, with the tools, inputs and outputs of `conformance/dev-mcp/server.json`, and the Boost skill. | `php/src/DevMcp/**`, `php/resources/boost/**` | done |
| T78.47 | **PH11's pages.** | `docs/**`'s PHP text, `php/src/Testing/Fake*`, `php/stubs/package/compatibility.yml.stub`, `php/examples/shop/app/Admin/Plugins` | done, see the notes |
| T78.48 | **AI access (P54).** See the notes below. | `php/src/Ai/**` | done |
| T78.49 | **The MCP server (P55).** See the notes below. | `php/src/Mcp/**`, `php/src/Ai/Tools/**` | done |
| T78.50 | **The HTTP API (P59),** with its OpenAPI document and API-only panels. | `php/src/Api/**` | done |
| T78.51 | **The assistant and its screens (P56).** See the notes below. | `php/src/{Assistant,Screens}/**`, `php/examples/demo/app/Admin/Assistant` | done |
| T78.52 | **PH12's pages.** See the notes below. | `docs/**`'s PHP text | done |
| T78.53 | **The first release with PHP.** See the notes below. | `release.yml` (the split and its tag), the release check | done |
| T78.54 | **The texts,** each rewritten whole in the release's pull request: AGENTS.md's introduction, `php/AGENTS.md`, `php/README.md`, the support policy, the compatibility pages, `getting-started/installation`, `plugins/publish`, `upgrade/index` and the skills. | the listed pages | done |
| T78.55 | **The Vue and Svelte renderers in PHP,** with P71 T71.8 and T71.10, as T70.54: The Forge under each renderer and the browser suite in each. | `php/vue/**`, `php/svelte/**` (created) | done: with P71 |

**T78.1 notes**
- **The package:** `halogen/halogen` requires PHP `^8.4`, `laravel/framework` at the floor minor of the day and `inertiajs/inertia-laravel` `^3.8`. Development requires Orchestra Testbench 11, Pest 5, PHPStan 2 with Larastan 3 and Pint. Every version is the newest that D76 allows when the task starts.
- **The applications** require the package through a `"type": "path"` repository.
- **AGENTS.md** gains PHP's row in each of its tables, and `php/AGENTS.md` holds PHP's commands, names and rules (D86), each rewritten whole.
- **The vocabulary** gains the PHP column and "Where PHP's shape differs", from the Names section above.

- **Done:** the package, its tools, `php.yml` with its callers, `php/AGENTS.md` and the vocabulary. A pull request tests the versions of `composer.lock` on PHP 8.4. The full round tests the oldest versions on 8.4 and the latest on 8.6.
- **Left:** the skill `writing-halogen-php-packages`, and PHP in `nightly.yml`'s `laravel-next`.
- **Boost's skills** are templates for an application, chosen by its packages, and the skeleton ships none. `php/` carries none.

**T78.2 notes**
- **The corpus and the presence cases** validate under Opis and Ajv with the same verdicts. A disagreement fails the suite and names the keyword.
- **The wire types** of PH1's page props round-trip every corpus file and presence case that they cover, byte for byte after a canonical sort, with numbers compared as numbers.
- **The vectors:** the naming rule against `names.json`, the expressions and field states, `ability-names.json`, `stored-names.json` and `averages.json`, each read by a Pest dataset.
- **The data keys:** `php` joins the lists of languages that T79.3 gives the HTTP cases' schema and the development server's cases.

- **Done: the wire types.** Every definition of `contract/v1` has a class, an enum or an interface in `Halogen\Schema`, is a type that PHP has, or is in `Definitions::UNTYPED` with its reason. The suite compares each class's properties with its definition, and round-trips samples written from every schema, the corpus and the presence cases.
- **The paginators have no type of Halogen's.** Laravel's own write the four shapes, which the suite checks, so a page's `records` takes Laravel's paginator contracts.
- **Done: the vectors** of names, labels, ability names, stored names, averages, stat ranges, expressions, field states, icon search, icon sets and validation messages.
- **Plurals** come from Doctrine's English inflector, which Laravel's `Str::plural()` uses too. A host that calls `Pluralizer::useLanguage()` would otherwise change the slugs that Halogen derives.
- **Opis against Ajv:** 54,487 verdicts on the cases and on broken copies of them (a value set to null, removed, retyped, or an unknown property added) had no disagreement. That ran once, in a scratch directory. In CI each validator accepts the same cases in its own suite, so a disagreement on a case fails one of them.
- **Reading JSON** is the tests' alone. The types have no named constructor from JSON until a request needs one.

**T78.3 notes**
- **The spike** builds, in a scratch app with a `Post` model, its migration and its policy: a resource with a text input, a select over a relation, a column and an ability.
- **It proves each check:**
  - an analysis that reports a misspelt column, a column of the wrong type for its builder and a relation of the wrong kind, over Larastan's model properties;
  - the boot check of casts, relations and abilities, with all problems in one exception;
  - `assertPanelBoots()` against the migrated database.
- **It measures** the cost of building the resource on a request under PHP-FPM, against the boot under Octane.
- **It records** in `roadmap/spike/s7-php.md`: what each check catches, what it misses, and what the analysis needs from Larastan's public API. If the analysis can't be built on PHPStan's and Larastan's documented extension points, the docs say that PHP checks at boot and in tests, and the record says why.

**T78.4 notes**
- **The login page** of a scratch app draws from the package's `dist/` with no Node, under a strict CSP, from the route and from a published copy.
- **The panel's routes** take Halogen's own middleware group, and a host's `HandleInertiaRequests` in `web` doesn't touch them: an HTTP case visits the panel with both installed and gets no 409.
- **The renderer** is selected with `->renderer(React::class)`, as `.renderer::<React>()` and `.Renderer(react.New())` select it.

- **Done.** A scratch Laravel 13.49 application drew the login page in Chromium from the route and from a published copy, with routes cached, no Node, no violation of the policy and no console error. The suites cover the rest: `php/tests/Http` on a small bundle of its own, and `php/react/tests` on the renderer's.
- **A host registers a panel** with a provider that extends `Halogen\PanelProvider`, whose `panel()` returns the `Panel`. The provider registers the routes, the middleware group `halogen.{id}` and the published files.
- **`ASSET_URL`'s origin** joins the policy's styles and fonts, since the page loads the bundle from there.
- **The host's `inertia.pages` settings** are off for a panel's request: the host has no file of the panel's pages.
- **The bundle's hash** reads five files on each request and its manifest on each document, about 9 ms for the whole login page on the maintainer's Mac. T78.27 caches it with `halogen:cache`.
- **`Cache-Control`:** Symfony adds a scope, so a revalidated file goes out as `no-cache, public`. The cases in `conformance/http/assets` accept it under `php`.
- **For the tasks that own them:** the host's sources in the policy and its reports (T78.26), the import map (T78.19), and `halogen:doctor`'s check of a published copy that is out of date (T78.27).

**T78.5 notes**
- **Done:** the login, the logout, the panel's access, the dashboard's empty page, a resource's index, create, store, show, edit, update and destroy, and the test kit's `HalogenPage`, `HttpCases` and `assertPanelBoots()`. `php/tests/Http` covers them on SQLite, with two cases of `conformance/http/authentication`. The Forge runs the rest (T78.7).
- **P16's tenant in the URL, as in T70.1:** `->tenant(Publication::class)`, the pages under `/{panel}/{tenant}`, the default tenant that the panel's own path leads to, a 404 for a tenant that the user isn't a member of, the switcher's `tenants`, and each owned resource's reads and writes kept to the tenant. The login stays outside. The logout answers under the tenant too, since the renderer posts to `panel.path`. T78.39 has the rest: the slug attribute, the route prefix, the domain, the menu's items and its opt-outs, avatars and labels, registration, profile, billing, the tenant that a queued job carries, the refusal of a tenant's slug that a panel route holds, and the test kit's isolation assertion.
- **A resource names a relation,** not a column: Eloquent scopes by it (`whereBelongsTo`, `whereAttachedTo`, `whereHas`) and associates with it.
- **Ownership fails closed.** The boot check runs with `app.debug` alone. Without it, a resource that declares nothing throws in a panel with tenants, an owned one outside a tenant reaches nothing, and a relationship field reaches no record of a model that the panel has no resource of.
- **A write checks its record last,** after the hooks and the observers, and a record that left the tenant rolls back with a 403.
- **P50's simple resources:** `isSimple()` leaves out the create, View and edit pages, and the list's `recordModal` starts the modal. The rest is in the notes of T78.31.
- **`accessFor()` names an ability of Laravel's gate** and has no default. A panel without one fails at boot, and an ability that no one defined lets nobody in.
- **A policy answers for each page and each write.** Laravel's gate denies what a policy leaves out. `view` falls back to `update` where the policy has no `view`. An ability that takes the record is asked for each row, and a row without it leaves the value out.
- **A write runs in a transaction** on the locked row, which it reads again through `query()` and the policy. It takes only the fields that the user sees.
- **`query()` keeps its conditions in parentheses,** so a host's `orWhere()` can't reach past a condition that Halogen adds.
- **A record's version** is the column that the resource's `version()` names, which each save counts up. Without one it is a keyed hash of the form's columns and `updated_at`, since Laravel stores its timestamps to the second.
- **What a model hides** reaches no page and no event.
- **For the tasks that own them:** the runner's `stream` step, which fails a case until its phase.

**T78.6 notes, the fields and the generators**
- **Done:** the parity suite, the setters that its files need, and the three generators.
- **Parity.** `php/tests/ParityTest.php` builds the corpus files that `php/tests/Parity/Declarations.php` declares: `text-input`, `textarea`, `toggle`, `checkbox`, `date-time-picker`, `hidden`, `field-state`, `icon-column` and `icon-column-labels` for this task. A file is built or listed in `known-missing.json`, never both.
- **A write enforces each state.** A field that is hidden, disabled or read-only is neither validated nor written, whatever the request carries, and a `default()` of its own stays on the page: the column's default holds. Rust and Go do the same, as the contract's `disabled` says, and no HTTP case covers it. `RecordForm` evaluates the conditions with `FieldStates`, over the stored values for what an update leaves out.
- **`nullable()`** is a setter of a text field, since a cast doesn't tell. A blank writes null with it and an empty text without it. The boot check over the tables reports a field that a user can leave blank and whose column takes no null.
- **`password()`** reaches no page and no conflict, and a blank one keeps the stored value. The boot check refuses it on a column that the model neither hashes nor encrypts.
- **Dates.** The browser sends UTC and Eloquent stores the digits of `app.timezone`, so the picker converts. A `date` cast goes over the wire as its day, in a list too. An uncast date column is a problem of the boot check.
- **A decimal cast** stays a text input with `inputMode`, as in Go.
- **The boot check** asks for every method of a policy, even with a `before()`: Laravel's gate denies a missing method without calling it.
- **`make:halogen-resource`** reads the migrated table. It writes `searchable()` on a text column, and a filter for a relationship, an enum and a boolean that is never null. It leaves out what it can't edit safely and says why: an uncast date or boolean, JSON, an encrypted or a hidden column, a polymorphic relation's. It writes a policy where the model has none, which denies everything.
- **`make:halogen-user`** asks for the password without showing it. `--password` works for scripts and warns that the shell keeps it. A user whom no panel lets in isn't created without `--force`.
- **`halogen:install`** takes the renderer's class, since nothing under `php/src` or `php/stubs` names a UI framework. Its gate opens the panel to every user in local development and in tests, and to nobody elsewhere.
- **Checked** in a scratch Laravel 13.49 application on SQLite. No other engine ran the generators.
- **`unique()` keeps to the tenant,** through `TenantOwnership::scope()`, for a record owned through a parent or a join table too. Rust and Go refuse it at boot for a parent. It counts the records in the trash, as Laravel's rule does, since a unique index does too. A unique index over the whole table still refuses another tenant's value, as a failed query: make it one with the tenant's key.
- **Left for the host:** the resources that `make:halogen-resource` adds to the panel, which the host lists by hand.

**T78.6 notes, the lists**
- **Done:** a list's search, sort and pages, `TernaryFilter`, `SelectFilter` over options, an enum or a relationship, `defaultSort()`, the bulk delete, and the options of a select and of a filter. `php/tests/Http/{ListTest,BulkDeleteTest,TenantListTest}.php` cover them, the last between two tenants.
- **A named constructor says what a filter keeps:** `TernaryFilter::make($post->featured)` for a boolean, `TernaryFilter::nullable($post->published_at)` for a column with or without a value, `SelectFilter::make()`, `SelectFilter::enum()` and `SelectFilter::relationship()`. Analysis checks each one's column. Rust and Go read the column's type instead, which a cast alone doesn't tell in PHP.
- **`HasLabel`** gives an enum's case a label of its own. Without it, `InReview` is "In review". T78.9's selects read it too.
- **What a user doesn't see can't be searched, sorted or filtered by.** That holds for a column that the policy decides on each record as well, whose matches would tell the values that the rows leave out, and for what the model hides.
- **The `query` prop holds what the list applied.** An unknown name, a value that a filter doesn't offer and text for a numeric key are left out of it. A bulk delete of every match reads the same query, so a filter that the server ignores widens it, as in Rust and Go. No HTTP case covers that.
- **A relationship offers what the user lists in the related model's resource.** Without that resource the boot check fails, as Go's does. Without its `viewAny`, the options answer 403 and no key passes validation, except the one that the record holds.
- **`Dialect` writes D41's SQL** from the connection's driver. PostgreSQL needs the `unaccent` extension, which `halogen:install` or the host's migration creates. T78.25 has what a sort costs.
- **The bulk delete** asks the policy, then runs `RecordWriter::delete()` for each record, in a transaction of its own on the locked row. One that the policy refuses, that another record holds or that left the user's reach stays, and the toast groups them by reason.
- **Run by hand on PostgreSQL and MariaDB,** with `DB_CONNECTION` before `vendor/bin/pest tests/Http`. T78.25 runs every engine.

**T78.7 notes**
- **The domain, the seed and the personas** of the Rust Forge, by `Role`. The seed gives the same keys, so each HTTP case's records are the same.
- **The runner** reads `conformance/http` with its known-missing list for PHP, in which every case starts with P78.
- **Reverb, queues and mail** use Laravel's fakes in the tests, as `Halogen\Testing` wraps them.
- **Done:** the application, its policies and its seed, the panel with nine resources on T78.5's and T78.6's builders, and the runner. `tests/known-missing.json` names the task of each case that doesn't pass.
- **A meetup's stream key is encrypted,** since the boot check refuses a `password()` that the database would hold as typed.
- **Left out of the schema until the task that reads them:** the portal's language (T78.39) and the search indexes (T78.25). A task adds its columns with its seed, and keeps the keys.
- **`viewPanel` refuses a member whose address isn't verified,** whom the panel sends to the page that asks for it. Admins and editors set up an authenticator app before they work.
- **`Relation::enforceMorphMap()`** gives the polymorphic types the names that the wire has, `post` and `meetup`.
- **What the cases changed in the engine:** a write answers `302`, which Inertia's middleware makes `303` for a visit. A resource names its version's column. The navigation leaves the dashboard out, since the renderer leads with it. A logged-in user has the user menu, and so the logout. A file beside the messages that isn't a module is a `404`. A record carries `$title` only where it lacks its title's column, as the contract says.

**T78.9 notes**
- **Done:** `Radio`, `CheckboxList`, `ToggleButtons`, `TagsInput`, `KeyValue`, `Slider`, `CodeEditor`, `ColorPicker`, `IconPicker`, `OneTimeCodeInput`, `PhoneInput`, `TimePicker`, `DateRangePicker`, a `Select` of fixed options, of an enum or of a standard's codes, and what P28 adds to the text, date and time fields. `make:halogen-resource` writes a select for an enum and a time picker for a `time` column.
- **Done, from the database:** a relationship's `searchable()`, `preload()`, `queryUsing()`, labels, descriptions and images; many-to-many selects and checkbox lists with `pivotData()`; `optionsUsing()` from other fields; `searchResultsUsing()`; the forms that create and edit an option; the table, tree and morph selects; and the icon picker's search and drawings.
- **Parity.** 25 files leave PHP's known-missing list. `codes` and `phone-input` stay for their list columns and infolists. The suite compares their other cases alone.
- **A source of options is a named constructor,** such as `Select::enum()`, `Select::country()` and `Radio::boolean()`, so that analysis checks the column's type.
- **`multiple()`, `Slider::range()` and `KeyValue`'s `reorderable()`** state the shape, since an `array` cast doesn't tell a list from a map.
- **`nullable()`** states that a choice, a slider, an icon or JSON may be null. Without it the server asks for a value, as Go does for a column without null.
- **A list keeps each value as its option declares it,** so the numbers of a JSON list stay numbers.
- **Values are cleaned before conditions, rules and `unique`:** a phone number becomes E.164, a time `08:30:00`, and tags and colors lose the space around them.
- **A range's end is compared on each write,** with the stored value for the end that a request leaves out.
- **`CodeEditor`** reads the JSON that the database holds, since PHP's arrays turn `{}` into `[]`.
- **Phone numbers** read through `giggsey/libphonenumber-for-php-lite`, which Composer suggests. The boot check asks for it.
- **Every read of an option** goes through the related resource's `scopedQuery()` after its `viewAny`, and a write asks the same of each key that it adds. A `queryUsing()` narrows both. The scope's conditions come after the host's, so its `orWhere()` can't reach another tenant.
- **A record that left the user's reach** stays chosen while the form sends its key back, without its label. A many-to-many save unlinks a key that it leaves out, one that the user can't list too, as Rust and Go do. The page therefore sends every linked key.
- **A record's version** covers its links, so two saves of the links alone conflict.
- **An option form** is the related resource's own form: its policy, fields, rules, hooks and events. A shorter `createOptionFormUsing()` drops any field that the resource's form hides from the user or locks. The boot check refuses one with a field that the resource lacks, or without one that it requires.
- **A morph select** takes the types that it declares. Changing the type or the key checks the pair again.
- **A tree** offers 1000 records. With `ignoreRecord()`, a write refuses a record that stands under the one it edits, past what the user reaches.
- **A related model needs a resource in the panel.** The boot check asks for it, for each type of a morph select too.
- **The icon picker's drawings** come from `php/resources/icon-nodes.json`, which CI writes through `scripts/copies.json`. Without the file the picker finds names and draws none, and its test skips.

**T78.8 notes**
- **Done:** 46 pages in PHP: the installation, the panel, the resource with its labels, hooks, list and Create and Edit pages, the users' five, the forms' introduction, fields and rules, the table with its columns, search and filters, and the images and files. The last two sets came before the rest of their sections, for T78.16 and T78.20.
- **Sections that wait** are in `docs/known-missing.json`, each with its task.
- **Upgrade guides** have no PHP and no entry until PHP has a release.
- **A sample's scene.** `SamplesTest` compares each field's and column's sample with the frozen scene of its ID. It found two faults in the package: `lineClamp()` didn't let the text wrap, and a field that a policy locks said `disabled` where the contract has `readOnly`.
- **The site** reads its own list of languages, so PHP shows there once that repository names it (D85).

**T78.12, T78.16 and T78.20 notes**
- **Done:** the rest of the forms, the lists of items and the editors; the tables' columns and sorting; the five pages of actions; relation managers, the View page and the policies of actions; the infolists; navigation and custom pages; the test kit's pages; how a panel works; and the quickstart.
- **Shop's orders** have tabs, filters, an infolist, their items as a relation manager, and **Mark as shipped** on a row and on a selection. No case of `smoke/` is on its list of known gaps.
- **Every sample runs.** `SamplesTest` and `ActionSamplesTest` compare those with a scene. The tests of each section boot the classes and run what the page says of them. `tests/Samples` holds the tests that the docs show.
- **Faults that the samples found in the package,** each fixed with a test: an optimistic update that reads the record skipped the check of its version; an action's `name()` took any text; a list's bullets, an entry's icons per item and an amount's currency beside `numeric()`; a list field whose limits contradict each other; and the test kit's live fields and pages with a form.
- **Sections that wait** are in `docs/known-missing.json` with the task whose docs bring them.
- **For the tasks that own them:** a repeated link between two records, and an owner with one related record, which a relation manager doesn't take.

**T78.24 notes**
- **Done:** widgets, stats, charts and dashboards; the summary above a list; notifications; registration, password reset and the profile; the confirmed password; exports and imports; custom components; and the test kit's sections on each.
- **The quickstart** ran in a fresh Laravel application. The page names what that application lacks: Pest, `opis/json-schema` for the test kit, and Node for `composer run dev`.
- **Shop** has a dashboard as its home page, with its three widgets in `app/Admin`.
- **Small faults fixed in the package,** each with a test: `withoutTrim()` on tags; a date format, a time zone, a top bar and a page's option form that the boot check let through; `ColorColumn::searchable()`; a typed `formatUsing()` on an export column; and the read-only address of a password reset.
- **Moved to T78.28,** since T78.23 builds the plugin API and no setter of PHP's changes the look yet: `customization/index`, `customization/design-tokens`, `customization/themes`, `panels/appearance` and `plugins/index`.

**T78.44 notes**
- **The tutorial** ran word by word in an empty Laravel application, with its tests, `halogen:doctor` and the pages in Chromium. Its samples are Shop's own files.
- **`coming-from-filament` and `filament-map`** name what Filament 5.12 has. The two panels ran in one application, at `/admin` and `/office`: routes, assets, logins, Livewire beside Inertia, saves in each and `optimize`.
- **OpenSpout:** `suggest` names `^5.16.1`, the first release without GHSA-84qc-g7hh-cwgg, and Filament 5 needs 4.x. Halogen installs beside either. The boot check refuses an `Xlsx` export over an older one, an import refuses its workbooks and takes CSV, and the doctor says why. No setting turns this off.
- **Pages with one file per language:** `getting-started/beside-laravel-php` and `reference/error-messages`, whose PHP text shares little with the others. The reference pages have no generator in any language.

**T78.32, T78.36 and T78.44 notes**
- **Done:** soft deletes, undo, lenses, nested resources, record pages, record navigation, the redirect after a create, a create page left out, a link that fills in a form, two lists of one model, `createRecord()` and `onInputs()`, queued actions, a stopped import's **Try again**, realtime, live messages, and the test kit's sections on each.
- **`resources/soft-deletes`** has a customer of its own in `docs/app/Models`, since Shop's customers have no trash and `conformance/http/smoke` deletes one for good.
- **Faults that the samples found in the package,** each fixed with a test: a nested resource stopped the boot of a panel without tenants, and an action that is `undoable()` on the queue passed the boot check and offered nothing.
- **A write of the host's own:** `saveRecord()` and `deleteRecord()` on a resource or a relation manager, and `createUsing()`, `saveUsing()` and `deleteUsing()` on one button. `RecordWriter` keeps the policy, the lock, the version, the hooks, the event and the tenant check around each. A delete that keeps the row counts a version and is checked for its tenant.
- **The log of such a write** holds what the database does after it, since the host may write past the model. A delete that keeps the row is logged as an update with its changes, and in bulk by the action's name with its changes. `RecordDeleted` still tells of it, as in Rust and Go, and its toast offers a restore only where the trash holds the record.
- **`saveUsing()` runs where Edit opens a modal.** The boot check refuses it where Edit opens a page, whose form saves through the resource. It also refuses Delete buttons of one resource with different `deleteUsing()`, since they share one URL.
- **`ResourceRelationManager`** lists a nested resource on its parent's pages, with uploads, option forms and Replicate, whose routes the nested resource serves. The trash, the board, the calendar, the order and the cells that write stay on the nested list.
- **After a save:** `resourceCreatePageRedirect()` and `resourceEditPageRedirect()` on the panel, `editPageRedirect()`, `createdNotification()` and `savedNotification()` on a resource. A section's own save stays on the Edit page.
- **A belongs-to names a record in the trash** in a list, its search, its sort, its groups with their summaries, a query builder's rule, the global search and an entry, still in the related resource's query and tenant. A relationship declared with `withoutTrashed()` keeps its own word.
- **Also:** a record page's `heading()` and `url()`, a list's `pollingToggle()`, the `FilesNotDeleted` event, and `undoUrl()`, `toastActionUrl()` and `assertNoToastAction()` in the test kit.

**T78.32 notes**
- **Pages:** all of `docs/tables`, with the single sections on columns that the pages of resources, panels, testing and production left out. `docs/tables/custom-data.md` covers a page's table over a source. A resource over a store is T78.39's.
- **Shop** runs every sample. `SamplesTest` compares each with its frozen scene, `ListLayoutsTest` serves the whole resources, and `docs/database/samples` holds the migrations of a trigram index, a full-text index and a stored vector, for PostgreSQL alone.
- **PHP's own rules, which the pages state:** a full-text search on SQLite works like the default mode, and on PostgreSQL its columns may hold no `null` without `searchVector()`; `searchEngine()` takes a function that returns keys, as Scout does; and a column that loads a page of values also loads in a relation manager and a table widget.
- **Faults that the samples found in the package:** a reorderable board that `only()` narrows passed the boot check; a grid of cards and of filters with one count took it at every width; an icon column refused a collection of enum cases in PHPStan; and a column with a search box of its own alone was named in the list's placeholder.

**T78.36 notes**
- **Pages:** global search, the command palette, the activity log, multi-factor authentication with passkeys, render hooks, routes, the code that runs at boot and a panel's stylesheet, with the test kit's sections on each. Shop runs every sample, and `web-auth/webauthn-lib` is in its `require-dev` for the passkeys.
- **`halogen:install --activity-log`** writes the log in the provider and publishes its migration, which an existing panel publishes with the tag `halogen-activity-log-migrations`.
- **`make:halogen-component --element --hook`** writes a render hook's element and the schema of its props. The props are an array on the panel, so it writes no class. `assertRenderHookProps()` holds computed ones to that schema.
- **`createRecord()` in the log:** the record that it saved is logged as created, and one that it found isn't logged.
- **Faults that the samples found in the package,** each fixed with a test: `ActivityLogEntry::changed()` always answered `false`, and the log's migration couldn't be published.
- **In The Forge:** the API tokens in Staff → Security, a password that saves on its own, the warning of a guessed password at either login, the demo's reset and the tree of a section's parents.
- **A change that an action reports:** `$this->changed(ActionChange::make(..))` in an `Action` or a `BulkAction`.

**T78.23 notes**
- **A plugin** implements `Halogen\Plugin`: `id()`, `schema()` and `register(Panel $panel)`. `plugins()` registers each as it is called, so its links follow those that the panel added before it. Its migrations, config, catalogs, commands and listeners come from its service provider, which Laravel discovers.
- **Its classes take it in their constructors,** and return its settings from `cluster()` or `navigationGroup()`. That is PHP's `Placement`. Each panel binds its own plugins and forgets another panel's.
- **Refused in every environment, as the panel is built:** an ID that isn't in kebab case or is there twice, another version of the schema or of the theme contract, a setting of one value that two owners set, two packages under one namespace, and a setting of who enters the panel or where it is, which only the application makes. The files, the components and the names of colors are checked while `APP_DEBUG` is on and by `assertPanelBoots()`.
- **`AssetModule::embedded()`** serves the types that a page loads from one directory of a package at `/vendor/{namespace}/{file}`, outside the session. Its URL carries a hash of its content, and the import map gives its chunks theirs. A page loads the modules whose components it shows.
- **The look:** the logos, icons, manifest, colors, fonts, density, modes, the environment's badge, icon sets, themes and a compiled stylesheet. PHP derives the same shades as Rust and Go, which `PaletteTest` holds. A color, an address, a height and a font's name are checked before the page's CSS or HTML takes them.
- **A resource's `maxContentWidth()`** came with the docs, which found it missing.
- **In The Forge:** the brand, the house style as `themes/forge`, the writers' blue, and the Redirects plugin in `plugins/redirects` with its list, Check a link, Search Console, the banner of a post's old links, the notice of the broken ones and their download. The application gives its list the column of posts.
- **The small gaps of T78.24:** `requiresPasswordConfirmation()` on a form's action, the confirmation of a user without a password by a recent login, a stable name for each column that `Format::write` gets, and `formatUsing()` for each item of a list.
- **A theme** and `stylesheet()` load only the application's own files, whatever origins the panel's policy allows.

**T78.28 notes**
- **Done:** `customization/index`, `customization/design-tokens`, `customization/themes`, `panels/appearance`, `plugins/index` and the plugin's cluster in `panels/navigation`.
- **Done after the engines and the audit:** `tables/searching`'s accents, `reference/databases`, `production/security`, `reference/events`, the uploads that wait on `forms/file-upload` and the disk of its own on `infolists/file-entry`. What they wait for is in `docs/known-missing.json`.
- **Shop** has the Stock alerts and Low stock plugins, a theme and a renderer in `docs`, and `AppearanceTest` runs them.
- **Done with T78.27:** `forms/drafts-and-autosave`, `production/deployment`, `production/health-checks`, `production/performance`, `production/queues-and-files`, `reference/configuration`, and the sections on autosave and on the doctor in a test.

**T78.17 notes**
- **Done:** `FileUpload` with its uploads, `ImageColumn`, `FileEntry`, `ImageEntry` and the infolist that holds them, the file viewer's details, `halogen:prune`, and The Forge's covers, portraits, slides and photos with the seed's files.
- **An upload waits on a private disk,** the panel's `filesDisk()`, for a day. Its encrypted token binds to the user, the panel, the session and the field. The boot check and the upload refuse a public disk.
- **The server decides by content.** Each rule reads the file, at the upload and again at the save. The stored extension comes from the content too, and one that a web server runs or shows as a page becomes `.bin`.
- **A write takes a token of the user's own or a path that the record holds in the field.** The names of `storeFileNamesIn()` come from the uploads alone.
- **A private file's URL needs the policy's `view` on its record.** `RecordFiles` makes each one: on lists, a select's table, the record's pages, its View modal, a simple resource's modal and an option's form.
- **One signed route of the panel's serves the private files,** outside the session, for 30 minutes. The local disk's `temporaryUrl()` can neither name a download nor force one, and a bucket's URL is of an origin that the panel's policy refuses. A type that `conformance/vectors/file-types.json` doesn't show downloads, in a sandbox.
- **The disk follows the database.** A rollback deletes what the save stored. A commit deletes the uploads that it took and the files that it replaced, and those of a deleted record, unless another record of the panel holds them or no save stored them.
- **An action on one record or on none takes uploads,** each for its own modal. The run stores them, and deletes them again where it fails. Its modal starts without files and takes no path. The boot check refuses a file field in a bulk action, whose records would share the file, and in one that downloads, which runs on a later request.
- **A copy of a record has none of its files,** since each belongs to one record.
- **An image column of a related record needs a public disk,** since the related record's policy decides on its files.
- **Left for the tasks that own the rest:** a CDN's origin in the panel's policy, a public `filesDisk()` and a quota of waiting uploads (T78.26).

**T78.10 notes**
- **Precognition** runs on `HandlePrecognitiveRequests` with the panel's rules, and a passed form still runs Halogen's own checks, as Go's routes do. The `precognition/**` cases hold all three languages to one answer.
- **Done:** expressions with every comparison, `and()`, `or()` and `not()`; the rules between fields, `unique` and `exists` over other rows and models, relative dates and the current password; the state's closures; live fields and `POST {slug}/form-state`; live validation; slots, hints and `editableFor()`. `VectorsTest` runs `expr-cases.json` and `field-state-cases.json` in full.
- **A controller's `RecordSave` parameter,** or `OptionSave` for an option form, authorizes and validates, since Laravel's precognitive dispatcher resolves the parameters and stops before the controller. The write can't run for a live validation. An option form shares the page's throttles.
- **A choice that `editableFor()` locks** offers nothing: neither its options, its table nor its option form. One that the policy decides on each record still offers them, since the URL names no record.
- **`currentPassword()`** takes five attempts a minute for each user and panel, counted before the check and outside the write's transaction, where a database cache would take the count back. A live validation never tries the password. What reads the values never sees it.
- **Live requests** are limited to 60 a minute for each user and panel. A save isn't.
- **A pattern has no delimiters,** as the browser takes it. The boot check refuses one that PHP can't read.
- **A value that no column holds** is `$user->input('name')`, which a hook reads and the write leaves out.
- **Laravel's `TrimStrings` and `ConvertEmptyStringsToNull`** are global. The routes that take a form skip the first, since a field trims for itself unless it has `withoutTrim()`.
- **Not in PHP:** `after_state_hydrated`, since `formatStateUsing()` reads the same JSON value, and a setter that makes a field live without a closure to run.
- **Parity.** `live-fields` leaves PHP's known-missing list. The suite compares `field-presentation`'s and `conditions`' cases that PHP builds. T78.11 builds the rest.
- **In The Forge:** each rule that the magazine asks for, and T78.9's fields, on the nine resources. The current password belongs to the profile.
- **Left for their tasks:** a resource's own rules, which read the record beside the fields. `rule()` takes a closure until a resource needs one.

**T78.11 notes**
- **Done, layouts:** `Section`, `Fieldset`, `Grid`, `Group`, `Flex`, `FusedGroup`, `Tabs`, `Wizard`, `Callout`, `EmptyState`, `Text`, `Icon`, `Image` and `UnorderedList`, a form's width and table of contents, and Markdown in hints and helper texts.
- **Done, languages and zones:** `locale()`, `localeUsing()`, `translations()`, `timezone()`, `timezoneUsing()`, `TextColumn::timezone()` and `formDefaults()`.
- **A field takes on the conditions of the layouts that hold it** when the form is built. Validation, states, live fields, option forms and writes therefore treat it as they would outside. A hidden tab's fields are neither validated nor written.
- **A layout whose fields are all hidden from the user** isn't sent. One declared empty is.
- **The boot check** walks layouts. It also refuses two fields that write one column on the same page, conditions that wait for each other, and two tabs with one key.
- **A wizard's step** is validated by Precognition with the names of its fields. `afterValidation()` runs when the names are exactly the step's, and its changes answer as a form's state does.
- **Validation messages** come through a translator of the panel's, given to Laravel's validator alone. The application's own translator and `lang` files are untouched.
- **A column's name in a language** is `validation.attributes.{column}` of the panel's messages, for its label and its errors. A host's own words stay in `__()`.
- **A morph select** refuses a type that it doesn't offer once, on the type, as Rust and Go do.
- **HTML in Markdown** passes through the sanitizer of rich text.
- **Markdown** renders with `league/commonmark`, which Laravel requires too.
- **Parity.** `conditions` and `field-presentation` leave PHP's known-missing list. `layout-options` and `section-actions` leave it too. The suite compares their other cases.
- **A layout's actions.** `headerActions()` and `footerActions()` on a section, and `controlActions()` and `footerActions()` on a callout, take classes that extend `FormAction`. One reads and sets the form through `FormState` and runs for whoever may save the form, or fewer with `ability()`. A policy method that takes a record keeps it off the create page. A layout that the user doesn't see runs nothing. `SaveSectionAction` saves its section alone.
- **An action's modal is a form.** Its closure returns fields and layouts, so conditions, abilities, hidden fields, form defaults, zones and a wizard's `afterValidation()` work as on a page. The boot check walks it. Only a resource's create and edit pages run form actions.
- **In The Forge:** six forms take their layouts. The panel is in Hanoi's zone and in the language of the staff member, or of a guest's browser. Meetups and issues show Hanoi time in the list as in the form, whoever reads them.
- **The Forge's copies.** It reads its media and its panel messages in `examples/forge`, and links its Vietnamese words. A host's messages go to `resources/messages`, since Laravel reads `resources/lang` in place of `lang` where it exists.
- **Left for their tasks:** the user menu's languages, translated fields and how each language writes amounts (T78.39).

**T78.13 notes**
- **Done:** actions on a record, on a selection, on the resource and by URL, their modals, footers, groups and downloads, the built-in ones with a copy, and `make:halogen-action`. `record-actions`, `toolbar-actions`, `optimistic-actions` and `action-presentation` left PHP's list. `php/tests/Http/{ActionTest,BulkActionTest,TenantActionTest}.php` cover the runs, the last between two tenants.
- **A class is an action,** and its short name is the one on the wire. `recordActions([Publish::class])` places it, and `Publish::using(fn (Definition $action) => $action->iconButton())` changes how one place shows it. An action that no page places answers 404, the built-in ones included.
- **A modal's fields bind to a class,** as in Rust and Go: `schema(PublishInput::class, fn (Columns $input) => [...])`, whose constructor takes a value for each field. A closure's `$record` types a relationship select. Analysis checks both.
- **A run** finds the record in the scope, asks for the action's visibility and its ability, counts the rate limit, validates what the user sees, then locks the row and asks for all of it again in the transaction. The tenant's check comes last. A version that changed answers with a toast.
- **A refusal keeps its status** (403, 404, 423, 429 and the server's errors), where a save's goes back with a toast. The HTTP cases say so.
- **A bulk action** asks for each record. One that is hidden, disabled, refused, changed or gone is skipped, one whose handler throws has failed, and the toast groups both by reason. `atomic()` writes them all or none, and `BulkCollectionAction` runs once over those that the user may run it on.
- **A copy** asks `view` on the source and `create`, then the policy's `replicate` where it has one. It takes the create form's fields that the user sees on the source too, and validates them as a create does.
- **The input** reaches no event, no log line of Halogen's and no session: a refused form flashes none of it. A download waits in the cache encrypted, for five minutes and one visit of the user who ran it. A query that fails still logs its bindings, as Laravel does for any write.
- **An action's URL** is relative, or its scheme is `http`, `https`, `mailto` or `tel`. A run that leads elsewhere fails, and a link of a record's shows nothing.
- **Differs from Rust and Go:** `optimistic()` and `optimisticUsing()` are two setters, since one reads no record. `make:halogen-action` writes a test with `--test`, where Rust's always does, and takes no `--test` beside `--page`.
- **Every write runs in a transaction,** without the option that Rust and Go have for it. A slow call to another service belongs in a queued job that starts after the commit.
- **A modal's form** takes every rule and state of T78.10. `ActionRequest` and `BulkActionRequest` authorize an action and answer its live validation, as `RecordSave` does for a page, and `.../actions/{action}/form-state` runs its live fields. Both spend the 60 live requests of the pages. Its routes keep the spaces of a text, and its options write no session.
- **A field that `editableFor()` locks** shows read-only in the modal, sends nothing to the action and offers no options.
- **`currentPassword()` in a modal** is `TextInput::make($input->input('current_password'))`, which needs no parameter of the input's constructor. It spends the five tries of the forms, before the run's transaction. A download asks for it once and keeps it out of the cache, and a footer's action never sees its parent's.
- **`unique()` has no column in a modal,** so the boot check asks for `uniqueIn()`.
- **A record's tabs.** `recordSubNavigation()` lists `SubNavigationPage::view()` and `edit()`, and the default Edit and View leave the header of a record whose tabs lead there. One that the resource declares stays.
- **`pastLabel()`** is what the activity log says that a run did, in the reader's language.
- **The toast of a delete** names the record.
- **The ticked rows.** `accessSelectedRecords(CopyCategoryInput::class, fn (Columns $input) => $input->posts)` gives a record's action the keys of the ticked rows, those that the user reaches alone. The action asks its policy for each of them.
- **In The Forge:** publishing with a schedule beside it, the review, featuring, a change of author, the partner feed, the moderation of comments and a meetup's copy. `php/examples/demo/tests/ActionsTest.php` covers what the HTTP cases don't. `replicate` waits for its toast's undo.
- **Run by hand on PostgreSQL and MariaDB.**

**T78.14 notes**
- **Done:** columns over a relation's count, existence, sum and average, over what PHP computes and over images; a column's description, link, list, width and header tooltip; filters over a range of dates and over a query; tabs with counts; the filters' layout; page sizes, simple pages and pages by cursor; the selection's limits, `poll()` and the empty state's texts. `text-column`, `column-details`, `image-column`, `custom-colors`, `cell-links`, `table-chrome`, `filters` and `filter-layouts` left PHP's list. `php/tests/Http/{ListStatesTest,TenantListTest}.php` cover them.
- **Sorts and searches over computed values.** A count sorts, and an existence, a sum and an average don't, as in Go. A computed column names the columns behind it with `sortableBy()` and `searchableBy()`.
- **What a user doesn't see** also drops the description, the tab, the search column and the order of a computed column that would tell it.
- **`queryUsing()` only adds conditions.** It runs in parentheses of its own, so an `orWhere()` in it never reaches past the tenant or the resource's query. A tab has no `constraint`: `Tab::filter()` takes a value, several or null, and a query says the rest.
- **A date filter's days** are those of the zone that the page shows. A column with a `date` cast compares its day.
- **A cursor** is encrypted and bound to the list and its order, since it holds the last row's values. Any other reads as the first page. Such a list sorts by its own columns and a `BelongsTo`'s, and none that may hold null: Laravel can't continue after one. The boot check reads that from the tables, and refuses a related model whose records a global scope or the open tenant may hide.
- **A list that the tenants share** shows, counts and searches the related records of the open tenant alone. Rust and Go read every tenant's.
- **Values.** A sum over no record is 0 and an average null. A decimal's sum is its text. `poll()` takes whole seconds, as Laravel's own intervals do. A page takes no more records than a selection.
- **For the tasks that own them:** a column's disk and openable image (T78.17).
- **The icons' drawings** go with the resource, the page's header, each record's actions, a modal and an option's form, since the browser draws no other. `IconDrawings::in()` finds the icons in what a response holds.
- **`ColorColumn`** shows a CSS color, or a list of them. An `IconColumn` without `icons()` shows the icon that the record names.
- **`promoted()`** shows a filter beside the search. The boot check takes three at most, in a layout that opens the others.
- **A default sort on several columns** is `defaultSortBy([Sort::ascending($post->stage), Sort::descending($post->published_at)])`.
- **The search's labels** are sent where the search looks in a column that the list doesn't show, as the contract asks.
- **A relationship's filter** takes `queryUsing()`, which narrows the related records that it offers, and `optionLabelUsing()`. It follows a `BelongsTo` alone, as in Rust and Go.
- **A filter's form may choose a related record** (T25.6): `Select::relationship()` in a `FormFilter` searches at the filter's own address, and the list sends what its fields decode in `filterForms` (T34.9). The boot check refuses an upload, a list, a password, `afterStateUpdated()` and an option's form or table there.
- **A model's own timestamps** sort a list that pages by cursor, though `timestamps()` lets them be null: Eloquent always writes them.
- **In The Forge:** the tabs, filters, search and sorts of the posts, the queue of comments, the upcoming meetups and the staff's time zones.
- **Run by hand on PostgreSQL and MariaDB.**

**T78.18 notes**
- **Done:** `RichEditor`, `MarkdownEditor`, `Repeater` and `Builder`, with uploads, live fields, relationship selects and `distinct()` in their items. Thirteen corpus files left the known-missing list.
- **The sanitizer is `symfony/html-sanitizer`,** from an allow-list of the elements that the editor writes. A pass over the DOM then checks the data of custom blocks, mentions and merge tags against what the field declares. `ContentHtml` sanitizes as the form is read and again as `RichContentRenderer` renders.
- **A link** is relative, or its scheme is `http`, `https`, `mailto`, `tel` or one of `linkProtocols()`. An image's is `http`, `https` or relative. Every link gets `rel="noopener noreferrer nofollow"`.
- **An item's class** comes with the list: `Repeater::make($meetup->speakers, Speaker::class, fn (Columns $speaker) => [...])`. Its parameters type the values, which reach the host's code as arrays.
- **`Repeater::hasMany()` writes each item through the related resource's policy,** in the record's transaction and after it. A key that isn't one of the record's own makes a new record. A record that the user can't reach is no item, and no save deletes it.
- **`Repeater::belongsToMany()` edits the rows of a join table** with Laravel's `sync()`.
- **A list in a column is written whole,** so one with a field that the user may not write is read-only.
- **An image or a file in an item** follows T78.17's rules, by the field's place in the form. An item may keep a file of any item of its list, since the user moves and copies them.
- **A list of more than 500 items answers a 413,** before an item is read. `maxItemsForProcessing()` changes the number.
- **`Select::records()`** chooses a record where no relation leads to it, in an action's modal or an item.
- **`Group` and `Fieldset` edit one related record** (P32 T32.6) through `belongsTo()` and `hasOne()`. Its values are an object under the relation's name, or `null` where there is none. One transaction writes both records, that of a belongs-to first.
- **The related resource's policy decides.** A user who may not update the record reads its fields, and one who may not view it sees no layout. A create is a 403 where the record can't do without a related one that the user may not create. A related record in the trash, of another tenant or outside its resource's query hides the layout, so no save puts another in its place.
- **A form names the related record that it was filled from.** Where another save put a different one in its place, nothing is written and the user gets the conflict.
- **The boot check refuses the layout** in a list's item, an action's modal, a relation manager, a simple resource and a page, and refuses in it another such layout, `distinct()`, an action, an option form and a select that links several records.
- **The join row of a relation manager** is such a layout in the related record's modals, as `join_row`. The row has no policy: the owner's and the related record's decide.
- **In The Forge:** a post's text and its signed preview on the website, a meetup's blurb, lineup and agenda, both Add speakers, an issue's note and sections, a comment's Markdown and a beat's Edit modal. `php/examples/demo/tests/EditorsTest.php` covers what the HTTP cases don't.
- **Left:** two people in one text (T78.38).

**T78.19 notes**
- **Done, infolists:** `TextEntry`, `IconEntry`, `ColorEntry`, `CodeEntry`, `KeyValueEntry`, `RepeatableEntry`, as cards or a table, and `CustomEntry`, inside the layouts that forms have, on a View page, in an action's modal and among a form's fields. A short entry takes one column and a long one the row: the renderer decides, and `columnSpan()` changes it.
- **Done, navigation:** groups, badges, order, parents, items of the panel's own, the user menu, clusters, breadcrumbs, a record's sub-navigation and the sub-navigation's place.
- **Done, pages:** `FormPage`, whose form binds to a class, `CustomPage`, whose component the host writes, `Cluster`, page actions, and `CustomField`, `CustomColumn`, `CustomEntry` and `CustomLayout`. The commands are `make:halogen-page`, `make:halogen-cluster`, `make:halogen-component` and `make:halogen-action --page`.
- **Done, forms:** `formLocked()` on a resource, and actions beside a field. A locked record takes no save, no live field and no upload, from its own pages or from a relation manager, which can't associate or dissociate it either.
- **A value goes out only to a reader who may see it.** `RecordEntries` reads each entry for every surface. An entry with an ability asks the policy on the record, one of a form's field asks for the field's abilities too, and related records go through their own resource's `viewAny`, query and tenant. What the model hides is refused at boot. An entry, a layout or an action left out leaves no name, label or icon behind.
- **A stored file's URL comes from `RecordFiles` on each of these surfaces,** which asks `view` on the record that holds the file. An item of a `RepeatableEntry` asks its own resource where the panel has one, and its holder's elsewhere. An entry of a page's form shows files of a public disk alone.
- **A form page is a resource without records** inside the engine, so its live fields, options, form actions and writes run the code that a resource's do. It saves in a transaction, on the values that `mount()` reads again there. A page with `version()` refuses a save that another came before, with the stored values to merge.
- **A simple resource keeps its View page** where its policy has `view()`, as in Rust and Go, with its infolist and its relation managers.
- **An asset module** is a file of the host's `public` directory, served at its content's hash, with `elements.js` naming the components that it registers. The boot check compares that list with what the panel shows.
- **The generators print what to add to the panel,** and edit no provider. `make:halogen-component` writes the element, its value's schema and its types, and reads the renderer's stubs, which CI copies to `php/react/stubs`.
- **In The Forge:** infolists of posts, meetups, venues and subscribers, the five desks, the badges, Settings in the Website cluster, the map's three components and the user menu. The settings are one row of a table of their own, since the Settings plugin has no PHP half. The index's rebuild waits for T78.36. Invite staff has its repeater and isn't placed.
- **For the tasks that own them:** a tenant's pages and an amount's locale on an entry (T78.39).

**T78.15 notes**
- **Done:** relation managers over `HasMany`, `MorphMany`, `BelongsToMany` and `HasManyThrough`, as tabs or groups of the record's pages or on a page of their own; associate, dissociate, attach and detach, on a record and on a selection; the join row's form; a tab's badge and visibility; `isEager()`; the empty state's actions; `make:halogen-relation-manager`; and the test kit.
- **The owner comes first.** It is found in its own scope and asked its policy before anything of the relation is read. A related record outside the relation is a 404. A link asks both sides, and each write locks its rows and asks again in its transaction.
- **A refused link** goes back with a toast. A record that the select doesn't offer is a 422 on `records`.
- **A manager is a class** that extends `RelationManager<Owner, Related>`. `relationship()` names the relation from the owner's columns, so analysis checks it.
- **The boot check** refuses what a manager can't run: `ReplicateAction`, a download and a select's option form.
- **The test kit** starts at `$this->panel('admin', $tenant)`. `resource()` and `relationManager()` visit pages, validate, write and run actions, and what a page shows is asserted on it. A failed assertion says what the page has. Fields' conditions are read as the browser reads them.
- **Not in PHP:** a relation that links one record twice.
- **In The Forge:** the posts, reviews and beats of the staff, a post's comments, tags and issues, a meetup's issues, a section's comments and a venue's meetups.

**T78.31 notes**
- **Done:** the trash with its filter, restore and force delete, alone and in bulk; a toast that takes back a delete or an `undoable()` run; nested resources; a record's own pages, to read or to save; lenses; the previous and next record; a create page that its URL fills; `hasCreatePage()`, `createPageRedirect()`, `onInputs()` and `createRecord()`.
- **Laravel's trait turns the trash on.** A resource whose model has `SoftDeletes` leaves its trash out until `TrashedFilter` asks for it. Without `restore` in the policy, a delete asks for confirmation and its toast offers nothing.
- **A nested resource** names its parent by `parentRelationship()`. Every route finds the parent in its own resource's scope and asks its `view`, then finds the record through the relation, as Laravel's scoped bindings do. A write asks the parent again, on its locked row. A parent in the trash is a 404 on every route.
- **A nested resource may delete softly,** which Rust and Go refuse at boot. A restore takes the URL of the record's own parent.
- **`unique()` on a nested resource** reads the whole table, within the tenant. `parentRecord()` narrows it.
- **An undo** waits encrypted in the cache for ten minutes under a token that works once, for its user, panel, tenant and resource. It asks for `update` or `restore` again and skips what changed since.
- **A record's own page** is a `RecordPage` or a `RecordFormPage` that `recordSubNavigation()` lists. It needs `view` on the record and the page's own ability, and a save needs `update` too. Its version is a hash of what it shows, so a save of another field is no conflict. It takes an upload from those who may save it, no action in its form and no live field.
- **Under a parent or a lens,** a queued action, an export and an import find the parent again in the job and ask its `view`, and stay on the list that started them. A lens exports and doesn't import. A widget's `scope()` on a nested resource's pages keeps to the parent, and elsewhere to every parent in reach.
- **Open pages** of a nested list listen on a channel that names the parent, which the user must be able to view. A widget that is `live()` over a nested model, or shows its table, is refused at boot.
- **A lens** is `Lens::make('top-writers')` in `Resource::lenses()`. It runs under the policy and the scope of its resource, and a delete from it returns to it. `Sort::count()` orders it by its related records.
- **A second registration of a model** is a subclass of its resource with another slug.
- **The neighbours of a record** compare by the list's own order in SQL. A list that `query()` orders is read by its first 1,000 keys. A page asks the policy about 100 records on each side at most.
- **A URL fills** only what the user may write on a create. It never fills a password, a file, an input that no column holds or a related record.
- **`createRecord()` may return another record.** The writer links it, checks its tenant and dispatches no `RecordCreated` for it.
- **In The Forge:** the comments' trash and undo, the agenda under its meetup with its figures and the venue's programme, a post's SEO preview, a colleague's contact details, Top writers, Archived posts, the double opt-in of a reader, and a post's reused tag.

**T78.21 notes**
- **Done, widgets:** stats, charts, tables and custom widgets; counts, sums, averages and extremes with a comparison, ranges and targets; trends from the minute to the year; partitions by a column or a relation; dashboards with filters, the panel's home among them; widgets on a resource's list and its record's pages; `eager()`, `poll()`, `cache()`, `visibleFor()`; `make:halogen-widget`, `make:halogen-dashboard`; and the test kit.
- **Done, notifications:** toasts with actions, the bell on Laravel PHP's `database` channel, `runUrl()`, `halogen:install --notifications`, and the test kit over `Notification::fake()`.
- **A dashboard is a page.** `pages()` takes it, with no setter of its own. An empty `slug()` makes it the home, and `widgets()` of the panel adds to the home alone.
- **A refused filter** leaves the widgets on the filters' defaults, and the form keeps the value with its error. The query string alone sets a filter.
- **Periods** follow `app.timezone`, and a stat's ranges UTC, as the contract says.
- **A cached widget** is kept by tenant, locale, zone, filters and the page. Laravel PHP's `Cache::flexible()` refreshes it.
- **The bell** shows a user their own notifications of the type `halogen`, whichever tenant they were about. They stay until the user removes them. A host prunes the table on its own schedule.
- **`runUrl()` isn't signed.** The run authorizes, limits and locks as a press on the page does. It refuses an action with a form.
- **A morph map** that a host enforces names its user model too, since a notification stores the user's type.

**T78.29 and T78.30 notes**
- **Done, layouts:** cards with a place for each column, column groups, `Split`, `Stack` and `Panel` on a grid, groups by a value, a relation or a day, a board, a calendar, an expanded row, and a row's color, density, stripes and click.
- **Done, queries:** `FormFilter`, `CustomFilter` and `QueryBuilder`, the filters' layouts and sections, `searchableIndividually()`, summaries of the page, the group and the list, and saved views.
- **Done, cells and order:** `SelectColumn`, `ToggleColumn`, `CheckboxColumn` and `TextInputColumn`, `reorderable()`, and `readOnlyFor()`, which the server holds too.
- **Done, large tables:** full-text and trigram searches, `searchEngine()`, `searchUsing()`, infinite scrolling, `countLimit()`, a total that a page carries to the next, columns that load after the page, and `clientSide()`.
- **A cell writes as the form does.** `RecordWriter` locks the row, asks the policy's `update`, and runs the form's field with its rules. It refuses a cell whose field the user may not write, and a save over a newer version. A board's rule and a calendar's order of dates come after the form's rules.
- **A refused cell or order keeps its status,** so that the list puts the value back under a toast.
- **Under a parent,** a cell, a card and an order lock the parent and ask its `view` again. A record of another parent is a 404.
- **In the trash,** a record takes a cell and a card as its edit page takes a save. An order holds the records outside the trash alone.
- **A cell, a card and an order save through `saveRecord()`** where the resource has one of its own, and count the version. Without one, an order writes past the model: no model event runs and `updated_at` stays, as in Rust and Go.
- **The activity log** has an update for each cell and card, and a `reorder` for each record that an order moved, under one batch. An order that moves none logs nothing.
- **An undo keeps a record** whose cell somebody wrote after the run. A cell itself offers no undo, as in Go.
- **A lens** has the list's rows, cells, expansion and searches over its own records, and its own saved views. A nested resource shares its views across its parents. `reorderable()` in a lens is refused at boot, since a lens has some of the records.
- **A relation manager** has no cell that writes, no board, no calendar and no order, which the boot check refuses. A nested resource's list among them shows its cells as values.
- **Exports and queued runs** read the list's query with its filters, group and search, so they reach the records that the list shows. A file calls a `loaded()` column's closure once for each batch.
- **An open list** loads its board and its rows' URLs again with its records, and an order tells of its records together.
- **The neighbours of a record** in a list grouped by another value than a day, sorted by a closure or ordered by relevance are among its first 1,000 keys. A record that left such a list has none.
- **A private file's link** asks the policy's `view` of its record on every surface: a list, a lens, an expanded row, an edit page and a modal. The value is null without it, though `viewAny` alone opens the list and the row.
- **A column that the user doesn't see** gives no group, search, layout, constraint or summary. A request that names one reads as if it named none. A query builder's tree that names one is dropped whole.
- **A query builder** takes at most 100 rules on 5 levels.
- **`searchUsing()` and an engine's keys only narrow the list.** The host's closure runs in a nested `where()`, and at most 1,000 keys filter the scoped query. When a searched column is withheld, the others are searched by what they contain.
- **A carried total is only a page count.** A page past the end counts again and answers with the last one.
- **`TableSource` feeds a page's table from anywhere,** such as an API. The page's ability opens it, and the columns answer to the page's abilities. The source leaves out the rows that the user may not see, orders them with a key at the end, applies each filter it declares and returns at most `limit()` rows. Its rows take no actions, cells that write, groups or files, which the boot check refuses.
- **A nested input** fills a filter's or a modal's input, such as the place of `filter[near][place][lat]`.
- **A list sends its resource's infolist,** as in Rust and Go.
- **In The Forge:** the posts' board and full-text search, the comments by day, the subscribers' segments, the meetups' calendar and places, the venues' cards, the sections' order and two saved views. Each has its row in the coverage map.
- **Laravel PHP writes a moment with its microseconds,** which `lists/calendar` accepts.
- **Left for their tasks:** the pages (T78.32), and a record store's own views (T78.39).

**T78.22 notes**
- **Done, accounts:** the login page, the password reset, the registration, the verified address, the profile with its password form, the password confirmation and the account's deletion, each with its page to extend; a page's `FileUpload`; and `make:halogen-page --profile` and `--registration`.
- **Done, exports and imports:** CSV and workbooks, streamed or queued, on a list and on a relation manager; dialogs with options; `make:halogen-exporter` and `make:halogen-importer`, which add the method to the resource.
- **Accounts** run on Laravel PHP's guards, password broker, `MustVerifyEmail` and events. Halogen's own pages and flows stay: Fortify is a host's choice, not Halogen's.
- **A reset asked for** answers the same for an unknown address, a refused user and one mailed a minute ago, within a timebox of 500 ms. A registration does tell that an address is taken, at two tries a minute.
- **A password update** rotates the remember token and ends the user's other sessions. A reset also ends their access tokens and connected clients in every panel (D48). The host's own `web` routes end them only with Laravel's `AuthenticateSession`.
- **Reset links** take their host from the request, so a host sets `TrustHosts`.
- **An email change** asks for the current password where the form declares it, as The Forge's profile does.
- **Workbooks** read and write through `openspout/openspout` 5, which a host requires itself. `composer.json` suggests it.
- **A CSV streams** up to `maxRows()`. Its link works once, for five minutes, for the user and the list that asked. A larger file and a workbook go through the queue and need `databaseNotifications()`.
- **A queued run** is a batch of Laravel PHP's. Each job asks for the panel, the tenant, the owner and the policy again, and refuses an export whose columns changed since it started. A host keeps the queue's `retry_after` above the export's `timeout()`.
- **A list's query that the export can't read whole** is refused, where Rust and Go export what they read of it.
- **An imported row** goes through the form, the policy and the hooks. It writes a field that the page only shows, as Go does, and never one that the policy keeps from the user. A blank cell of a created record takes the form's default.
- **`halogen_import_rows`** holds what came of each row, in the row's transaction, so a job that runs again writes none twice. This needs the model on the default connection. `halogen:prune` deletes what no import reads.
- **An import that fails** for another reason than a row's own tries each chunk three times, then says "Import stopped". The written rows stay, and the user may try the rest again.
- **The files** are on a private disk, under a path hashed from the panel, the user, the list, the tenant and the owner. `exportsRetention()` keeps them seven days.
- **In The Forge:** both profiles, the writers' portal with its sign-up at `/write`, Change role behind a confirmed password, the mailing list's export and import, the partners' feed, and the export of the posts and of a writer's posts.
- **Left for its task:** a translated column of a file (T78.39).

**T78.35 notes**
- **Fortify isn't used.** It owns its routes and one guard, keeps recovery codes readable, sends no email codes and knows no panel or tenant. `laravel/passkeys` is before 1.0, registers its own `/passkeys` routes and has one model and guard for the application. `pragmarx/google2fa` checks the codes. `web-auth/webauthn-lib` checks the passkeys, and a host with passkeys requires it itself.
- **The secrets:** the app's secret is encrypted on the user, a recovery code is kept as its SHA-256 hash, an email code as an HMAC in the cache, and a passkey as its public key.
- **A code works once.** The app's code spends its time step in a conditional update, a recovery code its row in a locked one, an email code its cache entry under a lock, and a passkey its challenge.
- **A half-finished login** is ten minutes of the session: the user isn't logged in, and a changed password or factor voids it.
- **Tries** are five a minute for each user, whatever the network, counted before the check.
- **A factor changes** behind a recent confirmation, by the password or by the factor itself. The first set-up that a panel requires stands on the login.
- **A passkey** belongs to the host and origin of `app.url`. The boot check refuses one without HTTPS, localhost aside.
- **Global search** asks each resource's policy and scoped query, sets the tenant's condition after the host's own, and leaves out the columns that the user can't see.
- **The activity log** is a table of its own, written in the write's transaction. `spatie/laravel-activitylog` logs a model's events, not a panel's writes, and previews no restore.
- **Changes to a user's own way in** are entries too, under the names in `conformance/vectors/stored-names.json`. Those of access tokens and connected apps hold the name, the scopes and the address, and never the token.
- **What it leaves out:** the values of hidden, encrypted, hashed and password fields, files, many-to-many links and an action's input.
- **Under a tenant,** the Activity page shows the logins of those who may enter it, where Go shows everyone's.
- **A render hook** finds its page's record again and checks it, since a request may ask for its props in place of a page that refuses it.
- **A panel's own stylesheet** is a file of the public directory. The policy loads none from another site.
- **The application's routes** come before the panel's own, so a wildcard takes their place.
- **In The Forge:** every admin and editor has a second factor, five resources answer the search, and the log keeps a year. A saved post's reindex shows in its history.
- **The entries of a nested record** share one resource path, such as `meetups/agenda-items`, and link under its parent. The search and the Activity page ask the parent's `view` first, and leave out what is under one in the trash.
- **A trashed record** keeps its entries for whoever may see it in the trash, and offers no restore of a version.
- **A page of a record** logs what it changed of the record, as an update. What the model hides stays out.
- **A resource that extends another** and inherits its search isn't searched, since its records would come twice.
- **A plugin** adds stylesheets, routes, render hooks, boot hooks and search providers. The factors, the passkeys, the log and who reads it are the application's alone.
- **The second factor,** and its set-up where a role requires one, stand before every page, upload, channel and route of the panel, and before each queued job.
- **Left for their tasks:** a write's origin (T78.49 to T78.51).

**T78.25 notes**
- **CI:** SQLite and PostgreSQL 19 on a pull request. The full round adds PostgreSQL 15, MySQL 8.4 and 9.7, and MariaDB 10.11 and 12.3, each with the package's suite, The Forge's and Shop's HTTP cases.
- **The package's tests** truncate their tables with Laravel's `DatabaseTruncation`, since a server's sequences go on after a rollback and the cases name records by key.
- **SQLite folds as D41 asks.** `SearchFolding` registers the function `halogen_fold` on the connection: canonical decomposition without its marks, `mb_convert_case()`'s case folding, and the Latin letters that don't decompose, such as `đ` and `ø`. `symfony/polyfill-intl-normalizer` stands in for a missing `intl`.
- **MySQL and MariaDB compare a `like` character by character.** The term is composed first, so a letter typed with a separate mark finds its own, and `strasse` doesn't find `Straße` there.
- **A sort leaves the index of use.** On 50,000 rows and a page of 25, the `is null` level that every column had made PostgreSQL 18 sort the table where a column that takes no null goes down (22 ms, against 1.5 ms by its index), and MariaDB 12.3 and SQLite where it goes up. MySQL 8.4 finds the index behind it. `TableColumns` reads from the schema what takes null and what is text, and keeps it a minute in the cache.
- **A column that takes null** needs an index on `(column is null, column)` for the direction that puts nulls first, on PostgreSQL, MySQL and SQLite. MariaDB has none that serves it.
- **A full-text search and an engine** get a term whose letters and marks are one character, since a copied term may hold them apart. PostgreSQL's `english` tells accents apart, so The Forge's configuration takes them off.
- **NOCASE** is on SQLite's text columns alone, since a date's index doesn't serve it.

**T78.26 notes**
- **The session lock** is Laravel's `Route::block()`, set by the panel's own `StartSession` for each write and each visit of the user's. A request that only reads the session takes none: the JSON reads, an upload, a discussion's message, a draft of collaborative text and a broadcast channel. `SessionUse` tells the last four by their controller, since a resource may have a route's name. A second factor's set-up takes the lock, since it may keep the page to return to after the password. A request that waits past `sessionLockWait()`, and an upload that waits past 30 seconds for the user's others, get `423 Locked` with `Retry-After`. The `cookie` driver has no lock, since the browser holds its session.
- **A plugin** may add sources to the policy and name where its reports go. The report-only mode, `frame-ancestors`, the session lock's three setters, `allowPublicFilesDisk()`, `maxPendingUploadBytes()` and `withoutHistoryEncryption()` are the application's alone.
- **The Content Security Policy** takes the host's sources with `contentSecurityPolicy(Directive::ImgSrc, [..])`, and refuses at boot one that ends its directive or runs what has no nonce. Its reports go to `POST /{panel}/csp-reports`, outside the session, or to a service.
- **A form that PHP cut.** `max_input_vars` drops the fields past its limit without an error, so `RefuseCutForm` answers 413 before anything reads the rest. A multipart form that is exactly full is refused too, since PHP keeps no body to count.
- **Waiting uploads** have `maxPendingUploadBytes()`, counted on the disk under a cache lock. `allowPublicFilesDisk()` lifts the private disk that uploads and transfers ask for.
- **A listener that fails** is reported, and the write stays with its own answer (`Support\Dispatch`). Laravel's own events keep Laravel's behavior.
- **The log** has the panel's logins, refusals, password and address changes, second factors, impersonations, access tokens, connected apps, exports and imports with their end, from Laravel's events and Halogen's own (`SecurityLog`). It never has a password.
- **The audit of the routes.** Each route that names a resource asks its policy, and finds its record through the resource's own query, tenant and parent. The routes that ask nobody are the bundle, the catalog, the policy's reports and the guests' pages. A stored file's URL is signed.

| Routes | Who | Bounds | Throttle |
|---|---|---|---|
| Login | Guests | | `loginRateLimit()` by network and login |
| Registration, password reset | Guests | | 2 a minute by network, and by login once one is named |
| `verify-email` | The user | A signed link of their own ID and address | 2 mails a minute |
| `confirm-password`, the password and the account on the profile | The user | Their own account | 5 a minute by user, and 20 in ten minutes from every network |
| Lists, pages, options, modals | `viewAny`, `view`, `create` or `update` | Tenant, parent, `query()` | |
| Saves, live fields, validation | `create` or `update`, then each field's ability | Tenant, parent, `query()`, the lock on the form | 60 live requests a minute by user |
| An opened row, a cell's options | `viewAny`, `view` of each file's record, and the field's ability for the options | Tenant, parent, `query()` | |
| Cells, cards, the calendar, the order | `update` and the field's ability on the locked row, or `reorder` | Tenant, parent, `query()`, the record's version | |
| Saved views | `viewAny`, and `shareViews` to share | The user's own, by panel, tenant and list | |
| Actions, bulk actions, undo, restore | The action's ability on each record | The same, and one token for one user and one run | The action's `rateLimit()` |
| Uploads | Who may write the field | A token for one user, session and field | 60 a minute, and `maxPendingUploadBytes()` |
| Exports, imports | The transfer's ability, `viewAny` and `create` or `update` | The same, and the file's own user | `TransferThrottle` |
| Second factors at the login | Who passed the password | Their own factors | 5 answers and 2 mailed codes a minute by user |
| Second factors on the profile | The user, who confirms their password first | Their own factors, the set-up's secret in the cache | The same 5 answers |
| Passkey login | Guests | A challenge that one answer takes | `loginRateLimit()`, and 60 challenges a minute |
| Social login | Guests | Socialite's state, once, then the access rule and the second factor | `loginRateLimit()` by network and account |
| `email-change/verify` | The user, and never who acts as them | A signed link of an hour and one use | 6 a minute by network and by user, and 2 requests a minute |
| `email-change/revert` | Whoever has the old address's mail | A signed link of 24 hours | The same 6 |
| `impersonation` | `canImpersonate()` and `canBeImpersonated()`, asked again on each request | A signed link of a minute, for its admin alone | 6 a minute by network and by user |
| The HTTP API and the MCP server | A token of this panel, then the resource's exposure, the grant and the policy | Tenant, parent, `query()`, the version where the record has one | 600 a minute by network, then `rateLimit()` and `writeRateLimit()` by user |
| `oauth/token`, `oauth/revoke`, `oauth/register` | A client, with a code, a refresh token or an assertion | One use of each, for its own client and resource | 60 a minute by network, and 10 registrations |
| `oauth/authorize`, `access-tokens`, `ai-clients` | The user, or `revokeAiAccess` for another's | What the user may do themselves | |
| Global search | The user | `viewAny`, tenant, `query()` and the fields that they may see | 60 a minute by user |
| Discussions | `view`, then `discuss` or `moderateDiscussion` | The record's own, and mentions of who may view it | 30 posts and edits a minute by user |
| Collaborative text | `update` and the field's ability | The record's own field | |
| Activity log, its restore | `view` and `viewActivity` on the record, or the page's own ability. `update` for the restore | The record's own entries, the fields that the user may write | |
| Broadcast channels, the bell, queued runs | The user | Their own channel, messages and runs, or a tenant that they are in | |
| `csp-reports` | Anyone | 64 KB, 20 lines | 60 a minute by network |

**T78.27 notes**
- **The per-request boot.** Under PHP-FPM a panel builds on every request. A request builds only what it serves: the panel registers its resources and pages by class, the navigation reads each one's label, icon, group and ability, and a resource's form and table are built when a route reaches them.
- **`halogen:cache`** runs in `php artisan optimize` through `optimizes()`, as `filament:optimize` does. It runs every check, caches discovery and refuses to cache a panel with problems, which fails a deploy as a compile error would.
- **`halogen:doctor`** reports a production application with no cache.
- **The benchmark** is `php/examples/demo/bench`, on the cases of the Rust Forge's, under PHP-FPM and Octane. It runs by hand and gates nothing (D87).
- **A page asks a policy once.** `Answers` keeps what the gate says for a request that reads. A write, a job and a command ask each time.
- **A reload builds what it asks for.** A partial reload of the bell, the badges or the records draws neither the form nor the schema.
- **Measured on SQLite with Laravel's caches,** in milliseconds of CPU, before and after: the login 38 to 7, the posts list 61 to 25, a post's edit page 65 to 25, the bell 45 to 8. The boot takes 2 with `optimize` and 110 without. The posts list asks the policies 93 times, where it asked 191 times. The number of queries fell in no page, and is 10 for the posts list.
- **The panel compresses its pages,** unless `zlib.output_compression` does. Small responses go as they are.
- **No `--advisories`.** `composer audit` reads the advisories of every package. The report names each plugin with its version, and has no key for its settings.
- **The readiness route** checks the tables, the columns and the disk, and counts no rows, since every request of PHP's would count them again.
- **No spans.** Telescope, Pulse and Nightwatch follow the routes, whose names tell the pages apart.
- **`php artisan down`** pauses the panel with the application, so PHP has no `halogen:down`.
- **`halogen:cache`** reads no database itself. A block or a field of the application's that does needs its tables, so a release migrates first.
- **Octane.** `FORGE_OCTANE=1` runs the HTTP cases in one worker, in the full round. The worker is Octane's own class in the test's process, not FrankenPHP, which the bench runs.
- **Autosave, the sticky form buttons and the question before leaving** came with it: `Resource::autosave()`, `hasStickyFormActions()` and `withoutUnsavedChangesAlerts()`.
- **Left for other tasks:** the bench's query plans, summaries and search in the posts, and its list that loads after the page (T78.29 and T78.30); the session lock (T78.26).

**T78.33 notes**
- **`broadcasting()`** tells the open pages of each write of the panel's, through the application's default broadcast connection. Lists, their counts, the sidebar's badges, clusters' badges, the bell, the queued runs, the widgets with `live()` and the Edit page's record are inertia-laravel's live props. Without a Reverb connection they poll as they are set to.
- **`RecordsChanged`** holds keys and the user's ID, never a value. A run on many records sends one for each 100 records or 9,000 bytes, since Reverb refuses a request over 10,000. The write's own page doesn't hear it.
- **The panel authorizes its channels itself,** at `broadcasting/auth` under the tenant, with the policies and the scope of the pages. The panel's own endpoint takes the user's channel alone. The application's `routes/channels.php` never sees them.
- **The boot checks `liveOnChannel()`:** an event that broadcasts under a fixed name, a channel outside `halogen.` and `halogen-`, and `{tenant}` once in a panel with tenants.
- **A queued run's progress** is broadcast by its worker (`ShouldBroadcastNow`). On the queue it would wait behind the run's own jobs.
- **`halogen.navigation-badges`** arrives with `[]` where the contract has `{}`: Laravel PHP broadcasts an array. The page reads no payload of it.
- **On the `sync` queue** an import tells of its records one by one, since their events wait for the batch's transaction.
- **In The Forge:** a send that the desk watches, the moderators' queue, and the toast of a published post. `CommentPosted` waits for the website's comments. Collaborative text (T78.38) and discussions bring their own channels.

**T78.34 notes**
- **A queued action** is a batch of Laravel PHP's: a job for each 100 records of a selection, or one job for an atomic action, a collection, a record or a page. `queued()`, `queue()`, `timeout()` and `withoutOverlapping()` set it up, and the panel needs `databaseNotifications()`.
- **Each job** asks again for the user, the panel, the tenant, the owner and the policy, on the locked record. Its payload is encrypted and holds no current password.
- **A job runs once.** It keeps what it did in the cache before each record, so a worker that dies leaves the count of what ran, and a job that the queue hands out twice writes nothing.
- **`withoutOverlapping()`** holds a cache lock from the dispatch to the end of the run, as Go does. The `WithoutOverlapping` job middleware would let a second run queue behind the first.
- **The boot refuses** a queued action whose timeout reaches the connection's `retry_after`, which would hand a running job to a second worker.
- **A bulk run in the request** stops between two records after 20 seconds, and names the rest as not attempted.
- **A user's runs** are in the cache for a day, by panel, tenant and user, and `queued-runs/{run}` cancels one of them alone.
- **Imports** run as job batches, where Rust and Go run workflows. Laravel PHP has none. A failed import keeps its files, and a new batch goes on after the rows that have their receipts, from its notification or the queued runs' widget: `queue:retry-batch` would run the jobs of a cancelled batch, which write nothing. A user has one import into a list at a time. Where a case shows a workflow's run, the PHP entry says why.

**T78.37 notes**
- **Setters:** `loginField()`, `socialLogin()`, `emailChangeVerification()` and `impersonation()` on the panel. The login page's method for its first field is `login()`, and `make:halogen-user` asks for the column.
- **`socialLogin()`** runs on `laravel/socialite` 5, which `composer.json` suggests. Socialite checks the state, once. The panel sets the callback's URL, and a provider without a client in `config/services.php` has no button. An OAuth 1 driver has no state, so it is refused.
- **`HasSocialLogin`** finds the user of a `SocialAccount`, whose `verifiedEmail` is null unless the provider verified it: GitHub's as Socialite reads it, and any other's by `email_verified`. The panel never creates or links an account. The access rule and the second factor follow, as after a password.
- **`EmailChange::request()`** needs the form's `currentPassword()` or a recent confirmation. The link to the replacement address takes an hour, its user's session and one use. The link to the old address takes 24 hours and no login. Halogen writes `email` and `email_verified_at` itself, so the model has no contract to implement.
- **An address that someone else has** gets the same answer and the same mails, and its link reads as expired. A form with `unique()` on the field would tell.
- **`HasImpersonation`** has both methods, where Rust and Go protect an impersonator by default: a PHP interface has no default. The action answers with a signed link of a minute, for its admin alone. Each request asks again whether the admin may. Laravel's `Login` stays silent.
- **While impersonating,** no confirmation, account deletion or second factor of the other user passes for the admin.
- **An invitation** is the application's own, as in Rust and Go. The admin's form gives the role and the tenant, and the mail leads to the password reset, whose broker token works once and carries neither.
- **In The Forge:** Invite staff, the GitHub login, the profile's changed address, and Impersonate in a staff row.

**T78.38 notes**
- **Yjs is Halogen's own,** in `src/Collaboration/Yjs`: it merges updates, writes a difference, reads a state vector and rewrites an image's attributes. P61's spec has the evidence.
- **Setters:** `discussions('name', 'email')`, `discussionMail()`, `collaborationDrafts()` and `collaborationDraftRetention()` on the panel, `hasDiscussions()` on a resource and a page, `moderateDiscussionAbility()` on a page, and `RichEditor::collaborative()`. The policy answers `discuss` and `moderateDiscussion`. The tables have fixed names, where Rust and Go name a model or a table.
- **`DiscussionAccess`** finds what a message is about in the resource's own query, under the tenant, and asks the policy. A write asks again on the locked record, in its transaction. A record in the trash has no discussion.
- **A mention** is asked as the colleague, whose roles answer. The jobs of the bell and of the email ask again when they run.
- **`DocumentAccess`** admits whoever the Edit page would let write the field: the record's policy and lock, the field's abilities and its conditions on the saved values.
- **A save never reads a draft.** It validates what the form sends. Once it commits, the draft's upload tokens become the stored paths.
- **The router keeps a controller for its route,** so a controller of records reads the record from the request.
- **In The Forge:** the threads of posts and issues, and an article that two people write.
- **Docs:** the page on collaboration, `collaborative()`, the policy's two abilities, and the tests of comments and drafts.

**T78.39 notes**
- **Tenants:** the panel takes a column for the slug, a prefix or a domain, the menu's items and opt-outs, a page that registers a tenant, one that edits it, and billing. `make:halogen-page` writes the two pages.
- **A tenant's own domain** needs the route key as the host's label. A slug column or a prefix with it is a boot problem, and the switcher leaves out a tenant whose key is no label. A browser sends the host in lowercase, so a key with a capital is none either.
- **A subscription** opens a resource's own pages through the middleware, and what another page shows of it through `ResourceAccess::shares()`: options, tables of choices, relation managers, peeks, trends, related entries, table widgets and channels. An option's request gets a `402`, a save refuses the choice, and a nested resource needs its parent's. The menus keep their links, which lead to the billing page.
- **A slug that a route of the panel holds** is refused at registration, in any case of its letters.
- **A host's queued job** carries the panel and the tenant in Laravel's hidden context. It doesn't ask the membership again. Halogen's own jobs do.
- **Isolation** has a test for each entry point: `TenantIsolationTest`, `TenantActionTest`, `TenantTransfersTest`, `RelationManagerTest`, `ChoicesTest`, `TrashTest` (undo), `QueuedActionTest`, `BroadcastingTest`, `DiscussionTest` and `CollaborationTest`. `assertTenantIsolation()` and `assertTenantOwns()` give a host the same.
- **Languages:** `locales`, `localeUsing` and `onLocaleChanged`. The route takes an offered language from the body alone.
- **Translated fields** go through a `TranslationDriver`. A repeater, a related item, `unique()` and `exists()` refuse them. A list that pages by cursor refuses to sort by them, since a language may have no value. The Forge reads spatie/laravel-translatable through one, and Shop a JSON column.
- **Amounts:** `locale()` on a column and an entry, and the panel's formatting locale.
- **Record stores:** `RecordStore` with an interface for each thing that a store may do: `FindsRecords`, `CreatesRecords`, `UpdatesRecords`, `DeletesRecords`, `VersionsRecords` and `ChecksExistence`. `TableSource` is a store that a page's table lists.
- **A record of a store** is an instance of a model without a table, so `Columns`, casts, hooks and policies work as they are. Rust and Go have a row type.
- **A resource names its store in `$recordStore`.** `scopedQuery()` then answers from the store, and a query that it can't answer throws. The panel refuses at boot what needs a table.
- **`hasEditPage()` and `hasViewPage()`** leave out those pages, for a resource of a model too.
- **A file that a save uploads** stays once the store has written, even if a later hook fails, since no transaction takes the write back.
- **A confirmation and Retry on a tenant's own domain** stay on the host of the page that asks.

**T78.42 notes**
- **Done, on records:** `ProgressEntry`, `SparklineEntry`, `ProgressColumn` and `SparklineColumn`, and `peek()` and `peekUsing()` on an entry and a column. `known-missing.json` of the builders' parity is empty for PHP.
- **Done, on the rest:** widgets above and below a page's form, which bring a resource's table to it too, `Form::disabledWhen()`, `withoutTopbar()`, `stripCharacters()` on tags, and in the test kit `assertWorks()`, `assertSchemaSnapshot()`, `export()`, `exportRows()`, `import()` and `FakeExportFormat`. Custom filters came with T78.29.
- **A peek** is a route of the related resource, `{slug}/{record}/peek`, which asks for `view` in that resource's scope, tenant and parent. A cell carries its address only where the user may view the record.
- **A trend** counts the related records that the user reaches, and nothing for a user who may not list them. Its periods follow `app.timezone`, as the widgets' do.
- **A bar's maximum** stays on the server where the user doesn't see the column that holds it.
- **`disabledWhen()`** locks the resource's own form over the saved record, as in Rust and Go. An update writes no field, and `formLocked()` is what gives a reason and refuses every write.
- **The first paint:** `Http\FirstPaint` draws the sidebar, or the login as a plain form, until the bundle runs, with the markup and the rules of the other languages' root views. A refused plain login keeps the address and "Remember me" for the next page alone, never the password. The specs `first-paint` and `login-first-paint` of the browser suite run with T78.43.
- **`timebox()`** takes milliseconds, 500 unless set, for the login's password step, a passkey, a social login and a password reset. A plugin may set it where the panel doesn't. `plugins/build-a-plugin` lists it with `formDefaults()`.
- **An import or an export on the toolbar** sends `resourceAction`, so that the list doesn't wait for a selection.
- **A value kept in another table:** `RelatedValue`, an abstract class with `cast()`, `load()` and `save()`. `check()`, `version()`, `replicate()`, `schema()` and `problems()` have defaults, and `SearchesOptions`, `OffersOptions` and `ImportsValue` are interfaces. `CustomField::related()` and `CheckboxList::related()` take one, with the field named by `input()`. Tags, Media library and Permissions (T78.45) build on it.
- **`cast()` stands for the type** that Rust and Go read from the value's own: the wire, the rules, the API and MCP read it, and `schema()` says more of an array.
- **`load()` answers by the record's key,** as `TextColumn::loaded()` takes it, so a column, an entry and a field share one method. `TextEntry::loaded()`, `CustomEntry::loaded()` and `CustomColumn::loaded()` came with it. An entry reads no field of the form, so it takes a `visibleFor()` of its own.
- **Inside a check,** a `ValidationException` places an error, at `tags.2` for an item. The user comes from `Auth`, and the locale from the application.
- **A panel without pages** boots with components that no asset module lists, since it draws none.
- **Shop's reorder point** is `ReorderPoints` of the Stock alerts plugin, which counts by it as Rust Shop and Go Shop do.
- **A closure that reads the user** takes them as its last argument, as `canMoveUsing()`, `searchUsing()`, `optionsUsing()` of a filter and `authorizeUsing()` do. Laravel's container would give the user of the default guard. A guest has none, so the panel answers for them: no result, no option, no move.
- **The name of a check** is `Policy::method` in snake case, from the policy's class without its namespace. An ability of `Gate::define()` is `Gate::view_panel`. An optional method, such as `export`, has a name where the policy has it.
- **`authorizeUsing()`** runs in `Http\Answers`, so that the pages, the API, MCP and the jobs all ask it. It grants nothing that no policy and no gate has, and `readOnlyFor()` and a required second factor leave it out. `Gate::before()` would run for the whole application.
- **`PanelAbilities`** lists the checks with `Authorization\AbilityList`, which walks what the panel declares.
- **Impersonation** asks `canImpersonate()` of the user, which has no name to grant.
- **`resourcesUsing()`** adds the columns, filters and actions that a table takes, so PHP has no classes such as `PanelColumn`. The closure runs with `table()`, since labels are in the user's language. An action whose `$model` is `Model::class` runs on every resource, and its `model()` says which.
- **`guestAccess()`** opens four routes, which `Http\GuestAccess` names: a list, a View page, its card and an opened row. The policy's method has to take a `?User`, which is read before the record, so a guest can't tell whether one is there. Every other route sends them to the login, or answers 401 to a program and to a reload that a page sends by itself.
- **A guest's page** has no action, saved view, widget, tab, activity or discussion, and follows no channel. Whatever the policy says, a guest creates and changes nothing. A lens, a nested resource, a page and a resource with a store stay closed.
- **`hasVersionCheck()`** returns false for a resource whose last save wins. A resource without pages has the check only where `version()` names a column. An action's `requiresVersion()` asks nothing of its records, and a field may be named `version`.
- **`pageHeading()` and `recordHeading()`** answer a `Schema\PageHeading`, or null for the defaults. A lens keeps its own.
- **`CalendarWidget`** names a resource, as `TableWidget` does, and both extend `ResourceWidget`. A user who may not see the calendar's date column doesn't have the widget. Rust and Go answer an error there.
- **The test kit's saved views:** `saveView()`, `updateView()` and `deleteView()` on a resource, `savedView()`, `savedViews()` and `assertSavedViewMissing()` on its list.
- **`ssr()`** draws the panel's first page through inertia-laravel's gateway, with its `inertia.ssr` settings, commands and `SsrRenderFailed` event. `Http\RootView` asks for the eight pages that core's `render()` draws and prints the shell for the others itself, since `@inertia` would send a guest's page wherever the host turns SSR on. `INERTIA_SSR_ENABLED` is on unless set, so a panel with `ssr()` and no files asks nobody. While Vite runs hot, the browser draws the panel.
- **`halogen:ssr`** keeps the server that Inertia's `BundleDetector` finds, `ssr.js` before `app.js`. No HTTP case covers it, since a case has no Node: `server-rendering.spec.ts` does, in every language.

**T78.41 notes**
- **Done:** `make:halogen-plugin`, `make:halogen-theme` and `make:halogen-icon-set`; `assertPluginConforms`, `assertThemeConforms` and `assertIconSetConforms`; the PHP leg of `nightly.yml`'s `plugin` job; and the docs of testing and releasing a plugin, a theme and an icon set.
- **A generated repository** has its root `composer.json` over `php/` (Plugins in PHP, above), and its workflows need no token. The files that name no language come from the stubs that Rust and Go read, in `stubs/plugin`.
- **Halogen's requirement** is what the application runs: `^0.7` of a release, `dev-main#<commit>` of the split, or a path repository into `.halogen`, which the `php` workflow checks out at the commit. The release workflow refuses the last two.
- **Packagist reads the plain tag,** so the release job uploads nothing and waits until Packagist lists it.
- **`assertThemeConforms`** runs the rules and the contrast pairs that Rust and Go run, from copies of core's `theme-contract.json` and `contrast.json`.
- **`assertPluginConforms`** takes a plugin's ID, on a panel of the application that adds it. The boot check answers for its schema's version, and each `panel()` visit of a test checks its resources against the contract.
- **In The Forge:** both assertions, over the house theme and the Redirects plugin.

**T78.43 notes**
- **Placed:** the website, with its posts, its readers' comments and the house style; the desks' last actions, which are Send test, Schedule a meetup, Upload slides, Download fee statement and Rebuild the search index; and the demo's login, which starts filled in.
- **The browser suite** runs with `HALOGEN_LANGUAGE=php`. `playwright.config.ts` seeds The Forge and serves it on `php -S` with eight workers, 300 seconds a request and debug off. `nightly.yml` runs it in CI.
- **Reverb** takes the `array` cache there. It polls the cache for a restart every five seconds, and ended when the seed had just dropped the cache's table.
- **`Section::key()`** names a lazy section whose heading is translated, as a tab's `key()` does. PHP's heading reaches the section in the reader's language, and the key goes in the page's requests.
- **The spans' row** of the map stays empty, since PHP's panel writes none.
- **A plugin's `authenticatedRoutes`** sit outside the tenant, as in the other languages.
- **A translatable field's change** is one change for each language in the activity log, and a restore puts one language back.
- **A colleague's API token** is an encrypted attribute, which the log masks.

**T78.45 notes**
- **Each plugin** gains its PHP package over Spatie's own: Health, Media library, Roles and permissions, Settings (`laravel-settings`), Translatable, Backup and Tags.
- **Operations** reads failed jobs and batches through Laravel's queue APIs. It has no workflow runs in PHP, recorded in its cases.
- **The Forge in PHP** takes the plugins where the coverage map places them, on the same seed. Composer installs them from their paths.
- **Left:** the Permissions plugin has no place in the PHP Forge yet. `lists/lens`, `mcp/tools-run-under-a-title`, `pages/sidebar-order`, `resources/access` and `roles.spec.ts` need it.
- **The sidebar's order** is the rule of the others: the resources outside a cluster, then each page and each cluster where the panel added its first member. `Panel` keeps the order of both lists.
- **The plugins' first releases with PHP** came out on 2026-12-26.

**T78.46 notes**
- **`halogen:mcp`** is a server of `laravel/mcp` ^1.4 that `Mcp::local()` starts. A host requires the package itself, as a development dependency. `composer.json` suggests it.
- **In development alone:** the provider adds the command and the server where the environment is `local` or `testing`. The server asks again as it starts, and serves no tool elsewhere, for a host that registers it itself.
- **A call** forgets the scoped instances, takes up the panel as a job does (`PanelSession::within()`) and leaves the application as it was. The panel's own locale answers, since `localeUsing()` reads a request.
- **`describe-resource`** has no user, so `defaultUsing()` isn't run: the field shows `[defaultUsing]`. In a panel with tenants it leaves the breadcrumbs out, whose URLs name a tenant.
- **`page-schema`** answers with the infolist on the View page alone. An entry that the policy decides on each record stays out.
- **Policy methods** (`Http\PolicyMethods`, which the doctor reads too) are in snake case, as the contract names abilities: `PostPolicy::view_any` is `viewAny()`. A gate's own ability has its name alone.
- **A panel whose declarations are refused** answers with its problems, so the agent reads what to fix.
- **The skill** is `halogen-development`. `halogen:install --agents` writes it on its own for a panel that exists.
- **What a case lacks** goes in `php/examples/demo/tests/dev-mcp-known-missing.json`, which is empty. A case that gains it fails until its entry goes.

**T78.47 notes**
- **Pages:** `getting-started/ai-coding-agents`, `plugins/build-a-plugin`, and the rest of `plugins/publish-a-plugin` and `testing/plugins-and-apis`.
- **Shop** has Stock alerts in its panel, the plugin that Rust Shop and Go Shop have.
- **Fakes:** `FakeGlobalSearchProvider`, `FakeTranslations` and `FakeIdentityProvider`. The container gives the first two in the place of the class that the panel names.
- **`compatibility.yml`** is in each package that the generators write. Its PHP job waits while `composer.json` has `repositories` or requires a branch.
- **For T78.53:** the plugin directory's `compatibility.yml@v2` takes `rust` and `go` alone. It has to take `php` before the first release with PHP, since each package's job starts once the package requires that release.

**T78.48 notes**
- **P54 in PHP:** personal access tokens and their scopes, the OAuth 2.1 server with consents and dynamic client registration, Enterprise-Managed Authorization, the challenges, the profile's AI access section, the step-up, the security events and the prune command.
- **Passport 13 isn't the server.** Passport 13.14 on `league/oauth2-server` failed each of P54's OAuth cases that the task ran against it. It binds no token to a resource (RFC 8707), sends no `iss` (RFC 9207), reads no Client ID Metadata Document, registers no client and serves no metadata. It takes PKCE's `plain`, and answers errors in its own words. A consent of its own is an active token's scopes, so none is kept for a server or a tenant. Its routes, its key pair and its views are one for the application and not one for a panel. Halogen's own server covers the whole of it (D38).
- **`oauth(OAuthServer::make())`** serves it in `src/Ai/OAuth`, on four tables. Codes and tokens are opaque, and the tables keep their SHA-256. A consent belongs to a panel, a user, a client and a server, so tables that two panels share mix nothing.
- **One address:** the issuer, the servers' URLs and their metadata come from `app.url`, whatever host a request names, and another host gets a 421. The panel's `domain()` takes the place of its host.
- **A token works** at the URL that it was asked for alone.
- **A consent that loses a scope or a tenant** ends the client's tokens at that panel, and a refresh reads the consent again. A code that comes twice ends the tokens that it gave.
- **A client's document** is read over HTTPS from a public address, which `CURLOPT_RESOLVE` pins to the one that was checked, so it needs `ext-curl`. Its host is a plain ASCII name. No redirect, no proxy, 5 KB and 5 seconds.
- **`AiAccess`** places the section on the profile. The View page of the panel's users shows it to whom the policy's `revokeAiAccess` lets, and `accessTokens()` and `oauth()` add its two routes there.
- **The events:** `AccessTokenCreated`, `AccessTokenRevoked`, `AiClientAuthorized`, `AiClientRevoked` and `AiScopeElevated`. `halogen:prune` deletes what stopped working over a day ago.
- **The second factor:** the consent page, a new token and the profile's section wait for a passed factor and a required set-up, and the first two for a recent confirmation. A token works on without them, as its user's password change leaves it.
- **An impersonator** gives no client access: the consent page refuses them.
- **Left:** No page sends an ability's name yet, so the conversion of camel case waits for the first that does.

**T78.49 notes**
- **A run on no record** answers a tool's client `empty`, in the user's language. The API answers a bulk action's with `200` and no records. A call that couldn't run asks for no wider token: a resource beyond its token is unknown to it.
- **`mcp()`** serves P55's tools at `{panel}/{tenant}/mcp`, on `laravel/mcp` 1.x over Streamable HTTP. The panel's own URL runs no call when the panel has tenants, and gives the OAuth metadata.
- **`laravel/mcp` serves the protocol:** the transport, the versions, the headers and the errors. Halogen adds its methods through the server's `addMethod`: `tools/list` by the token's grant, `tools/call` with the user's confirmation, and `tasks/get` and `tasks/cancel` over a queued run. The origins and the limits are middleware. `mcp/sdk` wasn't needed.
- **AI clients read by default** (D49), and `AiAccess::none()` closes a resource. Writes and actions open one by one, and the API opens nothing by itself.
- **The tools** in `src/Ai/Tools` name no protocol, so the assistant takes them (T78.51). They read and write through `src/Records`, as the API does.
- **A confirmation** is sealed with the user, the credential, the panel, the tenant and the arguments, and works once.
- **`identityProvider()`** on `OAuthServer` is Enterprise-Managed Authorization, for this server alone. `firebase/php-jwt` verifies the signature, and Halogen checks the claims. A user is linked by a verified address, then by the provider's subject in `halogen_oauth_identities`.
- **The HTTP cases** of the server pass but one. `blank-choice` and `oauth-metadata` have a `php` entry.
- **`search-records`** finds what the panel's palette does (T78.35), and no value that a resource withholds.
- **The origin** of a change is `Halogen\Events\Origin`: Laravel's hidden context carries the server, the client's name and the token's ID to the listeners, the queued run and the activity log, whose readers see the name alone.
- **A list takes `group`, `summaries` and `filters`** with the table's own. A filter's form takes an object of values.
- **The server's address** is `APP_URL` as a URL parser writes it, in lower case and without its scheme's own port, for the issuer, the resource and the audience alike.

**T78.50 notes**
- **`api()`** on the panel serves what each resource's own `api()` opens, under the tenant and the parent that its pages have. `withoutUi()` leaves the panel no page, and `ResourceWithoutPages` leaves a resource none.
- **The tokens** arrive with the API: `accessTokens()`, the `halogen_access_tokens` table and `access-tokens`, where the profile's section makes and revokes one. `AccessToken` extends Sanctum's model over a table of the panel's own, so a token of the host's API opens no panel and a panel's token opens no route of the host's.
- **A request signs in** through the token alone, never a session: its expiry, its user, the panel's `accessFor()`, the verified address and the tenant are asked each time.
- **One path** reads and writes for a page and for a program: `ListQuery`, `RecordEntries`, `RecordForm`, `RecordWriter`, `ActionRunner` and `RelationLinks`. `src/Records` adds what a program sees of it.
- **The limits** count a user's calls across their tokens, and an address's before its token is read.
- **A route keeps its controller,** and Octane keeps the route, so `ApiCall`, which holds the token's grant, is a method's argument and never a constructor's.
- **`GET {api}/openapi.json`** and `halogen:openapi` write one document for every user, in English.
- **`Api::search()`** serves `/search`, off by default, over the resources that tell a program all that their pages do.
- **A withheld field** closes its search, filters, tabs, sorts and relations, its foreign key's included. The host's own closures can still read it.
- **An operation that a resource leaves closed** answers `404`, and a method that the path never has `405`.
- **The writes** are the resource's own: `createRecord()`, `saveRecord()`, `deleteRecord()` and a `deleteUsing()`.
- **The gate's answers are kept for a user in a tenant,** for a request that only reads. The profile's token offer goes through the user's tenants in one request, and each MCP call asks again.
- **Only the application turns programs on.** A plugin that sets `api()`, `mcp()`, `oauth()`, `accessTokens()`, `maxTokenLifetime()` or `withoutUi()` fails the check, as one that sets the way in does. Its resources open what their own `api()` and `ai()` say, once the application serves programs.
- **`halogen:doctor` and the readiness route** ask for the tables of the tokens and of OAuth. In production the doctor also asks for an `APP_URL` with `https` where apps connect. A panel without pages has its readiness route and its place in `halogen:cache` too.

**T78.51 notes**
- **P56 in PHP** on `laravel/ai`: the assistant's runs, approvals, conversations and screens, with The Forge's scripted provider from `script.json` as Rust's and Go's.
- **The provider cases** of `conformance/assistant/providers` replay through `Http::fake()`, and the stream cases pass.
- **What the package gives:** the providers of `config/ai.php`, the messages, the gateways of the three wires, one step at a time, and `useTextGateway()`, where the test kit and a host's own model answer. Its agents, their loop, their approvals and their conversation store stay out: a proposal here freezes the records and the versions that the user saw, and a conversation belongs to a panel and a tenant.
- **`Assistant::provider()`** names a provider of `config/ai.php`, and `providerUsing()` takes one for each user. Without a name or a key the assistant is off, and the doctor says why. Another driver of the package's fails the boot.
- **A call runs through the MCP server's `Toolbox`,** under the same exposure, policies and tenant, with no grant between. A write waits for its approval as a frozen call, asks everything again as it runs, and claims its answer once.
- **A run stays in its request,** as P56 decided: it goes on once the reader leaves, writes its row as it streams, and another page follows the row. No queue runs it.
- **A user's share of the server:** three runs and five followers at once, each a lock of the cache, and messages counted before they are let through. The budget is one for the panels whose guards share a user provider. It takes a bounded overshoot, a step for each run, over a reservation, since no provider says beforehand what a step costs.
- **An approval holds its row** and compares the steps with those that it read, so that it answers the proposals that the user saw.
- **The card** names a secret inside a list's item by its place, and how many related records a save deletes or detaches.
- **The conversations** keep `{panel}/{tenant}` and the user beside their text, which is encrypted. `halogen:prune` deletes them after `retention()`.
- **A screen keeps queries alone.** `ScreenReader` reads each part as its viewer through the tools' gates and the list's own query, and a part that they may not read is a notice.
- **An undo's toast** stays until it's closed after a delete or a run on one record, and for the usual time after a bulk run, as in the shared cases.
- **In The Forge:** the script and the administrators' shared screen of the quarter. `AI_PROVIDER` names a provider in the script's place, with no script behind a busy one, which only the public demo needs.

**T78.52 notes**
- **Done:** the HTTP API, the MCP server, access tokens, OAuth and what AI can do, the sections on testing the server and the API, and those of actions, panels and policies that waited for them.
- **`panel()->mcp($token)`** in the test kit is an AI client: it lists the tools, runs one and answers the server's question. The API needs no helper beside Laravel's own HTTP tests.
- **`Grant::with()`** joins grants, for scopes that cover different resources.
- **The assistant's pages** name the gates in place of a rule, and `config/ai.php` in place of the environment's `AI_PROVIDER`.

**T78.53 notes**
- **The release check** (Packaging and release, above) runs on each push to a release branch.
- **The split and its tag** run in `release.yml` after `craft publish`. [Releasing](../README.md#releasing) says what to do when one fails.
- **Done:** the split repository with its ruleset on tags, and Packagist with its hook.
- **The maintainer** checks that Halogen Bot is installed on the split repository, and approves the release.
- **The first release that carries PHP** is the maintainer's to name.

## Risks

- **Weaker type safety.** PHP's checks run in analysis, at boot and in tests, not in a compiler. A host that skips PHPStan and `halogen:cache` meets a misspelt column at the request that builds it. The docs and `halogen:doctor` say so.
- **The boot's cost** under PHP-FPM, measured in T78.3 and T78.27 and held by the lazy build and the cache.
- **JSON in PHP:** arrays as objects, floats, big integers and dates, caught by the round trips.
- **Opis' gaps** in draft 2020-12, caught by the comparison with Ajv.
- **Three languages to keep green.** Every Rust or Go change that touches shared data carries its PHP change or its PHP entry, which costs every lane from PH0 on.
- **Laravel 14** may ship in the middle of the phase. The wave that is running finishes on 13, and the next Halogen minor moves.
- **No durable workflows** in PHP (T78.34).
- **Octane** keeps a worker's state between requests. The full round's Octane leg is the check.
- **Named arguments** make a parameter's rename a break, which the API review before the release covers.
- **Filament Neo** builds an Inertia panel for Laravel PHP, unreleased, with PHP leading. Halogen's PHP names follow Filament 6.x (D10), so the overlap stays in names, not code.
- **Outward steps** (the split repository, Packagist, the site) wait for the maintainer and can't be tested before they exist.

## Beside Filament

- Filament is Laravel PHP's leading admin panel: 5.12.7 on 2026-12-18 and 7.5 million downloads in the last month, on Livewire 4. Filament Neo's PHP is an experimental Inertia panel that builds its UI in the host's Vite.
- Halogen for Laravel PHP gives:
  - one panel across a team's Laravel languages;
  - the contract and its suites;
  - a real SPA from a prebuilt bundle, with no Node in the host;
  - declarations checked in analysis, at boot and in tests;
  - AI in core, on Laravel's AI SDK and MCP;
  - Filament 6.x's names.
- The docs say this as facts, with no comparison of quality and no "inspired by".

## Decisions for the maintainer

| Decision | Recommendation |
|---|---|
| When P78 runs, and whether a release waits for it | The maintainer's alone |
| A split of `main` too, beside D86's tags | Yes: a plugin on `main` then pins Halogen as D81 pins a crate, through a VCS repository, rather than by a checkout of the monorepo in its CI |
| The split's tool | `git subtree split`: it keeps history and splits a commit to the same commit every time, as splitsh-lite does, with nothing to build. `danharrin/monorepo-split-github-action` copies files into a new commit each time |
| The names | The package `halogen/halogen`, as the crate, and the split repository `halogenhq/halogen-php` |
| The PHP floor | 8.4, by D76's dependencies and Laravel 14, with D20 amended |
| Laravel PHP's majors | One major per Halogen minor, with a floor minor, and a major starts a Halogen minor (D75) |
| MCP in PHP | `laravel/mcp` for both servers, amending D68, since `mcp/sdk` is experimental |
| The constructor | `make()` |
| The closure suffix | `Using` |
| A plugin's PHP package | A root `composer.json` into `php/`, with no split |
| SQL Server | Out, as D41 |
| The Vue and Svelte renderers | PH14, with P71 |
| The assistant in PHP | Stable from its first release, on `laravel/ai` |

**Acceptance**
- Each wave's acceptance holds when it lands:
  - its parity cases are built in PHP and off the known-missing list;
  - its HTTP cases pass against The Forge in PHP, and the cases it writes pass in all three languages;
  - its pages are written, with PHP Shop's regions for every sample and each previewed scene equal to Rust's;
  - Shop's smoke cases for its resources pass;
  - `Halogen\Testing` has the fake and the assertion for each queued or broadcast feature;
  - Pint, PHPStan with Larastan and `composer audit` are clean.
- Every builder-parity case builds in PHP and equals its corpus file.
- Every HTTP case passes against The Forge in PHP on PostgreSQL, MySQL, MariaDB and SQLite, and under Octane.
- The docs render every page in PHP that isn't another language's alone, with every heading, and `docs/known-missing.json` is empty.
- The Forge in PHP holds every feature in the coverage map's place, and the browser suite passes against it.
- No PHP code reads a Laravel internal (the binding rules).
- The release check passes on a release branch, and the maintainer's steps are done.

**Order.**
- The waves run in sequence, PH0 to PH13, each on the last one merged. PH14 lands with P71's waves for each renderer.
- Inside a wave, the feature tasks run as lanes side by side, and the pages' task follows them.
- In PH0, T78.1 lands first. T78.2, T78.3 and T78.4 follow side by side. T78.3's record decides what T78.5 builds for the analysis check.
- The roadmap's workflow runs a wave as `{ "phase": "P78", "tasks": [...] }` and lands it as a few pull requests of related changes.
