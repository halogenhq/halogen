---
title: Customize the generators
description: Publish the templates that the make:halogen-* generators write from, change them for your application, and use the flags that every generator shares.
type: how-to
related:
  - reference/commands
  - resources/create-a-resource
  - extending/custom-components
  - extending/renderer-contract
prerequisites:
  - getting-started/installation
---

Make the `make:halogen-*` generators write code the way your application writes it, by editing the templates they write from.

Before you start: [Console commands](../reference/commands.md) lists every generator and its flags. A generator writes a starting point, which then becomes your code; a template changes what every later run writes.

## Publish the templates

```shell
laravel halogen:stubs
```

```text
Copied 46 templates to stubs/halogen. The `make:halogen-*` commands write from them.
```

The command copies each template into `stubs/halogen/` as a file of its own: Halogen's 40, which write Rust and custom elements, and the 6 of the panel's [renderer](renderers.md), which write its components, its pages, the asset module's build and the theme. A generator uses your copy of a template in place of its own.

## Edit a template

Shop's catalog belongs to its admins, so the policies that `make:halogen-resource` writes for a new model should let only admins write. Change the policy's template:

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

Each `{{ key }}` marks a value that the generator fills in, such as the policy's name, the model, and the `use` lines it needs. Keep the placeholders that a template has: a generator fills in the keys it knows, and a placeholder you delete leaves its value out of the file. A placeholder you invent stays in the output as you wrote it.

Every Rust file that a generator writes or edits goes through rustfmt with your `rustfmt.toml`, and the `mod` declarations and `pub use` lines it adds go to their sorted places, so `cargo fmt --check` passes on the result whatever a template's spacing.

## Keep only what you change

Delete the copies that you don't change. A generator reads your copy when there is one and its own otherwise, so the templates you keep are the ones you meant to change, and the rest follow Halogen's updates.

```shell
laravel halogen:stubs
```

A second run copies only the templates that you don't have, and leaves your copies as they are. `--force` (`-F`) replaces every copy with Halogen's, which is how you see what an update changed in a template you edited: publish with `--force` on a clean working tree, and read the diff.

## The templates

Halogen's own templates:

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

The renderer's templates, named by [the renderer contract](renderer-contract.md#stubs) and published in the renderer's file extension, `tsx` for `halogen-react`:

| Template | Written by |
|---|---|
| `component.field.tsx.stub`, `component.column.tsx.stub`, `component.entry.tsx.stub` | `make:halogen-component`, the component of a custom field, column or entry |
| `page.custom.tsx.stub` | `make:halogen-page --custom`, a custom page's component |
| `extensions.vite.config.stub` | The Vite configuration that builds the application's asset module, written with the first component |
| `theme.css.stub` | `make:halogen-theme`, the theme's entry |

A panel drawn by another renderer publishes that renderer's six templates instead, in its extension.

## Use the flags they share

Every generator that takes one of these flags reads it the same way:

| Flag | Does |
|---|---|
| `--model Product` | Names the model that the generated code is for. When the command also takes the model as its argument, the two must match |
| `--path src/catalog/product.rs` | Reads the model from a file that the modules of `src/lib.rs` don't lead to |
| `--generate`, `-G` | Fills the generated code in from the model's columns |
| `--force`, `-F` | Overwrites the files that the command writes, which it otherwise refuses to touch |

A generator that reads no model, such as `make:halogen-page`, `make:halogen-cluster` or `make:halogen-theme`, rejects `--model`, `--path` and `--generate` rather than ignoring them. `make:halogen-action`, `make:halogen-importer` and `make:halogen-widget` reject `--generate` too: an action's modal asks for input of its own, an import takes its columns from the form, and a widget writes from the model's name alone. A table widget reads its resource's model, so it rejects `--model` and `--path` as well.

The generators find models, resources, pages and policies the way the compiler does, through the `mod` declarations from `src/lib.rs`, or `src/main.rs`, and the `pub use` lines that re-export them. A model in `src/catalog/`, or a policy re-exported from `crate::policies`, is imported from wherever your own code imports it.

## Troubleshooting

### "already exists. Pass --force to overwrite it."

```text
src/admin/resources/products.rs already exists. Pass --force to overwrite it.
```

The generator never overwrites your code unless you ask. Pass `--force` to replace the file, after committing what you have.

### "reads no model, so it takes no --model"

```text
`make:halogen-page` reads no model, so it takes no --model.
```

The generator writes nothing from a model, so it refuses a flag that would suggest it does. Drop the flag.

### "names the model … and --model names …"

```text
The command names the model `Product` and --model names `Order`: name it once.
```

Name the model as the command's argument or with `--model`, not both differently.

### A generated file ignores your template

The generator reads `stubs/halogen/<name>` from the application's root, by the exact file name that `halogen:stubs` gave it. A renamed or moved copy isn't found, and the generator falls back to its own.

## See also

- Reference: [Console commands](../reference/commands.md)
- How-to: [Create a resource](../resources/create-a-resource.md)
- Reference: [The renderer contract](renderer-contract.md)
- How-to: [Write a custom field, column or entry](custom-components.md)
