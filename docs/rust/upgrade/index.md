---
title: Upgrade guide
description: Choose a version guide, align Halogen packages, and verify your application before deploying.
type: how-to
related:
  - upgrade/0-3
  - upgrade/0-2
  - getting-started/compatibility
  - shared/changelog
  - deployment/deployment
---

Upgrade a Halogen application by aligning its dependencies, applying each intervening version's guide in order and checking the panel before deployment.

Before you start: read [Version support](../getting-started/compatibility.md) for compatibility requirements and support windows.

## Pick the guides you need

| Target API line | Starting API line | Laravel for Rust | Guide |
|---|---|---|---|
| 0.3 | 0.2 | 0.3 | [Upgrading to 0.3 from 0.2](0-3.md) |
| 0.2 | 0.1 | 0.3 | [Upgrading to 0.2 from 0.1](0-2.md) |

Each guide describes an API line. Confirm that your target is published in the [release history](../../shared/changelog.md), which records 0.2.0 on 2026-12-10 and 0.1.0 on 2026-12-08.

Patch releases preserve compatibility. Before 1.0, each minor release may require application changes, so an application two lines behind follows both guides, oldest first. A Cargo requirement of `"0.2"` accepts compatible 0.2 releases and excludes 0.3.

## Raise every piece together

Set `halogen` and its renderer crate to the same target line, beside the framework line that the table names:

```toml {title="Cargo.toml"}
[dependencies]
halogen = "0.3"
halogen-react = "0.3"
laravel-rust = { version = "0.3", features = ["database-postgres"] }
```

Choose `database-mysql` or `database-sqlite` instead for those engines. The renderer depends on the matching Halogen release. Mixing minor lines can resolve two copies of `halogen`, whose renderer traits are distinct types.

For frontend code of your own, align the npm packages too:

```json {title="package.json"}
{
    "devDependencies": {
        "@halogenhq/core": "^0.3.0",
        "@halogenhq/react": "^0.3.0"
    }
}
```

Update both lock files and rebuild your [theme](../extending/themes.md) or [asset module](../extending/asset-modules.md). Keep the manifests, lock files and application changes in one commit.

## Make each version's changes

Work through each guide's high, medium and low impact lists. Every entry names the code it affects, the compiler error or behavior that reveals it and the change to make, with the code before and after. Before 1.0, most breaking changes show up as compiler errors, so build first and search the guide for each error's text. Then check behavior through your feature tests and screenshots.

## Check the result

Run the application's tests:

```shell
cargo test
```

The `panel_boots` test that `halogen:install` generates runs the [boot check](../concepts/type-safety.md), including the renderer's compatibility. A renderer that targets a different schema version fails that check.

Run [`halogen:doctor`](../deployment/doctor.md) against a copy of the production database to check indexes and deployment settings. An application with imports migrates the workflow and row-receipt storage before it processes them.

## Deploy

Follow [Deploy a panel](../deployment/deployment.md). The renderer's bundle is embedded in `halogen-react` and ships with the binary. Include the rebuilt assets of your application's themes and asset modules, and restart workers so they load the release's code.

## See also

- How-to: [Upgrading to 0.3 from 0.2](0-3.md)
- How-to: [Upgrading to 0.2 from 0.1](0-2.md)
- Reference: [Version support](../getting-started/compatibility.md)
- How-to: [Deploy a panel](../deployment/deployment.md)
