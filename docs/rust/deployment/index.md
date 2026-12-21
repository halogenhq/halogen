---
title: Deployment and operations
description: Build, inspect and operate the services that a production panel requires.
type: explanation
related:
  - deployment/index
  - getting-started/how-it-works
prerequisites:
  - getting-started/how-it-works
---

A panel release includes the application binary, its runtime configuration and the services that finish its work. Begin with the [framework deployment guide](https://laravel.com/rust/docs/0.x/deployment); this section covers Halogen’s access, storage, worker and browser requirements.

## Release order

Build the application, deploy runtime files and set production secrets. Run migrations once, then run `halogen:doctor --strict` before admitting traffic. Restart queue workers with the release. Use `/up` for liveness and an enabled readiness route for database and storage admission checks.

## Why it works this way

The renderer ships inside its server crate, so ordinary panel releases need no frontend build and no Node process. A panel that [renders its pages on the server](server-rendering.md) asks for that process itself. Application-owned themes and custom component modules have their own builds. Workers share durable private storage and cache with the server so jobs and one-use links work across instances. This deployment boundary differs from an application that rebuilds its renderer in every project.

## Guides

- [Deploy a panel](deployment.md)
- [Check a release with halogen:doctor](doctor.md)
- [Run workers, scheduling and pruning](workers.md)
- [Store uploads and generated files](files.md)
- [Run realtime in production](../../panels/realtime.md#production)
- [Diagnose and tune performance](performance.md)
- [Render pages on the server](server-rendering.md)
- [Trace requests and audit security](observability.md)
- [Configure Content Security Policy](csp.md)

## Reference

- [Production checklist](checklist.md): release requirements and their verification.

Read [security boundaries](../concepts/security.md) before choosing production access, and use [event tests](../testing/events-and-notifications.md) to verify the audit trail.

## See also

- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
