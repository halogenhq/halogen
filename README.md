# halogen-health

The application's health checks on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's [laravel-health](https://spatie.be/docs/laravel-health) for Laravel PHP, and its ports for [Laravel Rust](https://spatie.be/docs/laravel-health-rust) and [Laravel Go](https://spatie.be/docs/laravel-health-go). Each check has a card with its last result, a table keeps the runs before it, and **Run checks** runs them again, five times a minute at most for each user. The sidebar counts the checks that need attention, and so does a card on the home dashboard.

| Language | Package |
|---|---|
| [Laravel Rust](rust/README.md) | `halogen-health` |
| [Laravel Go](go/README.md) | `github.com/halogenhq/halogen-health/go` |
| [Laravel PHP](php/README.md) | `halogen/health` |

## Installation

The plugin requires Halogen 0.6 on Laravel 0.5. The PHP package waits for the first release of Halogen for Laravel PHP.

```shell
cargo add halogen-health
go get github.com/halogenhq/halogen-health/go
composer require halogen/health
```

Each language's README has its setup, its settings, its compatibility and its tests.

The plugin draws with Halogen's own pages, widgets and tables, so it has no frontend of its own and runs on every renderer. It speaks English and Vietnamese, the same in each language.

## Where the languages differ

- **Who sees and runs the checks.** In Rust and Go the user's model answers, and the checks go by the names `HealthPolicy::view` and `RunHealthChecks::authorize`, which the panel lists among its abilities and a roles plugin grants. In PHP the application's gate answers `viewHealth` and `runHealthChecks`.
- **Where the checks are registered.** The plugin takes them in Rust and Go. In PHP it reads those that the application registers with laravel-health.
- **Where the runs are kept.** Each language keeps them in its own package's table, `health_history` in Rust and `health_check_result_history_items` in Go and PHP. The Go port keeps its results in the cache by default, which holds no history, so the Go module makes the port's database store the first one, as it is in Rust and PHP.

## Releases

A tag `vX.Y.Z` releases the crate at that version, tags the Go module `go/vX.Y.Z` and is the PHP package's version on Packagist, once `CHANGELOG.md` has a section of it, the crate's manifest is at it, the crate and the module build and `composer.json` requires a release of Halogen.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the language's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose), and [Packagist's](https://packagist.org/apidoc#list-security-advisories) for a PHP package, which takes the advisory that the repository publishes on GitHub.

## License

Licensed under the [MIT license](LICENSE).
