# Halogen Tags

Spatie's tags in a [Halogen](https://halogenhq.dev) panel, for both editions: a field that writes the tags of one type of a record, and a column, an entry and a filter that read them.

- [Rust](rust/README.md): the crate `halogen-tags`, over `spatie-laravel-tags`.
- [Go](go/README.md): the module `github.com/halogenhq/halogen-tags/go`, over `github.com/spatie/laravel-tags-go`.

## What it does differently from Filament's plugin

- A field writes the type that it names, or the untyped tags, and never attaches a tag of another type by its name.
- A field keeps each tag by its ID and shows its name in the reader's locale, so a rename or a missing translation never creates a tag again.
- A new tag is created only for a user whom the field lets, and the others choose among the tags that exist.
- Suggestions are searched by the field's type in the reader's locale, a page at a time, rather than sent whole with the page.

## License

MIT. See [LICENSE](LICENSE).
