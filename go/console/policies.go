package console

import (
	"fmt"
	"go/ast"
	"os"
	"path"
	"path/filepath"
	"slices"
	"strings"

	"go.laravel.com/console"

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

// A policy file to write or, when the model has one, to replace with the functions that it lacks. A policy that lacks
// none is the zero draft, which writes nothing.
type policyDraft struct {
	draft
	replaces, denies bool
	functions        string
}

// draftPolicy renders the abilities that the policies package doesn't declare in the model's file there. They let
// everyone in, or with denies nobody.
func draftPolicy(base, module, model string, abilities []policyAbility, denies bool) (policyDraft, error) {
	policy := policyDraft{denies: denies}
	declared, err := declaredIn(filepath.Join(base, "policies"))
	if err != nil {
		return policy, err
	}
	abilities = slices.DeleteFunc(slices.Clone(abilities), func(ability policyAbility) bool { return declared[ability.Name] })
	if len(abilities) == 0 {
		return policy, nil
	}
	missing := make([]string, len(abilities))
	for i, ability := range abilities {
		missing[i] = "`" + ability.Name + "`"
	}
	policy.functions = strings.Join(missing, ", ")
	file := path.Join("policies", fileStem(model, "policy")+".go")
	data := map[string]any{"Module": module, "Model": model, "Plural": names.LabelsOf(model).Plural, "Abilities": abilities, "Denies": denies}
	if _, err := os.Stat(filepath.Join(base, file)); err != nil {
		policy.draft, err = drafted(base, file, "policy.go.stub", data)

		return policy, err
	}
	data["Module"] = ""
	functions, err := render(base, "policy.go.stub", data)
	if err != nil {
		return policy, err
	}
	policy.replaces = true
	var added bool
	policy.draft, added, err = changed(base, file, func(l *listing) bool {
		l.edits = append(l.edits, edit{len(l.source), "\n" + string(functions)})

		return l.imports("context", "go.laravel.com/auth", module+"/models")
	})
	if err == nil && !added {
		err = fmt.Errorf("the imports of `%s` leave no place for those of %s: write them there first, then run the command again", file, policy.functions)
	}

	return policy, err
}

func (p policyDraft) write(c *console.Console, base string) error {
	if p.functions == "" {
		return nil
	}
	write := p.create
	if p.replaces {
		write = p.replace
	}
	if err := write(base); err != nil {
		return err
	}
	c.Successf("Policy written to `%s`.", p.file)
	if p.denies {
		c.Warnf("Nobody passes %s until you write the rules.", p.functions)
	} else {
		c.Warnf("%s let every panel user in: narrow them to the application's rules before you deploy.", p.functions)
	}

	return nil
}

func declaredIn(dir string) (map[string]bool, error) {
	files, err := packageOf(dir)
	if err != nil {
		return nil, err
	}
	declared := map[string]bool{}
	for _, file := range files {
		for _, decl := range file.Decls {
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
