# Contributing

Ask before a big change, in [Discussions](https://github.com/halogenhq/halogen/discussions). Add what users will notice to `CHANGELOG.md`, under `Unreleased`.

## Run the tests

The tests use SQLite unless you name another database.

PHP, with the `gd` extension: `composer.json` is at the root of the repository, and the checks run in `php/`.

```shell
composer install
cd php
vendor/bin/pint
vendor/bin/phpstan analyse
vendor/bin/phpunit
DB_CONNECTION=pgsql DB_DATABASE=media vendor/bin/phpunit
```

Rust, in `rust/`:

```shell
cargo clippy --all-targets --features database-sqlite -- -D warnings
cargo test
DATABASE_URL=postgres://127.0.0.1/media cargo test
```

Go, in `go/`:

```shell
go vet ./...
go test ./...
DATABASE_URL=postgres://127.0.0.1/media go test ./...
```

## Change the frontend

`ui/` holds the upload field, the thumbnails, their styles and the translations. After a change there, run:

```shell
cd ui
npm ci
npm test
npm run build
```

The build copies the result into `php/`, `rust/` and `go/`. Commit the copies, and don't edit them by hand. CI checks that they match.

## Release

1. Set the version in `rust/Cargo.toml` and `rust/Cargo.lock`, and give `CHANGELOG.md` a section for it, such as `## [1.2.3]`.
2. Merge to `main`, then push the tag:

```shell
git tag v1.2.3
git push origin v1.2.3
```

The `release` workflow publishes the crate and tags the Go module `go/v1.2.3`. Packagist reads the PHP package from the tag. The workflow publishes nothing if the changelog or the version doesn't match, if `Cargo.toml` patches a dependency, or if a package doesn't build.
