# Halogen Tags

Spatie's tags in a [Halogen](https://halogenhq.dev) panel, for both editions: a field that writes the tags of one type of a record, a column, an entry and a filter that read them, and a page of each type's tags.

- [Rust](rust/README.md): the crate `halogen-tags`, over `spatie-laravel-tags`.
- [Go](go/README.md): the module `github.com/halogenhq/halogen-tags/go`, over `github.com/spatie/laravel-tags-go`.

## What it does differently from Filament's plugin

- A field writes the type that it names, or the untyped tags, and never attaches a tag of another type by its name.
- A field keeps each tag by its ID and shows its name in the reader's locale, so a rename or a missing translation never creates a tag again.
- A new tag is created only for a user whom the field lets, and the others choose among the tags that exist.
- Suggestions are searched by the field's type in the reader's locale, a page at a time, rather than sent whole with the page.
- A filter keeps the records with any, or every, of the chosen tags, and a tag of another type in the URL filters by nothing.
- A page of each type lists its tags with how many records carry them, renames a tag in each language, keeps their order and deletes one, which takes it off every record.
- Under a tenant, each type is the tenant's own, since Spatie's tags have no tenant column, unless the plugin shares it.

## License

MIT. See [LICENSE](LICENSE).
