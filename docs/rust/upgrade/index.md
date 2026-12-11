---
title: Upgrade an application
description: Upgrade matching packages, apply each minor release guide and verify the deployed panel.
type: how-to
related:
  - upgrade/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Upgrade one minor release at a time so compiler errors and runtime checks identify a bounded set of changes. Before 1.0, minor releases may change public APIs. Back up stored data and record the application’s locked versions before starting.

## Pick the guides you need

Apply [0.2 from 0.1](0-2.md), then [0.3 from 0.2](0-3.md) when crossing both releases. Each guide groups changes by impact and retains before/after examples and searchable diagnostics. Skip a step only when its affected condition does not apply.

## Raise every piece together

Update Halogen and its renderer to matching product versions. Match application-owned frontend packages too, including core and renderer imports used by custom components or themes. Follow the framework upgrade guide for the resolved version. Keep the application’s database driver feature.

Update the lock files deliberately and rebuild custom assets. Product versions and schema version are separate: a package upgrade does not by itself change the wire version.

## Make each version's changes

Read high-impact entries first, then review medium and low entries against your declarations and integrations. Rename generated models and exports where required, preserve explicit table names and migrate storage only when the guide requires it. Search for replaced-write hooks that may compile without being invoked.

## Check the result

Compile the application, run boot and resource smoke tests, then check roles, refused writes, snapshots and important actions. Run browser workflows for changed controls and custom components. Review generated diffs rather than accepting them without inspection. Enable contract checks in development dependencies to validate page and JSON responses.

## Deploy

Migrate once, run `halogen:doctor --strict` with production settings, then admit traffic and restart workers. Check generated-file links and background delivery. Keep the encryption key stable and use the [production checklist](../deployment/checklist.md) for infrastructure.

## See also

- Reference: [Release and support policy](../../shared/support-policy.md)
- How-to: [Deploy a panel](../deployment/deployment.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
