package console

import (
	"context"
	"flag"
	"fmt"
	"go/ast"
	"go/token"
	"maps"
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
	dashboard, err := drafted(base, filepath.Join(m.dir, str.Snake(name)+"_dashboard.go"), "dashboard.go.stub", data)
	if err != nil {
		return err
	}
	display := filepath.ToSlash(dashboard.file)
	write := dashboard.create
	if missing(base, dashboard.file) != nil {
		if !m.force {
			return fmt.Errorf("`%s` is there already: pass --force to replace it", display)
		}
		write = dashboard.replace
	}
	if m.home || m.force {
		if err := m.refuseAnother(base, function, filepath.Base(dashboard.file)); err != nil {
			return err
		}
	}
	var stats *draft
	if m.home {
		if stats, err = m.stats(ctx, base, module, name+"Stats"); err != nil {
			return err
		}
	}
	if stats != nil {
		if err := stats.create(base); err != nil {
			return err
		}
		c.Successf("Widget created at `%s`.", filepath.ToSlash(stats.file))
	}
	if err := write(base); err != nil {
		return err
	}
	c.Successf("Dashboard created at `%s`.", display)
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

// refuseAnother refuses a home beside another one, and to replace the file written when it holds something other than
// function, or another file does.
func (m *makeDashboardCommand) refuseAnother(base, function, written string) error {
	files, err := packageOf(filepath.Join(base, m.dir))
	if err != nil {
		return err
	}
	for _, path := range slices.Sorted(maps.Keys(files)) {
		display := m.dir + "/" + filepath.Base(path)
		holds := false
		for _, decl := range files[path].Decls {
			declared, ok := decl.(*ast.FuncDecl)
			if !ok || declared.Recv != nil {
				continue
			}
			if declared.Name.Name == function {
				holds = true
			} else if m.home && isHome(declared) {
				return fmt.Errorf("the panel has a home, %s in `%s`, and a panel has one. Change it, or remove it from the panel first", declared.Name.Name, display)
			}
		}
		if holds != (filepath.Base(path) == written) {
			if holds {
				return fmt.Errorf("%s is in `%s` already", function, display)
			}

			return fmt.Errorf("`%s` holds something other than %s. Move it first", display, function)
		}
	}

	return nil
}

// isHome reports whether function makes a dashboard at the panel's own path, as panels.NewDashboard[struct{}]("") does.
func isHome(function *ast.FuncDecl) bool {
	home := false
	ast.Inspect(function, func(node ast.Node) bool {
		call, ok := node.(*ast.CallExpr)
		if !ok || len(call.Args) != 1 {
			return true
		}
		called := call.Fun
		if typed, ok := called.(*ast.IndexExpr); ok {
			called = typed.X
		}
		method, isMethod := called.(*ast.SelectorExpr)
		slug, isText := call.Args[0].(*ast.BasicLit)
		home = home || isMethod && isText && method.Sel.Name == "NewDashboard" && (slug.Value == `""` || slug.Value == "``")

		return !home
	})

	return home
}

// stats renders the figures of a home, so that it isn't blank before the first widget of the application's own, or
// returns nil when the application has them.
func (m *makeDashboardCommand) stats(ctx context.Context, base, module, widget string) (*draft, error) {
	file := filepath.Join(m.dir, "widgets", str.Snake(widget)+".go")
	if missing(base, file) != nil {
		return nil, nil
	}
	resources, err := listedModels(filepath.Join(base, m.dir))
	if err != nil {
		return nil, err
	}
	// The users of a tenant's panel belong to other tenants too.
	hasTenants := slices.ContainsFunc(panelsOf(ctx), func(panel panel) bool {
		info := panel.Info()

		return info.ID == m.dir && info.TenantModel != nil
	})
	lists := slices.DeleteFunc(slices.Clone(resources), func(list modelList) bool { return !list.isCallable() })
	if len(resources) == 0 && !hasTenants {
		lists = []modelList{{model: "User"}}
	}
	stats, err := drafted(base, file, "widget.go.stub", statsData(module, widget, lists[:min(len(lists), 4)]))

	return &stats, err
}

// A model that a resource of the panel lists.
type modelList struct {
	model string
	// The function of the policy that says who may list the records, such as policies.ViewAnyPost, and the import that
	// it needs, "" when another package can't call it.
	ability, spec string
	// Whether the function decides for a guest too.
	guests bool
}

func (l modelList) isCallable() bool { return l.ability != "" }

// listedModels returns the models whose resources the panel's package declares, in the order of its files.
func listedModels(dir string) ([]modelList, error) {
	files, err := packageOf(dir)
	if err != nil {
		return nil, err
	}
	var lists []modelList
	policies := map[string]modelList{}
	for _, path := range slices.Sorted(maps.Keys(files)) {
		file := files[path]
		ast.Inspect(file, func(node ast.Node) bool {
			switch node := node.(type) {
			case *ast.IndexExpr:
				function, isMethod := node.X.(*ast.SelectorExpr)
				model, isModel := modelIn(node.Index)
				if isMethod && isModel && function.Sel.Name == "NewResource" && !slices.ContainsFunc(lists, func(list modelList) bool { return list.model == model }) {
					lists = append(lists, modelList{model: model})
				}
			case *ast.CompositeLit:
				if model, ok := policyModel(node.Type); ok && !policies[model].isCallable() {
					policies[model] = listOf(file, model, node)
				}
			}

			return true
		})
	}
	for i, list := range lists {
		if policy, ok := policies[list.model]; ok {
			lists[i] = policy
		}
	}

	return lists, nil
}

func modelIn(expr ast.Expr) (string, bool) {
	model, ok := expr.(*ast.SelectorExpr)
	if !ok {
		return "", false
	}
	from, ok := model.X.(*ast.Ident)

	return model.Sel.Name, ok && from.Name == "models"
}

// policyModel returns the model of the type Policy[models.Post], the panel's alias, or of
// halogen.Policy[models.Post, models.User].
func policyModel(policy ast.Expr) (string, bool) {
	var model ast.Expr
	switch typed := policy.(type) {
	case *ast.IndexExpr:
		policy, model = typed.X, typed.Index
	case *ast.IndexListExpr:
		policy, model = typed.X, typed.Indices[0]
	default:
		return "", false
	}
	if qualified, ok := policy.(*ast.SelectorExpr); ok {
		policy = qualified.Sel
	}
	if name, ok := policy.(*ast.Ident); !ok || name.Name != "Policy" {
		return "", false
	}

	return modelIn(model)
}

// The names that a widget's own code calls something else.
var widgetNames = []string{"auth", "context", "ctx", "c", "err", "model", "models", "schema", "stats", "time", "widgets"}

// listOf reads who may list the model's records of the policy that file holds. GuestViewAny decides in place of ViewAny.
func listOf(file *ast.File, model string, policy *ast.CompositeLit) modelList {
	list := modelList{model: model}
	for _, element := range policy.Elts {
		pair, ok := element.(*ast.KeyValueExpr)
		if !ok {
			continue
		}
		key, ok := pair.Key.(*ast.Ident)
		if !ok || key.Name != "ViewAny" && key.Name != "GuestViewAny" || list.guests {
			continue
		}
		list.ability, list.spec, list.guests = "", "", key.Name == "GuestViewAny"
		function, isSelector := pair.Value.(*ast.SelectorExpr)
		if !isSelector || !function.Sel.IsExported() {
			continue
		}
		from, isName := function.X.(*ast.Ident)
		if !isName || slices.Contains(widgetNames, from.Name) {
			continue
		}
		for _, spec := range file.Imports {
			if _, name := importOf(spec); name == from.Name {
				list.ability, list.spec = from.Name+"."+function.Sel.Name, spec.Path.Value
				if spec.Name != nil {
					list.spec = spec.Name.Name + " " + list.spec
				}
			}
		}
	}

	return list
}
