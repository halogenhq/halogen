# What CI runs

`ci.yml` and `nightly.yml` in `.github/workflows` hold the exact flags.

Its `ci` job, which needs every other job and allows a skipped one, is the only required check. A pull request, and a push to `main`, run the jobs of the paths that they change, by the filters of `ci.yml`'s `changes` job, and a push to a line such as `release/0.6` runs them all. `browser` runs on a pull request alone (D97). The same job's `audits` filter picks the languages whose manifests or lock files change, and only their advisories are read (D88).

## On a pull request

| Job of `ci.yml` | What it runs |
|---|---|
| `copies` | `npm run copies`, `npm run copies:check` and the Headline notice plugin's committed stylesheet against its rebuild. It uploads the copies that every backend job tests with |
| `frontend` | `npm run check`, `npm audit` after a change of npm's dependencies, `npm run types:check`, `npm test`, the Headline notice plugin's element cases on the packages that npm gets, and The Forge's asset module and theme, type-checked and built in a project of their own on core and the React library as npm gets them |
| `rust-lint` | rustfmt, clippy over the workspace and over `halogen` without its default features, cargo-machete, the crates' `cargo doc` with warnings denied, and cargo-deny, whose bans read `halogen` with all its features, and whose advisories wait for a change of Cargo's dependencies |
| `rust-test` | cargo-nextest on PostgreSQL 19, in three legs: the crates with their doctests, Shop with each docs crate in a run of its own and the previews' crate last, and The Forge |
| `go-lint` | gofmt, `go generate ./schema` with no change, then `go mod tidy -diff` in each module, and govulncheck after a change of Go's dependencies. golangci-lint runs on all but Shop, which the night lints |
| `go-test` | Two legs. The first takes the module, `halogen:mcp` behind its build tag, the Go Forge and the official plugins on PostgreSQL 19. Shop's takes its tests on SQLite, its smoke cases on PostgreSQL and `go vet` |
| `php-lint` | Pint over `php/`, then `composer validate --strict` and PHPStan in the package, the PHP Forge, Shop and the plugins, `composer audit` in all four after a change of Composer's dependencies, and PHPStan over the package's `tests/Fixtures/Faults`, where each fault names its error |
| `php-test` | On PostgreSQL 19, in a process for each core, each with a database of its own: `vendor/bin/testbench package:test --parallel` in the package, `vendor/bin/pest --parallel` in the PHP Forge and `php artisan test --parallel` in Shop. `pest --parallel` gives the processes one database wherever Testbench is installed |
| `docs` | `npm run test:docs`, each language's rendering of the pages against its Shop, `node scripts/docs.mjs` and `npm run changelog:check` |
| `browser` | `browser.yml` against the Rust Forge, in Chromium, with the renderers whose filters in `changes` match: the one whose package changed, all three for core, the contract or the suite, and React for a backend or The Forge |

golangci-lint is the released binary at the version of `.golangci-lint-version`. Go's other tools are at the versions of `go/tools/go.mod`, and Rust's at those that the jobs pin.

## In the night

`nightly.yml` runs the jobs below, each night on `main`, on a push to `release/X.Y.Z` and by hand on any branch, with `gh workflow run nightly.yml --ref <branch>`. A push to `release/X.Y.Z`, and a run by hand with `-f full=true`, run all of them. An ordinary night leaves out what the table says. The `ci` job, which a release waits for, needs them all but the report's: `webkit`, `firefox`, `links`, `upgrade` and the frameworks' `0.x`:

| Job of `nightly.yml` | What it runs |
|---|---|
| `checks` | `ci.yml` whole. An ordinary night leaves it out, since each push to `main` runs it |
| `<language> on <engine>` | The Forge, Shop and the official plugins on PostgreSQL 15, MySQL 8.4 and 9.7, MariaDB 10.11 and 12.3 and SQLite (D41). An ordinary night leaves out MySQL 9.7 and MariaDB 12.3. Go Shop takes its smoke cases, as PHP Shop does but on SQLite, and PHP adds the package. On SQLite, Go also runs the assistant's tests under the race detector, and PHP the HTTP cases in one worker of Octane's |
| `Laravel <language>'s ..` | The tests on each framework's latest patch and, for PHP, on the oldest and the latest versions that `composer.json` allows. Rust leaves out the compile-fail cases, whose wording is the lock file's |
| `Laravel Rust 0.x`, `Laravel Go 0.x` | A report: the same on the frameworks' `0.x` branches. A red one is the next minor's port. A release branch doesn't run them |
| `first install` | `.github/actions/first-install` runs the `sh` blocks of the pages "Installation" and "Quickstart" in order, in the application that the page makes or in one from `laravel new`. `follow.sh` holds the edits that the pages ask for in prose, each after the command before it, so a page that changes a command with an edit after it changes the script too. It opens the panel signed in, is refused a product without its price and creates one. On `commit` it installs the checkout, and `generate-rust.sh`, `generate-go.sh` or `generate-php.sh` then builds and tests the other generators' output. On `released` it installs the latest release with the pages of its `release/X.Y` branch, which a release branch leaves out |
| `upgrade` | A report: the same action on `upgrade`. It follows the released pages, turns on what keeps tables, moves the application to the checkout by the migrations of its upgrade guide, runs the application's tests and `halogen:doctor --strict`, opens the panel with the rows from before, and compares the tables with those that this commit's installer writes. A step that a guide asks for in prose is in `follow_guide` of `upgrade.sh` |
| `breaking changes` | What the support policy counts as a break since the release that the commit follows, in the job's summary: cargo-semver-checks for the crates but `halogen-macros`, apidiff for the Go module, Roave's check for the PHP package, and the release's corpus, presence cases and streams against `contract/v1`. It leaves the plugins out. It fails the job within one major, so from `1.0.0-rc.1` on, and is a report otherwise. What the policy lets a release add is in `rust/Cargo.toml`'s `cargo-semver-checks` lints and `php/.roave-backward-compatibility-check.xml`. An ordinary night leaves it out |
| `packages` | The published crates on their `rust-version` and as `cargo package` verifies them, and every audit of advisories, whatever changed: `npm audit`, `cargo deny check advisories`, govulncheck and `composer audit` |
| `plugin` | A plugin generated with each Shop's console: the files that the languages share are compared, and each is built and tested |
| `browser` | `browser.yml` against every Forge with every renderer, in Chromium, with the trace. An ordinary night runs the Go and PHP Forges with React alone |
| `go-shop-lint` | golangci-lint on Go Shop, whose docs' samples are more than a hundred packages |
| `webkit` | A report: `browser.yml` against the same, in WebKit. An ordinary night runs the Rust Forge alone |
| `firefox` | A report: `browser.yml` against the Rust Forge with every renderer, in Firefox |
| `links` | A report: lychee with `lychee.toml` over the docs, the READMEs, the changelog and the community files. A dead link turns the job red and never the run |

The benchmarks of the Rust and the PHP Forge run by hand. Their READMEs have the commands, and Rust's has those that profile a case. A case added to one goes into the other under the same name. The thresholds of a comparison are in `rust/examples/demo/benches/panel/report.rs`.
