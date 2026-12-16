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

Make the generators write code that matches your application by overriding the templates they write from. Start with the panel installed and its renderer chosen. Everything a generator writes is ordinary code that you own from then on, in your application or in a plugin module of your own.

## Publish the templates

```shell
laravel halogen:stubs
```

`halogen:stubs` copies the bundled templates into `stubs/halogen`: Halogen's own, and the renderer's of each listed panel. A generator reads the application's copy when a file of that exact name exists there, and the bundled template otherwise.

## Edit a template

A catalog's resource can let the team read records while it keeps writes for the admins:

```text {title="stubs/halogen/resource.go.stub"}
package {{.Package}}

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"{{.Module}}/models"
)

// {{.Function}} is the {{.Label}} resource, which every member of the team
// reads and the admins change.
func {{.Function}}() *Resource[models.{{.Model}}] {
	team := func(context.Context, *models.User) error { return nil }
	admins := func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin changes a {{.Label}}.")
	}
	change := func(*models.{{.Model}}) auth.Ability[models.User] { return admins }

	return panels.NewResource[models.{{.Model}}]().{{if .Title}}
		RecordTitleAttribute({{.Title}}).{{end}}
		Policy(Policy[models.{{.Model}}]{
			ViewAny: func() auth.Ability[models.User] { return team },
			Create:  func() auth.Ability[models.User] { return admins },
			Update:  change,
			Delete:  change,
		}).
		Form(func(p *models.{{.Model}}) *form.Form {
			return form.New({{range .Fields}}
				{{.}},{{end}}
			)
		}).
		Table(func(p *models.{{.Model}}) *table.Table {
			return table.New({{range .Columns}}
				{{.}},{{end}}
			)
		}){{if .Managers}}.
		RelationManagers({{range $i, $m := .Managers}}{{if $i}}, {{end}}{{$m}}{{end}}){{end}}
}
```

A Go template is a `text/template`, whose actions read the generator's values, such as `{{.Model}}` and the `{{range .Fields}}` that `--generate` fills. Keep the actions the template needs, the package, the module's path and the model's name among them. A value the generator doesn't have renders as `<no value>`. The generator formats the Go it writes with `go/format`, and a template that doesn't render Go fails the command, naming the template and the line:

```text
the resource.go.stub stub doesn't render Go: 2:14: expected ')', found '{'
```

The renderer's templates and the custom elements' use `{{ name }}` placeholders instead, which the generator replaces with their values, leaving a placeholder it doesn't know as written.

## Keep only what you change

Delete the copies you didn't change, so that those templates keep following the installed module. Running `halogen:stubs` again writes the copies that are missing and keeps the ones you have. `--force` overwrites them, so read the diff in version control before you keep the result.

Read your copies again on each upgrade: a bundled template may follow an API change that your copy hides, such as a field of `halogen.Policy` that a resource's pages need, or the Vite manifest that the asset module's build writes.

## Choose the template

| Family | Templates |
|---|---|
| Resource | Resource, with its policy, and resource test |
| Relation manager | Relation manager |
| Action | Record, bulk and page action, with their test |
| Page | Schema, form, read-only, profile, registration, tenant and custom-page declarations, with their test |
| Widget | Stats, charts and tables |
| Export and import | Exporter and importer |
| Component | Go declarations of fields, columns, entries, widgets and hooks, their schemas, and custom elements of each kind and of a page |
| Panel and cluster | The panel, its boot test and a cluster |
| Storage | Each store that `halogen:install` writes, and the migrations of the notifications, saved views, activity log, discussions, collaborative drafts and imported rows |
| Plugin | An application's plugin and its conformance test; a plugin module's `go.mod`, library, tests, migrations, README, changelog, license, `.gitignore`, Dependabot configuration, Stylelint configuration, CI, compatibility and release workflows, `package.json` and custom-element cases |
| Theme | A theme module's library, test, stylesheet, README, `.gitignore`, Dependabot configuration, Stylelint configuration, CI and `package.json` |
| Renderer | Field, column, entry, custom page, the asset module's build and the theme |

A [custom field, column or entry](custom-components.md) binds to a column, so its templates write a value beside the props. The Go constructor takes the field's pointer, whose type is the value's. `{{.Name}}Value` sits under the `$defs` of `component.value.schema.json.stub`, and the renderer's and the element's templates type the component's value with it. A widget, a hook and a custom page bind to none, and their templates write props alone.

A renderer provides six templates by name: `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`, which `halogen:stubs` copies as `component.field.tsx.stub` and the like, with its renderer's file extension. Its frontend package keeps them and type-checks them as the generators fill them, and its Go package embeds a copy. The [command reference](../reference/commands.md) lists each command's files and flags.

### The asset module's build

`extensions.vite.config` builds an asset module for the panel's renderer, and two generators write from it: `make:halogen-component` and `make:halogen-page --custom` for the application's module, written to `vite.halogen.config.ts`, and `make:halogen-plugin --module` for a plugin module's, without `--element`. A copy of yours keeps these placeholders:

