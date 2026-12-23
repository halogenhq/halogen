# halogen-tags

Spatie's tags in a [Halogen](https://github.com/halogenhq/halogen) panel, over Spatie's laravel-tags for each language: [Rust](https://spatie.be/docs/laravel-tags-rust), [Go](https://github.com/spatie/laravel-tags-go) and [PHP](https://spatie.be/docs/laravel-tags). A field writes the tags of one type of a record, a column, an entry and a filter read them, and a page of each type lists its tags with how many records carry them, renames one in each language, keeps their order and deletes one.

| Language | Package |
|---|---|
| [Laravel Rust](rust/README.md) | `halogen-tags` |
| [Laravel Go](go/README.md) | `github.com/halogenhq/halogen-tags/go` |
| [Laravel PHP](php/README.md) | `halogen/tags` |

## Installation

The plugin requires Halogen 0.6 on Laravel 0.5. The PHP package waits for the first release of Halogen for Laravel PHP.

```shell
cargo add halogen-tags
go get github.com/halogenhq/halogen-tags/go
composer require halogen/tags
```

Each package embeds the field's element, so an application installs nothing from npm. Each language's README has its setup, its settings and its tests.

The field is a custom element that imports no framework, so it runs on every renderer, and the pages draw with Halogen's own list and actions. The plugin speaks English and Vietnamese, the same in each language.

## What it does differently from Filament's plugin

- **A field writes one type, always**, the one that it names or the untyped tags, so a tag of another type, such as a role, is never attached through it.
- **A tag is its ID.** A field keeps each tag by its ID and shows its name in the reader's locale, so a rename or a missing translation never creates a tag again.
- **A new tag is an ability.** A field creates one only for a user whom its `creates_tags_for`, `CreatesTagsFor` or `createsTagsFor` allows, and the others choose among the tags that exist.
- **Suggestions are searched** in the field's type, in the reader's locale, a page at a time, rather than sent whole with the page.
- **A filter** keeps the records with any, or every, of the chosen tags, and a tag of another type in the URL filters by nothing.
- **A page for each type** that the panel names, which Filament has none of, for the users whom the application's `TagsUser`, `tags.User` or tag policy lets.

## Tenants

Spatie's tags have no tenant column, so under a tenant each type is the tenant's own, stored as `topic:Publication:3` from the tenant's model and key, and the untyped tags under `Publication:3`. A tenant's identity rather than its slug keeps its tags when the slug changes. A type that every tenant shares, such as `language`, is named with `shared_type`, `SharedType` or `sharedTypes`, and the untyped tags with `shared_untyped`, `SharedUntyped` or `sharedUntyped`. The field, the filter and the page follow the same type.

## Where the languages differ

| | Rust | Go | PHP |
|---|---|---|---|
| Spatie's settings | Spatie's `Config`, from the application's configuration | `TAGS_TABLE` and `TAGS_MORPH_NAME` in the process's environment, as the port reads them, since it exports no configuration | `config/tags.php` |
| Spatie's migrations | The plugin brings them, with an index of the tags' order | As in Rust | The application publishes them |
| A deleted owner's tags | Spatie's listener of the model's `Deleted` event | A listener of `model.Deleted` in the delete's transaction, which calls the port's `DetachAll` | Spatie's `HasTags` trait |
| A page of a type | The plugin's `TagsPage` | The plugin's `NewPage` | A `TagResource` that the application extends and lists |
| Who manages the tags | `TagsUser` | `CanManageTags` | The policy of the tag's model |

## What it leaves out

- **Merging two tags**, which none of the packages does and which would rewrite `taggables` behind Spatie's back.
- **Two saves that create the same new tag at once**, which Spatie says it can't stop either.

## The element

`ui/` holds the field's element, its stylesheet, its props' schema and the plugin's translations, which `npm run build` copies into each language's package:

```shell
cd ui
npm ci
npm test
npm run build
```

`npm test` runs the element against Halogen's element contract and its own behavior, with no renderer. CI fails when a language's copy isn't what `ui/` builds, and when a stylesheet names a color rather than a design token.

## Releases

A tag `vX.Y.Z` releases the crate at that version, tags the Go module `go/vX.Y.Z` and is the PHP package's version on Packagist, once `CHANGELOG.md` has a section of it, the crate's manifest is at it, the crate and the module build and `composer.json` requires a release of Halogen.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the language's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose), and [Packagist's](https://packagist.org/apidoc#list-security-advisories) for a PHP package, which takes the advisory that the repository publishes on GitHub.

## License

Licensed under the [MIT license](LICENSE).
