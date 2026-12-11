package form

import (
	"errors"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// KeyValue is a field that edits pairs of text, one row per key, in a
// column of a map of strings.
type KeyValue struct {
	field[*KeyValue]

	keyLabel             string
	valueLabel           string
	keyPlaceholder       string
	valuePlaceholder     string
	withoutAdding        bool
	withoutDeleting      bool
	withoutEditingKeys   bool
	withoutEditingValues bool
}

// NewKeyValue returns an editor of the pairs that the column of field
// holds, a pointer to a field of the probe that the resource's form function
// receives, such as a db.JSON[map[string]string]:
//
//	form.NewKeyValue(&p.Sources).KeyLabel("Outlet").ValueLabel("Link")
func NewKeyValue[V any](field *V) *KeyValue {
	k := &KeyValue{}
	k.field = newField(k, field)

	return k
}

// KeyLabel sets the heading of the keys' column in place of the catalog's.
func (k *KeyValue) KeyLabel(label string) *KeyValue {
	k.keyLabel = label

	return k
}

// ValueLabel sets the heading of the values' column in place of the
// catalog's.
func (k *KeyValue) ValueLabel(label string) *KeyValue {
	k.valueLabel = label

	return k
}

// KeyPlaceholder sets the text that an empty key input shows.
func (k *KeyValue) KeyPlaceholder(placeholder string) *KeyValue {
	k.keyPlaceholder = placeholder

	return k
}

// ValuePlaceholder sets the text that an empty value input shows.
func (k *KeyValue) ValuePlaceholder(placeholder string) *KeyValue {
	k.valuePlaceholder = placeholder

	return k
}

// WithoutAdding doesn't let the user add rows.
func (k *KeyValue) WithoutAdding() *KeyValue {
	k.withoutAdding = true

	return k
}

// WithoutDeleting doesn't let the user delete rows.
func (k *KeyValue) WithoutDeleting() *KeyValue {
	k.withoutDeleting = true

	return k
}

// WithoutEditingKeys doesn't let the user change the keys of the rows that
// are there.
func (k *KeyValue) WithoutEditingKeys() *KeyValue {
	k.withoutEditingKeys = true

	return k
}

// WithoutEditingValues doesn't let the user change the values.
func (k *KeyValue) WithoutEditingValues() *KeyValue {
	k.withoutEditingValues = true

	return k
}

func (k *KeyValue) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(k.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	pairs := valueType(column.Type)
	if inner, ok := jsonInner(pairs); ok {
		pairs = inner
	}
	if pairs != reflect.TypeFor[map[string]string]() {
		problems = append(problems, fmt.Errorf("the %s field edits pairs of text, which its column, a %s, can't hold: use a db.JSON[map[string]string]", column.Column, column.Type))
	} else if !k.hasDefault {
		k.setDefault(map[string]string{})
	}
	resolved, err := k.resolve(probe)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	editor := &schema.KeyValue{FieldBase: resolved.base}
	for value, text := range map[**string]string{
		&editor.KeyLabel: k.keyLabel, &editor.ValueLabel: k.valueLabel,
		&editor.KeyPlaceholder: k.keyPlaceholder, &editor.ValuePlaceholder: k.valuePlaceholder,
	} {
		if text != "" {
			*value = new(text)
		}
	}
	for value, off := range map[**bool]bool{
		&editor.Addable: k.withoutAdding, &editor.Deletable: k.withoutDeleting,
		&editor.EditableKeys: k.withoutEditingKeys, &editor.EditableValues: k.withoutEditingValues,
	} {
		if off {
			*value = new(false)
		}
	}
	input := resolved.input
	input.Wire, input.Dehydrate = unwrapped(column.Type)
	component, err := schema.ComponentOf(schema.BuiltinComponent{KeyValue: editor})

	return component, []bind.Input{input}, err
}
