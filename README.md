# halogen-media-library

The Media library plugin of [Halogen](https://github.com/halogenhq/halogen) panels.

| Edition | Package |
|---|---|
| [Laravel for Rust](rust/README.md) | `halogen-media-library` |
| [Laravel for Go](go/README.md) | `github.com/halogenhq/halogen-media-library/go` |

An edition's README has its installation, its settings and its tests.

## Frontend

`ui/src` has the plugin's custom elements, plain ES modules that need no bundler, and `ui/resources` the schemas of their props. Both are copied into each edition, which embeds and publishes them:

```shell
cd ui
npm install
npm test
npm run build
```

`npm test` checks the elements against the element contract with `@halogenhq/conformance`, and `npm run build` makes the copies. Commit them, since CI compares them with `ui`.

## Releases

Every package has the plugin's version, and one tag releases them all:

```shell
git tag v0.1.0
git push origin v0.1.0
```

The `release` workflow publishes nothing unless `CHANGELOG.md` has a section of the version, each manifest that carries a version is at it, and every package builds.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the edition's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), and [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose).

## License

Licensed under the [MIT license](LICENSE).
