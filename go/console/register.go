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
	"go.laravel.com/str"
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

// A line of the panel's or of a resource's that registers what a generator wrote: a call of method with item, which needs
// imports.
type line struct {
	method, item string
	imports      []string
	// Whether the method takes one alone, so that the host's own stays.
	isSingle bool
}

func (n line) call() string { return "." + n.method + "(" + n.item + ")" }

// replaces reports whether a later call of the method drops what an earlier one set.
func (n line) replaces() bool { return n.isSingle || n.method == "RelationManagers" }

// isSetApart reports whether the package calls the method on a value that it built before, as in a statement of its own
// or a branch, where the call and the line would replace each other.
func (n line) isSetApart(files map[string]*ast.File) bool {
	if !n.replaces() {
		return false
	}
	for _, parsed := range files {
		if has(parsed, func(node ast.Node) bool {
			call, ok := node.(*ast.CallExpr)
			if !ok {
				return false
			}
			name, _ := methodOf(call)

			return sets(name, n.method) && !isConstructed(call)
		}) {
			return true
		}
	}

	return false
}

func (n line) report(c *console.Console, owner, file string, listed bool) {
	done, todo := "Listed it in", "List"
	if n.isSingle {
		done, todo = "Set it as", "Set"
	}
	if listed {
		c.Successf("%s %s's %s in `%s`.", done, owner, n.method, file)
	} else {
		c.Infof("%s it with `%s` on %s.", todo, n.call(), owner)
	}
}

func panelFile(dir string) string { return path.Join(filepath.ToSlash(dir), "panel.go") }

// addToPanel adds the line to the panel in dir.
func (n line) addToPanel(c *console.Console, base, dir string) error {
	file := panelFile(dir)
	files, err := packageOf(filepath.Join(base, dir))
	// What a package that doesn't parse calls is unknown.
	isApart := err != nil && n.replaces() || n.isSetApart(files)
	listed, err := register(base, file, func(l *listing) bool { return l.holds(n) || !isApart && l.list(isNewPanel, n) })
	if err != nil {
		return err
	}
	n.report(c, "the panel", file, listed)

	return nil
}

// addToResource adds the line to the one resource of model that the panel's package in dir declares.
func (n line) addToResource(c *console.Console, base, dir, model string) error {
	// A package that doesn't parse gets the line printed.
	files, _ := packageOf(filepath.Join(base, dir))
	isResource := func(call *ast.CallExpr) bool {
		of, ok := newResourceOf(call.Fun)

		return ok && of == model
	}
	isApart := n.isSetApart(files)
	file, resources := "", 0
	for name, parsed := range files {
		if _, _, found := (&listing{parsed: parsed}).chain(isResource, ""); found > 0 {
			file, resources = path.Join(filepath.ToSlash(dir), filepath.Base(name)), resources+found
		}
	}
	listed := false
	if resources == 1 {
		var err error
		if listed, err = register(base, file, func(l *listing) bool { return l.holds(n) || !isApart && l.list(isResource, n) }); err != nil {
			return err
		}
	}
	n.report(c, "the "+strings.ToLower(str.Headline(model))+" resource", file, listed)

	return nil
}

// holds reports whether the file has the line's item already, as in a branch.
func (l *listing) holds(n line) bool {
	return has(l.parsed, func(node ast.Node) bool { item, ok := node.(ast.Expr); return ok && l.text(item) == n.item })
}

// list adds the line to the calls on the file's one root.
func (l *listing) list(isRoot func(*ast.CallExpr) bool, n line) bool {
	chain, called, roots := l.chain(isRoot, n.method)
	if roots != 1 || n.isSingle && called != nil {
		return false
	}
	if called == nil {
		l.edits = append(l.edits, edit{l.offset(chain.End()), ".\n" + strings.TrimPrefix(n.call(), ".")})
	} else if !l.append(called, n.item) {
		return false
	}

	return l.imports(n.imports...)
}

