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

A failed boot reports declaration problems together, before the panel serves requests. Start with the named owner and message, then use the area catalogue to repair its configuration.

## Read the report

The panel's `Register` returns every problem it found, joined with `errors.Join`, and `laravel.New` fails with them, naming the package. Shop with a second tags resource at a slug that isn't kebab case and a link that leads nowhere fails to start with:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the Storefront navigation item leads nowhere: set its URL or URLFunc
halogen: the admin panel's Labels resource: its slug "Labels" isn't in kebab case: set one with Slug, such as "labels"
```

Each line identifies a declaration, its panel and its rejected combination, and says how to fix it. Fix all listed problems and start again; one declaration can expose another check after its first problem is resolved. Some problems, such as two resources at one slug, stop the check of the resources before the rest of their problems are found.

## Run the check in a test

::include[../../../go/examples/shop/docs/reference/boot-errors/tests/panel_test.go#reference/boot-errors/2]{meta='title="admin/panel_test.go"'}

`halogentest.AssertPanelBoots` fails the test with the combined report of the panel's `Check`, which runs the declaration checks of `Register` before it installs anything: the resources' and pages' slugs and declarations, the render hooks, the Content Security Policy, the plugins and the renderer's bundle. `halogen:install` writes this test beside the panel. Run it for every panel. It reads neither the public directory nor the database tables, and runs no plugin's `Install` or `Boot`: start the application for those, and use the doctor after migrations.

## Diagnostic areas

| Area | Catalogue |
|---|---|
| Actions and key bindings | [Action and key-binding boot errors](boot-actions.md) |
| The compiler's refusals of typed fields | [Compiler diagnostics](compile-errors.md) |

The panels, renderers, assets, navigation, plugins and locales, the resources, relations, record pages, nesting and tenants, the fields and validation, and the columns, filters and sources each name their declaration and the fix in their message, as the report above does. The guide of each feature quotes the boot errors that it refuses.

## Checks after boot

Use `halogentest.AssertResourceSmoke` and the [resource page and write tests](../testing/resources.md) for ordinary page and write paths. Run [the doctor](../deployment/doctor.md) for database schema, selected indexes and storage access. Test user-specific policy and query boundaries through requests; declarations alone cannot establish those outcomes.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
- Explanation: [Testing a panel](../testing/index.md)
