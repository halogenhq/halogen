package console

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path"
	"path/filepath"
	"slices"
	"strings"

	"go.laravel.com/console"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/names"
)

type policyAbility struct {
	Name, Verb string
	Record     bool
}

// policyAbilities are the abilities that a resource asks of its model's policy, by the names that Laravel gives them.
func policyAbilities(model string, view bool) []policyAbility {
	abilities := []policyAbility{
		{Name: "ViewAny" + model, Verb: "list"},
		{Name: "Create" + model, Verb: "create"},
		{Name: "Update" + model, Verb: "change", Record: true},
		{Name: "Delete" + model, Verb: "delete", Record: true},
	}
	if view {
		abilities = append(abilities, policyAbility{Name: "View" + model, Verb: "open", Record: true})
	}

	return abilities
}

// writePolicy writes the abilities that the policies package doesn't declare into the model's file there. They let
// everyone in, or with denies nobody.
func writePolicy(c *console.Console, base, module, model string, abilities []policyAbility, denies bool) error {
	declared, err := declaredIn(filepath.Join(base, "policies"))
	if err != nil {
		return err
	}
	abilities = slices.DeleteFunc(slices.Clone(abilities), func(ability policyAbility) bool { return declared[ability.Name] })
	if len(abilities) == 0 {
		return nil
	}
	missing := make([]string, len(abilities))
	for i, ability := range abilities {
		missing[i] = "`" + ability.Name + "`"
	}
	listed := strings.Join(missing, ", ")
	file := path.Join("policies", str.Snake(model)+".go")
	data := map[string]any{"Module": module, "Model": model, "Plural": names.LabelsOf(model).Plural, "Abilities": abilities, "Denies": denies}
	err = write(base, file, "policy.go.stub", data)
	if exists(err) {
		data["Module"] = ""
		var functions []byte
		if functions, err = render(base, "policy.go.stub", data); err != nil {
			return err
		}
		var added bool
		added, err = register(base, file, func(l *listing) bool {
			l.edits = append(l.edits, edit{len(l.source), "\n" + string(functions)})

			return l.imports("context") && l.imports("go.laravel.com/auth") && l.imports(module+"/models")
		})
		if err == nil && !added {
			c.Warnf("Write %s in `%s`: the generated code calls them.", listed, file)
			return nil
		}
	}
	if err != nil {
		return err
	}
	c.Successf("Policy written to `%s`.", file)
	if denies {
		c.Warnf("%s lets nobody in yet: write its rule.", listed)
	} else {
		c.Warnf("%s let every panel user in: narrow them to the application's rules before you deploy.", listed)
	}

	return nil
}

func declaredIn(dir string) (map[string]bool, error) {
	files, err := filepath.Glob(filepath.Join(dir, "*.go"))
	if err != nil {
		return nil, err
	}
	declared := map[string]bool{}
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		source, err := os.ReadFile(file)
		if err != nil {
			return nil, err
		}
		parsed, err := parser.ParseFile(token.NewFileSet(), file, source, parser.SkipObjectResolution)
		if err != nil {
			return nil, err
		}
		for _, decl := range parsed.Decls {
			switch decl := decl.(type) {
			case *ast.FuncDecl:
				declared[decl.Name.Name] = declared[decl.Name.Name] || decl.Recv == nil
			case *ast.GenDecl:
				for _, spec := range decl.Specs {
					if value, ok := spec.(*ast.ValueSpec); ok {
						for _, name := range value.Names {
							declared[name.Name] = true
						}
					}
				}
			}
		}
	}

	return declared, nil
}
