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

Customize generator templates so later `make:halogen-*` runs produce code matching your application's conventions.

Before you start: [Console commands](../reference/commands.md) lists generators and their flags. Generated files become application code; templates affect subsequent generation.

## Publish the templates

```shell
laravel halogen:stubs
```

For the React renderer, the command copies 40 Rust and custom-element templates plus six renderer templates:

```text
Copied 47 templates to stubs/halogen. The `make:halogen-*` commands write from them.
```

The copies live in `stubs/halogen/`. Each generator uses an application copy when present and its bundled template otherwise.

## Edit a template

To generate catalog write policies restricted to Shop's admins, edit the policy stub:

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

Placeholders such as `{{ policy }}`, `{{ model }}` and `{{ uses }}` are replaced by generator-provided values. Keep the placeholders the generated file needs. An unrecognized placeholder remains literal output.

Generated and edited Rust files pass through rustfmt using the application's configuration. Module declarations and re-exports are inserted in sorted order.

## Keep only what you change

Delete unmodified copies so those templates follow the bundled definitions. Keep overrides in version control and review them when upgrading Halogen.

```shell
laravel halogen:stubs
```

Repeating the command fills missing templates and preserves existing copies. `--force` or `-F` overwrites them all. To compare bundled definitions with your overrides, run it on a clean working tree and inspect the diff.

## Choose the template

Halogen supplies the Rust and custom-element templates:

| Templates | Written by |
|---|---|
| `resource.rs.stub`, `resource.test.rs.stub`, `policy.rs.stub` | `make:halogen-resource`, with its test, and the policy of a model that has none |
| `relation-manager.rs.stub` | `make:halogen-relation-manager` |
| `action.rs.stub`, `action.bulk.rs.stub`, `action.page.rs.stub`, and a `.test.rs.stub` of each | `make:halogen-action`, for a row, a selection or a page's header, with its test |
| `page.rs.stub`, `page.form.rs.stub`, `page.read-only.rs.stub`, `page.test.rs.stub`, `page.form.test.rs.stub` | `make:halogen-page`, a schema page and its test |
| `page.custom.rs.stub` | `make:halogen-page --custom`, the Rust half of a custom page |
| `page.profile.rs.stub`, `page.registration.rs.stub`, `page.tenant-registration.rs.stub`, `page.tenant-profile.rs.stub` | `make:halogen-page` with `--profile`, `--registration`, `--tenant-registration` or `--tenant-profile` |
| `cluster.rs.stub` | `make:halogen-cluster` |
| `dashboard.rs.stub` | `halogen:install`, the panel's home dashboard |
| `widget.stats.rs.stub`, `widget.stats.model.rs.stub`, `widget.chart.rs.stub`, `widget.chart.model.rs.stub`, `widget.table.rs.stub` | `make:halogen-widget`, by kind, and from a model's records with `--model` |
| `component.rs.stub`, `component.widget.rs.stub` | `make:halogen-component`, the Rust half of a custom component |
| `element.field.js.stub`, `element.column.js.stub`, `element.entry.js.stub`, `element.widget.js.stub`, `element.hook.js.stub`, `element.page.js.stub` | `make:halogen-component --element` and `make:halogen-page --custom --element`, a [custom element](custom-elements.md) of each kind |
| `panel.rs.stub` | `make:halogen-panel` |
| `plugin.rs.stub`, `plugin.crate.rs.stub`, `plugin.crate.toml.stub`, `plugin.test.rs.stub` | `make:halogen-plugin`, in the application or as a crate, with its test |

The selected [renderer](../concepts/schema-and-renderers.md) supplies six frontend templates. React publishes these names:

| Template | Written by |
|---|---|
| `component.field.tsx.stub`, `component.column.tsx.stub`, `component.entry.tsx.stub` | `make:halogen-component`, the component of a custom field, column or entry |
| `page.custom.tsx.stub` | `make:halogen-page --custom`, a custom page's component |
| `extensions.vite.config.stub` | The Vite configuration that builds the application's asset module, written with the first component |
| `theme.css.stub` | `make:halogen-theme`, the theme's entry |

Other renderers publish component and page files in their own extension. [Stubs](renderer-integration.md) gives the required contract names.

## Use the flags they share

| Flag | Does |
|---|---|
| `--model Product` | Names the model that the generated code is for. When the command also takes the model as its argument, the two must match |
| `--path src/catalog/product.rs` | Reads the model from a file that the modules of `src/lib.rs` don't lead to |
| `--generate`, `-G` | Fills the generated code in from the model's columns |
| `--force`, `-F` | Overwrites the files that the command writes, which it otherwise refuses to touch |

Commands that read no model, including page, cluster and theme generators, reject model flags. Action, importer and widget generators also reject `--generate`. A table widget reads its resource's model, so it rejects `--model` and `--path`.

Model discovery follows `mod` declarations from `src/lib.rs` or `src/main.rs` and follows re-exports. Generated imports use the paths exposed by those modules. Use `--path` when the source file isn't reachable through that module tree.

## Troubleshooting

### "already exists. Pass --force to overwrite it."

```text
src/admin/resources/products.rs already exists. Pass --force to overwrite it.
```

Commit the existing file before using `--force` to replace it.

### "reads no model, so it takes no --model"

```text
`make:halogen-page` reads no model, so it takes no --model.
```

Remove the model flag from a command that doesn't inspect models.

### "names the model … and --model names …"

```text
The command names the model `Product` and --model names `Order`: name it once.
```

Supply matching names when both the positional argument and `--model` identify a model.

### A generated file ignores your template

Check the exact filename under `stubs/halogen/` at the application root. A moved or renamed override isn't found, so the generator uses its bundled template.

## See also

- Reference: [Console commands](../reference/commands.md)
- How-to: [Create a resource](../resources/create-a-resource.md)
- Reference: [The renderer contract](renderer-integration.md)
- How-to: [Write a custom field, column or entry](custom-components.md)
