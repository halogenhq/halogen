---
title: Upgrade an application
description: Upgrade matching packages, apply each minor release guide and verify the deployed panel.
type: how-to
related:
  - test-and-deploy/set-up-tests
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Upgrade one minor release at a time, so each compiler error and boot problem belongs to one guide. Before 1.0, a minor release may change public APIs. Back up the stored data and commit the lock files before you start.

## Pick the guides you need

Start from the release your application runs, and apply each guide after it in order.

| From | To | Guide |
|---|---|---|
| 0.4 | 0.5 | [Upgrade to 0.5](0-5.md) |
| 0.3 | 0.4 | [Upgrade to 0.4](0-4.md) |
| 0.2 | 0.3 | [Upgrade to 0.3](0-3.md) |
| 0.1 | 0.2 | [Upgrade to 0.2](0-2.md) |

An application on 0.3 moves to 0.4, passes its tests there, and then moves to 0.5. Each guide groups its changes by impact. Every change says who is affected, how it shows and what to do, with the code before and after.

## Raise every piece together

Give `halogen` and `halogen-react` the same minor version. Raise `@halogenhq/core` and `@halogenhq/react` to it too, when your custom components, asset modules or themes depend on them. Update plugins to a release that supports that version. Keep the application's database driver feature.

Update both lock files and rebuild your asset modules. A guide says when Laravel Rust has to move as well. The package version and the schema version are separate, and an upgrade of the packages doesn't change the schema version by itself.

## Make each version's changes

Work in this order:

1. Read the high impact changes, then the medium and the low ones against your code.
2. Fix the compiler errors.
3. Start the application. The panel names its [boot problems](../concepts/type-safety.md#what-the-boot-check-catches) and refuses to serve until you fix them.
4. Check the changes that compile and behave differently. A guide names them near its start.
5. Migrate storage when the guide says so.

## Check the result

Run the [smoke tests](../../test-and-deploy/set-up-tests.md#smoke-tests) of every resource first. Then test each role, the writes that a policy refuses, and the actions that matter most to your team. Review the changes in snapshots and generated files before you accept them.

Open the pages that have custom components in a browser. Enable the [`contract-checks`](../../test-and-deploy/set-up-tests.md#check-every-page-against-the-contract) feature in the development dependencies, which checks each page and JSON answer that a test reads.

## Deploy

Finish the queued work of the version you leave when its guide asks for it. Then migrate once, run `halogen:doctor --strict` with the production settings, admit traffic and restart the workers.

Keep the encryption key. Open a generated file's link and check that background work arrives. The [production checklist](../../test-and-deploy/deployment.md#checklist) covers the infrastructure.

## See also

- Reference: [Release and support policy](../../shared/support-policy.md)
- How-to: [Deploy a panel](../../test-and-deploy/deployment.md)
- Testing: [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
