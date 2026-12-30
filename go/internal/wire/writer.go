package wire

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"slices"

	"halogenhq.dev/halogen/schema"
)

// Writer writes the attributes of a page's records, each a pointer, as the
// record's own JSON holds them. It encodes each record once and reads the
// members that it was asked for in one pass, so a record that changes needs a
// writer of its own. It isn't safe for concurrent use.
type Writer struct {
	// members are those asked for so far. A page asks the same of each
	// record, so only its first is encoded again for a name that comes later.
	members map[string]*member
	// numbers is whether an integer past JavaScript's exact ones stays a number.
	numbers bool
	encoded bytes.Buffer
	decoder *jsontext.Decoder
	// The record that the members' values are of, and the array that holds them.
	record any
	kept   []byte
}

// A member of a record's JSON: an attribute, whose value is nil when the JSON
// leaves it out, or a relationship, of whose records the writer reads columns.
type member struct {
	isAttribute bool
	value       jsontext.Value
	columns     []*column
}

type column struct {
	name  string
	value jsontext.Value
	// The values of a relationship to many, each after a comma.
	list []byte
}

// NewWriter returns a writer for the browser.
func NewWriter() *Writer {
	return &Writer{members: map[string]*member{}, decoder: new(jsontext.Decoder)}
}

// NewNumberWriter returns a writer whose integers are all numbers, as a file
// holds them.
func NewNumberWriter() *Writer {
	w := NewWriter()
	w.numbers = true

	return w
}

// Attributes returns the attributes of record that names name, without those
// that its JSON doesn't hold.
func (w *Writer) Attributes(record any, names []string) (schema.ResourceRecord, error) {
	for _, name := range names {
		w.attribute(name)
	}
	if err := w.read(record); err != nil {
		return nil, err
	}
	attributes := make(schema.ResourceRecord, len(names))
	for _, name := range names {
		if value := w.members[name].value; value != nil {
			attributes[name] = value
		}
	}

	return attributes, nil
}

// Attribute returns the attribute of record that name names, or nil when its
// JSON doesn't hold it.
func (w *Writer) Attribute(record any, name string) (jsontext.Value, error) {
	attribute := w.attribute(name)
	if err := w.read(record); err != nil {
		return nil, err
	}

	return attribute.value, nil
}

// Related returns the value of column of the record that relation, a
// relationship of record by its name in JSON, relates to it, a list of the
// values other than null when it relates many, and null when it relates none.
func (w *Writer) Related(record any, relation, column string) (jsontext.Value, error) {
	related := w.related(relation, column)
	if err := w.read(record); err != nil {
		return nil, err
	}
	if related.value == nil {
		return jsontext.Value("null"), nil
	}

	return related.value, nil
}

func (w *Writer) attribute(name string) *member {
	asked := w.member(name)
	if !asked.isAttribute {
		asked.isAttribute, w.record = true, nil
	}

	return asked
}

func (w *Writer) related(relation, name string) *column {
	asked := w.member(relation)
	for _, known := range asked.columns {
		if known.name == name {
			return known
		}
	}
	w.record = nil
	asked.columns = append(asked.columns, &column{name: name})

	return asked.columns[len(asked.columns)-1]
}

func (w *Writer) member(name string) *member {
	asked := w.members[name]
	if asked == nil {
		asked = &member{}
		w.members[name] = asked
	}

	return asked
}

func (w *Writer) read(record any) error {
	if w.record != nil && w.record == record {
		return nil
	}
	w.record = nil
	for _, asked := range w.members {
		asked.value = nil
		for _, column := range asked.columns {
			column.value = nil
		}
	}
	w.encoded.Reset()
	if err := json.MarshalWrite(&w.encoded, record); err != nil {
		return err
	}
	// The values outlive the buffer, which the next record takes. They need about as much room as the last record's.
	w.kept = make([]byte, 0, len(w.kept))
	// The json package wrote each name once.
	w.decoder.Reset(&w.encoded, jsontext.AllowDuplicateNames(true))
	if err := w.pick(); err != nil {
		return err
	}
	w.record = record

	return nil
}