| Placeholder | The application's module | A plugin module's |
|---|---|---|
| `{{ entry }}` | `resources/js/halogen-extensions.ts` | `src/<plugin>.ts` |
| `{{ out_dir }}` | `public/build/halogen-extensions` | `../go/dist`, the directory that the Go module embeds |
| `{{ file_name }}` | `extensions.js` | `<plugin>.js` |
| `{{ build_script }}`, `{{ watch_script }}` | `build:halogen`, `watch:halogen` | `build`, `watch` |
| `{{ external }}` | The import map's specifiers, which the build leaves to the panel | The same |

Keep `{{ external }}` in the build's external modules: a module that bundles its own copy of a shared specifier breaks the registry that the panel's components share.

Keep `manifest: 'manifest.json'` and Vite's default chunk names as well. The panel versions the module by the manifest beside it and loads the chunks by their hashed names, as [asset modules](asset-modules.md#loading-and-versions) explains. `{{ out_dir }}` is a directory of the module's own, which the build empties first, so no chunk of an earlier build stays behind and no other build's manifest shares it.

## Use the flags they share

| Flag | Effect |
|---|---|
| `--dir` | Names the panel's package directory, `admin` unless you pass another |
| `--model` | Names the model of a command that reads one beside its name |
| `--generate` | Fills what the command supports from the model and its table |
| `--force`, `-F` | Replaces files that exist, for `halogen:stubs`, `make:halogen-panel` and `make:halogen-cluster` |

A generator finds models among the structs of the application's `models` package, and with `--generate` reads their tables from the database, so run the migrations first. A command that reads no model refuses `--model`, and only the resource and exporter generators take `--generate`.

## Follow what a generator adds to the panel

A generator writes its files and prints the line that adds what they declare to the panel, for you to add in `admin/panel.go`. It changes no file of yours that exists:

| Command | Prints |
|---|---|
| `make:halogen-resource` | `.Resources(Stores())` |
| `make:halogen-page` | `.Pages(ReportsPage())`, `.CustomPages(halogen.NewCustomPage(CalendarPage{}))` with `--custom`, or an account or tenant page's own setter, such as `.Profile(AccountPage())` |
| `make:halogen-relation-manager` | `.RelationManagers(CustomerOrders())` on the owner's resource |
| `make:halogen-plugin` | `.Plugins(plugins.Reviews{})`, for a plugin of the application |
| `make:halogen-panel` | The panel's `Panel()` entry in `Packages` in `bootstrap/app.go` |

`make:halogen-plugin --module` adds nothing to the application. It writes the module under `packages/`, where it publishes from a repository of its own. It prints the `go get`, or the `go mod edit -replace` while you develop it, and the `.Plugins(..)` line that install it. [Package and publish a plugin](../plugins/publish.md) walks through the module.

A custom component and a custom page also need the asset module that registers them in the browser, and its manifest, the list of what the module registers. The boot check reads it: a panel that renders a component that no loaded module lists fails to boot. `make:halogen-component` and `make:halogen-page --custom` register the component or page in the module, `resources/js/halogen-extensions.ts` for the panel's renderer or `public/halogen/elements.js` for custom elements, and print the manifest that lists it:

```text
Load the module with `.AssetModules(halogen.NewAssetModule(react.New(), "/build/halogen-extensions/extensions.js").Components("Gauge"))` on the panel.
```

Each command prints the one name it wrote. The first component or page of a module adds the `AssetModules` call. Each one after it joins that module's list, `Components` for a field, a column, an entry, a widget or a hook and `Pages` for a page. The boot check names a component until you list it.

## Troubleshooting

### An output file already exists

```text
a resource is at `admin/products.go` already
```

A generator never writes over a file. Move the file aside, or pick another name, before you run the command again.

### A command reads no model

```text
--model names a tenant page's model: pass --tenant-registration or --tenant-profile
```

Leave the model flag off a command that reads no model.

### An action names a model and a page [#the-model-is-named-twice]

```text
--page writes an action of a page's header, which runs on no record: leave out --model and --bulk
```

Name the model whose records the action runs on, or the page whose header runs it, not both.

### A template of yours isn't used

Check that the file is in `stubs/halogen` at the application's root, under the exact name of the template. A file of another name isn't a copy of it.

### A build writes to the wrong place

A copy of `extensions.vite.config` that hard-codes `public/build/halogen-extensions` or `resources/js/halogen-extensions.ts` writes a plugin module's build there too. Replace the paths with the placeholders above.

### A changed chunk doesn't reach open pages

A copy of `extensions.vite.config` without `manifest: 'manifest.json'`, or with chunk names of its own, such as `chunkFileNames: 'halogen/[name].js'`, builds a module that the panel versions by its entry alone. A change to a chunk then leaves the module's version as it was, and browsers keep the chunk they cached. Publish the template again with `--force` and carry your changes over, or add the manifest and remove the chunk names.

## See also

- How-to: [Package and publish a plugin](../plugins/publish.md)
- How-to: [Integrate custom fields, columns and entries](custom-components.md)
- How-to: [Integrate custom elements](custom-elements.md)
- Reference: [Commands](../reference/commands.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
