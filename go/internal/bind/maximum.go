package bind

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"

	"halogenhq.dev/halogen/schema"
)

// Maximum is what fills the bar of the progress column or entry Name on each
// record: the value of the model's Column, or what Value returns, whose zero
// is none.
type Maximum struct {
	Name   string
	Column string
	Value  func(record any) float64
}

func (m *Maximum) of(record any, attribute func(column string) (jsontext.Value, error)) (jsontext.Value, error) {
	if m.Value != nil {
		maximum := m.Value(record)
		if maximum == 0 {
			return nil, nil
		}
		// A maximum that is no number is none.
		encoded, err := json.Marshal(maximum)
		if err != nil {
			return nil, nil
		}
		return encoded, nil
	}
	value, err := attribute(m.Column)
	if value.Kind() == 'n' {
		return nil, err
	}

	return value, err
}

func (m *Maximum) isOut(isWithheld func(column string) bool) bool {
	return m.Column != "" && isWithheld(m.Column)
}

// writeMaxValues writes to states, a row or the states of a record's entries,
// the maximums of record under schema.MaxValues, where attribute returns the
// record's value of a column, or nil for none.
func writeMaxValues(states map[string]jsontext.Value, maximums []*Maximum, record any, attribute func(column string) (jsontext.Value, error)) error {
	values := map[string]jsontext.Value{}
	for _, maximum := range maximums {
		value, err := maximum.of(record, attribute)
		if err != nil {
			return err
		}
		if value != nil {
			values[maximum.Name] = value
		}
	}
	if len(values) == 0 {
		return nil
	}
	encoded, err := json.Marshal(values, json.Deterministic(true))
	states[schema.MaxValues] = encoded

	return err
}

// HideMaximums leaves out the maximums of the progress columns that isHidden
// holds, and those that a column it holds gives.
func (t *Table) HideMaximums(isHidden func(column string) bool) {
	t.Maximums = slices.DeleteFunc(slices.Clone(t.Maximums), func(maximum *Maximum) bool {
		return isHidden(maximum.Name) || maximum.isOut(isHidden)
	})
}

// WithoutMaximums returns entries, of which those whose maximum a column that
// isWithheld keeps from the user gives have none.
func WithoutMaximums(entries []Entry, isWithheld func(column string) bool) []Entry {
	kept := slices.Clone(entries)
	for i, entry := range kept {
		if entry.Maximum != nil && entry.Maximum.isOut(isWithheld) {
			kept[i].Maximum = nil
		}
	}

	return kept
}

// WriteEntryMaxValues writes to states, those of entries on record, whose
// attributes, as the browser receives them, are attributes, the maximums of
// the progress entries under schema.MaxValues.
func WriteEntryMaxValues(states map[string]jsontext.Value, entries []Entry, record any, attributes schema.ResourceRecord) error {
	var maximums []*Maximum
	for _, entry := range entries {
		if entry.Maximum != nil {
			maximums = append(maximums, entry.Maximum)
		}
	}

	return writeMaxValues(states, maximums, record, func(column string) (jsontext.Value, error) { return attributes[column], nil })
}
