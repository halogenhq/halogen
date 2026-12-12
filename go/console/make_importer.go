package console

import (
	"context"
	"flag"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"
)

// MakeImporter is make:halogen-importer, which writes the import of a
// model's resource: a column for each of the model's columns that a field of
// the resource's form writes, since an import writes each row through the
// form.
type MakeImporter struct {
	dir string
}

// Name returns the command's name.
func (*MakeImporter) Name() string { return "make:halogen-importer" }

// Description returns the command's summary.
func (*MakeImporter) Description() string {
	return "Create the import of a model's resource, rows of a CSV file written through its form"
}

// Arguments declares MODEL, the model whose resource imports.
func (*MakeImporter) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "MODEL", Description: "The model whose resource imports, such as Post", Required: true}}
}

// Flags declares --dir, the panel's package directory.
func (m *MakeImporter) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
}

// Run writes the import.
func (m *MakeImporter) Run(ctx context.Context, c *console.Console) error {
	model := c.Args[0]
	if !token.IsExported(model) || !token.IsIdentifier(model) {
		return console.Usagef("%q isn't an exported Go type, such as Post", model)
	}
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	models, err := readModels(filepath.Join(base, "models"))
	if err != nil {
		return err
	}
	data, err := importerData(models, model, filepath.Join(base, m.dir))
	if err != nil {
		return err
	}
	data["Package"], data["Module"] = m.dir, module
	source, err := render(base, "importer.go.stub", data)
	if err != nil {
		return err
	}
	function := data["Function"].(string)
	file := str.Snake(function) + ".go"
	display := filepath.ToSlash(filepath.Join(m.dir, file))
	err = create(filepath.Join(base, m.dir, file), source)
	if exists(err) {
		return fmt.Errorf("an import is at `%s` already", display)
	}
	if err != nil {
		return err
	}
	c.Successf("Import created at `%s`.", display)
	c.Infof("Give it to the %s resource with `.Import(%s)`: its list's header shows the import.", data["Label"], function)

	return nil
}

// importerData returns what the stub writes of the import of model's
// resource, which a file of the panel's package in dir declares.
func importerData(models map[string]modelStruct, model, dir string) (map[string]any, error) {
	read, ok := models[model]
	if !ok {
		return nil, fmt.Errorf("the models package declares no %s struct", model)
	}
	resource, written, err := formFields(dir, model)
	if err != nil {
		return nil, err
	}
	var columns []string
	for _, field := range written {
		at := slices.IndexFunc(read.fields, func(f modelField) bool { return f.name == field.name })
		if at < 0 {
			continue
		}
		column := read.fields[at]
		if column.relation != "" || column.column == "id" || column.column == "password" || unwritten[column.column] {
			continue
		}
		code := fmt.Sprintf("imports.NewColumn(&p.%s)", field.name)
		if field.relation != "" {
			code = fmt.Sprintf("imports.NewRelationshipColumn(&p.%s, %q)", field.relation, field.title)
		}
		if !column.hasDefault && !strings.HasPrefix(column.goType, "*") && !strings.HasPrefix(column.goType, "[]") && !strings.HasPrefix(column.goType, "map[") && !strings.Contains(column.goType, "JSON[") {
			code += ".RequiredMapping()"
		}
		columns = append(columns, code)
	}
	if len(columns) == 0 {
		return nil, fmt.Errorf("%s's form writes none of %s's columns, which an import writes each row through: add its fields first", resource, model)
	}

	return map[string]any{
		"Model":    model,
		"Function": model + "Import",
		"Label":    strings.ToLower(str.Headline(model)),
		"Columns":  columns,
	}, nil
}

// formField is a field of a resource's form: the probe's field it writes,
// and for a relationship's select the relationship and the related
// model's column that labels its records.
type formField struct {
	name     string
	relation string
	title    string
}

