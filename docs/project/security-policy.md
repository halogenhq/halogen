---
title: Reporting a vulnerability
description: Report a security vulnerability in Halogen privately through GitHub, what to include, and what happens after you report it.
type: reference
related:
  - production/security
  - project/versions
  - project/contributing
---

Report a Halogen vulnerability through [GitHub’s private vulnerability reporting](https://github.com/halogenhq/halogen/security/advisories/new) for `halogenhq/halogen`; keep the report out of public issues, pull requests and discussions.

## What to include

| Information | What to send |
|---|---|
| Affected component | The crate or npm package: `halogen`, `halogen-macros`, `halogen-schema`, `halogen-react`, `@halogenhq/core`, `@halogenhq/react` or `@halogenhq/conformance` |
| Version | The package version or repository commit |
| Reproduction | The resource declaration, request or test that demonstrates the problem; [Shop](../getting-started/example-apps.md) provides a shared starting point |
| Impact | What an attacker can read, write or execute, and the access they need to do it |

The packages share a release version. [Version support](versions.md#one-version-for-every-piece) describes how their versions fit together.

## What happens next

The maintainers confirm the report in the advisory’s private thread and prepare a fix for each version covered by the [security support policy](versions.md#security-fixes). They publish the advisory with the release containing the fix. The advisory credits you unless you ask otherwise.

## Halogen or Laravel for Rust

Report vulnerabilities in Laravel for Rust to [its project](https://github.com/laravel/rust-framework). If the affected component is uncertain, report to Halogen; the maintainers pass framework reports to that project.

## What the panel protects

The [security guide](../production/security.md) describes Halogen’s authorization, query scoping, validation, HTML sanitization, upload and export protections, CSRF handling, throttles and processing limits. The [Content Security Policy](../production/csp.md) describes the browser’s script and style restrictions.

Include the policy and configuration involved in a report. They help distinguish a failure to enforce an application’s rule from a rule that grants the reported access.

For support coverage, consult [Version support](versions.md). For development checks and repository conventions, consult [Contributing](contributing.md).
