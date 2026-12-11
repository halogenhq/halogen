---
title: "Report a vulnerability"
description: Report a Halogen vulnerability privately, identify its impact and follow coordinated fixes and disclosure.
type: reference
related:
  - concepts/security
  - shared/support-policy
  - shared/contributing
---

Report vulnerabilities through [GitHub private vulnerability reporting](https://github.com/halogenhq/halogen/security/advisories/new) for `halogenhq/halogen`. Keep exploit details out of public issues, pull requests and discussions while maintainers investigate.

## Report contents

| Information | Include |
|---|---|
| Component | Backend package, npm package, renderer or contract boundary |
| Version | Resolved package version or repository commit |
| Reproduction | Minimum declaration and request or focused test demonstrating the issue |
| Impact | Data or operations exposed, and the access an attacker needs |
| Environment | Relevant backend edition, database and configuration |

Remove real credentials and personal data from the reproduction. If a secret was exposed, revoke it through the application's credential controls as well as reporting the underlying defect.

## Response and disclosure

Maintainers confirm the report in the private advisory thread, investigate the affected boundaries and prepare fixes for supported versions. The advisory is published with the correcting release, crediting the reporter unless they request otherwise.

The [support policy](support-policy.md#feature-and-fix-policy) defines security-fix coverage. An advisory can require application configuration or dependency changes; follow its instructions and the release's upgrade guide.

## Dependency reports

A vulnerability in an underlying framework or library belongs to that project's security process. When the boundary is uncertain, report privately to Halogen and let maintainers coordinate it. Public issue reports are appropriate for ordinary bugs without security impact.

## Application responsibilities

The panel's policies, scoping and protocol checks don't replace application access design, credential handling or secure deployment. Read the [security explanation](../rust/concepts/security.md) for those boundaries and keep supported dependencies in use.

## See also

- Explanation: [Security responsibilities](../rust/concepts/security.md)
- Reference: [Release support](support-policy.md)
- How-to: [Contribute a fix](contributing.md)
