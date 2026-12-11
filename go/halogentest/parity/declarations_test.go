package parity

import (
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

// declarations are Go's implementations of the declarations of
// conformance/parity/cases.json, by their IDs: each builds the cases of its
// corpus file with Go's builders.
var declarations = halogentest.Declarations{
	"resources/resource-names": resourceNames,
}

// The models of the declarations, with the fields their builders name.

type staff struct {
	ID       int64  `json:"id"`
	Email    string `json:"email"`
	Password string `json:"-"`
}

func (s staff) AuthIdentifier() string    { return "" }
func (s staff) AuthPassword() string      { return s.Password }
func (s staff) AuthRememberToken() string { return "" }

var _ auth.Authenticatable = staff{}

// HTTPLogEntry is a model whose name has several words and an acronym, as
// Go spells it.
type HTTPLogEntry struct {
	ID   int64  `json:"id"`
	Path string `json:"path"`
}

// resourceNames is a resource whose slug and labels derive from its model's
// name by the contract's naming rule.
func resourceNames(t testing.TB) []any {
	resource := halogen.NewResource[HTTPLogEntry, staff]().
		Table(func(p *HTTPLogEntry) *table.Table {
			return table.New(table.NewTextColumn(&p.Path))
		})
	if err := resource.Boot(); err != nil {
		t.Fatal(err)
	}

	return []any{map[string]any{
		"name":     "the empty list of a resource named by the contract's rule",
		"resource": resource.Declared(),
		"records":  []any{},
		"expect": []any{map[string]any{"text": map[string]any{
			"message": "table.empty_state.heading",
			"replace": map[string]any{"label": "http log entries"},
		}}},
	}}
}
