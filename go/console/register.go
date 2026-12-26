package console

import (
	"bytes"
	"errors"
	"go/ast"
	"go/format"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path"
	"path/filepath"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/console"
)

const (
	bootstrapFile  = "bootstrap/app.go"
	migrationsFile = "database/migrations/migrations.go"
)

// A file of the host's that lists what the application runs. Each edit returns false when the file isn't laid out as
// expected, so that the command prints the line to add instead of guessing.
type listing struct {
	parsed *ast.File
	source []byte
	edits  []edit
}

type edit struct {
	at   int
	text string
}

// register changes the file at name with change, and reports whether the file lists it, as it does already on a second
// run.
func register(base, name string, change func(*listing) bool) (bool, error) {
	file, listed, err := changed(base, name, change)
	if err != nil || !listed || file.source == nil {
		return listed, err
	}

	return true, file.replace(base)
}

// changed returns the file at name with change, and with no source when it holds it already, and reports whether the
// file could take it.
func changed(base, name string, change func(*listing) bool) (draft, bool, error) {
	file := filepath.Join(base, filepath.FromSlash(name))
	source, err := os.ReadFile(file)
	if errors.Is(err, fs.ErrNotExist) {
		return draft{}, false, nil
	}
	if err != nil {
		return draft{}, false, err
	}
	parsed, err := parser.ParseFile(token.NewFileSet(), file, source, parser.ParseComments|parser.SkipObjectResolution)
	if err != nil {
		return draft{}, false, nil
	}
	list := &listing{parsed: parsed, source: source}
	if !change(list) {
		return draft{}, false, nil
	}
	if len(list.edits) == 0 {
		return draft{}, true, nil
	}
	slices.SortFunc(list.edits, func(a, b edit) int { return b.at - a.at })
	for _, edit := range list.edits {
		source = slices.Insert(source, edit.at, []byte(edit.text)...)
	}
	written, err := format.Source(source)
	if err != nil {
		return draft{}, false, nil
	}

	return draft{name, written}, true, nil
}

func (l *listing) offset(pos token.Pos) int { return int(pos - l.parsed.FileStart) }

func (l *listing) text(node ast.Node) string {
	return string(l.source[l.offset(node.Pos()):l.offset(node.End())])
}

// add puts item after items, which end at the bracket closing.
func (l *listing) add(items []ast.Expr, closing token.Pos, item string) {
	at := l.offset(closing)
	switch {
	case bytes.HasSuffix(bytes.TrimRight(l.source[:at], " \t"), []byte("\n")):
		l.edits = append(l.edits, edit{at, item + ",\n"})
	case len(items) == 0:
		l.edits = append(l.edits, edit{at, item})
	default:
		l.edits = append(l.edits, edit{l.offset(items[len(items)-1].End()), ", " + item})
	}
}

// imports adds the import of each module beside those that share its first segment, and returns false when another
// package has its name.
func (l *listing) imports(modules ...string) bool {
	// The modules to add beside an import, or with none at the package clause.
	missing := map[*ast.ImportSpec][]string{}
	for _, module := range modules {
		beside, known, ok := l.imported(module)
		if !ok {
			return false
		}
		if !known {
			missing[beside] = append(missing[beside], strconv.Quote(module))
		}
	}
	for beside, quoted := range missing {
		lines := strings.Join(quoted, "\n")
		if beside == nil {
			if len(quoted) > 1 {
				lines = "(\n" + lines + "\n)"
			}
			l.edits = append(l.edits, edit{l.offset(l.parsed.Name.End()), "\n\nimport " + lines})
			continue
		}
		declared := l.parsed.Decls[slices.IndexFunc(l.parsed.Decls, func(decl ast.Decl) bool { return decl.Pos() <= beside.Pos() && beside.End() <= decl.End() })].(*ast.GenDecl)
		if declared.Lparen == token.NoPos {
			l.edits = append(l.edits, edit{l.offset(beside.Pos()), "(\n"}, edit{l.offset(beside.End()), "\n" + lines + "\n)"})
			continue
		}
		l.edits = append(l.edits, edit{l.offset(beside.Pos()), lines + "\n"})
	}

	return true
}

// imported reports whether the file imports module by its own name, and otherwise the import to add it beside, and
// false for a module whose name the file can't use.
func (l *listing) imported(module string) (beside *ast.ImportSpec, known, ok bool) {
	root, _, _ := strings.Cut(module, "/")
	for _, spec := range l.parsed.Imports {
		found, name := importOf(spec)
		if found == module {
			return nil, true, spec.Name == nil
		}
		if name == path.Base(module) {
			return nil, false, false
		}
		if first, _, _ := strings.Cut(found, "/"); first == root {
			beside = spec
		}
	}
	if beside == nil && len(l.parsed.Imports) > 0 {
		beside = l.parsed.Imports[len(l.parsed.Imports)-1]
	}

	return beside, false, true
}

// importOf returns the path of an import, and the name that the file calls it by.
func importOf(spec *ast.ImportSpec) (string, string) {
	module, _ := strconv.Unquote(spec.Path.Value)
	if spec.Name != nil {
		return module, spec.Name.Name
	}

	return module, path.Base(module)
}

