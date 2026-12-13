package console

import (
	"context"
	"flag"
	"fmt"
	"go/token"
	"os"
	"path/filepath"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
)

// MakePage is make:halogen-page, which writes a page of the panel: a schema
// page by default, whose form lays out fields, entries and layouts, with
// --form one whose form its mount fills and its submit saves, with
// --read-only one whose entries show what its mount reads, the account
// pages (--profile, --registration) and a tenant's (--tenant-registration,
// --tenant-profile), or with --custom a custom page, which a component of
// the application's asset module renders with typed props, for the panel's
// renderer or with --element as a custom element. A schema, form or
// read-only page comes with its test.
type MakePage struct {
	panels             panels
	dir                string
	model              string
	custom             bool
	element            bool
	form               bool
	readOnly           bool
	profile            bool
	registration       bool
	tenantRegistration bool
	tenantProfile      bool
}

// Name returns the command's name.
func (*MakePage) Name() string { return "make:halogen-page" }

// Description returns the command's summary.
func (*MakePage) Description() string { return "Create a page of the panel" }

// Arguments declares NAME, the page.
func (*MakePage) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The page, such as Reports", Required: true}}
}

// Flags declares the page's kinds, --element, --model, a tenant page's
// model, and --dir, the panel's package directory.
func (m *MakePage) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&m.form, "form", false, "Make a schema page whose form its mount fills and its submit saves")
	flags.BoolVar(&m.readOnly, "read-only", false, "Make a read-only schema page, whose entries show what its mount reads")
	flags.BoolVar(&m.custom, "custom", false, "Make a custom page, which a component of the asset module renders with typed props")
	flags.BoolVar(&m.element, "element", false, "With --custom, write the page's component as a custom element, which every renderer hosts")
	flags.BoolVar(&m.profile, "profile", false, "Make the logged-in user's profile, which leads the user menu")
	flags.BoolVar(&m.registration, "registration", false, "Make the panel's sign-up page")
	flags.BoolVar(&m.tenantRegistration, "tenant-registration", false, "Make the page that registers a new tenant")
	flags.BoolVar(&m.tenantProfile, "tenant-profile", false, "Make the current tenant's profile")
	flags.StringVar(&m.model, "model", "", "With --tenant-registration or --tenant-profile, the tenant's model, else the page's name")
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory, and the ID of the panel whose renderer a custom page's component is written for")
}

// kind returns the page's kind, or "" when the flags name more than one.
func (m *MakePage) kind() string {
	kinds := map[string]bool{
		"form": m.form, "read-only": m.readOnly, "custom": m.custom, "profile": m.profile,
		"registration": m.registration, "tenant-registration": m.tenantRegistration, "tenant-profile": m.tenantProfile,
	}
	chosen := "schema"
	for name, on := range kinds {
		if !on {
			continue
		}
		if chosen != "schema" {
			return ""
		}
		chosen = name
	}

	return chosen
}

// Run writes the page, with its test or its component.
func (m *MakePage) Run(ctx context.Context, c *console.Console) error {
	kind := m.kind()
	tenant := kind == "tenant-registration" || kind == "tenant-profile"
	switch {
	case kind == "":
		return console.Usagef("make:halogen-page writes one kind of page: pass one of --form, --read-only, --custom, --profile, --registration, --tenant-registration and --tenant-profile, or none for a schema page")
	case m.element && kind != "custom":
		return console.Usagef("--element writes a custom page's component: pass --custom")
	case m.model != "" && !tenant:
		return console.Usagef("--model names a tenant page's model: pass --tenant-registration or --tenant-profile")
	}
	name := strings.TrimSuffix(str.Studly(c.Args[0]), "Page")
	if !token.IsExported(name) || !token.IsIdentifier(name) {
		return console.Usagef("%q isn't an exported Go type, such as Reports", c.Args[0])
	}
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	data := map[string]any{
		"Package": m.dir,
		"Module":  module,
		"Name":    name,
		"Page":    name + "Page",
		"Var":     str.Camel(name),
		"Kebab":   str.Kebab(name),
		"Title":   str.Headline(name),
		"Props":   name + "Props",
		"Path":    m.dir,
		"URL":     "/" + m.dir + "/" + str.Kebab(name),
	}
	if tenant {
		model := str.Studly(m.model)
		if model == "" {
			model = name
		}
		data["Tenant"], data["TenantTitle"], data["TenantHeadline"], data["TenantSlug"] = model, strings.ToLower(str.Headline(model)), str.Headline(model), str.Kebab(model)
		// A models package that doesn't parse leaves the key to its default.
		models, _ := readModels(filepath.Join(base, "models"))
		data["TenantKey"] = modelKey(models, model)
	}
	file := filepath.Join(m.dir, str.Snake(name)+".go")
	if kind == "custom" {
		return m.makeCustom(c, base, file, data)
	}
	stub := map[string]string{
		"schema":              "page.go.stub",
		"form":                "page.form.go.stub",
		"read-only":           "page.read_only.go.stub",
		"profile":             "page.profile.go.stub",
		"registration":        "page.registration.go.stub",
		"tenant-registration": "page.tenant_registration.go.stub",
		"tenant-profile":      "page.tenant_profile.go.stub",
	}[kind]
	test := ""
	if kind == "schema" || kind == "form" || kind == "read-only" {
		test = filepath.Join(m.dir, str.Snake(name)+"_test.go")
		data["Fields"], data["Submits"] = kind != "schema", kind == "form"
	}
	if err := missing(base, file, test); err != nil {
		return err
	}
	if err := write(base, file, stub, data); err != nil {
		return err
	}
	c.Successf("Page created at `%s`.", filepath.ToSlash(file))
	if test != "" {
		if err := write(base, test, "page_test.go.stub", data); err != nil {
			return err
		}
		c.Successf("Created `%s`, which opens the page.", filepath.ToSlash(test))
	}
	setter := map[string]string{"profile": "Profile", "registration": "Registration", "tenant-registration": "TenantRegistration", "tenant-profile": "TenantProfile"}[kind]
	if setter == "" {
		setter = "Pages"
	}
	c.Infof("List it with `.%s(%sPage())` on the panel.", setter, name)
	if tenant {
		c.Warnf("The page reads `models.%[1]s`'s Name and Slug, its `users` relation, and `policies.Create%[1]s` and `policies.Update%[1]s`: adjust it to the tenant model's own.", data["Tenant"])
	}

	return nil
}

