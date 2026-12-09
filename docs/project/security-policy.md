---
title: Reporting a vulnerability
description: Report a security vulnerability in Halogen privately through GitHub, what to include, and what happens after you report it.
type: reference
related:
  - production/security
  - project/versions
  - project/contributing
---

Report a vulnerability in Halogen privately, through [GitHub's private vulnerability reporting](https://github.com/halogenhq/halogen/security/advisories/new) for the `halogenhq/halogen` repository. Never report one in a public issue, pull request or discussion.

## What to include

| Item | Example |
|---|---|
| The crate or package | `halogen`, `halogen-macros`, `halogen-schema`, `halogen-react`, `@halogenhq/core`, `@halogenhq/react` or `@halogenhq/conformance` |
| The version or commit | `0.2.0`, or the commit on `main` |
| How to reproduce it | A resource, a request, or a test that shows it, ideally over [Shop](../getting-started/example-apps.md) |
| What an attacker gains | Records they may not read, a write a policy should refuse, a script that runs in another user's session |

One version covers every crate and package, so the version you name places the report in all of them ([Version support](versions.md#one-version-for-every-piece)).

## What happens next

1. The maintainers confirm the report with you in the advisory's private thread.
2. They fix it in every version that gets security fixes, as [Version support](versions.md#security-fixes) lists.
3. They publish a GitHub security advisory with the release that fixes it, and credit you unless you ask them not to.

## Halogen or Laravel for Rust

A vulnerability in Laravel for Rust itself belongs to [its project](https://github.com/laravel/rust-framework). When you aren't sure which side it's on, report it to Halogen, and the maintainers pass it on.

## What the panel protects

[Security](../production/security.md) describes what the panel protects with no code of yours and what stays your application's job: authorization on every read and write, scoped queries, validated input, sanitized HTML, upload and export protections, CSRF and throttling, processing caps, the [Content Security Policy](../production/csp.md) and the boot check. A report that the panel fails one of those protections is a vulnerability; a policy of your application that allows too much isn't Halogen's.

## See also

- Concept: [Security](../production/security.md)
- Reference: [Version support](versions.md)
- How-to: [Contributing](contributing.md)
