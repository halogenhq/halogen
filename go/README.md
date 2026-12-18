# halogen-media-library

The Media library plugin of [Halogen](https://github.com/halogenhq/halogen) panels.

## Installation

Add the module to your application:

```shell
go get github.com/halogenhq/halogen-media-library/go
```

Then add the plugin to the panel, in `admin/panel.go`:

```go
import example "github.com/halogenhq/halogen-media-library/go"

halogen.NewPanel("admin", viewPanel).
	Plugins(example.New[models.User]())
```

The panel installs the rest: the plugin's settings and its migrations, once for the application, whichever of its panels list the plugin.

## Configuration

`Install` reads each field of `Config` from an environment variable of its own, such as `MEDIA_LIBRARY_ENABLED`, into the application's services. The settings hold for every panel of the application, and `example.ConfigOf(ctx)` returns them.

## Migrations

The plugin's tables come from its migrations in `go/migrations`, which `Install` adds to the application's, so the application's `migrate` creates them with its own, in the order of their names. They run on the application's engine, whichever it is, and CI runs the tests on SQLite, PostgreSQL, MySQL and MariaDB.

## Compatibility

| github.com/halogenhq/halogen-media-library/go | halogenhq.dev/halogen |
|---|---|
| v0.1.0 | v0.0.0-20261216213021-4bf327af4907 |

`go list -m halogenhq.dev/halogen` prints the version that a release was built and tested on. The `compatibility` workflow runs the [plugin directory](https://github.com/halogenhq/plugins)'s check on it, and on each later Halogen release that is compatible with it.

## Development

`dist` and `resources/js` are copies of what `ui` builds. The tests run on SQLite in memory, or on the database that `DATABASE_URL` names:

```shell
cd go
go vet ./...
go test ./...
DATABASE_URL=postgres://127.0.0.1/example go test ./...
DATABASE_URL=mysql://root@127.0.0.1/example go test ./...
DATABASE_URL=mariadb://root@127.0.0.1/example go test ./...
```

The `release` workflow tags the module `go/vX.Y.Z` on the commit of the plugin's tag, and the Go module proxy fetches it from there.

## License

Licensed under the [MIT license](../LICENSE).
