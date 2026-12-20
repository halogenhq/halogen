# Security policy

## Supported versions

Before 1.0, only the minor of the [latest release](https://github.com/halogenhq/halogen/releases/latest) receives security fixes. Halogen for Laravel Go has no release yet, so its fixes land on `main`.

The [support policy](https://halogenhq.dev/docs/0.x/shared/support-policy) lists each release line with its coverage, and the [compatibility reference](https://halogenhq.dev/rust/docs/0.x/getting-started/compatibility) the frameworks and databases that Halogen supports.

## Report a vulnerability

Report it through [GitHub's private vulnerability reporting](https://github.com/halogenhq/halogen/security/advisories/new) for this repository, never in a public issue, pull request or discussion. Include:

- The crate, npm package or Go package, with its version or commit
- How to reproduce the problem
- What an attacker could gain, and the access they need

The maintainers confirm the report, fix it in the supported versions and publish a GitHub security advisory with the release that carries the fix. They credit you unless you ask them not to.

## Other projects and your application

A vulnerability in [Laravel Rust](https://github.com/laravel/rust-framework), [Laravel Go](https://github.com/laravel/go-framework) or another dependency belongs to that project. If you aren't sure where it belongs, report it here and the maintainers will pass it on.

The [security guide](https://halogenhq.dev/rust/docs/0.x/concepts/security) explains what the panel protects and what stays your application's responsibility.
