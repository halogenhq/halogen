---
title: Customize the generators
description: Publish the templates that the make:halogen-* generators write from, change them for your application, and see what each generator adds to your panel.
type: how-to
related:
  - reference/commands
  - resources/create-a-resource
  - extending/custom-components
  - plugins/publish
  - extending/renderer-integration
prerequisites:
  - getting-started/installation
---

Make the generators write code that matches your application by overriding the templates they write from. Start with the panel installed and its renderer chosen. Everything a generator writes is ordinary code that you own from then on, in your application or in a plugin crate of your own.

## Publish the templates

```shell
laravel halogen:stubs
```

`halogen:stubs` copies the bundled templates into `stubs/halogen`: Halogen's own, and the panel's renderer's. A generator reads the application's copy when a file of that exact name exists there, and the bundled template otherwise.

## Edit a template

A catalog's policy can let the staff read records while it keeps writes for the admins:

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

Keep the placeholders the template needs, the imports and the model's and the policy's names among them. The generator replaces each with its value, and leaves a placeholder it doesn't know as written. It formats the Rust it writes with the application's rustfmt configuration.

## Keep only what you change

Delete the copies you didn't change, so that those templates keep following the installed package. Running `halogen:stubs` again writes the copies that are missing and keeps the ones you have. `--force` overwrites them, so read the diff in version control before you keep the result.

Read your copies again on each upgrade: a bundled template may follow an API change that your copy hides, such as the `type Value` that a custom field's trait asks for, or the Vite manifest that the asset module's build writes.

## Choose the template

| Family | Templates |
|---|---|
| Resource | Resource, policy and resource test |
| Action | Record, bulk and page action, with their tests |
| Page | Schema, form, read-only, account, tenant and custom-page declarations, with their tests |
| Widget | Stats, charts and tables |
| Component | Rust declarations of fields, columns, entries, widgets and hooks, their schemas, and custom-element modules |
| Panel and cluster | Registration and navigation declarations |
| Plugin | An application's plugin and its conformance test; a plugin crate's manifest, library, tests, README, changelog, licences, `.gitignore`, Dependabot configuration, CI and release workflows, `package.json` and custom-element cases |
| Renderer | Field, column, entry, custom page, the asset module's build and the theme |

A field, a column and an entry bind to a column, so their templates write a value beside the props: `type Value = String` in the Rust declaration, `{{ name }}Value` under the `$defs` of `component.value.schema.json.stub`, and the renderer's and the element's templates type the component's value with it. A widget, a hook and a custom page bind to none, and their templates write props alone.

A renderer provides six templates by name: `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`, each with its renderer's file extension. Its frontend package keeps them and type-checks them as the generators fill them, and its crate carries a copy. The [command reference](../reference/commands.md) lists each command's files and flags.

### The asset module's build

`extensions.vite.config` builds an asset module for the panel's renderer, and two generators write from it: `make:halogen-component` and `make:halogen-page --custom` for the application's module, and `make:halogen-plugin --crate` for a plugin crate's. A copy of yours keeps these placeholders:

| Placeholder | The application's module | A plugin crate's module |
|---|---|---|
| `{{ entry }}` | `resources/js/halogen-extensions.ts` | `resources/js/<plugin>.ts` |
| `{{ out_dir }}` | `public/build/halogen-extensions` | `dist`, the directory that the crate embeds |
| `{{ file_name }}` | `extensions.js` | `<plugin>.js` |
| `{{ build_script }}`, `{{ watch_script }}` | `build:halogen`, `watch:halogen` | `build`, `watch` |
| `{{ external }}` | The import map's specifiers, which the build leaves to the panel | The same |

Keep `{{ external }}` in the build's external modules: a module that bundles its own copy of a shared specifier breaks the registry that the panel's components share.

Keep `manifest: 'manifest.json'` and Vite's default chunk names as well. The panel versions the module by the manifest beside it and loads the chunks by their hashed names, as [asset modules](asset-modules.md#loading-and-versions) explains. `{{ out_dir }}` is a directory of the module's own, which the build empties first, so no chunk of an earlier build stays behind and no other build's manifest shares it.

## Use the flags they share

