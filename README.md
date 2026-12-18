# halogen-health

The application's health checks on a page of a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's [laravel-health](https://spatie.be/docs/laravel-health-rust) for Laravel for Rust and [its Go port](https://spatie.be/docs/laravel-health-go). Each check has a card with its last result, a table keeps the runs before it, and **Run checks** runs them again, five times a minute at most for each user. The sidebar counts the checks that need attention, and so does a card on the home dashboard.

| Edition | Package |
|---|---|
| [Laravel for Rust](rust/README.md) | `halogen-health` |
| [Laravel for Go](go/README.md) | `github.com/halogenhq/halogen-health/go` |

Neither package has a release yet. An edition's README has its installation from this repository, its settings, its compatibility and its tests.

The plugin draws with Halogen's own pages, widgets and tables, so it has no frontend of its own and runs on every renderer. Its texts are in its catalog, in English and Vietnamese, the same in both editions. Its checks go by the same names in both editions too, `HealthPolicy::view` and `RunHealthChecks::authorize`, which the panel lists among its abilities and a roles plugin grants.

The editions differ where Spatie's packages do. Each keeps its runs in its own package's table, `health_history` in Rust and `health_check_result_history_items` in Go. The Go port keeps its results in the cache by default, which holds no history, so the Go edition makes the port's database store the first one, as the crate's default is.

## Releases

A tag `vX.Y.Z` releases the crate and the Go module at that version, once `CHANGELOG.md` has a section of it, the manifest is at it and both build. The first one follows Halogen 0.5.0, which the crate requires.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the edition's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), and [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose).

## License

Licensed under the [MIT license](LICENSE).
