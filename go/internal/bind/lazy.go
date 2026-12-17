package bind

import (
	"context"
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

// LazyStates returns the values of the table's lazy columns for records, a
// page's, by column name for each in their order, rendered as a row's are,
// null for a value that doesn't encode.
func (t *Table) LazyStates(ctx context.Context, records []any) ([]schema.ResourceRecord, error) {
	states := make([]schema.ResourceRecord, len(records))
	for at := range states {
		states[at] = schema.ResourceRecord{}
	}
	if len(records) == 0 {
		return states, nil
	}
	for _, computed := range t.Computed {
		if !computed.Lazy {
			continue
		}
		var values []any
		if computed.Load != nil {
			var err error
			if values, err = computed.Load(ctx, records); err != nil {
				return nil, err
			}
		} else {
			for _, record := range records {
				values = append(values, computed.State(ctx, record))
			}
		}
		for at, value := range values {
			encoded, err := json.Marshal(value)
			if err != nil {
				encoded = jsontext.Value("null")
			}
			states[at][computed.Name] = encoded
		}
	}
	for _, row := range states {
		t.RenderRow(row)
	}

	return states, nil
}
