---
title: Customize the generators
description: Override the templates used by Halogen commands and keep generated registrations and browser builds in sync.
type: how-to
related:
  - reference/commands
  - extending/custom-components
  - extending/asset-modules
  - extending/build-a-plugin
---

Run `laravel halogen:stubs` to copy Halogen's templates and the renderer's templates into `stubs/halogen`.

## Edit a template

:::rust
To change the policy generated for each resource, edit `policy.rs.stub`. Keep `{{ uses }}` for imports, `{{ policy }}` for the policy type and `{{ model }}` for the record type. Change the body of the relevant ability.
:::

:::go
To change each resource's policy, edit `resource.go.stub`. The generator uses `text/template`. Keep `{{.Package}}`, `{{.Module}}`, `{{.Function}}` and `{{.Model}}` for names and imports. Change the abilities passed to the resource.
:::

Generate a resource in a scratch application. Check its policy and registration before sharing the template. Keep only the templates you changed. A local file of the exact name wins over the bundled copy. Removing the override restores the bundled template for future runs.

## Choose the template

| Family | Files it controls |
|---|---|
| Panel, dashboard, cluster, policy | Panel setup, access and navigation |
| Models and migrations | Storage selected by `halogen:install` |
| Resource, relation manager, action, page, widget | Declarations and their tests |
| Component and element | Declarations, props schemas, browser files and registrations |
| Plugin and theme | Application files and standalone package repositories |
| Renderer | `component.field`, `component.column`, `component.entry`, `page.custom`, `theme.css` and `extensions.vite.config` |

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Model | `--model` | `--model` | Chooses a model for commands that read one. |
| Source | `--path` | `--dir` | Selects a model file in Rust or a panel directory in Go. |
| Generate | `--generate`, `-G` | `--generate`, `-G` | Derives supported declarations from the model. |
| Overwrite | `--force`, `-F` | `--force`, `-F` | Replaces existing files on commands that support it. Save local edits first. |

## Register generated code

:::rust
Use `user-command` for the installer’s `make:halogen-user` command. Check the generator’s edits to the panel, including `resource`, `page`, `custom_page` and `plugin`. A relation manager goes in `relation_managers`. Register panels in `src/app.rs`. A plugin generated with `--crate` needs separate installation. Check the `plugin.crate.*`, `theme.crate.*` and shared `plugin/` templates for standalone packages.
:::

:::go
Apply the printed registration to `Resources`, `Pages`, `CustomPages`, `Plugins` or the owner's `RelationManagers`. List panels in `Packages` in `bootstrap/app.go`. Install a plugin generated with `--module` separately. Check `plugin.module.*`, `theme.module.*` and the shared `plugin/` templates for standalone packages.
:::

## Build application and plugin modules

Keep `{{ entry }}`, `{{ out_dir }}` and `{{ file_name }}` in the Vite template. Application builds write `extensions.js` in `public/build/halogen-extensions`. Plugin builds run in `ui/` and copy their output into the package.

Keep the build isolated from the main Vite output. Avoid overriding `chunkFileNames` with a fixed filename. Preserve `{{ build_script }}`, `{{ watch_script }}` and `{{ external }}`. Leave shared dependencies external and keep `manifest.json` beside the entry with content hashes in chunk names. See [Loading and versions](asset-modules.md#loading-and-versions).
