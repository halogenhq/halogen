# halogen-settings

Typed groups of settings for a [Halogen](https://github.com/halogenhq/halogen) panel's settings page and the application's own code, in one table behind the application's cache. A group is a struct of yours. A page edits it through the plugin's store, and your code reads it with one typed call.

| Language | Package |
|---|---|
| [Laravel Rust](rust/README.md) | `halogen-settings` |
| [Laravel Go](go/README.md) | `github.com/halogenhq/halogen-settings/go` |

## Installation

The plugin requires Halogen 0.6 on Laravel 0.5.

```shell
cargo add halogen-settings
go get github.com/halogenhq/halogen-settings/go
```

Each language's README has its use, its compatibility and its tests.

## Features

- **No lost save.** The page reads the group's row and checks each save against its revision, read with the row locked, so a save that another overtook merges in the form, field by field.
- **A cache that stays right.** The cache serves the application's own reads. A save puts the group there once it commits, and a read fills a missing entry without ever replacing one, so a read that raced a save can't bring old values back.
- **Secrets stay secret.** A field of Halogen's `Secret` type is never sent to the browser, a blank input keeps it, the activity log masks it, and the table and the cache hold it encrypted with the application's key.
- **A new field needs no migration.** A field that the stored group lacks takes its default, in a nested struct too, and a stored value that the struct doesn't declare stays for a release that is rolled back.
- **A group for each tenant**, when the page's store is the tenant's. The application's group is every tenant's, so its page is for the application's own staff.

The plugin adds a table and no component of its own, so it runs on every renderer.

## Releases

A tag `vX.Y.Z` releases the crate at that version and tags the Go module `go/vX.Y.Z`, once `CHANGELOG.md` has a section of it, the manifest is at it and both build.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the language's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), and [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose).

## License

Licensed under the [MIT license](LICENSE).
