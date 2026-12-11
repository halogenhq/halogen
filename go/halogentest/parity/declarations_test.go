package parity

import (
	"encoding/json/jsontext"
	"encoding/json/v2"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/table"
)

// declaration builds the cases of a corpus file with Go's builders, as JSON.
type declaration func() ([]jsontext.Value, error)

// declarations are Go's implementations of the declarations of
// conformance/parity/cases.json, by their IDs.
var declarations = map[string]declaration{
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
func resourceNames() ([]jsontext.Value, error) {
	resource := halogen.NewResource[HTTPLogEntry, staff]().
		Table(func(p *HTTPLogEntry) *table.Table {
			return table.New(table.NewTextColumn(&p.Path))
		})
	if err := resource.Boot(); err != nil {
		return nil, err
	}

	return cases(map[string]any{
		"name":     "the empty list of a resource named by the contract's rule",
		"resource": resource.Declared(),
		"records":  []any{},
		"expect": []any{map[string]any{"text": map[string]any{
			"message": "table.empty_state.heading",
			"replace": map[string]any{"label": "http log entries"},
		}}},
	})
}

// cases encodes each case as JSON.
func cases(built ...map[string]any) ([]jsontext.Value, error) {
	var values []jsontext.Value
	for _, c := range built {
		value, err := json.Marshal(c)
		if err != nil {
			return nil, err
		}
		values = append(values, value)
	}

	return values, nil
}
