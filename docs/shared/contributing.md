---
title: "Contribute to Halogen"
description: Find the owning package, verify a change against the contract and submit it with focused checks and documentation.
type: how-to
related:
  - shared/schema
  - shared/frontend-conformance
  - shared/support-policy
prerequisites:
  - concepts
---

Start with one behavior a reviewer can reproduce. Trace it to the package that implements it and the contract that defines it.

## Choose where to start

- Ask usage questions in [Discussions Q&A](https://github.com/halogenhq/halogen/discussions/categories/q-a).
- Report reproducible bugs with the [issue form](https://github.com/halogenhq/halogen/issues/new?template=bug-report.yml).
- Discuss feature proposals in [Discussions Ideas](https://github.com/halogenhq/halogen/discussions/categories/ideas) before implementing them.
- Follow the [Code of Conduct](https://github.com/halogenhq/halogen/blob/main/CODE_OF_CONDUCT.md).
- Use [private reporting](security-policy.md) for vulnerabilities.

Search open and closed issues and pull requests first. Include a minimal reproduction for a bug. For a feature, describe the use case, phase, name, authorization rules and errors.

## Find the owning boundary

| Path | Responsibility |
|---|---|
| `contract/` | Shared JSON Schema wire definitions |
| `conformance/` | Corpus, presence cases, vectors, parity cases, HTTP cases and browser scenarios |
| `packages/core` | Framework-free types, browser logic, registry, catalog and CSS |
| `packages/react` | React renderer and public frontend components |
| `packages/conformance` | Framework-free renderer test suites |
| `rust/`, `go/` | Backend packages and applications |
| `docs/rust`, `docs/go` | Each language's guides and server declarations |
| `docs/shared` | Wire, browser, client and project documentation |
| `roadmap/` | Decisions, phase ownership and acceptance requirements |

Choose an example that belongs in the application. The Forge demonstrates features in a magazine. Shop supplies store data and compiled documentation samples.

Read `AGENTS.md`, the relevant skill and the project's decisions. Verify behavior in source and primary documentation. Use public APIs and standard build tools.

## Keep the contract together

Update `contract/v1` alongside changes to the JSON a backend emits or a renderer reads. Close objects except at declared extension points. Cover absent and null fields with presence cases. Derive expectations from the contract.

Add the corresponding builder parity, HTTP or renderer cases. Preserve frozen corpus checksums. Keep framework names and imports out of the contract and framework-free packages.

Update both backend copies of the contract. CI checks them with `npm run copies:check`.

## Write documentation as a whole

Read the sources and write each page from a blank file. Describe the resulting behavior and leave history to git and the changelog. Follow the documentation skill for the outline, metadata, headings and sample checks.

Keep server declarations, tests and commands in each language's pages. Compile Rust examples in Shop and verify their Go counterparts under matching headings. Use JSON, browser code and protocol examples for shared behavior.

## Build and verify

Run the frontend checks from the repository root.

```shell
npm ci
npm run copies
npm run check
npm run types:check
npm test
```

Choose checks for the affected areas. See the [server reference](../rust/reference/server-api.md) for backend commands and features and [frontend conformance](frontend-conformance.md) for renderer checks. CI combines the affected jobs into the `ci` check required for merge.

CI commits the bundles, catalogs, documentation for development search and demo build output. If you build those locally with `npm run copies`, run `npm run copies:restore` before submitting.

## Send a pull request

Use a lowercase branch and imperative commit subjects. Give each logical change its own commit. Include the example and coverage with the feature. Link the issue, describe the problem and result, and list checks and limitations so reviewers can reproduce it.

A maintainer can add `e2e` to exercise both backends in the browser. For an intentional visual change, `update snapshots` tells CI to retake the baselines and commit them to the branch.

## Releases

Write one changelog section for all packages before preparing a release. The workflow requires that section and uses it for GitHub release notes. Maintainers publish after the release branch passes the full CI matrix.

The crates, npm packages and Go module share a version. Starting with Halogen 0.5.0, the workflow tags the same commit `vX.Y.Z` and `go/vX.Y.Z`.

## See also

- Reference: [Renderer requirements](renderer-contract.md)
- Reference: [Schema rules](schema.md)
- Testing: [Frontend conformance](frontend-conformance.md)
- Reference: [Support policy](support-policy.md)
