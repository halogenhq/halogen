# The repository's structure (2026-12-21)

The audit behind D86 and P79: the layout of the monorepo on `main` at `2d2b846670`, measured with `git ls-tree` and line counts, against comparable repositories that span languages and each ecosystem's documented conventions. Nothing was moved or built for it.

## Baseline

- **Size:** 12,791 tracked files, 95.4 MB. By tree: `go` 5,034, `rust` 4,979, `conformance` 1,092, `packages` 808, `docs` 673, `roadmap` 108.
- **Bundle copies:** 4,726 files, 37% of the repository, are the two byte-identical copies of the React bundle, `rust/halogen-react/dist` and `go/react/dist`, each 2,363 files and 9.1 MB.
- **Root:** 29 entries. Filament's `neo-ui-improvements` has 51, oxc 42, Biome 40.
- **The largest units:**

| Unit | Files | Source lines | For comparison |
|---|---|---|---|
| `rust/halogen` | 637 | 226,597, plus 20,693 of tests | laravel-rust's largest crate, `http`, has 49,347; its facade 25,073 |
| The Go root package | 203 | 62,926, plus 18,897 of tests | Laravel Go's root package: 37 files, 9,742 lines |
| `go/form` | 57 | 15,307 | |
| `packages/react/src` | 365 | 45,999 | |
| `packages/core/src` | 107 | 26,516 | |
| `halogen-schema`, `halogen-macros` | 102, 71 | 21,686, 20,202 | |

- **Open pull requests on the day:** nine, every one of which edits `CHANGELOG.md`. Seven edit Go's root files, seven the docs, six `packages/`, six the Go Forge, five the Rust Forge and five phase specs.
- **`release/0.5`** is 50 commits ahead of the merge base and 94 behind `main`; fixes reach it as pairs of pull requests.
- **The website** mounts `docs/` of `main` and of the release branch as submodules.

## Clear wins

1. **The npm packages ship without a license.** The tarballs of `@halogenhq/core@0.4.1` and `@halogenhq/react@0.4.1` hold only `README.md`. npm packs a LICENSE that sits in the package's folder, and none did, while each crate and the Go module carry one.
2. **The Cargo workspace's members by glob.** 29 of its 37 hand-written members were Shop's docs crates. The Cargo guide recommends globs "to minimize churn".
3. **A README for `conformance/`:** 1,092 files in 9 folders had none, where `contract/` and Filament's `conformance/` have one.
4. **One name pattern for Halogen's skills.** `writing-laravel-rust-packages` pairs with `writing-halogen-go-packages` and reads like the framework's own `writing-laravel-rust-apps`.
5. **Dead references and leftover names.** `neutrality:check` excludes `go/vue` and `go/svelte`, which don't exist. AGENTS.md's Go layout leaves out `go/ability` (22 importers) and `go/testdata`. Two generator stubs carry "edition" in their names. `packages/react`'s `watch` script writes into `rust/halogen-react/dist`, so a renderer script names one language. A comment in `ci.yml` sits above the wrong job.
6. **One list of languages in the tooling's data (D85).** The copies are written out in ten places: four npm scripts, `.gitattributes`, `actions/build-copies`, `build.yml`, the `cp` lines of three CI jobs, `scripts/docs.mjs` and AGENTS.md's table. `conformance/http/case.schema.json` has fixed `rust` and `go` properties, where the parity files use a `language` field, and the browser suite says `backend` and `HALOGEN_BACKEND` where D85 says `language`. No tool of npm, Cargo or Go copies files between them, so one data file read by one script replaces four shell one-liners without adding machinery.
7. **The community files in one folder.** `CODE_OF_CONDUCT.md` and `SECURITY.md` sit at the root, `CONTRIBUTING.md` and `SUPPORT.md` in `.github/`. GitHub reads all four from `.github/`.

## Choices

