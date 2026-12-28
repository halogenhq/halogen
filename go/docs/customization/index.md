# Customization

Choose how to change the look of a panel, add your own content to its pages or draw a part of it yourself.

## Introduction

Halogen draws the pages of your panel from the fields, columns and actions that you describe on the server. You may change how those pages look, add your own content to them, or replace a part with a component you wrote.

Each section below covers one kind of change, from the smallest to the largest.

## Changing the look

To set your own color, logo or font, use the methods of the panel described in [Appearance](../panels/appearance.md). You don't need any CSS.

To go further, such as changing the shape of the buttons, write a [theme](themes.md). A theme is a stylesheet that changes Halogen's [design tokens](design-tokens.md), the CSS variables that every part of the panel reads.

## Adding content to a page

A [render hook](render-hooks.md) adds a component of yours at a named place of the panel, such as under the login form or beside the search field. The rest of the page stays the same.

If your content needs its own address, add a [custom page](../panels/custom-pages.md) instead. It gets a link in the sidebar, and you choose who may open it. To add numbers or a chart to a dashboard or a list, write a [widget](../widgets/index.md).

## Drawing a part yourself

A field of Halogen may fit even if no column holds its value. A [related value](custom-components.md#storing-a-value-in-another-table) loads and saves it in your own code, and you write no JavaScript.

When no field, column or filter fits your data, you may write a [custom component](custom-components.md). For a field, you draw the control, and Halogen adds the label, validates the value and saves it.

You may write a component in one of two ways:

- **For your panel's [renderer](../getting-started/installation.md#choosing-a-renderer).** The renderer is the package that draws the panel with React, Vue or Svelte. You write the component in the same framework, and may use [the panel's own controls](panel-controls.md) and Tailwind classes. This is the best choice for your own application.
- **As a [custom element](custom-elements.md).** You write it in plain JavaScript without a build step, or with a small library that you bundle. It works with every renderer, which makes it the best choice for a plugin that you share.

## Sharing your changes

You may put several changes in a plugin, which a panel adds with one line. See how to [install a plugin](../plugins/index.md), [build your own](../plugins/build-a-plugin.md) or [publish one](../plugins/publish-a-plugin.md).

## Changing what the commands generate

Commands such as `make:halogen-resource` write files from templates. If you make the same edits after each command, [change the templates](../reference/commands.md#generators) instead.

## What stays on the server

Components run in the browser, where a user can read everything that you send them. Load your data and check permissions on the server, and send only what the user may see. For example, count the products that run low on the server and send the number, instead of sending the products.

## Writing your own renderer

You may write a renderer to draw the whole panel your own way, or with a framework that Halogen has no renderer for. This is a large task: a renderer draws every page and component of Halogen.

Create a module with a type that implements `halogen.Renderer`, and embed the files that your frontend builds. This renderer uses Solid:

```go title="solid.go"
import (
	"embed"
	"io/fs"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
)

//go:embed all:dist
var dist embed.FS

//go:embed stubs
var stubs embed.FS

// Solid draws a panel's pages with Solid and its Inertia adapter.
type Solid struct{}

// New returns the Solid renderer.
func New() *Solid { return &Solid{} }

// ID names the renderer as its asset modules' target.
func (*Solid) ID() string { return "solid" }

// Bundle returns the embedded bundle, with what the import map and the
// generators read of it.
func (s *Solid) Bundle() halogen.RendererBundle {
	files, _ := fs.Sub(dist, "dist")
	read := func(file string) string {
		stub, _ := stubs.ReadFile("stubs/" + file)
		return string(stub)
	}

	return halogen.RendererBundle{
		ID:         s.ID(),
		Package:    "solid-halogen",
		Stylesheet: "solid-halogen/app.css",
		Assets:     files,
		SharedModules: []halogen.SharedModule{
			{Specifier: "solid-js", Entry: "runtime/solid.js"},
			{Specifier: "inertia-adapter-solid", Entry: "runtime/inertia-solid.js"},
		},
		Extension: "tsx",
		Pages:     "src/pages",
		Stubs: map[string]string{
			"component.field":        read("component.field.tsx.stub"),
			"component.column":       read("component.column.tsx.stub"),
			"component.entry":        read("component.entry.tsx.stub"),
			"page.custom":            read("page.custom.tsx.stub"),
			"extensions.vite.config": read("extensions.vite.config.stub"),
			"theme.css":              read("theme.css.stub"),
		},
	}
}

// Register serves the bundle at /vendor/halogen-solid/.
func (s *Solid) Register(app *laravel.Registrar) error {
	s.Bundle().Serve(app)

	return nil
}

```

`Bundle` returns the files of your package and how a panel loads them. `Register` is the method of every Laravel Go package. Here it serves the files, using the `Serve` method of `RendererBundle`.

Your renderer sets these values:

| Value | In code | Holds |
|---|---|---|
| Name | `ID` | A short name in lowercase, which the [asset modules](custom-components.md#targets) for this renderer use too. |

| npm package | `Package`, `Stylesheet` | The package that components import, and the stylesheet that a theme imports. |
| Files | `Assets` | The built files. |
| Shared code | `SharedModules` | The packages that components share with the panel, each with its file. |
| Pages | `Pages`, `Extension` | The directory and the file extension of your pages, so that the panel can load the first one early. |

| Templates | `Stubs` | The six [templates](../reference/commands.md#generators) that commands write components from. |

A component must use the same copy of a package as the panel. List the packages of your framework in `SharedModules`. Halogen shares four more packages, and your bundle must have a file for each:

| Package | File |
|---|---|
| `@halogenhq/core` | `runtime/halogen-core.js` |
| `@halogenhq/core/registry` | `runtime/halogen-core-registry.js` |
| `@inertiajs/core` | `runtime/inertia-core.js` |
| `@tiptap/core` | `runtime/tiptap-core.js` |

The bundle must also contain `app.js`, `app.css`, `fonts.css`, `manifest.json` and `version.json`. See the [renderer contract](../shared/renderer-contract.md) for everything that your code does in the browser.

To use the renderer, call `.Renderer(solid.New())` on a panel. Halogen checks the bundle when the application starts. You may test it using `halogentest.AssertRendererConforms(t, solid.New())`, which fails if a file, page or template is missing.
