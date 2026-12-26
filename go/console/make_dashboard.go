package console

import (
	"context"
	"flag"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"slices"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"
)

// makeDashboardCommand is make:halogen-dashboard, which writes a dashboard of
// a panel and lists it there, or with --home the panel's home, with the
// figures it opens on: the records of the panel's first resources.
type makeDashboardCommand struct {
	dir   string
	home  bool
	force bool
}

// Name returns the command's name.
func (*makeDashboardCommand) Name() string { return "make:halogen-dashboard" }

// Description returns the command's summary.
func (*makeDashboardCommand) Description() string { return "Create a dashboard of a panel" }

// Arguments declares NAME, the dashboard's.
func (*makeDashboardCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The dashboard, such as Sales or SalesDashboard", Required: true}}
}

// Flags declares --home, --dir, the panel's package directory, and --force,
// and -F for it.
func (m *makeDashboardCommand) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&m.home, "home", false, "Make it the panel's home")
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
	flags.BoolVar(&m.force, "force", false, "Replace the existing dashboard file")
	flags.BoolVar(&m.force, "F", false, "Replace the existing dashboard file")
}

// Run writes the dashboard and lists it on the panel.
func (m *makeDashboardCommand) Run(ctx context.Context, c *console.Console) error {
	name := strings.TrimSuffix(str.Studly(c.Args[0]), "Dashboard")
	if !token.IsExported(name) || !token.IsIdentifier(name) {
		return console.Usagef("%q isn't an exported Go name, such as Sales", c.Args[0])
	}
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	function := name + "Dashboard"
	data := map[string]any{
		"Module":   module,
		"Package":  m.dir,
		"Function": function,
		"Title":    str.Headline(name),
		"Slug":     str.Kebab(name),
		"Home":     m.home,
	}
	if m.home {
		data["Slug"], data["Stats"] = "", name+"Stats"
	}
	file := filepath.Join(m.dir, str.Snake(name)+"_dashboard.go")
	source, err := render(base, "dashboard.go.stub", data)
	if err != nil {
		return err
	}
	if m.force {
		err = os.Remove(filepath.Join(base, file))
	}
	if err == nil || os.IsNotExist(err) {
		err = create(filepath.Join(base, file), source)
	}
	if exists(err) {
		return fmt.Errorf("`%s` is there already: pass --force to replace it", filepath.ToSlash(file))
	}
	if err != nil {
		return err
	}
	c.Successf("Dashboard created at `%s`.", filepath.ToSlash(file))
	if m.home {
		if err := m.writeStats(ctx, c, base, module, name+"Stats"); err != nil {
			return err
		}
	}
	listed, err := registerOnPanel(base, m.dir, "Dashboards", function)
	if err != nil {
		return err
	}
	if listed {
		c.Successf("Listed it in the panel's Dashboards in `%s`.", filepath.ToSlash(filepath.Join(m.dir, "panel.go")))
	} else {
		c.Infof("List it with `.Dashboards(%s())` on the panel.", function)
	}
	c.Info("Create its widgets with `make:halogen-widget`. Every user of the panel may open it, unless its `.VisibleFor(ability)` names a stricter ability.")

	return nil
}

// writeStats writes the figures of a home, so that it isn't blank before the first widget of the application's own.
func (m *makeDashboardCommand) writeStats(ctx context.Context, c *console.Console, base, module, widget string) error {
	models, err := listedModels(filepath.Join(base, m.dir))
	if err != nil {
		return err
	}
	// The users of a tenant's panel belong to other tenants too.
	hasTenants := slices.ContainsFunc(panelsOf(ctx), func(panel panel) bool {
		info := panel.Info()

		return info.ID == m.dir && info.TenantModel != nil
	})
	if len(models) == 0 && !hasTenants {
		models = []string{"User"}
	}
	plural, counts := countsOf(models[:min(len(models), 4)])
	file := filepath.Join(m.dir, "widgets", str.Snake(widget)+".go")
	err = write(base, file, "widget.go.stub", map[string]any{
		"Module": module, "Widget": widget, "Chart": false, "Date": "", "Model": strings.Join(models, ","), "Plural": plural, "Counts": counts,
	})
	if exists(err) {
		return nil
	}
	if err != nil {
		return err
	}
	c.Successf("Widget created at `%s`.", filepath.ToSlash(file))

	return nil
}

// listedModels returns the models whose resources the panel's package declares, in the order of its files.
func listedModels(dir string) ([]string, error) {
	files, err := filepath.Glob(filepath.Join(dir, "*.go"))
	if err != nil {
		return nil, err
	}
	var models []string
	for _, path := range files {
		if strings.HasSuffix(path, "_test.go") {
			continue
		}
		file, err := parser.ParseFile(token.NewFileSet(), path, nil, parser.SkipObjectResolution)
		if err != nil {
			return nil, err
		}
		ast.Inspect(file, func(node ast.Node) bool {
			typed, ok := node.(*ast.IndexExpr)
			if !ok {
				return true
			}
			function, isMethod := typed.X.(*ast.SelectorExpr)
			model, isNamed := typed.Index.(*ast.SelectorExpr)
			if isMethod && isNamed && function.Sel.Name == "NewResource" && !slices.Contains(models, model.Sel.Name) {
				if from, ok := model.X.(*ast.Ident); ok && from.Name == "models" {
					models = append(models, model.Sel.Name)
				}
			}

			return true
		})
	}

	return models, nil
}
