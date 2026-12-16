package wire

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"

	"halogenhq.dev/halogen/schema"
)

// Writer writes the attributes of a page's records, each a pointer, as the
// record's own JSON holds them. It encodes each record once and keeps the
// members that it was asked for, so a record that changes needs a writer of
// its own. It isn't safe for concurrent use.
type Writer struct {
	// names are the members asked for so far. A page asks the same of each
	// record, so only its first is encoded again for a name that comes later.
	names map[string]bool
	// numbers is whether an integer past JavaScript's exact ones stays a number.
	numbers bool
	encoded bytes.Buffer
	// The last record, and those of its members that names names.
	record  any
	members schema.ResourceRecord
}

// NewWriter returns a writer for the browser.
func NewWriter() *Writer { return &Writer{names: map[string]bool{}} }

// NewNumberWriter returns a writer whose integers are all numbers, as a file
// holds them.
func NewNumberWriter() *Writer { return &Writer{names: map[string]bool{}, numbers: true} }

// Attributes returns the attributes of record that names name, without those
// that its JSON doesn't hold.
func (w *Writer) Attributes(record any, names []string) (schema.ResourceRecord, error) {
	members, err := w.read(record, names...)
	if err != nil {
		return nil, err
	}
	attributes := make(schema.ResourceRecord, len(names))
	for _, name := range names {
		if value, ok := members[name]; ok {
			attributes[name] = value
		}
	}

	return attributes, nil
}

// Attribute returns the attribute of record that name names, or nil when its
// JSON doesn't hold it.
func (w *Writer) Attribute(record any, name string) (jsontext.Value, error) {
	members, err := w.read(record, name)

	return members[name], err
}

// Related returns the value of column of the record that relation, a
// relationship of record by its name in JSON, relates to it, a list of the
// values when it relates many, and null when it relates none.
func (w *Writer) Related(record any, relation, column string) (jsontext.Value, error) {
	related, err := w.Attribute(record, relation)
	if err != nil {
		return nil, err
	}

	return valuesOf(related, column), nil
}

func (w *Writer) read(record any, names ...string) (schema.ResourceRecord, error) {
	for _, name := range names {
		if !w.names[name] {
			w.names[name], w.record = true, nil
		}
	}
	if w.record == record {
		return w.members, nil
	}
	w.encoded.Reset()
	if err := json.MarshalWrite(&w.encoded, record); err != nil {
		return nil, err
	}
	members, err := w.pick(jsontext.NewDecoder(&w.encoded))
	if err != nil {
		return nil, err
	}
	w.record, w.members = record, members

	return members, nil
}

func (w *Writer) pick(decoder *jsontext.Decoder) (schema.ResourceRecord, error) {
	start, err := decoder.ReadToken()
	if err != nil {
		return nil, err
	}
	if start.Kind() != '{' {
		return nil, errors.New("a record's JSON is not an object of its attributes")
	}
	members := make(schema.ResourceRecord, len(w.names))
	for decoder.PeekKind() != '}' {
		token, err := decoder.ReadToken()
		if err != nil {
			return nil, err
		}
		name := token.String()
		if !w.names[name] {
			if err := decoder.SkipValue(); err != nil {
				return nil, err
			}
			continue
		}
		value, err := decoder.ReadValue()
		if err != nil {
			return nil, err
		}
		// The next record takes the buffer that holds it.
		value = value.Clone()
		if !w.numbers {
			if value, err = Value(value); err != nil {
				return nil, err
			}
		}
		members[name] = value
	}

	return members, nil
}

func valuesOf(related jsontext.Value, column string) jsontext.Value {
	switch related.Kind() {
	case '{':
		var record schema.ResourceRecord
		if json.Unmarshal(related, &record) == nil && record[column] != nil {
			return record[column]
		}
	case '[':
		var records []schema.ResourceRecord
		if json.Unmarshal(related, &records) != nil {
			break
		}
		values := make([]jsontext.Value, 0, len(records))
		for _, record := range records {
			if value, ok := record[column]; ok {
				values = append(values, value)
			}
		}
		if encoded, err := json.Marshal(values); err == nil {
			return encoded
		}
	}

	return jsontext.Value("null")
}