- **The Forge's and Shop's neutral half lives in the Rust tree.** `go/examples/demo/public/build` links to the Rust Forge's, Go's tests read the Rust Forge's theme and schema files, the Go Forge embeds a CI copy of the Rust Forge's catalogs, its README sends readers to the Rust one for the domain, the logins and the coverage map, and 57 more files are byte-identical across both trees outside the Copies table. PHP's Forge would read the Rust tree too. Options: keep it; move the neutral half to top-level `examples/forge` and `examples/shop`, with each language's app where it is; or one self-contained demo per language, as Filament's branch has.
- **The docs checker lives in Rust Shop.** `rust/examples/shop/tests/docs_pages.rs`, 1,595 lines and 19 tests over all three docs areas, compares Go against Rust in three tests and reimplements Fumadocs' include rules, which `scripts/docs.mjs` already calls through Fumadocs' own `remarkInclude`. The CI docs job installs Rust and builds Shop to lint Markdown.
- **`CHANGELOG.md` is the conflict hotspot.** Every open pull request edits it; since 2026-12-14, 1,050 commits touched it, and `main` holds 836 merges of `origin/main` into a branch against 745 merged pull requests. Options: keep it; Craft's `changelog.policy: auto`, which reads each pull request's "Changelog Entry" section and groups the entries by `.github/release.yml`, with Craft already the release tool; or fragment files, as changie (Pulumi) and Changesets (Biome).
- **PHP and Packagist.** Packagist reads `composer.json` at a repository's root. Laravel splits `src/Illuminate/*` into read-only `illuminate/*` repositories with splitsh-lite, Filament splits `packages/*` on every tag, and Filament's branch keeps `laravel-php/filament/composer.json` in a folder. Options: `php/` in the monorepo split to a read-only repository on each tag; a root `composer.json` that excludes every other folder from its archive; or a repository of its own.
- **CI writes out each language by hand:** twelve jobs across `ci.yml`, `full.yml`, `laravel.yml` and `bench.yml`, and nine branches on `backend == 'rust'` in `e2e.yml` and `use-forge`. `uses:` takes no expression, so the standard shape is one reusable workflow per language, called with inputs.
- **The copy commits.** `main` has 262 "build: copy" commits, changing 392 files each on average as the chunks' hashes change, past git's rename detection limit of 4,622 files; GitHub reports 711 MB for a 95 MB tree. Options: on every push, as today; nightly and by hand; or on release branches alone, which breaks `go get @main` and the plugins that build on `main`.
- **Splitting `rust/halogen`.** laravel-rust is a facade over 16 crates, while Halogen's modules depend on each other both ways (resource and form 83 and 28 references, action and form 37 and 35, resource and table 72 and 39, panel and resource 30 and 21). A split waits until those seams are cut, and only where measured build times ask for it.
- **The Go root package,** 6.5 times Laravel Go's. go.dev's layout guide keeps packages in `internal` where it can. Moving the engine to `go/internal/engine` breaks no import path and conflicts with most open pull requests, so it goes one cluster of files a pull request, in a quiet window: resource (17 files), assistant (12), plugin (11), tools (7).
- **The Forge's folder** is `demo`, as its crate, its Go module and demo.halogenhq.dev are, while the docs say The Forge. A bare "forge" in a Laravel repository reads as Laravel Forge.
- **The account area** is `halogen::auth` in Rust and `accounts` in Go, where Go can't take `auth` beside `go.laravel.com/auth` without an alias.
- **One AGENTS.md for every language.** The root file mixes Rust's and Go's commands, names and rules, and PHP would add a third set. agents.md's rule is that the nearest file wins, and Filament's branch keeps an AGENTS.md in each language's folder.
- **The roadmap** stays in the repository: the lanes and 67 files of code and skills cite its decisions. Biome, oxc, Pulumi and Playwright keep none in their code repositories, and rust-lang and Kubernetes keep proposals in repositories of their own.

## Right as it is

- **`rust/`, `go/` and later `php/` at the top,** the values of D85's `language`. Go's tag prefix is its folder, so `go/` is fixed once `go/v0.5.0` is tagged.
- **Two committed bundle copies.** `go:embed` can't reach outside the module or through a link, module zips skip links, Cargo packs only the package's folder, and a git dependency or a Go pseudo-version builds from the commit, with no Node.
- **Go's copies in four packages,** since `go:embed` reads only its package's folder and the dev server's 3.9 MB `docs.json` must stay behind its build tag.
- **`go/LICENSE` without `.md`,** the one name the go command adds to a module from the repository's root.
- **The Go examples as nested modules** named `demo`, `shop` and `redirects`: module zips skip folders with a `go.mod`, and one `go.work` needs distinct names.
- **`go/tools` with `tool` directives,** how Go pins tools.
- **31 public Go packages and 55 internal ones,** against Laravel Go's 73 and 37.
- **`halogentest` and an always compiled `halogen::testing`,** as Laravel Go's `eventtest` and laravel-rust's `pub mod testing`.
- **29 Rust Shop docs crates,** split for CI's memory, not by URL.
- **`docs/` and Shop's paths,** which the site reads on both branches and 526 pages include by path.
- **The empty lists** of known-missing and accepted differences, which a third language fills.
- **`packages/` for npm,** as Playwright, Biome and oxc name it.
- **`.craft.yml` and `art/` at the root,** where Craft requires the first.
- **Skills at the root and in each language's folder,** by agents.md's nearest-file rule.
- **`snapshots.yml` and `update-snapshots.yml`,** split by their tokens' privileges.
- **`conformance/browser`,** where Filament keeps its browser suite too.
- **Rust's and Go's module names mirror each other** in every area but the account area.

## Sources

- Filament's branch: <https://github.com/filamentphp/filament/tree/neo-ui-improvements>, its [split workflow](https://github.com/filamentphp/filament/blob/neo-ui-improvements/.github/workflows/monorepo-split.yml), and Laravel's [`bin/split.sh`](https://github.com/laravel/framework/blob/13.x/bin/split.sh)
- <https://github.com/laravel/rust-framework>, <https://github.com/laravel/go-framework>, <https://github.com/encoredev/encore>, Pulumi's [`sdk/`](https://github.com/pulumi/pulumi/tree/master/sdk) and [`changelog/`](https://github.com/pulumi/pulumi/tree/master/changelog), Playwright's [packages](https://github.com/microsoft/playwright/tree/main/packages) and [Python repository](https://github.com/microsoft/playwright-python), <https://github.com/biomejs/biome>, <https://github.com/oxc-project/oxc>
- [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html), [Cargo's include and exclude](https://doc.rust-lang.org/cargo/reference/manifest.html#the-exclude-and-include-fields), [Go's module layout](https://go.dev/doc/modules/layout), [embed](https://pkg.go.dev/embed), [module zips](https://go.dev/ref/mod#zip-files), [npm's files](https://docs.npmjs.com/cli/v11/configuring-npm/package-json#files), [npm workspaces](https://docs.npmjs.com/cli/v11/using-npm/workspaces), [Packagist](https://packagist.org/about), [Composer's path repositories](https://getcomposer.org/doc/05-repositories.md#path)
- [Craft's changelogs](https://github.com/getsentry/craft/blob/HEAD/docs/src/content/docs/changelogs.md), [Craft's configuration](https://getsentry.github.io/craft/configuration), [agents.md](https://agents.md/), [GitHub's community health files](https://docs.github.com/en/communities/setting-up-your-project-for-healthy-contributions/creating-a-default-community-health-file)
