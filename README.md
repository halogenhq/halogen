# halogen-media-library

The Media library plugin of [Halogen](https://github.com/halogenhq/halogen) panels, over Spatie's media library: a record's collections of files in its form, uploaded, reordered, renamed, cropped and deleted, their thumbnails in a list's column and on the View page, and a Media page that lists every collection's media.

| Language | Package |
|---|---|
| [Laravel Rust](rust/README.md) | `halogen-media-library` |
| [Laravel Go](go/README.md) | `github.com/halogenhq/halogen-media-library/go` |

## Installation

The plugin requires Halogen 0.6 on Laravel 0.5.

```shell
cargo add halogen-media-library
go get github.com/halogenhq/halogen-media-library/go
```

Each package embeds the plugin's frontend, so an application installs nothing from npm. Each language's README has its setup, its settings and its tests.

## Frontend

`ui/src` has the plugin's custom elements, plain ES modules that need no bundler, and `ui/resources` the schemas of their props. `ui/css` is the elements' stylesheet, which Tailwind compiles from the panel's design tokens into `ui/src`. `ui/lang/vi.json` has the translations of every text that the plugin shows, the elements' and the pages'. Rust and Go embed and publish copies of them:

```shell
cd ui
npm install
npm test
npm run build
```

`npm test` checks the elements against the element contract with `@halogenhq/conformance`, and their behavior. `npm run build` compiles the stylesheet, then makes the copies. Commit them, since CI compares them with `ui`.

## Releases

A tag `vX.Y.Z` releases the crate at that version and tags the Go module `go/vX.Y.Z`, once `CHANGELOG.md` has a section of it, the manifest is at it and both build.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the language's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), and [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose).

## License

Licensed under the [MIT license](LICENSE).
