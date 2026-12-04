# Upgrade guide

Each section of this guide covers one minor version of Halogen and lists the changes your application needs to upgrade to it, with how likely each is to affect you. The three crates share one version, so you upgrade `halogen` alone.

Before 1.0, a minor version, such as 0.2, may change Halogen's public API, and Cargo treats it as incompatible: an application that requires `halogen = "0.1"` stays on the newest 0.1 release until you change the requirement. A patch release, such as 0.1.1, never requires a change. From 1.0 on, a minor version deprecates a name before it removes it, as the [version support policy](version-support.md#renames-and-upgrades) describes.

To upgrade:

1. Change the `halogen` version in your application's `Cargo.toml`.
2. Work through the section of each version from yours to the new one.
3. Run `cargo test`, whose `panel_boots` test runs the [boot check](testing.md#the-boot-check) on your panel.
4. Deploy as usual (see [Deployment](deployment.md)). The React bundle ships inside the crate, so the frontend changes with it and there is no asset step.

## 0.1

The first release, with nothing to upgrade from.
