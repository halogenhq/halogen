---
title: Publishing a Plugin
description: Package a plugin for other applications, include its browser assets and migrations, and check the release before publishing.
type: how-to
related:
  - extending/build-a-plugin
  - extending/plugins
  - extending/asset-modules
  - extending/themes
---

:::rust
Package Maintenance Banner as a crate that any panel can install with its own user type.

```shell
laravel make:halogen-plugin MaintenanceBanner --crate --element --repository https://github.com/acme/halogen-maintenance-banner
```

Replace the sample URL with your repository. The generator writes a repository under `packages/halogen-maintenance-banner`. Keep the crate in `rust/` and browser sources in `ui/`. Use `--vendor acme` to prefix a community package name. Add `--migration` for a plugin with its own table. Omit `--element` to target the panel's renderer.
:::

:::go
Generate a standalone module for Maintenance Banner. Use the repository URL where you intend to release it. The module path ends in `/go`.

```shell
laravel make:halogen-plugin MaintenanceBanner --module --element --repository https://github.com/acme/halogen-maintenance-banner
```

Work under `packages/halogen-maintenance-banner`. The module lives in `go/` and browser sources in `ui/`. Use `--vendor acme` for a community prefix and `--migration` for a table. Without `--element`, the generated module targets the panel's renderer.
:::

## Support any panel

:::rust
Implement `Plugin<U, P>` over the user and panel ID. Register the service provider through `providers`. Discover the crate's configuration there so the application can supply the message.

Keep `BUNDLE` from the generated crate, defined with `laravel::embed!("dist")`. Set `MAINTENANCE_BANNER` to show a message. Its absence leaves the hook out.

Set `VERSION` from `CARGO_PKG_VERSION` for the doctor and `MANIFEST_DIR` from `CARGO_MANIFEST_DIR` for props checks. Set `SCHEMA` to the version the browser bundle implements. Give each asset module the same literal version.
:::

:::go
Parameterize the constructor over `auth.Authenticatable`. Have `Install` register the message as a service. Read it when the hook builds its props. Register the hook and assets on each panel.

Set `MAINTENANCE_BANNER_MESSAGE` in the environment. An empty message hides the hook.

Keep `Schema` equal to the version the browser bundle implements. Pass that number to every asset module. The doctor reads the package release from the binary's module information.
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/6]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/banner/plugin.go#extending/publish-a-plugin/6]{meta='title="go/plugin.go"'}

## Use the application's types [#make-it-generic-over-the-applications-user]

:::rust
For announcements, put the publishing decision on `AnnouncementsUser`. Let the application implement the trait and keep the policy and resource generic.
:::

:::go
Declare a `User` interface with `CanPublishAnnouncements`. Use the same constraint for the constructor, resource and policies. The host decides which users may publish.
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/7]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/announcements/plugin.go#extending/publish-a-plugin/7]{meta='title="go/plugin.go"'}

:::rust
If the application owns the table, define the smallest model trait the resource needs. Here `TagModel` supplies the typed name column and route key. The host maps its `Tag` to that trait.
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/model-of-the-application]{meta='title="rust/src/lib.rs"'}

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/application-tag-model]{meta='title="src/admin/tags.rs"'}

## Ship the plugin's tables

:::rust
Keep migrations in `rust/database/migrations`. Collect them with `laravel::db::migrations!` and register the collection in the provider. Have `build.rs` watch the directory so Cargo picks up added files.
:::

:::go
Keep migrations in a package the plugin can import. Pass the ordered collection to `app.Migrations` in `Install` so multiple panels share one registration.
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/8]{meta='title="rust/database/migrations/2026_12_01_090000_create_announcements_table.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/announcements/migrations/migrations.go#extending/publish-a-plugin/8]{meta='title="go/migrations/migrations.go"'}

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/9]{meta='title="rust/build.rs"'}

:::rust
Leave constraints on application tables to a host migration. Add the redirects foreign key only after both tables exist.
:::

