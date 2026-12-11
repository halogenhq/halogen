---
title: "Contribute to Halogen"
description: Choose the owning package, establish behavior from primary sources and contribute a reviewed change with contract and documentation coverage.
type: how-to
related:
  - shared/schema
  - shared/frontend-conformance
  - shared/support-policy
prerequisites:
  - concepts
---

A contribution should make one behavior concrete, reviewable and verifiable. Start with the owning code, contract and focused cases before changing the implementation.

## Find the owning boundary

| Path | Responsibility |
|---|---|
| `contract/` | Shared JSON Schema wire definitions |
| `conformance/` | Corpus, presence cases, vectors, builder parity, HTTP cases and browser scenarios |
| `packages/core` | Framework-free types, browser logic, registry, catalog and CSS |
| `packages/react` | React renderer and public frontend components |
| `packages/conformance` | Framework-free renderer test harness |
| `rust/`, `go/` | Each backend edition's packages and applications |
| `docs/rust`, `docs/go` | Edition procedures and server declarations |
| `docs/shared` | Wire, browser, client and project documentation |
| `roadmap/` | Decisions, phase ownership and acceptance requirements |

The Forge is the feature reference application. Shop is the documentation application with store data and compiled examples. Place behavior where its domain needs it rather than adding demonstration-only models.

## Establish the change

Read `AGENTS.md`, the area skill and the relevant decisions. Facts come from current source and primary documentation. Use documented library APIs and standard build mechanisms. Don't depend on hidden framework internals.

For a bug, provide the smallest faithful failing case. For a feature, establish its phase, name, wire shape, authorization and error behavior before implementation. Search existing issues and pull requests before filing an upstream problem.

## Keep the contract together

A change to emitted or consumed JSON changes `contract/v1` in the same contribution. Use closed objects except for its declared extension points. Add presence cases when a field can be absent or null. Expected results come from the contract's rules, not from one backend's output.

Update builder parity, HTTP or renderer cases at the boundary that owns the behavior. Preserve frozen corpus checksums through reviewed case changes. Framework-free packages and contract data must remain free of renderer-framework names and imports.

## Write documentation as a whole

A touched documentation page is written again from a blank file after reading its sources. Keep one account of the final behavior; history belongs in git and the changelog. Follow the approved outline, metadata, neutral headings and next-action links.

Edition pages contain their server declarations, tests and commands. Shared pages contain only behavior both editions share, with JSON, browser code and protocol examples. Rust examples compile in Shop; Go pages document verified counterparts with matching headings. The docs skill defines the exact sample and navigation checks.

## Build and verify

Install the frontend workspace from the repository root:

```shell
npm ci
npm run check
npm run types:check
npm test
npm run build
```

Choose checks appropriate to the change; the repository instructions and CI define required gates. [The edition server reference](../rust/reference/server-api.md) supplies backend toolchain commands and features. [Frontend conformance](frontend-conformance.md) explains the renderer checks.

CI owns committed renderer output, catalog copies and demo build output. Build those locally when verification needs them, then restore generated copies before submitting. The contract copy required for a published backend package is updated with its contract change and checked for equality.

## Submit the contribution

Use a lowercase branch name, imperative commit subjects and one logical change per commit. Describe the triggering problem, resulting behavior and meaningful verification. Explain material limits rather than listing every command run.

Security-sensitive findings use [private reporting](security-policy.md). Ordinary fixes and features use the public repository's review workflow. Maintainers handle release publication and its CI-gated release branch.

## See also

- Reference: [Renderer requirements](renderer-contract.md)
- Reference: [Schema rules](schema.md)
- Testing: [Frontend conformance](frontend-conformance.md)
- Reference: [Support policy](support-policy.md)
