# Upgrade guide

Each section of this guide covers one minor version of Halogen and lists the changes to make to your application when you upgrade to it. The three crates share one version, so upgrade `halogen` alone.

Until 1.0, a new minor version, such as 0.2, may change Halogen's public API. Cargo treats it as incompatible, so an application that requires `halogen = "0.1"` stays on the newest 0.1 release until you change that requirement. Patch releases, such as 0.1.1, never require changes to your application.

From 1.0 on, a minor version deprecates a name before it removes it: the old name stays for one minor version, marked `#[deprecated]`, and the compiler warns at each use. The [version support policy](version-support.md#renames-and-upgrades) has the rules, and the schema that the renderer reads stays at version 1 through every 1.x release.

To upgrade, change the `halogen` version in your application's `Cargo.toml`, then work through the section for each version from yours to the new one. Each change says how likely it is to affect your application. The React bundle ships inside the crate, so an upgrade has no asset step: the frontend changes with the crate. Run `cargo test` afterwards, whose `panel_boots` test runs the [boot check](testing.md#the-boot-check) on your panel, then deploy as usual (see [Deployment](deployment.md)).

## 0.1

The first release, with nothing to upgrade from.
