package halogen

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strings"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// recordedChanges returns changes, those of a form with inputs, without the passwords that they hold: a list whose items
// hold one is masked whole. A log may hold changes that a release before 0.6.1 stored with them.
func recordedChanges(inputs []bind.Input, changes []FieldChange) []FieldChange {
	changes = slices.Clone(changes)
	for i := range changes {
		change := &changes[i]
		if change.Label != "" {
			continue
		}
		for _, input := range inputs {
			if input.Field.Column == change.Field {
				change.Old, change.New = withoutPasswords(input, change.Old, change.New)
			}
		}
	}

	return changes
}

func withoutPasswords(input bind.Input, old, current jsontext.Value) (jsontext.Value, jsontext.Value) {
	switch {
	case !recordsPassword(input):
		return old, current
	case input.Items == nil || !input.Items.One:
		return redactedValue(old), redactedValue(current)
	}

	return inRecords(old, current, func(was, is schema.ResourceRecord) {
		for _, field := range input.Items.Kinds[0].Inputs {
			if !recordsPassword(field) {
				continue
			}
			name := field.Field.Column
			from, to := filledValue(was[name], false), filledValue(is[name], false)
			if bind.SameJSON(from, to) && !bytes.Equal(from, masked) {
				delete(was, name)
				delete(is, name)
				continue
			}
			redact(was, name, from)
			redact(is, name, to)
		}
	})
}

// inRecords runs mask on the values of the one related record or join row that old and current hold, whose changes show
// by field.
func inRecords(old, current jsontext.Value, mask func(was, is schema.ResourceRecord)) (jsontext.Value, jsontext.Value) {
	var was, is schema.ResourceRecord
	if json.Unmarshal(old, &was) != nil || json.Unmarshal(current, &is) != nil {
		return redactedValue(old), redactedValue(current)
	}
	mask(was, is)
	for value, record := range map[*jsontext.Value]schema.ResourceRecord{&old: was, &current: is} {
		if record == nil {
			continue
		}
		encoded, err := json.Marshal(record, json.Deterministic(true))
		if err != nil {
			encoded = masked
		}
		*value = encoded
	}

	return old, current
}

func redact(record schema.ResourceRecord, name string, value jsontext.Value) {
	if record != nil {
		record[name] = redactedValue(value)
	}
}

// recordsPassword reports whether a change of input may hold a password. The items of related records leave out their
// own.
func recordsPassword(input bind.Input) bool {
	if input.Password {
		return true
	}
	related := input.Children != nil && !input.Children.One()
	if input.Items != nil && slices.ContainsFunc(input.Items.Kinds, func(kind bind.ItemKind) bool {
		return slices.ContainsFunc(kind.Inputs, func(field bind.Input) bool {
			return (!related || !field.Password) && recordsPassword(field)
		})
	}) {
		return true
	}

	return input.Children == nil && holdsSecret(input.Field.Type, nil)
}

// holdsSecret reports whether the JSON of a t holds a form.Secret, with a field or without one.
func holdsSecret(t reflect.Type, seen []reflect.Type) bool {
	if t == nil || slices.Contains(seen, t) {
		return false
	}
	if t == reflect.TypeFor[form.Secret]() {
		return true
	}
	seen = append(seen, t)
	switch t.Kind() {
	case reflect.Pointer, reflect.Slice, reflect.Array, reflect.Map:
		return holdsSecret(t.Elem(), seen)
	case reflect.Struct:
		for field := range t.Fields() {
			if (field.IsExported() || field.Anonymous) && field.Tag.Get("json") != "-" && holdsSecret(field.Type, seen) {
				return true
			}
		}
	}

	return false
}

// relatedPasswords are the passwords of the related records that a field edits, and their columns that no JSON holds,
// which their items leave out, each by its path: the record's key and the field's name in a list, and the name alone in a
// layout. One that a record lacks is nil.
type relatedPasswords map[string]any

func passwordsOf(children *bind.Children, record any) relatedPasswords {
	passwords := relatedPasswords{}
	passwords.add("", children, reflect.ValueOf(record).Elem())

	return passwords
}

func (p relatedPasswords) add(path string, children *bind.Children, parent reflect.Value) {
	held := parent.FieldByIndex(children.Relation.Index)
	if children.One() {
		if !held.IsNil() {
			p.addRecord(path, children, held.Elem())
		}
		return
	}
	for i := range held.Len() {
		record := held.Index(i)
		p.addRecord(path+keyText(record.FieldByIndex(children.Key.Index))+"/", children, record)
	}
}

func (p relatedPasswords) addRecord(path string, children *bind.Children, record reflect.Value) {
	for _, input := range children.Inputs {
		name := path + input.Field.Column
		switch {
		case input.Children != nil:
			p.add(name+"/", input.Children, record)
		case isLeftOut(record.Type(), input):
			p[name] = nil
			value := reflect.Indirect(record.FieldByIndex(input.Field.Index))
			if value.IsValid() && !value.IsZero() {
				p[name] = value.Interface()
			}
		}
	}
}

// changed reports whether the write changed a password under path from before. The password of a record that it deleted
// went with the record.
func (p relatedPasswords) changed(before relatedPasswords, path string) bool {
	for name, value := range p {
		if strings.HasPrefix(name, path) && !reflect.DeepEqual(before[name], value) {
			return true
		}
	}

	return false
}

// tell masks what the change of input says of the related records whose passwords p are, once the write changed one from
// before: a list whole, and in a layout's record each password that changed.
func (p relatedPasswords) tell(input bind.Input, before relatedPasswords, old, current jsontext.Value) (jsontext.Value, jsontext.Value) {
	if !input.Children.One() {
		if p.changed(before, "") {
			return redactedValue(old), redactedValue(current)
		}
		return old, current
	}

	return inRecords(old, current, func(was, is schema.ResourceRecord) {
		for _, field := range input.Children.Inputs {
			name := field.Field.Column
			switch {
			case field.Children != nil && p.changed(before, name+"/"):
				redact(was, name, filledValue(was[name], false))
				redact(is, name, filledValue(is[name], false))
			case !reflect.DeepEqual(before[name], p[name]):
				redact(was, name, before.held(name))
				redact(is, name, p.held(name))
			}
		}
	})
}

// isLeftOut reports whether the item of a record of the type of leaves out input's value: a password's, or that of a
// column that the record's JSON never holds.
func isLeftOut(of reflect.Type, input bind.Input) bool {
	if input.Password {
		return true
	}
	if input.Field.Extra || len(input.Field.Index) == 0 {
		return false
	}

	return of.FieldByIndex(input.Field.Index).Tag.Get("json") == "-"
}

func (p relatedPasswords) held(name string) jsontext.Value {
	if p[name] == nil {
		return jsontext.Value("null")
	}

	return masked
}
