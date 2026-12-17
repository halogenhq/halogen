---
title: Customize the generators
description: Change the templates that halogen:install and the make:halogen-* generators write from, and see what each generator adds to your panel.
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

Make the installer and the generators write code that matches your application by overriding the templates they write from. Start with the panel installed and its renderer chosen. Everything a generator writes is ordinary code that you own from then on, in your application or in a plugin crate of your own.

## Publish the templates

```shell
laravel halogen:stubs
```

`halogen:stubs` copies every template into `stubs/halogen`: Halogen's own, and those of the panel's renderer. A command reads your application's copy when a file of that exact name exists there, and the bundled template otherwise.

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

Keep the placeholders the template needs, such as the imports, the model's name and the policy's. The generator replaces each with its value, and leaves a placeholder it doesn't know as written. It formats the Rust it writes with your application's rustfmt configuration.

## Keep only what you change

Delete the copies you didn't change, so that those templates keep following the installed package. Running `halogen:stubs` again writes the copies that are missing and keeps the ones you have. `--force` overwrites them, so read the diff in version control before you keep the result.

Read your copies again on each upgrade. A bundled template may follow an API change that your copy hides, such as the `type Value` that a custom field's trait asks for, or the Vite manifest that the asset module's build writes.

## Choose the template

The first word of a template's name is its family:

| Family | Templates |
|---|---|
| `panel`, `dashboard`, `cluster` | The admin panel with its dashboard and boot test, a panel beside it, and a cluster |
| `policy` | The admin panel's access rule, with and without verified email addresses, and a resource's policy |
| `user-command` | The `make:halogen-user` command that the installer writes |
| `model`, `migration` | The models and migrations of the installer's storage options: notifications, saved views, the activity log, discussions, collaborative drafts, imports, access tokens and OAuth |
| `resource` | A resource and its test, and the methods that the exporter, the importer and the relation managers add to it |
| `relation-manager` | A relation manager |
| `action` | A record, bulk or page action, with its test |
| `page` | Schema, form, read-only, account, tenant and custom pages, with their tests |
| `widget` | Stats, charts and tables |
| `component` | The Rust declarations of fields, columns, entries, widgets and hooks, and the schemas of their props |
| `element`, `elements` | The custom elements of each kind, and the module that registers them |
| `extensions` | The module that registers the components written for your renderer |
| `plugin` | An application's plugin with its conformance test, and the files of a plugin's crate, `plugin.crate.*` |
| `plugin/` | A directory: the asset modules of plugins, and the files of a plugin's or a theme's repository outside its crate |
| `theme` | The files of a theme's crate, `theme.crate.*`, and the entry of your own theme, which the renderer provides |

A template can be a part that a command adds to another one. `policy.view.rs.stub` is the `view` method that a resource's policy takes with `--view`, and `plugin.crate.release.yml.stub` holds the job that a crate adds to its repository's release workflow. A part fills a placeholder of the template it joins, such as `{{ view }}` above, so a copy without that placeholder leaves the part out.

A field, a column and an entry bind to a column, so their templates write a value beside the props. It's `type Value = String` in the Rust declaration and `{{ name }}Value` under the `$defs` of `component.value.schema.json.stub`, and the component's template types its value with it. A widget, a hook and a custom page bind to none, and their templates write props alone.

A renderer provides six templates by name: `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`. `halogen:stubs` gives the first four the renderer's file extension, as in `component.field.tsx.stub`. The renderer's frontend package keeps them and type-checks them as the generators fill them, and its crate carries a copy. The [command reference](../reference/commands.md) lists each command's files and flags.

### The asset module's build

`extensions.vite.config` builds an asset module for the panel's renderer. `make:halogen-component` and `make:halogen-page --custom` write from it for the application's module, and `make:halogen-plugin --crate` for a plugin's, without `--element`. A copy of yours keeps these placeholders:

| Placeholder | The application's module | A plugin's module, from `ui/` |
|---|---|---|
| `{{ entry }}` | `resources/js/halogen-extensions.ts` | `src/<plugin>.ts` |
| `{{ out_dir }}` | `public/build/halogen-extensions` | `dist`, which the build copies into the crate |
| `{{ file_name }}` | `extensions.js` | `<plugin>.js` |
| `{{ build_script }}`, `{{ watch_script }}` | `build:halogen`, `watch:halogen` | `build`, `watch` |
| `{{ external }}` | The import map's specifiers, which the build leaves to the panel | The same |

Keep `{{ external }}` in the build's external modules. A module that bundles its own copy of a shared specifier breaks the registry that the panel's components share.

Keep `manifest: 'manifest.json'` and Vite's default chunk names as well. The panel versions the module by the manifest beside it and loads the chunks by their hashed names, as [asset modules](asset-modules.md#loading-and-versions) explains. `{{ out_dir }}` is a directory of the module's own, which the build empties first. No chunk of an earlier build stays behind, and no other build's manifest shares the directory.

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

A generator parses the file and edits the code it finds there, keeping your comments and formatting settings. When it can't read the file, or your panel is built in another shape, it leaves the file as it is and prints the line to add.

`make:halogen-plugin --crate` adds nothing to the application. It writes a repository under `packages/`, with the crate in `rust/`. It prints the `cargo add --path` and the `.plugin::<..>()` line that install it in the application you develop it in. [Package and publish a plugin](../plugins/publish.md) walks through it.

A custom component and a custom page also need the asset module that registers them in the browser. The panel declares that module with a manifest, the list of what it registers. The boot check reads the list, and a panel that renders a component that no loaded module lists fails to boot.

`make:halogen-component` and `make:halogen-page --custom` keep the module and its manifest in step. They register the component or page in `resources/js/halogen-extensions.ts` for the panel's renderer, or in `public/halogen/elements.js` for custom elements. They then list it in the module's manifest in the panel:

```text {title="src/admin/mod.rs"}
.asset_module(
    halogen::AssetModule::new(halogen_react::React, "/build/halogen-extensions/extensions.js")
        .components([components::MapPicker::COMPONENT, components::Rating::COMPONENT])
        .pages([pages::CalendarPage::COMPONENT]),
)
```

The first component or page of a module adds the `asset_module` call, and each one after it joins that call's list. `.components([..])` holds the fields, columns, entries and widgets, and `.pages([..])` the pages. A list that holds it already, by its type or by its name, stays as it is. The generator imports the trait whose `COMPONENT` it reads, such as `halogen::custom::CustomField`.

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

The panel versions a module by its entry alone when the build writes no manifest or names its chunks itself, as with `chunkFileNames: 'halogen/[name].js'`. A change to a chunk then leaves the module's version as it was, and browsers keep the chunk they cached. Publish the template again with `--force` and carry your changes over, or add `manifest: 'manifest.json'` and remove the chunk names.

## See also

- How-to: [Package and publish a plugin](../plugins/publish.md)
- How-to: [Integrate custom components](custom-components.md)
- How-to: [Package a renderer](renderer-integration.md)
- Reference: [Commands](../reference/commands.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