// registerPanel lists the panel of the application's package in Packages.
func registerPanel(base, module string) (bool, error) {
	call := path.Base(module) + ".Panel()"

	return register(base, bootstrapFile, func(l *listing) bool {
		packages, ok := l.field("Packages")
		if !ok {
			return false
		}
		if slices.ContainsFunc(packages.Elts, func(item ast.Expr) bool { return l.text(item) == call }) {
			return true
		}
		l.add(packages.Elts, packages.Rbrace, call)

		return l.imports(module)
	})
}

func listPanel(c *console.Console, base, module, pkg string) error {
	listed, err := registerPanel(base, path.Join(module, pkg))
	if err != nil {
		return err
	}
	if listed {
		c.Successf("Listed it in `%s`.", bootstrapFile)
	} else {
		c.Infof("List it with `%s.Panel()` in Packages in `%s`.", pkg, bootstrapFile)
	}

	return nil
}

func listMigration(c *console.Console, base, name, run, module string) error {
	listed, err := registerMigration(base, name, run, module)
	if err != nil {
		return err
	}
	if listed {
		return nil
	}
	imported := ""
	if module != "" {
		imported = ", importing `" + module + "`"
	}
	c.Infof("Add `{Name: %q, Run: %s}` to `All` in `%s`%s.", name, run, migrationsFile, imported)

	return nil
}

// field returns the list that the options' field name is set to, when one literal of the file sets it.
func (l *listing) field(name string) (*ast.CompositeLit, bool) {
	var found []*ast.CompositeLit
	set := 0
	ast.Inspect(l.parsed, func(node ast.Node) bool {
		pair, ok := node.(*ast.KeyValueExpr)
		if !ok {
			return true
		}
		if key, ok := pair.Key.(*ast.Ident); !ok || key.Name != name {
			return true
		}
		set++
		if list, ok := pair.Value.(*ast.CompositeLit); ok {
			found = append(found, list)
		}

		return true
	})
	if set != 1 || len(found) != 1 {
		return nil, false
	}

	return found[0], true
}

// registerMigration lists the migration that run creates the tables of in All.
func registerMigration(base, name, run, module string) (bool, error) {
	return register(base, migrationsFile, func(l *listing) bool {
		all, ok := l.all()
		if !ok {
			return false
		}
		if l.runs(all, run) {
			return true
		}
		l.add(all.Elts, all.Rbrace, "{Name: "+strconv.Quote(name)+", Run: "+run+"}")

		return module == "" || l.imports(module)
	})
}

func (l *listing) runs(all *ast.CompositeLit, run string) bool {
	return slices.ContainsFunc(all.Elts, func(item ast.Expr) bool {
		migration, ok := item.(*ast.CompositeLit)

		return ok && slices.ContainsFunc(migration.Elts, func(value ast.Expr) bool {
			if pair, ok := value.(*ast.KeyValueExpr); ok {
				value = pair.Value
			}

			return l.text(value) == run
		})
	})
}

// all returns the list that var All is set to, as make:migration finds it.
func (l *listing) all() (*ast.CompositeLit, bool) {
	for _, decl := range l.parsed.Decls {
		general, ok := decl.(*ast.GenDecl)
		if !ok || general.Tok != token.VAR {
			continue
		}
		for _, spec := range general.Specs {
			spec := spec.(*ast.ValueSpec)
			for i, name := range spec.Names {
				if name.Name != "All" || i >= len(spec.Values) {
					continue
				}
				list, ok := spec.Values[i].(*ast.CompositeLit)

				return list, ok
			}
		}
	}

	return nil, false
}

// registerOnPanel lists what function returns in a call of method on the panel in dir, such as Resources.
func registerOnPanel(base, dir, method, function string) (bool, error) {
	return register(base, path.Join(filepath.ToSlash(dir), "panel.go"), func(l *listing) bool {
		if l.calls(function) {
			return true
		}
		chain, listed, ok := l.panel(method)
		if !ok {
			return false
		}
		if listed == nil {
			l.edits = append(l.edits, edit{l.offset(chain.End()), ".\n" + method + "(" + function + "())"})
			return true
		}
		if listed.Ellipsis != token.NoPos {
			return false
		}
		l.add(listed.Args, listed.Rparen, function+"()")

		return true
	})
}

func (l *listing) calls(function string) bool {
	found := false
	ast.Inspect(l.parsed, func(node ast.Node) bool {
		if call, ok := node.(*ast.CallExpr); ok {
			name, ok := call.Fun.(*ast.Ident)
			found = found || ok && name.Name == function
		}

		return !found
	})

	return found
}

// panel returns the calls on the file's one halogen.NewPanel, the last around the others, and the call of method among
// them.
func (l *listing) panel(method string) (chain, called *ast.CallExpr, ok bool) {
	panels := 0
	ast.Inspect(l.parsed, func(node ast.Node) bool {
		outer, isCall := node.(*ast.CallExpr)
		if !isCall {
			return true
		}
		var found *ast.CallExpr
		for call := outer; ; {
			selector, isMethod := call.Fun.(*ast.SelectorExpr)
			if !isMethod {
				return true
			}
			if name, isName := selector.X.(*ast.Ident); isName {
				if name.Name == "halogen" && selector.Sel.Name == "NewPanel" {
					panels++
					chain, called = outer, found
					return false
				}

				return true
			}
			if selector.Sel.Name == method && found == nil {
				found = call
			}
			before, isCall := selector.X.(*ast.CallExpr)
			if !isCall {
				return true
			}
			call = before
		}
	})

	return chain, called, panels == 1
}