| Flag | Effect |
|---|---|
| `--model` | Names the model of a command that reads one |
| `--path` | Reads the model from a file outside the crate's modules |
| `--generate`, `-G` | Fills what the command supports from the model's columns |
| `--force`, `-F` | Replaces files that exist |

A generator finds models through the modules and re-exports of the crate's root. A command that reads no model refuses the model flags. Actions, importers and widgets refuse `--generate`, and a table widget reads its resource's model rather than taking one.

## Follow what a generator adds to the panel

A generator writes its files and then adds what they declare to the panel in `src/admin/mod.rs`, so the application boots with them:

| Command | Adds to the panel |
|---|---|
| `make:halogen-resource` | `.resource::<resources::ProductResource>()` |
| `make:halogen-page` | `.page::<pages::..>()`, `.custom_page::<pages::..>()` with `--custom`, or an account or tenant page's own setter, such as `.profile::<pages::..>()` |
| `make:halogen-relation-manager` | `.add::<..>()` in its resource's `relation_managers` |
| `make:halogen-plugin` | `.plugin::<plugins::..>()`, for a plugin of the application |
| `make:halogen-panel` | The panel's registration, in `src/app.rs` |

`make:halogen-plugin --crate` adds nothing to the application. It writes the crate under `packages/`, where it publishes from a repository of its own, and prints the `cargo add --path` and the `.plugin::<..>()` line that install it in the application you develop it in. [Package and publish a plugin](../plugins/publish.md) walks through the crate.

A custom component and a custom page also need the asset module that registers them in the browser, and its manifest, the list of what the module registers, which the boot check reads: a panel that renders a component that no loaded module lists fails to boot. `make:halogen-component` and `make:halogen-page --custom` keep the two in step. They register the component or page in the module, `resources/js/halogen-extensions.ts` for the panel's renderer or `public/halogen/elements.js` for custom elements, and then list it in the module's manifest in the panel:

```text {title="src/admin/mod.rs"}
.asset_module(
    halogen::AssetModule::new::<halogen_react::React>("/build/halogen-extensions/extensions.js")
        .components([components::MapPicker::COMPONENT, components::Rating::COMPONENT])
        .pages([pages::CalendarPage::COMPONENT]),
)
```

The first component or page of a module adds the `asset_module` call. Each one after it joins that call's list, `.components([..])` for a field, a column, an entry or a widget and `.pages([..])` for a page, and a list that holds it already, by its type or by its name, stays as it is. The generator imports the trait whose `COMPONENT` it reads, such as `halogen::custom::CustomField`.

A manifest that the generator can't extend, such as a list kept in a constant, stays as you wrote it. The command prints the entry to add instead, and the boot check names the component until you add it.

## Troubleshooting

### An output file already exists

```text
src/admin/resources/products.rs already exists. Pass --force to overwrite it.
```

Keep a copy of the file before you pass `--force`.

### A command reads no model

```text
`make:halogen-page` reads no model, so it takes no --model.
```

Leave the model flags off a command that reads no model.

### The model is named twice

```text
The command names the model `Product` and --model names `Order`: name it once.
```

Name the same model in both places, or name it once.

### A template of yours isn't used

Check that the file is in `stubs/halogen` at the application's root, under the exact name of the template. A file of another name isn't a copy of it.

### A build writes to the wrong place

A copy of `extensions.vite.config` that hard-codes `public/build/halogen-extensions` or `resources/js/halogen-extensions.ts` writes a plugin crate's module there too. Replace the paths with the placeholders above.

### A changed chunk doesn't reach open pages

A copy of `extensions.vite.config` without `manifest: 'manifest.json'`, or with chunk names of its own, such as `chunkFileNames: 'halogen/[name].js'`, builds a module that the panel versions by its entry alone. A change to a chunk then leaves the module's version as it was, and browsers keep the chunk they cached. Publish the template again with `--force` and carry your changes over, or add the manifest and remove the chunk names.

## See also

- How-to: [Package and publish a plugin](../plugins/publish.md)
- How-to: [Integrate custom components](custom-components.md)
- How-to: [Package a renderer](renderer-integration.md)
- Reference: [Commands](../reference/commands.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
