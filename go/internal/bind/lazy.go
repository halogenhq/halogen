package bind

import (
	"encoding/json/jsontext"
	"encoding/json/v2"

	"halogenhq.dev/halogen/schema"
)

// LazyColumns returns the names of the table's lazy columns, whose values
// the list's page holds apart from its rows.
func (t *Table) LazyColumns() []string {
	var names []string
	for _, computed := range t.Computed {
		if computed.Lazy {
			names = append(names, computed.Name)
		}
	}

	return names
}

// LazyStates returns the values that the table's lazy columns compute from
// record, by column name, rendered as a row's are, null for a value that
// doesn't encode.
func (t *Table) LazyStates(record any) schema.ResourceRecord {
	states := schema.ResourceRecord{}
	for _, computed := range t.Computed {
		if !computed.Lazy {
			continue
		}
		encoded, err := json.Marshal(computed.State(record))
		if err != nil {
			encoded = jsontext.Value("null")
		}
		states[computed.Name] = encoded
	}
	t.RenderRow(states)

	return states
}