// formFields finds the resource of model among the panel package's files in
// dir, a function that returns a *halogen.Resource[models.<model>, ...],
// and returns its name with the fields that its form writes, in their
// order: each form.NewX(&p.Field) in a function of its file over a
// *models.<model>, such as the form's or a section's that it calls, but a
// hidden field's, which keeps a value rather than taking one.
func formFields(dir, model string) (string, []formField, error) {
	entries, err := os.ReadDir(dir)
	if err != nil {
		return "", nil, fmt.Errorf("the panel's package can't be read: %w", err)
	}
	set := token.NewFileSet()
	for _, entry := range entries {
		if entry.IsDir() || !strings.HasSuffix(entry.Name(), ".go") || strings.HasSuffix(entry.Name(), "_test.go") {
			continue
		}
		file, err := parser.ParseFile(set, filepath.Join(dir, entry.Name()), nil, parser.SkipObjectResolution)
		if err != nil {
			return "", nil, fmt.Errorf("the panel's package can't be read: %w", err)
		}
		for _, decl := range file.Decls {
			if function, ok := decl.(*ast.FuncDecl); ok && function.Type.Results != nil && len(function.Type.Results.List) == 1 &&
				strings.HasPrefix(types.ExprString(function.Type.Results.List[0].Type), "*halogen.Resource[models."+model+",") {
				return function.Name.Name, fieldsOf(file, model), nil
			}
		}
	}

	return "", nil, fmt.Errorf("the panel's package declares no resource of %s: write one with make:halogen-resource %s", model, model)
}

func fieldsOf(file *ast.File, model string) []formField {
	var fields []formField
	seen := map[string]int{}
	related := map[token.Pos]formField{}
	ast.Inspect(file, func(node ast.Node) bool {
		var params *ast.FieldList
		switch function := node.(type) {
		case *ast.FuncDecl:
			params = function.Type.Params
		case *ast.FuncLit:
			params = function.Type.Params
		default:
			return true
		}
		probes := false
		for _, param := range params.List {
			if types.ExprString(param.Type) != "*models."+model {
				continue
			}
			probes = true
			for _, name := range param.Names {
				ast.Inspect(node, func(node ast.Node) bool {
					call, ok := node.(*ast.CallExpr)
					if !ok {
						return true
					}
					selector, ok := call.Fun.(*ast.SelectorExpr)
					if !ok {
						return true
					}
					if selector.Sel.Name == "Relationship" && len(call.Args) == 2 {
						if relation := probeField(call.Args[0], name.Name); relation != "" {
							if title, err := strconv.Unquote(types.ExprString(call.Args[1])); err == nil {
								if at := constructorOf(selector.X); at != nil {
									related[at.Pos()] = formField{relation: relation, title: title}
								}
							}
						}
						return true
					}
					if pkg, ok := selector.X.(*ast.Ident); !ok || pkg.Name != "form" || !strings.HasPrefix(selector.Sel.Name, "New") ||
						selector.Sel.Name == "NewHidden" || len(call.Args) == 0 {
						return true
					}
					field := probeField(call.Args[0], name.Name)
					if _, ok := seen[field]; field == "" || ok {
						return true
					}
					seen[field] = len(fields)
					read := related[call.Pos()]
					read.name = field
					fields = append(fields, read)
					return true
				})
			}
		}
		return !probes
	})

	return fields
}

// probeField returns Field of an argument &probe.Field.
func probeField(argument ast.Expr, probe string) string {
	address, ok := argument.(*ast.UnaryExpr)
	if !ok || address.Op != token.AND {
		return ""
	}
	selector, ok := address.X.(*ast.SelectorExpr)
	if !ok {
		return ""
	}
	if receiver, ok := selector.X.(*ast.Ident); !ok || receiver.Name != probe {
		return ""
	}

	return selector.Sel.Name
}

// constructorOf returns the form.NewX call that a chain of setters starts
// from, as form.NewSelect(&p.CategoryID) of its .Relationship(...).
func constructorOf(chain ast.Expr) *ast.CallExpr {
	for {
		call, ok := chain.(*ast.CallExpr)
		if !ok {
			return nil
		}
		selector, ok := call.Fun.(*ast.SelectorExpr)
		if !ok {
			return nil
		}
		if pkg, ok := selector.X.(*ast.Ident); ok && pkg.Name == "form" {
			return call
		}
		chain = selector.X
	}
}
