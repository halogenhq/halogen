# halogen-settings

Typed groups of settings for a [Halogen](https://github.com/halogenhq/halogen) panel's settings page and the application's own code, in one table behind the application's cache. A group is a struct of yours. A page edits it through the plugin's store, and your code reads it with one typed call.

| Edition | Package |
|---|---|
| [Laravel for Rust](rust/README.md) | `halogen-settings` |
| [Laravel for Go](go/README.md) | `github.com/halogenhq/halogen-settings/go` |

Neither package has a release yet. An edition's README has its installation from this repository, its use and its tests.

- **No lost save.** The page checks each save against the group's revision, read with its row locked, so a save that another overtook merges in the form, field by field.
- **A cache that stays right.** A save puts the group in the cache once it commits, and a read fills a missing entry without ever replacing one, so a read that raced a save can't bring old values back.
- **Secrets stay secret.** A field of Halogen's `Secret` type is never sent to the browser, a blank input keeps it, the activity log masks it, and the table and the cache hold it encrypted with the application's key.
- **A new field needs no migration.** A field that the stored group lacks takes its default, and a stored value that the struct no longer declares stays for a release that is rolled back.
- **A group for each tenant**, when the page's store is the tenant's.

The plugin adds a table and no component of its own, so it runs on every renderer.

## Releases

A tag `vX.Y.Z` releases the crate and the Go module at that version, once `CHANGELOG.md` has a section of it, the manifest is at it and both build.

## Reporting a vulnerability

Report a vulnerability privately through the repository's security advisories, not in an issue. Once a release fixes it, the maintainers publish it in:

- Halogen's [plugin directory](https://github.com/halogenhq/plugins), through a pull request that adds it to `advisories.toml`, or an issue. `halogen:doctor --advisories` then warns the applications on an affected version.
- The database that the edition's tools read: [RustSec's](https://github.com/rustsec/advisory-db) for a crate, once it meets [the lower bounds of use](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md), and [Go's](https://go.dev/doc/security/vuln/) for a module, through an [issue](https://github.com/golang/vulndb/issues/new/choose).

## License

Licensed under the [MIT license](LICENSE).
