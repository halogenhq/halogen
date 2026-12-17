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

// Children is a relationship whose related records a field writes in place of
// a column: a has-many one, whose records a repeater's items are, or a has-one
// or a belongs-to one, whose record a layout edits. The record's field of the
// relationship holds them, from the read that the edit page shows to the save
// that pairs them with the items.
type Children struct {
	Relation Relation
	// Local is the record's column that Foreign, a column of each related
	// record, holds: of a belongs-to relationship, the record's foreign key
	// and the column that it refers to.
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

// One reports whether the relationship relates one record, whose values are an
// object in place of a list.
func (c *Children) One() bool {
	return c.Relation.Kind != "has_many"
}

// Precedes reports whether a save writes the related record before the record,
// whose Local column takes its key.
func (c *Children) Precedes() bool {
	return c.Relation.Kind == "belongs_to"
}

// NewChildren returns the related records of relation, a relationship of the
// model owner.
func NewChildren(owner reflect.Type, relation Relation) (*Children, error) {
	key, err := KeyColumn(relation.Related)
	if err != nil {
		return nil, err
	}
	children := &Children{Relation: relation}
	local, foreign, tags := relation.LocalKey, relation.ForeignKey, "local_key or foreign_key"
	if children.Precedes() {
		local, foreign, tags = relation.ForeignKey, relation.OwnerKey, "foreign_key or owner_key"
	}
	for _, column := range []struct {
		into  *Field
		model reflect.Type
		name  string
	}{
		{&children.Local, owner, local},
		{&children.Foreign, relation.Related, foreign},
		{&children.Key, relation.Related, key},
	} {
		field, ok := ColumnField(column.model, column.name)
		if !ok {
			return nil, fmt.Errorf("the %s relationship's key %s is no column of %s: name it with the tag's %s", relation.Name, column.name, column.model.Name(), tags)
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
// the repeater, or of the one related record, as the values of its layout: the
// key and the shown columns of each, as the form starts with them when format,
// else as they are stored. It returns nil for records that nothing loaded, and
// null for the one that the record doesn't have.
func (c *Children) Items(records jsontext.Value, format bool) (jsontext.Value, error) {
	if c.One() && (len(records) == 0 || string(records) == "null") {
		return jsontext.Value("null"), nil
	}
	if len(records) == 0 {
		return nil, nil
	}
	if c.One() {
		var stored schema.ResourceRecord
		if err := json.Unmarshal(records, &stored); err != nil {
			return nil, err
		}
		item, err := c.itemOf(stored, format)
		if err != nil {
			return nil, err
		}

		return json.Marshal(item, json.Deterministic(true))
	}
	var stored []schema.ResourceRecord
	if err := json.Unmarshal(records, &stored); err != nil {
		return nil, err
	}
	items := make([]schema.ResourceRecord, len(stored))
	for i, record := range stored {
		var err error
		if items[i], err = c.itemOf(record, format); err != nil {
			return nil, err
		}
	}

	return json.Marshal(items, json.Deterministic(true))
}

func (c *Children) itemOf(record schema.ResourceRecord, format bool) (schema.ResourceRecord, error) {
	item := schema.ResourceRecord{c.Key.Column: record[c.Key.Column]}
	for _, column := range c.Shown {
		if value, ok := record[column]; ok {
			item[column] = value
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
			delete(item, input.Field.Column)
		} else {
			item[input.Field.Column] = value
		}
	}

	return item, nil
}
