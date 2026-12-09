---
title: Upgrade guide
description: Choose an upgrade guide, align the crates and npm packages, and verify your application before deploying.
type: how-to
related:
  - project/upgrade/0-2
  - project/versions
  - project/changelog
  - production/deployment
---

Move your application to a later release of Halogen: raise the versions together, make the changes each minor version lists, and let the compiler and the boot check show what's left.

Before you start: read [Version support](../versions.md) for which releases ask for changes and which get fixes.

## Pick the guides you need

Each minor release has a guide of its own, which lists every change it asks of an application, sorted by how likely it is to affect yours:

| Upgrade | From | Guide |
|---|---|---|
| 0.2 | 0.1 | [Upgrading to 0.2 from 0.1](0-2.md) |

The guides describe the 0.1 and 0.2 API lines. Confirm the target in the [published release history](../changelog.md) before selecting its version.

A patch release, such as 0.1.1, never asks for a change. Before 1.0, a minor release, such as 0.2, may change Halogen's public API, so Cargo treats it as incompatible: an application that requires `halogen = "0.1"` stays on the newest 0.1 release until you raise the requirement. To skip a minor version, work through each guide between yours and the one you move to, in order.

## Raise every piece together

Everything Halogen releases carries one version. Your application depends on two of its crates, `halogen` and the panel's renderer, `halogen-react`, and moves them in one change:

```toml {title="Cargo.toml"}
[dependencies]
halogen = "0.2"
halogen-react = "0.2"
```

Each `halogen-react` requires the `halogen` of its own release. A renderer's crate left on an older minor version brings that older `halogen` along, and `.renderer::<React>()` doesn't compile until both crates match.

When your application builds frontend code of its own, such as a [theme](../../extending/themes.md) or an [asset module](../../extending/asset-modules.md), raise the npm packages it builds against to the same version:

```json {title="package.json"}
{
    "devDependencies": {
        "@halogenhq/core": "^0.2.0",
        "@halogenhq/react": "^0.2.0"
    }
}
```

Update the Cargo and npm lock files, then rebuild your frontend code. Commit the dependency changes and lock files together.

## Make each version's changes

Open the guide of each minor version from yours to the target, and work down its list from high impact to low. Each change says who it affects, the compiler error, boot error or behaviour that shows it, and the code before and after.

Most changes before 1.0 are compile errors. When the build stops on an error you don't recognise, search the guide for its text: each change quotes the message you see.

## Check the result

Run your tests:

```shell
cargo test
```

The `panel_boots` test that `halogen:install` writes runs the [boot check](../../core-concepts/type-safety.md) on your panel. It also refuses a renderer built for another schema version than `halogen`'s, and names the version it needs. Then run [`halogen:doctor`](../../production/doctor.md) against a copy of your production database, which reports the indexes and settings that a release expects.

## Deploy

Deploy as you always do ([Deploy a panel](../../production/deployment.md)). The renderer's bundle is embedded in `halogen-react`, so the panel's frontend changes with the crate, and the deploy has no asset step. A theme or an asset module of your own ships with the build you made in the step above.

## See also

- How-to: [Upgrading to 0.2 from 0.1](0-2.md)
- Reference: [Version support](../versions.md)
- Reference: [Changelog](../changelog.md)
- How-to: [Deploy a panel](../../production/deployment.md)
