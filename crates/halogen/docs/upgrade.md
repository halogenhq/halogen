# Upgrade guide

This guide has one section for each minor version of Halogen. A section lists the changes your application makes to upgrade to that version, and how likely each change is to affect you.

Everything Halogen releases carries one version. Your application depends on two of its crates, `halogen` and the panel's renderer, `halogen-react`, and upgrades them together. When it also builds frontend code of its own, a [custom theme](panel.md#custom-theme) or an [asset module](plugins.md#asset-modules), the npm packages that code builds against, `@halogenhq/core` and `@halogenhq/react`, move to the same version.

## Which releases ask for changes

A patch release, such as 0.1.1, never asks for a change. Before 1.0, a minor release, such as 0.2, may change Halogen's public API, so Cargo treats it as incompatible: an application that requires `halogen = "0.1"` stays on the newest 0.1 release until you raise the requirement. From 1.0 on, a minor release deprecates a name before a later one removes it, as the [version support policy](version-support.md#renames-and-upgrades) describes.

## Upgrading

1. In your application's `Cargo.toml`, raise `halogen` and `halogen-react` to the version you upgrade to, and `@halogenhq/core` and `@halogenhq/react` in its `package.json` when it has frontend code of its own. Each `halogen-react` requires the `halogen` of its own release, so a renderer's crate left on an older minor release brings that older `halogen` along, and `.renderer::<React>()` doesn't compile until both crates match.
2. Make the changes in the section of each minor version from yours to the one you upgrade to.
3. Run `cargo test`. Its `panel_boots` test runs the [boot check](testing.md#the-boot-check) on your panel, which also refuses a renderer built for another schema version than `halogen`'s and names the version it needs.
4. Deploy as usual (see [Deployment](deployment.md)). The renderer's bundle is embedded in `halogen-react`, so the panel's frontend changes with the crate and the deploy has no asset step.

## 0.1

The first release, with nothing to upgrade from.