func (w *Writer) pick() error {
	if w.decoder.PeekKind() != '{' {
		return errors.New("a record's JSON is not an object of its attributes")
	}
	if _, err := w.decoder.ReadToken(); err != nil {
		return err
	}
	for {
		name, ok, err := nextName(w.decoder)
		if err != nil || !ok {
			return err
		}
		asked := w.members[string(name)]
		if asked != nil && !asked.isAttribute {
			if err := w.pickRelated(w.decoder, asked.columns); err != nil {
				return err
			}
			continue
		}
		value, err := w.decoder.ReadValue()
		if err != nil {
			return err
		}
		if asked == nil {
			continue
		}
		if asked.value, err = w.keep(value); err != nil {
			return err
		}
		if len(asked.columns) > 0 {
			if err := w.pickRelated(jsontext.NewDecoder(bytes.NewReader(asked.value)), asked.columns); err != nil {
				return err
			}
		}
	}
}

func (w *Writer) pickRelated(decoder *jsontext.Decoder, columns []*column) error {
	switch decoder.PeekKind() {
	case '{':
		return w.pickColumns(decoder, columns)
	case '[':
		return w.pickLists(decoder, columns)
	}
	_, err := decoder.ReadValue()

	return err
}

func (w *Writer) pickColumns(decoder *jsontext.Decoder, columns []*column) error {
	if _, err := decoder.ReadToken(); err != nil {
		return err
	}
	for {
		name, ok, err := nextName(decoder)
		if err != nil || !ok {
			return err
		}
		at := slices.IndexFunc(columns, func(c *column) bool { return c.name == string(name) })
		value, err := decoder.ReadValue()
		if err != nil {
			return err
		}
		if at >= 0 {
			if columns[at].value, err = w.keep(value); err != nil {
				return err
			}
		}
	}
}

func (w *Writer) pickLists(decoder *jsontext.Decoder, columns []*column) error {
	if _, err := decoder.ReadToken(); err != nil {
		return err
	}
	for _, column := range columns {
		column.list = column.list[:0]
	}
	for decoder.PeekKind() != ']' {
		for _, column := range columns {
			column.value = nil
		}
		if err := w.pickRelated(decoder, columns); err != nil {
			return err
		}
		for _, column := range columns {
			if column.value != nil && column.value.Kind() != 'n' {
				column.list = append(append(column.list, ','), column.value...)
			}
		}
	}
	for _, column := range columns {
		column.value = w.hold([]byte("["), bytes.TrimPrefix(column.list, []byte(",")), []byte("]"))
	}
	_, err := decoder.ReadToken()

	return err
}

// nextName returns the name of an object's next member, until the next read,
// or false once it has read the object's end.
func nextName(decoder *jsontext.Decoder) ([]byte, bool, error) {
	if decoder.PeekKind() == '}' {
		_, err := decoder.ReadToken()
		return nil, false, err
	}
	quoted, err := decoder.ReadValue()
	if err != nil {
		return nil, false, err
	}
	name := quoted[1 : len(quoted)-1]
	if bytes.IndexByte(name, '\\') >= 0 {
		name, err = jsontext.AppendUnquote(nil, quoted)
	}

	return name, true, err
}

func (w *Writer) keep(value jsontext.Value) (jsontext.Value, error) {
	var err error
	if w.numbers {
		value, err = ordered(value)
	} else {
		value, err = Value(value)
	}
	if err != nil {
		return nil, err
	}

	return w.hold(value), nil
}

func (w *Writer) hold(parts ...[]byte) jsontext.Value {
	start := len(w.kept)
	for _, part := range parts {
		w.kept = append(w.kept, part...)
	}

	return jsontext.Value(w.kept[start:len(w.kept):len(w.kept)])
}
