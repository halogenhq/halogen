# Security

Found a vulnerability? [Report it privately](https://github.com/halogenhq/halogen-media-library/security/advisories/new), not in a public issue. Say which version you use, what an attacker could do and how to reproduce it.

## After the fix

Once a release has the fix, a maintainer publishes the advisory in each place that people's tools read:

- **GitHub:** publish the repository's advisory. Packagist reads it from there.
- **Halogen:** add it to [`advisories.toml`](https://github.com/halogenhq/plugins/blob/main/CONTRIBUTING.md#publish-an-advisory) in the plugin directory. `halogen:doctor --advisories` then warns applications on an affected version.
- **Rust:** send it to [RustSec](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md).
- **Go:** report it to the [Go vulnerability database](https://github.com/golang/vulndb/issues/new/choose).
