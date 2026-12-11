---
title: Customize the generators
description: Publish the templates that the make:halogen-* generators write from, change them for your application, and use the flags that every generator shares.
type: how-to
related:
  - reference/commands
  - resources/create-a-resource
  - extending/custom-components
  - extending/renderer-integration
prerequisites:
  - getting-started/installation
---

Make subsequent generator output match your application by overriding its templates. Start with the installed panel and selected renderer; generated files remain ordinary application code.

## Publish the templates

```shell
laravel halogen:stubs
```

`halogen:stubs` copies bundled templates into `stubs/halogen`. An application override wins when its exact filename exists; otherwise the generator uses the bundled copy. Renderer templates come from the selected renderer.

## Edit a template

A catalog policy can allow staff reads while reserving writes for admins:

```text {title="stubs/halogen/policy.rs.stub"}
use laravel::auth::policy;

{{ uses }}

pub struct {{ policy }};

/// Lets every member of the team read {{ records }}, and the admins change them.
#[policy]
impl {{ policy }} {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _record: &{{ model }}) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, _record: &{{ model }}) -> bool {
        user.is_admin()
    }
{{ view }}}
```

Keep required placeholders, including imports, model and policy names. Generator-provided values replace them; unknown placeholders remain literal. Generated Rust is formatted with the application's rustfmt configuration.

## Keep only what you change

Remove unmodified overrides so those templates continue to follow the installed package. Repeating `halogen:stubs` fills missing copies and preserves existing ones. `--force` overwrites them, so inspect a version-controlled diff before accepting replacements.

Review overrides during upgrades: a bundled template may reflect an API change that a local copy conceals.

## Choose the template

| Family | Templates cover |
|---|---|
| Resource | Resource, policy and resource test |
| Action | Record, bulk and page action, with their tests |
| Page | Schema, form, read-only, account, tenant and custom-page declarations |
| Widget | Stats, charts and tables |
| Component | Rust declarations and custom-element implementations |
| Panel and cluster | Registration and navigation declarations |
| Plugin | Application-local and packaged plugin declarations |
| Renderer | Field, column, entry, custom page, extension build and theme |

The renderer contract requires six template names: `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`. File extensions follow the renderer. The [command reference](../reference/commands.md) lists each command's output and flags.

## Use the flags they share

| Flag | Effect |
|---|---|
| `--model` | Select the model for commands that inspect one |
| `--path` | Read a model file outside discovered modules |
| `--generate`, `-G` | Fill supported output from model columns |
| `--force`, `-F` | Replace existing generated files |

Model discovery follows modules and re-exports from the crate root. Commands without models reject model flags. Actions, importers and widgets reject `--generate`; a table widget reads its resource model rather than accepting another model.

## Troubleshooting

### An output file already exists

```text
src/admin/resources/products.rs already exists. Pass --force to overwrite it.
```

Preserve the existing file before choosing `--force`.

### A command reads no model

```text
`make:halogen-page` reads no model, so it takes no --model.
```

Remove model flags from commands that don't inspect a model.

### The model is named twice

```text
The command names the model `Product` and --model names `Order`: name it once.
```

Match the positional model and `--model`, or name it once.

### An override is ignored

Check the application-root path and exact stub filename. A differently named file isn't an override.

## See also

- How-to: [Define a resource](../resources/create-a-resource.md)
- How-to: [Integrate custom components](custom-components.md)
- How-to: [Package a renderer](renderer-integration.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
