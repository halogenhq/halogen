---
title: Diagnose a failed boot
description: Read the combined boot report and locate the diagnostic catalogue for its area.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

A failed boot reports every declaration problem it finds before the panel serves a request. Start with the declaration and the message on each line, then look up its area below.

## Read the report

The panel's `Register` returns every problem it found, joined with `errors.Join`, and `laravel.New` fails with them, naming the package. Shop with a second tags resource at a slug that isn't kebab case and a link that leads nowhere fails to start with:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the Storefront navigation item leads nowhere: set its URL or URLFunc
halogen: the admin panel's Labels resource: its slug "Labels" isn't in kebab case: set one with Slug, such as "labels"
```

Each line names a declaration, its panel and the combination it refuses, and says how to fix it. Fix every listed problem and start again, since a declaration can show another problem once its first one is fixed. Some problems, such as two resources at one slug, stop the check of the resources before the rest of their problems are found.

## Run the check in a test

::include[../../../go/examples/shop/docs/reference/boot-errors/tests/panel_test.go#reference/boot-errors/2]{meta='title="admin/panel_test.go"'}

`halogentest.AssertPanelBoots` fails the test with the combined report of the panel's `Check`, which runs the declaration checks of `Register` before it installs anything: the resources' and pages' slugs and declarations, the render hooks, the Content Security Policy, the plugins and the renderer's bundle. `halogen:install` writes this test beside the panel. Run it for every panel. It reads neither the public directory nor the database tables, and runs no plugin's `Install` or `Boot`: start the application for those, and run the doctor after migrations.

## Diagnostic areas

| If the report names | Look under |
|---|---|
| Renderer, asset module, navigation item, cluster, plugin, locale or panel | [Panel configuration](boot-configuration.md) |
| Slug, relation, record page, dashboard, nested resource or tenant | [Resources and ownership](boot-resources.md) |
| Field, create value or validation rule | [Forms](boot-forms.md) |
| Column, filter, data source or import | [Tables](boot-tables.md) |
| Action or key binding | [Actions and key bindings](boot-actions.md) |
| A type error from `go build` before startup | [Compiler diagnostics](compile-errors.md) |

## Checks after boot

Run [the doctor](../../test-and-deploy/doctor.md) after migrations to check database tables, selected indexes and storage access. Exercise list and write requests with [smoke tests](../../test-and-deploy/set-up-tests.md#smoke-tests) and `halogentest.AssertResourceSmoke`. Use [role-specific requests](../../test-and-deploy/test-resources.md#authorization) for policy decisions and record scopes, since declarations alone can't establish those outcomes.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
- How-to: [Check a release with halogen:doctor](../../test-and-deploy/doctor.md)
