# halogen-translatable

A [Halogen](https://github.com/halogenhq/halogen) panel's translatable fields, columns and entries over Spatie's [laravel-translatable](https://spatie.be/docs/laravel-translatable-rust) for Laravel Rust and [its Go port](https://github.com/spatie/laravel-translatable-go). Each locale's value goes through the model's own mutator, accessor and fallback, and Spatie's `TranslationHasBeenSetEvent` reaches the application's listeners, on a create, an edit, an import and in a list, a View page and an export alike.

| Language | Package |
|---|---|
| [Laravel Rust](rust/README.md) | `halogen-translatable` |
| [Laravel Go](go/README.md) | `github.com/halogenhq/halogen-translatable/go` |

## Installation

The plugin requires Halogen 0.6 on Laravel 0.5.

```shell
cargo add halogen-translatable
go get github.com/halogenhq/halogen-translatable/go
```

Each language's README has its setup, its settings, its compatibility and its tests.

## How it works

Halogen draws the fields, the **Content language** switcher, the lists in a locale and the "no translation in" filter, so the plugin has no frontend of its own and runs on every renderer. It is the panel's translation driver: Halogen hands it each locale that a save changes, on a copy of the record, and asks it for a record's value in the shown locale. The panel names the content locales, since Spatie keeps no list of allowed locales.

Rust and Go differ where their frameworks do. A Go create sets the locales on the new record before it inserts it. Laravel Rust has no unsaved model for a package to change, so a Rust create inserts empty maps, then sets the locales on the created record and writes them with an update, in the create's transaction: its create events see the empty maps, and the update's events the translations. A Rust panel names its models with `Translatable::model`, since a driver can't name a type from its `TypeId`, where a Go model is translated by the `translatable.Model` methods that it implements.

## Releases

A tag `vX.Y.Z` releases the crate at that version and tags the Go module `go/vX.Y.Z`, once `CHANGELOG.md` has a section of it, the manifest is at it and both build.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the language's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), and [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose).

## License

Licensed under the [MIT license](LICENSE).
