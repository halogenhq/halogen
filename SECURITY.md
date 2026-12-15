# Security policy

Halogen's 0.3 release line receives security fixes until the next minor release. Before 1.0, only the latest minor is supported. The Go edition is in progress and untagged until it matches Rust. The [support policy](https://halogenhq.dev/docs/0.x/shared/support-policy) describes release coverage, and the [compatibility reference](https://halogenhq.dev/rust/docs/0.x/getting-started/compatibility) lists the supported dependencies.

The [security guide](https://halogenhq.dev/rust/docs/0.x/concepts/security) explains what the panel protects and what stays your application's responsibility.

## Report a vulnerability

Please report vulnerabilities through [GitHub's private vulnerability reporting](https://github.com/halogenhq/halogen/security/advisories/new) for this repository. Don't report them in public issues, pull requests or discussions.

Include the affected crate or package, its version or commit, how to reproduce the problem and what an attacker could gain. Reports can concern any Halogen package, including `halogen`, `halogen-macros`, `halogen-schema` and the frontend packages.

The maintainers confirm the report, fix it in every supported version and publish a GitHub security advisory with the release that fixes it. They'll credit you unless you ask them not to.

A vulnerability in Laravel Rust itself belongs to [its project](https://github.com/laravel/rust-framework). Vulnerabilities in Laravel Go or another dependency belong to that project's security process. If you aren't sure where the problem belongs, report it here and the maintainers will pass it on.
