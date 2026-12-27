package form

import (
	"errors"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// KeyValue is a field that edits pairs of text, one row per key, in a
// column of a map of strings, or of a list of pairs that keeps the order that
// the user gives them, whose rows move by their handles. WithoutAdding,
// WithoutDeleting, WithoutEditingKeys and WithoutEditingValues shape the form
// alone: a save takes the pairs that the request sends.
type KeyValue struct {
	field[*KeyValue]
	textKeys

	keyLabel                 string
	valueLabel               string
	keyPlaceholder           string
	valuePlaceholder         string
	withoutAdding            bool
	withoutDeleting          bool
	withoutEditingKeys       bool
	withoutEditingValues     bool
	withoutReorderingButtons bool
}

// NewKeyValue returns an editor of the pairs that the column of field
// holds, a pointer to a field of the probe that the resource's form function
// receives: a db.JSON[map[string]string], or a db.JSON[[][2]string] that keeps
// the pairs in the order of their rows, which the user drags by their handles,
// moves from the keyboard or moves with buttons:
//
//	form.NewKeyValue(&p.Sources).KeyLabel("Outlet").ValueLabel("Link")
func NewKeyValue[V any](field *V) *KeyValue {
	k := &KeyValue{}
	k.field = newField(k, field)

	return k
}

// KeyLabel sets the heading of the keys' column in place of the catalog's.
func (k *KeyValue) KeyLabel[T i18n.Words](label T) *KeyValue {
	var key *i18n.Label
	k.keyLabel, key = messages.WordsOf(label)
	k.set("keyLabel", key)

	return k
}

// ValueLabel sets the heading of the values' column in place of the
// catalog's.
func (k *KeyValue) ValueLabel[T i18n.Words](label T) *KeyValue {
	var key *i18n.Label
	k.valueLabel, key = messages.WordsOf(label)
	k.set("valueLabel", key)

	return k
}

// KeyPlaceholder sets the text that an empty key input shows.
func (k *KeyValue) KeyPlaceholder[T i18n.Words](placeholder T) *KeyValue {
	var key *i18n.Label
	k.keyPlaceholder, key = messages.WordsOf(placeholder)
	k.set("keyPlaceholder", key)

	return k
}

// ValuePlaceholder sets the text that an empty value input shows.
func (k *KeyValue) ValuePlaceholder[T i18n.Words](placeholder T) *KeyValue {
	var key *i18n.Label
	k.valuePlaceholder, key = messages.WordsOf(placeholder)
	k.set("valuePlaceholder", key)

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

// WithoutReorderingButtons leaves out the buttons that move each row of a
// list of pairs up and down, so that its handle
// alone moves it.
func (k *KeyValue) WithoutReorderingButtons() *KeyValue {
	k.withoutReorderingButtons = true

	return k
}

func (k *KeyValue) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(k.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	pairs := bind.ValueType(column.Type)
	ordered := pairs == reflect.TypeFor[[][2]string]()
	switch {
	case ordered:
		k.defaultUnlessSet([][2]string{})
	case pairs == reflect.TypeFor[map[string]string]():
		k.defaultUnlessSet(map[string]string{})
		if k.withoutReorderingButtons {
			problems = append(problems, fmt.Errorf("the %s field leaves out the buttons that move its rows, which has no effect on its column, a map, whose pairs keep no order: use a db.JSON[[][2]string]", column.Column))
		}
	default:
		problems = append(problems, fmt.Errorf("the %s field edits pairs of text, which its column, of type %s, can't hold: use a db.JSON[map[string]string], or a db.JSON[[][2]string] that keeps their order", column.Column, column.Type))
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
	setFlags(map[**bool]bool{
		&editor.WithoutAdding: k.withoutAdding, &editor.WithoutDeleting: k.withoutDeleting,
		&editor.WithoutEditingKeys: k.withoutEditingKeys, &editor.WithoutEditingValues: k.withoutEditingValues,
		&editor.Reorderable: ordered, &editor.WithoutReorderingButtons: k.withoutReorderingButtons,
	})
	input := resolved.input
	input.Wire, input.Dehydrate = unwrapped(column.Type)
	input.Whole = true
	component, err := schema.ComponentOf(schema.BuiltinComponent{KeyValue: editor})

	return component, []bind.Input{input}, err
}
