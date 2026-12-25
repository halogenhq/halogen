package halogen_test

import (
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"io/fs"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

// The function that a setter takes, as its declaration writes it. Most setters are generic methods, which reflection
// leaves out.
type setter struct {
	name            string
	params, results []string
}

func setters(t *testing.T) []setter {
	t.Helper()
	var found []setter
	files := token.NewFileSet()
	err := filepath.WalkDir(".", func(path string, entry fs.DirEntry, err error) error {
		switch {
		case err != nil:
			return err
		case entry.IsDir() && path != "." && (slices.Contains([]string{"examples", "internal", "testdata", "tools"}, entry.Name()) || strings.HasPrefix(entry.Name(), ".")):
			return filepath.SkipDir
		case entry.IsDir() || !strings.HasSuffix(path, ".go") || strings.HasSuffix(path, "_test.go"):
			return nil
		}
		file, err := parser.ParseFile(files, path, nil, parser.SkipObjectResolution)
		if err != nil {
			return err
		}
		for _, declared := range file.Decls {
			method, ok := declared.(*ast.FuncDecl)
			if !ok || method.Recv == nil || !method.Name.IsExported() {
				continue
			}
			for _, param := range method.Type.Params.List {
				if taken, ok := param.Type.(*ast.FuncType); ok {
					name := files.Position(method.Pos()).String() + ": " + types.ExprString(method.Recv.List[0].Type) + "." + method.Name.Name
					found = append(found, setter{name, typesOf(taken.Params), typesOf(taken.Results)})
				}
			}
		}

		return nil
	})
	if err != nil {
		t.Fatal(err)
	}

	return found
}

func typesOf(fields *ast.FieldList) []string {
	if fields == nil {
		return nil
	}
	var written []string
	for _, field := range fields.List {
		for range max(len(field.Names), 1) {
			written = append(written, types.ExprString(field.Type))
		}
	}

	return written
}

func isQuery(written string) bool { return strings.HasPrefix(written, "*model.Builder[") }

func TestAFunctionThatReadsTheRequestTakesItsContextFirstAndReturnsItsError(t *testing.T) {
	checked := map[string]int{}
	for _, s := range setters(t) {
		name := s.name[strings.LastIndex(s.name, ".")+1:]
		reads := len(s.params) > 0 && s.params[0] == "context.Context"
		fails := len(s.results) > 0 && s.results[len(s.results)-1] == "error"
		if slices.Contains(s.params[min(1, len(s.params)):], "context.Context") {
			t.Errorf("%s takes its context after another parameter", s.name)
		}
		switch narrows := slices.ContainsFunc(s.params, isQuery) && slices.ContainsFunc(s.results, isQuery); {
		case narrows && slices.Contains([]string{"Scope", "OrderFunc", "UniqueWhere", "UniqueInWhere", "ExistsInWhere"}, name):
			if reads || fails {
				t.Errorf("%s takes func(%s), but needs the query alone", s.name, strings.Join(s.params, ", "))
			}
		case narrows, strings.HasSuffix(name, "URLFunc"):
			if !reads || !fails {
				t.Errorf("%s takes func(%s) (%s): take a context.Context first and return an error last", s.name, strings.Join(s.params, ", "), strings.Join(s.results, ", "))
			}
		case name == "DisabledOptionsFunc":
			if !reads {
				t.Errorf("%s takes func(%s): take a context.Context first", s.name, strings.Join(s.params, ", "))
			}
		default:
			continue
		}
		checked[name]++
	}
	for _, name := range []string{"Scope", "QueryFunc", "OrderFunc", "SearchFunc", "ModifyGlobalSearchQueryFunc", "URLFunc", "RecordURLFunc", "GlobalSearchResultURLFunc", "DisabledOptionsFunc"} {
		if checked[name] == 0 {
			t.Errorf("no setter named %s was found", name)
		}
	}
}
