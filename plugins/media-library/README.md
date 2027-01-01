# Halogen Media Library

Upload images and files to the records of your [Halogen](https://halogenhq.dev) panel, with [Spatie's laravel-medialibrary](https://spatie.be/docs/laravel-medialibrary).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/media-library/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/media-library/cover-light.webp" alt="The Photos page: three meetup photos, each with its name, its thumbnail, its owner, its collection and its size">
</picture>

- A field to upload, reorder, rename, crop and delete files, and to reuse a file of another record.
- An alternative text, a caption, a credit and texts of your own for each file, in several languages if you need them.
- Images in lists and on record pages.
- Private files behind links that expire.
- A page to search and manage the files of every record.

## Install

| Laravel | Command | Setup |
|---|---|---|
| PHP | `composer require halogen/media-library` | [Guide](php/README.md) |
| Rust | `cargo add halogen-media-library` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-media-library/go` | [Guide](go/README.md) |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/media-library`](https://github.com/halogenhq/halogen/tree/main/plugins/media-library) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-media-library` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE). The upload field is built with [Lit](https://lit.dev) and draws [Lucide](https://lucide.dev)'s icons, whose licenses each package carries in `dist/licenses.md`.
