package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"strconv"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/schema"
)

// Children is a has-many relationship whose related records a repeater's
// items are, in place of a JSON column's values. The record's field of the
// relationship holds them, from the read that the edit page shows to the
// save that pairs them with the items.
type Children struct {
	Relation Relation
	// Local is the record's column that Foreign, a column of each related
	// record, holds.
	Local, Foreign Field
	// Key is the related model's key, which each item carries.
	Key Field
	// Position, when set, is the related model's column that keeps the
	// order of the items, from 1.
	Position *Field
	// Keeps is whether a save keeps the related records that it leaves out.
	Keeps bool
	// Shown are the columns of a related record that its item holds beside
	// its key.
	Shown []string
	// Inputs are the fields of the item form.
	Inputs []Input
	// The hooks run inside the save's transaction, over a related record.
	AfterCreate, AfterSave, BeforeDelete, AfterDelete func(ctx context.Context, record any) error
}

// NewChildren returns the related records of relation, a has-many
// relationship of the model owner.
func NewChildren(owner reflect.Type, relation Relation) (*Children, error) {
	if relation.Kind != "has_many" {
		return nil, fmt.Errorf("the %s relationship is a %s: a repeater of related records takes a has_many", relation.Name, relation.Kind)
	}
	key, err := KeyColumn(relation.Related)
	if err != nil {
		return nil, err
	}
	children := &Children{Relation: relation}
	for _, column := range []struct {
		into  *Field
		model reflect.Type
		name  string
	}{
		{&children.Local, owner, relation.LocalKey},
		{&children.Foreign, relation.Related, relation.ForeignKey},
		{&children.Key, relation.Related, key},
	} {
		field, ok := ColumnField(column.model, column.name)
		if !ok {
			return nil, fmt.Errorf("the %s relationship's key %s is no column of %s: name it with the tag's local_key or foreign_key", relation.Name, column.name, column.model.Name())
		}
		*column.into = field
	}

	return children, nil
}

// ColumnField returns the field of the model that holds column.
func ColumnField(model reflect.Type, column string) (Field, bool) {
	for _, field := range db.Fields(model) {
		if field.Column == column {
			return Field{Column: field.Column, Index: field.Index, Type: model.FieldByIndex(field.Index).Type}, true
		}
	}

	return Field{}, false
}

// KeyOf returns the key that item, decoded from JSON, carries as text, or ""
// when it carries none.
func (c *Children) KeyOf(item map[string]any) string {
	switch key := item[c.Key.Column].(type) {
	case string:
		return key
	case float64:
		return strconv.FormatFloat(key, 'f', -1, 64)
	}

	return ""
}

// Items returns records, the JSON of the related records, as the items of
// the repeater: the key and the shown columns of each, as the form starts
// with them when format, else as they are stored. It returns nil for records
// that nothing loaded.
func (c *Children) Items(records jsontext.Value, format bool) (jsontext.Value, error) {
	if len(records) == 0 {
		return nil, nil
	}
	var stored []schema.ResourceRecord
	if err := json.Unmarshal(records, &stored); err != nil {
		return nil, err
	}
	items := make([]schema.ResourceRecord, len(stored))
	for i, record := range stored {
		items[i] = schema.ResourceRecord{c.Key.Column: record[c.Key.Column]}
		for _, column := range c.Shown {
			if value, ok := record[column]; ok {
				items[i][column] = value
			}
		}
		for _, input := range c.Inputs {
			value, err := record[input.Field.Column], error(nil)
			switch {
			case input.Password:
				continue
			case input.Children != nil && !format:
				value, err = input.Children.Items(value, false)
			case input.Canonical != nil && !format:
				value, err = input.Canonical(value)
			case input.Format != nil && format:
				value, err = input.Format(value)
			default:
				continue
			}
			if err != nil {
				return nil, err
			}
			if value == nil {
				delete(items[i], input.Field.Column)
			} else {
				items[i][input.Field.Column] = value
			}
		}
	}

	return json.Marshal(items, json.Deterministic(true))
}