// makeCustom writes a custom page, the props' schema of its component, and
// the component from the renderer's stub or the custom element's,
// registered in the application's asset module.
func (m *MakePage) makeCustom(c *console.Console, base, file string, data map[string]any) error {
	var renderer halogen.Renderer
	if !m.element {
		var err error
		if renderer, err = m.panels.renderer(m.dir); err != nil {
			return err
		}
	}
	name, kebab := data["Name"].(string), data["Kebab"].(string)
	target := assetModule{renderer: renderer}
	schema := filepath.Join("resources", "js", "halogen", kebab+".schema.json")
	component := target.file("pages", kebab)
	if err := missing(base, file, schema, component); err != nil {
		return err
	}
	if err := write(base, file, "custom_page.go.stub", data); err != nil {
		return err
	}
	c.Successf("Page created at `%s`.", filepath.ToSlash(file))
	if err := write(base, schema, "component.schema.json.stub", data); err != nil {
		return err
	}
	c.Successf("Its props' schema created at `%s`.", filepath.ToSlash(schema))
	tag := "app-" + kebab + "-page"
	values := map[string]string{"name": name, "kebab": kebab, "tag": tag, "props": name + "Props", "types": "../../../resources/js/halogen/" + kebab + ".schema"}
	var source string
	if renderer != nil {
		stub, err := rendererStub(base, renderer, "page.custom")
		if err != nil {
			return err
		}
		source = renderStub(stub, values)
	} else {
		var err error
		if source, err = neutralStub(base, "element.page.js.stub", values); err != nil {
			return err
		}
	}
	if err := create(filepath.Join(base, component), []byte(source)); err != nil {
		return err
	}
	c.Successf("Created `%s`.", component)
	load, err := target.register(c, base, registration{name: name, tag: tag, file: component, page: true})
	if err != nil {
		return err
	}
	c.Infof("List it with `.CustomPages(halogen.NewCustomPage(%sPage{}))` on the panel, and load the module with `%s`.", name, load)
	c.Warnf("Describe `%sProps` in %s, from which `npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen` generates its TypeScript.", name, filepath.ToSlash(schema))

	return nil
}

// modelKey returns the Go type of the key of models' model, int64 when it
// can't be read.
func modelKey(models map[string]modelStruct, model string) string {
	for _, field := range models[model].fields {
		if field.column == "id" && field.goType != "" {
			return field.goType
		}
	}

	return "int64"
}

// missing returns an error that names the first of paths, relative to base,
// that is there already, which a generator never overwrites. An empty path
// is none.
func missing(base string, paths ...string) error {
	for _, path := range paths {
		if path == "" {
			continue
		}
		if _, err := os.Stat(filepath.Join(base, path)); err == nil {
			return fmt.Errorf("`%s` is there already", filepath.ToSlash(path))
		}
	}

	return nil
}

// write renders the stub name with data into the new file at path, relative
// to base, which a generator never overwrites.
func write(base, path, name string, data any) error {
	source, err := render(base, name, data)
	if err != nil {
		return err
	}
	err = create(filepath.Join(base, path), source)
	if exists(err) {
		return fmt.Errorf("`%s` is there already: %w", filepath.ToSlash(path), err)
	}

	return err
}
