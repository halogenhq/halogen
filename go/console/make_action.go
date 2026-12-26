package console

import (
	"context"
	"flag"
	"go/token"
	"path/filepath"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"
)

// makeActionCommand is make:halogen-action, which writes an action over a model of
// the application's models package: a record action, or with --bulk an
// action on the records selected in a table, which the policy's Update
// authorizes, or with --page an action in a page's header, which the panel's
// access authorizes, with --input the modal that asks for its input, and
// the test that runs it. A record's action asks the policies package's
// Update of the model, which it writes to deny everyone when there is none.
type makeActionCommand struct {
	dir   string
	model string
	page  string
	bulk  bool
	input bool
}

// Name returns the command's name.
func (*makeActionCommand) Name() string { return "make:halogen-action" }

// Description returns the command's summary.
func (*makeActionCommand) Description() string {
	return "Create an action of a resource's rows, of its table's selection or of a page's header"
}

// Arguments declares NAME, the action's type.
func (*makeActionCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The action's type, such as Publish", Required: true}}
}

// Flags declares --model, --bulk, --page, --input and --dir, the panel's
// package directory.
func (m *makeActionCommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.model, "model", "", "The model's type in the models package that the action runs on, such as Post")
	flags.BoolVar(&m.bulk, "bulk", false, "Run the action on the records selected in the resource's table")
	flags.StringVar(&m.page, "page", "", "Run the action from the header of the page of this name, such as Reports, on no record")
	flags.BoolVar(&m.input, "input", false, "Give the action an input, which its modal asks for before it runs")
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
}

// Run writes the action and its test.
func (m *makeActionCommand) Run(ctx context.Context, c *console.Console) error {
	name := c.Args[0]
	if m.page != "" && (m.model != "" || m.bulk) {
		return console.Usagef("--page writes an action of a page's header, which runs on no record: leave out --model and --bulk")
	}
	identifiers := []string{name, m.model}
	if m.page != "" {
		identifiers = []string{name, strings.TrimSuffix(str.Studly(m.page), "Page")}
	}
	for _, identifier := range identifiers {
		if !token.IsExported(identifier) || !token.IsIdentifier(identifier) {
			return console.Usagef("%q isn't an exported Go type: name the action, such as Publish, and its --model, such as Post, or its --page, such as Reports", identifier)
		}
	}
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	inputType := "struct{}"
	if m.input {
		inputType = name + "Input"
	}
	data := map[string]any{
		"Package":   m.dir,
		"Module":    module,
		"Action":    name,
		"Name":      str.Kebab(name),
		"Model":     m.model,
		"Plural":    str.Plural(m.model),
		"Label":     strings.ToLower(str.Headline(m.model)),
		"Ran":       str.UpperFirst(strings.ReplaceAll(str.Kebab(name), "-", " ")),
		"Bulk":      m.bulk,
		"Input":     m.input,
		"InputType": inputType,
		"URL":       "/" + m.dir + "/" + str.Kebab(str.Plural(m.model)),
	}
	stub := "action.go.stub"
	if m.page != "" {
		page := identifiers[1]
		data["Page"], data["PageTitle"], data["URL"] = page, str.Headline(page), "/"+m.dir+"/"+str.Kebab(page)
		stub = "action.page.go.stub"
	}
	stem := filepath.Join(m.dir, fileStem(name, "action"))
	if err := missing(base, stem+".go", stem+"_test.go"); err != nil {
		return err
	}
	action, err := drafted(base, stem+".go", stub, data)
	if err != nil {
		return err
	}
	test, err := drafted(base, stem+"_test.go", "action_test.go.stub", data)
	if err != nil {
		return err
	}
	var policy policyDraft
	if m.page == "" {
		update := []policyAbility{{Name: "Update" + m.model, Verb: "change", Record: true}}
		if policy, err = draftPolicy(base, module, m.model, update, true); err != nil {
			return err
		}
	}
	if err := action.create(base); err != nil {
		return err
	}
	c.Successf("Action created at `%s`.", filepath.ToSlash(action.file))
	if err := policy.write(c, base); err != nil {
		return err
	}
	if err := test.create(base); err != nil {
		return err
	}
	c.Successf("Created `%s`, which runs the action.", filepath.ToSlash(test.file))
	switch {
	case m.page != "":
		c.Infof("List it with `.HeaderActions(action.NewPageAction(%s{}))` on the %s page.", name, data["PageTitle"])
	case m.bulk:
		c.Infof("List it with `.ToolbarActions(action.NewBulkAction(%s{}))` on the resource.", name)
	default:
		c.Infof("List it with `.RecordActions(action.NewRecordAction(%s{}))` on the resource.", name)
	}
	if m.page == "" {
		c.Warnf("`%s` creates its %s with `factories.%s`: give %s a factory before you run it.", filepath.ToSlash(test.file), m.model, m.model, m.model)
	}

	return nil
}
