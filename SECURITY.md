# Security policy

Halogen has no release yet. The [version support policy](crates/halogen/docs/version-support.md) says which versions get security fixes once it does, and the [security guide](crates/halogen/docs/security.md) says what the panel protects by default and what stays your application's job.

## Reporting a vulnerability

Report a vulnerability in Halogen privately, through [GitHub's private vulnerability reporting](https://github.com/halogenhq/halogen/security/advisories/new) for this repository, and not in a public issue, pull request or discussion. Say which crate or package it is in (`halogen`, `halogen-macros`, `halogen-schema` or `@halogenhq/react`), which version or commit, how to reproduce it, and what an attacker gains.

The maintainers confirm the report, fix it in every supported version, and publish a GitHub security advisory with the release that fixes it, crediting you unless you ask them not to.

A vulnerability in Laravel for Rust itself belongs to [its project](https://github.com/laravel/rust-framework). When you aren't sure which side it is on, report it here, and the maintainers pass it on.
