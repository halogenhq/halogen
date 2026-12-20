# halogen-tags

Spatie's tags in a [Halogen](https://github.com/halogenhq/halogen) panel, over [laravel-tags](https://spatie.be/docs/laravel-tags-rust) for Laravel Rust and [its Go port](https://github.com/spatie/laravel-tags-go). A field writes the tags of one type of a record, a column, an entry and a filter read them, and a page of each type lists its tags with how many records carry them, renames one in each language, keeps their order and deletes one.

| Language | Package |
|---|---|
| [Laravel Rust](rust/README.md) | `halogen-tags` |
| [Laravel Go](go/README.md) | `github.com/halogenhq/halogen-tags/go` |

Neither package has a release yet. Each language's README has its installation from this repository, its settings and its tests.

The field is a custom element that imports no framework, so it runs on every renderer, and the pages draw with Halogen's own list and actions. Every word that the plugin shows is a key of its catalog, `lang/en.json` and `lang/vi.json`, the same in Rust and Go.

## What it does differently from Filament's plugin

- **A field writes one type, always**, the one that it names or the untyped tags, so a tag of another type, such as a role, is never attached through it.
- **A tag is its ID.** A field keeps each tag by its ID and shows its name in the reader's locale, so a rename or a missing translation never creates a tag again.
- **A new tag is an ability.** A field creates one only for a user whom its `creates_tags_for` or `CreatesTagsFor` allows, and the others choose among the tags that exist.
- **Suggestions are searched** in the field's type, in the reader's locale, a page at a time, rather than sent whole with the page.
- **A filter** keeps the records with any, or every, of the chosen tags, and a tag of another type in the URL filters by nothing.
- **A page for each type** that the panel names, which Filament has none of, for the users whom the application's `TagsUser` or `tags.User` lets.

## Tenants

Spatie's tags have no tenant column, so under a tenant each type is the tenant's own, stored as `topic:Publication:3` from the tenant's model and key, and the untyped tags under `Publication:3`. A tenant's identity rather than its slug keeps its tags when the slug changes. A type that every tenant shares, such as `language`, is named with `shared_type` or `SharedType`, and the untyped tags with `shared_untyped` or `SharedUntyped`. The field, the filter and the page follow the same type.

## Where Rust and Go differ

| | Rust | Go |
|---|---|---|
| The assignments' table | Spatie's `Config`, from the application's configuration | `TAGS_TABLE` and `TAGS_MORPH_NAME` in the process's environment, as the port reads them, since it exports no configuration |
| A deleted owner's tags | Spatie's listener of the model's `Deleted` event | A listener of `model.Deleted` in the delete's transaction, which calls the port's `DetachAll` |
| Another language than English and Vietnamese | Waits on [laravel/rust-framework#1293](https://github.com/laravel/rust-framework/issues/1293) | The application gives the plugin's catalog each locale's messages, as the [Go README](go/README.md#languages) shows |

## What it leaves out

- **Merging two tags**, which neither package does and which would rewrite `taggables` behind Spatie's back.
- **Two saves that create the same new tag at once**, which Spatie says it can't stop either.

## The element

`ui/` holds the field's element, its stylesheet, its props' schema and the catalog, which `npm run build` copies into each language's package:

```shell
cd ui
npm ci
npm test
npm run build
```

`npm test` runs the element against Halogen's element contract and its own behavior, with no renderer. CI fails when a language's copy isn't what `ui/` builds, and when a stylesheet names a color rather than a design token.

## Releases

A tag `vX.Y.Z` releases the crate and the Go module at that version, once `CHANGELOG.md` has a section of it, the manifest is at it and both build.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the language's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), and [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose).

## License

Licensed under the [MIT license](LICENSE).
