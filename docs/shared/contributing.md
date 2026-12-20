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

Contribute one behavior that reviewers can reproduce and verify. Start with the code that owns it and the contract that describes it.

## Choose where to start

- Ask usage questions in [Discussions Q&A](https://github.com/halogenhq/halogen/discussions/categories/q-a).
- Report reproducible bugs with the [issue form](https://github.com/halogenhq/halogen/issues/new?template=bug-report.yml).
- Discuss feature proposals in [Discussions Ideas](https://github.com/halogenhq/halogen/discussions/categories/ideas) before implementing them.
- Follow the [Code of Conduct](https://github.com/halogenhq/halogen/blob/main/CODE_OF_CONDUCT.md).
- Use [private reporting](security-policy.md) for vulnerabilities.

Search existing issues and pull requests before filing a problem. A bug report needs the smallest faithful reproduction. A feature proposal needs its use case, phase, name, authorization rules and error behavior.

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

The Forge is the feature reference application. Shop provides store data and compiled documentation examples. Place a feature where the application's domain needs it.

Read the repository's `AGENTS.md`, the area skill and the relevant decisions. Establish behavior from current source and primary documentation. Use public library APIs and standard build mechanisms.

## Keep the contract together

A change to emitted or consumed JSON changes `contract/v1` in the same contribution. Keep objects closed except at declared extension points. Add presence cases for fields that can be absent or null. Derive expected values from the contract's rules.

Update builder parity, HTTP or renderer cases at the boundary that owns the behavior. Preserve the frozen corpus checksums. Keep renderer-framework names and imports out of framework-free packages and contract data.

The contract copies shipped by backend packages change with the source contract. `npm run copies:check`, which CI runs, checks that the copies match.

## Write documentation as a whole

Read a page's sources, then rewrite the page from a blank file. Describe the final behavior; record history in git and the changelog. Follow the docs skill's outline, metadata, headings and sample checks.

A language's pages contain its server declarations, tests and commands. Shared pages describe common behavior through JSON, browser code and protocol examples. Rust samples compile in Shop. Go pages document verified counterparts with matching headings.

## Build and verify

Install and check the frontend workspace from the repository root:

```shell
npm ci
npm run copies
npm run check
npm run types:check
npm test
```

Run checks appropriate to the change. CI runs the checks of the areas a pull request touches and reports them in one `ci` check, which a pull request needs to merge. The [server reference](../rust/reference/server-api.md) lists backend commands and features. [Frontend conformance](frontend-conformance.md) describes renderer verification.

CI commits renderer bundles, catalog copies, the docs that the development server searches and demo build output, which `npm run copies` builds and writes. Build them locally when verification needs them, then run `npm run copies:restore` before submitting.

## Send a pull request

Use a lowercase branch name and imperative commit subjects. Keep one logical change per commit. Describe the triggering problem, resulting behavior and checks run. Link the issue and explain any material limits.

Include the feature's application example and coverage in the same change. The reviewer should be able to reproduce the result from the pull request.

A maintainer adds the `e2e` label to run the browser suite against both backends, and the `update snapshots` label to retake the screenshot baselines after an intended visual change. CI commits the retaken baselines to the pull request's branch.

## Releases

Maintainers publish through the release branch, which passes CI with the full matrix first. One product version covers the crates and npm packages. The Go module joins that version when it reaches parity.

Write each release's changelog section before preparing the release. Each section covers all packages. The release workflow refuses a version without a section and uses that section for the GitHub release notes.

## See also

- Reference: [Renderer requirements](renderer-contract.md)
- Reference: [Schema rules](schema.md)
- Testing: [Frontend conformance](frontend-conformance.md)
- Reference: [Support policy](support-policy.md)
