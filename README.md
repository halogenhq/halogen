# halogen-translatable

A [Halogen](https://github.com/halogenhq/halogen) panel's translatable fields, columns and entries over Spatie's [laravel-translatable](https://spatie.be/docs/laravel-translatable) for Laravel PHP, and its ports for [Laravel Rust](https://spatie.be/docs/laravel-translatable-rust) and [Laravel Go](https://github.com/spatie/laravel-translatable-go). Each locale's value goes through the model's own mutator, accessor and fallback, and Spatie's `TranslationHasBeenSetEvent` reaches the application's listeners, on a create, an edit, an import and in a list, a View page and an export alike.

| Language | Package |
|---|---|
| [Laravel Rust](rust/README.md) | `halogen-translatable` |
| [Laravel Go](go/README.md) | `github.com/halogenhq/halogen-translatable/go` |
| [Laravel PHP](php/README.md) | `halogen/translatable` |

## Installation

The plugin requires Halogen 0.6 on Laravel 0.5. The PHP package waits for the first release of Halogen for Laravel PHP.

```shell
cargo add halogen-translatable
go get github.com/halogenhq/halogen-translatable/go
composer require halogen/translatable
```

Each language's README has its setup, its settings, its compatibility and its tests.

## How it works

Halogen draws the fields, the **Content language** switcher, the lists in a locale and the "no translation in" filter, so the plugin has no frontend of its own and runs on every renderer. It is the panel's translation driver: Halogen hands it each locale that a save changes, on a copy of the record, and asks it for a record's value in the shown locale. The panel names the content locales, since Spatie keeps no list of allowed locales.

## Where the languages differ

- **How a panel takes it.** A plugin in Rust and Go, which registers the driver. In PHP the package is the driver alone, which the panel names with `translationDriver()`.
- **Which models it translates.** Those that `Translatable::model` names in Rust, since a driver can't name a type from its `TypeId`. Those with the `translatable.Model` methods in Go, and those that use `HasTranslations` in PHP.
- **What a create does.** Go and PHP set the locales on the new record before they insert it. Laravel Rust has no unsaved model for a package to change, so a Rust create inserts empty maps, then sets the locales on the created record and writes them with an update, in the create's transaction: its create events see the empty maps, and the update's events the translations.
- **What an export writes.** The accessor's text of each locale in Rust and Go. In PHP, what the column stores, as the edit form shows it.

## Releases

A tag `vX.Y.Z` releases the crate at that version, tags the Go module `go/vX.Y.Z` and is the PHP package's version on Packagist, once `CHANGELOG.md` has a section of it, the crate's manifest is at it, the crate and the module build and `composer.json` requires a release of Halogen.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the language's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose), and [Packagist's](https://packagist.org/apidoc#list-security-advisories) for a PHP package, which takes the advisory that the repository publishes on GitHub.

## License

Licensed under the [MIT license](LICENSE).
