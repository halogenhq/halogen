# halogen-settings

Typed groups of settings for a [Halogen](https://github.com/halogenhq/halogen) panel's settings page and the application's own code. In Rust and Go a group is a struct of yours, which the plugin keeps in one table behind the application's cache. In PHP it is a class of Spatie's [laravel-settings](https://github.com/spatie/laravel-settings), and the plugin adds the page.

| Language | Package |
|---|---|
| [Laravel Rust](rust/README.md) | `halogen-settings` |
| [Laravel Go](go/README.md) | `github.com/halogenhq/halogen-settings/go` |
| [Laravel PHP](php/README.md) | `halogen/settings` |

## Installation

The plugin requires Halogen 0.6 on Laravel 0.5. The PHP package waits for the first release of Halogen for Laravel PHP.

```shell
cargo add halogen-settings
go get github.com/halogenhq/halogen-settings/go
composer require halogen/settings
```

Each language's README has its use, its compatibility and its tests.

## Features

- **No lost save.** The page reads the stored group and checks each save against its version, read with the rows locked, so a save that another overtook merges in the form, field by field.
- **Secrets stay secret.** A secret is never sent to the browser, a blank input keeps it, the activity log masks it, and the table and the cache hold it encrypted with the application's key.
- **A new field takes its default.** The page works before anything stores the field, and a stored value that the group doesn't declare stays for a release that is rolled back.
- **A group for each tenant**, where you ask for it. The application's group is every tenant's, so its page is for the application's own staff.

The plugin has no component of its own, so it runs on every renderer.

## Where the languages differ

- **What keeps the settings.** Rust and Go have a table of the plugin's, with a row for each group. PHP has laravel-settings' repositories, with a row for each property, and its settings migrations, casts and locks.
- **What a secret is.** A field of Halogen's `Secret` type in Rust and Go. In PHP, a property that laravel-settings encrypts, whose field needs `password()`.
- **The cache.** In Rust and Go, a read that raced a save never brings old values back. In PHP the cache is laravel-settings' own, off unless you enable it, and such a read may keep the old values until the next save or the cache's `ttl`.
- **A field that nothing stored yet.** In PHP the page adds it, and the application's own `save()` needs a settings migration first.

## Releases

A tag `vX.Y.Z` releases the crate at that version, tags the Go module `go/vX.Y.Z` and is the PHP package's version on Packagist, once `CHANGELOG.md` has a section of it, the crate's manifest is at it, the crate and the module build and `composer.json` requires a release of Halogen.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the language's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose), and [Packagist's](https://packagist.org/apidoc#list-security-advisories) for a PHP package, which takes the advisory that the repository publishes on GitHub.

## License

Licensed under the [MIT license](LICENSE).