:::go
Put foreign keys to host tables in the application. Order the migration after both the plugin's redirects and the host's posts.
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/10]{meta='title="database/migrations/2026_12_12_090000_constrain_redirects_to_posts.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/redirects/migrations.go#extending/publish-a-plugin/10]{meta='title="database/migrations/migrations.go"'}

## Package the browser assets

:::rust
Run `npm run build` in `ui/`. Include `dist/` and `resources/js/halogen/` in the crate. Embed the bundle with `laravel::embed!`. Compare `cargo package --list` with the module's entry, chunks, stylesheets and schemas.
:::

:::go
Run `npm run build` in `ui/`. Keep the copied files in `go/` under version control. Embed `all:dist` and pass a filesystem rooted there to `NewEmbeddedAssetModule`. Keep the props schemas in the module for conformance checks. Run `go mod tidy` in `go/`.
:::

### Build on Halogen between two releases

:::rust
For development against an unreleased commit, keep the crates.io patch in the development workspace. Remove it and check against a published Halogen version before packaging. Let the application select its database driver.
:::

:::go
A local `replace` helps during development. Remove it before release and require a version the consuming application can resolve. Leave driver selection to the application.
:::

## Check the package [#test-the-crate]

:::rust
Run `assert_plugin_conforms` and exercise routes in `plugin_app`. Check the package in isolation with the generated test driver.

```shell
cargo publish --locked --dry-run --features database-sqlite
```
:::

:::go
Use `halogentest.AssertPluginConforms` on a panel with the plugin installed. Pass the filesystem containing its props schemas. Run `go vet ./...` and `go test ./...` from the module root.
:::

### Check a plugin that needs the application's types

:::rust
The directory check needs a user it can construct outside the host. Export a default user implementing the additional trait. Set the generated compatibility workflow's `plugin` input to `halogen_announcements::Announcements[halogen_announcements::CheckUser]`.
:::

:::go
Export a user whose zero value satisfies the interface and has a stable identifier. Set the compatibility workflow's `plugin` input to `announcements.New[announcements.CheckUser]`. If the usual constructor needs an application resource, supply a zero-argument constructor using a package fixture.
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/directory-check]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/announcements/plugin.go#extending/publish-a-plugin/directory-check]{meta='title="go/plugin.go"'}

## Release the package

:::rust
Run the generated CI checks on the archive and the UI build. Keep `.github/workflows/compatibility.yml` in the repository. Set `renderers` for a renderer-specific build. Omit it for custom elements.

Set the version and repository in `rust/Cargo.toml` and add the release to `CHANGELOG.md`. Publish the first crate version manually from `rust/` with `cargo publish --locked --features database-sqlite`. Configure trusted publishing for the generated release workflow and its `release` environment for later versions.
:::

:::go
Check the browser build and module in CI. Keep the generated `.github/workflows/compatibility.yml`. Its `package` is the module path and `plugin` names the constructor. List supported `renderers` for a renderer-specific build. Omit that input for custom elements.

The release workflow checks the changelog for the tagged version. For example, consumers request `github.com/acme/halogen-maintenance-banner/go@v0.1.0`.
:::

## List it in the plugin directory

:::rust
Tag the published version `vX.Y.Z`. Check the published archive before submitting a [directory listing](https://github.com/halogenhq/plugins). Include the crate name, repository, documentation and licence in the submission.

Include supported renderers, screenshots and any data sent to external services. Report affected and fixed versions through the directory's `advisories.toml` and RustSec when eligible. Use `halogen:doctor --advisories` to check installed versions.
:::

:::go
Document installation, supported renderers and the licence. Add the release to `CHANGELOG.md`. The generated workflow takes `vX.Y.Z` and tags the module `go/vX.Y.Z` on the same commit. Check that a separate application can resolve it before submitting a [directory listing](https://github.com/halogenhq/plugins).

Include screenshots and disclose external services and data transfers. Report affected and fixed versions to the directory's `advisories.toml` and the Go vulnerability database. Check installed releases with `halogen:doctor --advisories`.
:::