// append adds item to the arguments of call, and returns false when they come from a slice.
func (l *listing) append(call *ast.CallExpr, item string) bool {
	if call.Ellipsis != token.NoPos {
		return false
	}
	l.add(call.Args, call.Rparen, item)

	return true
}

func has(parsed *ast.File, is func(ast.Node) bool) bool {
	found := false
	ast.Inspect(parsed, func(node ast.Node) bool {
		found = found || node != nil && is(node)

		return !found
	})

	return found
}

// methodOf returns the name of the method that the call calls, or none for a function of the file's own, and the call
// whose result has the method.
func methodOf(call *ast.CallExpr) (string, *ast.CallExpr) {
	function := call.Fun
	// A method with its types written out, as in Tenant[models.Shop]().
	switch typed := function.(type) {
	case *ast.IndexExpr:
		function = typed.X
	case *ast.IndexListExpr:
		function = typed.X
	}
	selector, ok := function.(*ast.SelectorExpr)
	if !ok {
		return "", nil
	}
	on, _ := selector.X.(*ast.CallExpr)

	return selector.Sel.Name, on
}

// sets reports whether the method of this name sets what method does, as ImportWithExtra does for Import.
func sets(name, method string) bool { return strings.TrimSuffix(name, "WithExtra") == method }

// isConstructed reports whether the call is on a chain that starts at a package's constructor, such as panels.NewResource.
func isConstructed(call *ast.CallExpr) bool {
	name, on := methodOf(call)
	for on != nil {
		name, on = methodOf(on)
	}

	return strings.HasPrefix(name, "New")
}

func isNewPanel(call *ast.CallExpr) bool {
	selector, ok := call.Fun.(*ast.SelectorExpr)
	if !ok || selector.Sel.Name != "NewPanel" {
		return false
	}
	name, ok := selector.X.(*ast.Ident)

	return ok && name.Name == "halogen"
}

// newResourceOf returns the model of panels.NewResource[models.Post].
func newResourceOf(function ast.Expr) (string, bool) {
	typed, ok := function.(*ast.IndexExpr)
	if !ok {
		return "", false
	}
	if method, ok := typed.X.(*ast.SelectorExpr); !ok || method.Sel.Name != "NewResource" {
		return "", false
	}

	return modelIn(typed.Index)
}

// listInModule adds name to what the file's one asset module at url holds of a kind, method, such as Components.
func (l *listing) listInModule(url, method, name string) bool {
	name = strconv.Quote(name)
	chain, listed, modules := l.chain(func(call *ast.CallExpr) bool {
		constructor, ok := call.Fun.(*ast.SelectorExpr)

		return ok && constructor.Sel.Name == "NewAssetModule" && len(call.Args) == 2 && l.text(call.Args[1]) == strconv.Quote(url)
	}, method)
	switch {
	case modules != 1:
		return false
	case listed == nil:
		l.edits = append(l.edits, edit{l.offset(chain.End()), "." + method + "(" + name + ")"})
		return true
	case slices.ContainsFunc(listed.Args, func(held ast.Expr) bool { return l.text(held) == name }):
		return true
	}

	return l.append(listed, name)
}

// chain returns the calls on the file's first root, the last around the others, the call of method among them, and how
// many roots the file has.
func (l *listing) chain(isRoot func(*ast.CallExpr) bool, method string) (chain, called *ast.CallExpr, roots int) {
	ast.Inspect(l.parsed, func(node ast.Node) bool {
		outer, ok := node.(*ast.CallExpr)
		if !ok {
			return true
		}
		var found *ast.CallExpr
		for call := outer; call != nil; {
			if isRoot(call) {
				if roots++; roots == 1 {
					chain, called = outer, found
				}

				return false
			}
			name, on := methodOf(call)
			if sets(name, method) && found == nil {
				found = call
			}
			call = on
		}

		return true
	})

	return chain, called, roots
}
