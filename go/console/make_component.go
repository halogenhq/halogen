package console

import (
	"context"
	"flag"
	"go/token"
	"path/filepath"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
)

// MakeComponent is make:halogen-component, which writes a form field, with
// --column a table column, or with --entry an entry, whose component is the
// application's own, for the panel's renderer, or with --element as a
// custom element, which every renderer hosts and which may also be a
// widget's content (--widget) or a render hook's component (--hook): the
// constructor that the panel's declarations call, the props that the
// component receives, the component's <name>.schema.json, which describes
// them, and the component itself, registered in the application's asset
// module.
type MakeComponent struct {
	panels  panels
	dir     string
	column  bool
	entry   bool
	widget  bool
	hook    bool
	element bool
}

// Name returns the command's name.
func (*MakeComponent) Name() string { return "make:halogen-component" }

// Description returns the command's summary.
func (*MakeComponent) Description() string {
	return "Create a field, column, entry, widget or render hook whose component is the application's own"
}

// Arguments declares NAME, the component.
func (*MakeComponent) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The component, such as MapPicker", Required: true}}
}

// Flags declares the kinds, --column, --entry, --widget and --hook, a form
// field by default, --element, and --dir, the panel's package directory.
func (m *MakeComponent) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&m.column, "column", false, "Make a table column rather than a form field")
	flags.BoolVar(&m.entry, "entry", false, "Make an entry of an infolist rather than a form field")
	flags.BoolVar(&m.widget, "widget", false, "With --element, make a widget's content rather than a form field")
	flags.BoolVar(&m.hook, "hook", false, "With --element, make a render hook's component rather than a form field")
	flags.BoolVar(&m.element, "element", false, "Write the component as a custom element, which imports no framework, rather than for the panel's renderer")
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory, and the ID of the panel whose renderer the component is written for")
}

// kind returns the contract's name of the component's kind, or "" when the
// flags name more than one.
func (m *MakeComponent) kind() string {
	kinds := map[string]bool{"column": m.column, "entry": m.entry, "widget": m.widget, "hook": m.hook}
	chosen := "field"
	for name, on := range kinds {
		if !on {
			continue
		}
		if chosen != "field" {
			return ""
		}
		chosen = name
	}

	return chosen
}

// Run writes the component's constructor and props, its schema and the
// component, and registers it in the asset module.
func (m *MakeComponent) Run(ctx context.Context, c *console.Console) error {
	kind := m.kind()
	switch {
	case kind == "":
		return console.Usagef("make:halogen-component writes one kind of component: pass one of --column, --entry, --widget and --hook, or none for a form field")
	case (kind == "widget" || kind == "hook") && !m.element:
		return console.Usagef("--%s writes a custom element, which the renderer's stubs have no kind of: pass --element", kind)
	}
	name := str.Studly(c.Args[0])
	if !token.IsExported(name) || !token.IsIdentifier(name) {
		return console.Usagef("%q isn't an exported Go type, such as MapPicker", c.Args[0])
	}
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	var renderer halogen.Renderer
	if !m.element {
		var err error
		if renderer, err = m.panels.renderer(m.dir); err != nil {
			return err
		}
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	kebab := str.Kebab(name)
	target := assetModule{renderer: renderer}
	data := map[string]any{
		"Package": m.dir,
		"Module":  module,
		"Name":    name,
		"Kebab":   kebab,
		"Props":   name + "Props",
		"Kind":    kind,
	}
	file := filepath.Join(m.dir, str.Snake(name)+".go")
	schema := filepath.Join("resources", "js", "halogen", kebab+".schema.json")
	component := target.file("components", kebab)
	if err := missing(base, file, schema, component); err != nil {
		return err
	}
	if err := write(base, file, "component.go.stub", data); err != nil {
		return err
	}
	c.Successf("Component created at `%s`.", filepath.ToSlash(file))
	schemaStub := "component.schema.json.stub"
	if kind == "field" || kind == "column" || kind == "entry" {
		schemaStub = "component.value.schema.json.stub"
	}
	if err := write(base, schema, schemaStub, data); err != nil {
		return err
	}
	c.Successf("Its props' schema created at `%s`.", filepath.ToSlash(schema))
	tag := "app-" + kebab
	values := map[string]string{"name": name, "kebab": kebab, "tag": tag, "props": name + "Props", "types": "../../../resources/js/halogen/" + kebab + ".schema"}
	var source string
	if renderer != nil {
		stub, err := rendererStub(base, renderer, "component."+kind)
		if err != nil {
			return err
		}
		source = renderStub(stub, values)
	} else if source, err = neutralStub(base, "element."+kind+".js.stub", values); err != nil {
		return err
	}
	if err := create(filepath.Join(base, component), []byte(source)); err != nil {
		return err
	}
	c.Successf("Created `%s`.", component)
	load, err := target.register(c, base, registration{name: name, tag: tag, file: component})
	if err != nil {
		return err
	}
	c.Infof("Load the module with `%s` on the panel.", load)
	switch kind {
	case "field", "column", "entry":
		c.Infof("Use it as `%s(&p.Field)`.", name)
	case "widget":
		c.Infof("Use it as a widget's content, `widgets.NewCustom(%sProps{})`.", name)
	default:
		c.Infof("List it with `.RenderHooks(%s(schema.RenderHookBodyEnd))` on the panel, in the place that it renders in.", name)
	}
	built := ""
	if renderer != nil {
		built = ", run `npm run build:halogen`"
	}
	c.Warnf("Describe `%sProps` in %s, from which `npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions` generates its TypeScript%s, and check its props with `halogentest.AssertCustomProps`.", name, filepath.ToSlash(schema), built)

	return nil
}
