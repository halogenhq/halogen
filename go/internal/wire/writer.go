package wire

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"

	"halogenhq.dev/halogen/schema"
)

// Writer writes the attributes of a page's records, pointers to structs of
// one type, each as the record's own JSON holds it and no other, so that a
// column that the page doesn't show is never encoded. It isn't safe for
// concurrent use, and an error ends it.
type Writer struct {
	encoder *encoder
	// numbers is whether an integer past JavaScript's exact ones stays a number.
	numbers bool
	out     bytes.Buffer
	json    *jsontext.Encoder
	// The members of the last record whose type only writes its whole JSON.
	of  any
	all schema.ResourceRecord
}

// NewWriter returns a writer of records of type t for the browser.
func NewWriter(t reflect.Type) *Writer {
	w := &Writer{encoder: encoderOf(t)}
	w.json = jsontext.NewEncoder(&w.out)

	return w
}

// NewNumberWriter returns a writer whose integers are all numbers, as a file
// holds them.
func NewNumberWriter(t reflect.Type) *Writer {
	w := NewWriter(t)
	w.numbers = true

	return w
}

// Attributes returns the attributes of record that names name, without those
// that its JSON doesn't hold.
func (w *Writer) Attributes(record any, names []string) (schema.ResourceRecord, error) {
	attributes := make(schema.ResourceRecord, len(names))
	for _, name := range names {
		value, err := w.Attribute(record, name)
		if err != nil {
			return nil, err
		}
		if value != nil {
			attributes[name] = value
		}
	}

	return attributes, nil
}

// Attribute returns the attribute of record that name names, or nil when its
// JSON doesn't hold it.
func (w *Writer) Attribute(record any, name string) (jsontext.Value, error) {
	return w.attribute(w.encoder, reflect.ValueOf(record).Elem(), name)
}

func (w *Writer) attribute(encoder *encoder, record reflect.Value, name string) (jsontext.Value, error) {
	if encoder.whole {
		all, err := w.members(record)
		return all[name], err
	}
	field, ok := encoder.fields[name]
	if !ok {
		return nil, nil
	}
	value, err := record.FieldByIndexErr(field.index)
	if err != nil || field.omitZero && value.IsZero() {
		// The record embeds a nil struct, or leaves the field out.
		return nil, nil
	}
	if field.alone != nil {
		alone := reflect.New(field.alone).Elem()
		alone.Field(0).Set(value)
		all, err := w.members(alone)
		return all[name], err
	}

	return w.written(field, value)
}

func (w *Writer) written(field field, value reflect.Value) (jsontext.Value, error) {
	start := w.out.Len()
	if err := field.write(w, value); err != nil {
		return nil, err
	}
	// The encoder ends each value with a newline.
	end := w.out.Len() - 1
	written := jsontext.Value(w.out.Bytes()[start:end:end])
	if field.token || w.numbers {
		return written, nil
	}

	return Value(written)
}

func (w *Writer) members(record reflect.Value) (schema.ResourceRecord, error) {
	of := record.Addr().Interface()
	if w.of == of {
		return w.all, nil
	}
	read := Record
	if w.numbers {
		read = decoded
	}
	all, err := read(of)
	if err != nil {
		return nil, err
	}
	w.of, w.all = of, all

	return all, nil
}

// Related returns the value of column of the record that relation, a
// relationship of record by its name in JSON, relates to it, a list of the
// values when it relates many, and null when it relates none.
func (w *Writer) Related(record any, relation, column string) (jsontext.Value, error) {
	field, ok := w.encoder.fields[relation]
	if !ok || !field.related {
		related, err := w.Attribute(record, relation)
		if err != nil {
			return nil, err
		}
		return valuesOf(related, column), nil
	}
	related, err := reflect.ValueOf(record).Elem().FieldByIndexErr(field.index)
	if err != nil || field.omitZero && related.IsZero() {
		return null, nil
	}
	if related = reflect.Indirect(related); related.Kind() != reflect.Slice {
		value, err := w.valueOf(related, column)
		if value == nil {
			value = null
		}
		return value, err
	}
	values := make([]jsontext.Value, 0, related.Len())
	for i := range related.Len() {
		value, err := w.valueOf(reflect.Indirect(related.Index(i)), column)
		if err != nil {
			return nil, err
		}
		if value != nil {
			values = append(values, value)
		}
	}

	return json.Marshal(values)
}

var null = jsontext.Value("null")

// valueOf reads a related record, the zero Value for a nil pointer's.
func (w *Writer) valueOf(related reflect.Value, column string) (jsontext.Value, error) {
	if !related.IsValid() {
		return nil, nil
	}

	return w.attribute(encoderOf(related.Type()), related, column)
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

	return null
}
