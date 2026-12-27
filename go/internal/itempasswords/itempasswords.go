// Package itempasswords leaves the passwords in the items of a form's lists
// out of what a read returns, and puts them back where a save leaves them blank.
package itempasswords

import (
	"context"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/crypt"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// itemKey is the member of a list's item that names the stored item which a read left the passwords out of. A save that
// sends it back with a blank password keeps the stored one.
const itemKey = "_key"

// HideForEntries leaves the passwords in the lists of inputs out of values, what entries show, except one that an
// entry of the list's items is for.
func HideForEntries(inputs []bind.Input, entries []bind.Entry, values schema.ResourceRecord) error {
	var lists []bind.Input
	for _, entry := range entries {
		for _, input := range inputs {
			if input.Field.Column != entry.Name || !takesPassword(input) {
				continue
			}
			items := *input.Items
			items.Kinds = slices.Clone(items.Kinds)
			for k, kind := range items.Kinds {
				items.Kinds[k].Inputs = slices.DeleteFunc(slices.Clone(kind.Inputs), func(field bind.Input) bool {
					return field.Password && slices.ContainsFunc(entry.Items, func(shown bind.Entry) bool { return shown.Name == field.Field.Column })
				})
			}
			input.Items = &items
			lists = append(lists, input)
		}
	}

	return (&Passwords{Inputs: lists}).Hide(values, nil)
}

// WithoutPasswords leaves the passwords in the lists of inputs out of values, those of a new record.
func WithoutPasswords(inputs []bind.Input, values schema.ResourceRecord) error {
	return (&Passwords{Inputs: inputs}).Hide(values, nil)
}

// Passwords are those in the items of a form's lists. An item in a column has no key of its own, and the user may move
// it, so its key is a hash of what the column holds of it.
type Passwords struct {
	// Inputs are the lists whose items take one.
	Inputs []bind.Input
	secret []byte
}

// Of returns the passwords of the lists of inputs, or nil when no list's item takes one.
func Of(ctx context.Context, inputs []bind.Input) (*Passwords, error) {
	inputs = slices.DeleteFunc(slices.Clone(inputs), func(input bind.Input) bool { return !takesPassword(input) })
	if len(inputs) == 0 {
		return nil, nil
	}
	encrypter, err := crypt.From(ctx)
	if err != nil {
		return nil, err
	}
	keys := encrypter.Keys()

	return &Passwords{Inputs: inputs, secret: keys[len(keys)-1]}, nil
}

// takesPassword reports whether an item of the list of input takes a password that its record doesn't keep under a
// key: a related record finds its own.
func takesPassword(input bind.Input) bool {
	return input.Items != nil && slices.ContainsFunc(input.Items.Kinds, func(kind bind.ItemKind) bool {
		return keepsPasswords(input, kind) || slices.ContainsFunc(kind.Inputs, takesPassword)
	})
}

func keepsPasswords(list bind.Input, kind bind.ItemKind) bool {
	return list.Children == nil && slices.ContainsFunc(kind.Inputs, func(field bind.Input) bool { return field.Password })
}

// Hide leaves the passwords out of shown's lists. Each item takes the key of the one at its place in stored, which holds
// the lists as the record does.
func (p *Passwords) Hide(shown, stored schema.ResourceRecord) error {
	return p.hideIn(p.Inputs, "", shown, stored)
}

func (p *Passwords) hideIn(inputs []bind.Input, path string, shown, stored schema.ResourceRecord) error {
	for _, list := range inputs {
		column := list.Field.Column
		value, ok := shown[column]
		if !ok || !takesPassword(list) {
			continue
		}
		items, held := itemsIn(list, value), itemsIn(list, stored[column])
		for i, item := range items {
			kind, within, ok := kindOfItem(list, path, item)
			if !ok {
				continue
			}
			var of schema.ResourceRecord
			if len(held) == len(items) {
				if _, at, ok := kindOfItem(list, path, held[i]); ok && at == within {
					of = held[i].values
				}
			}
			if keepsPasswords(list, *kind) {
				delete(item.values, itemKey)
				if of != nil && !list.Items.One {
					key, err := p.keyOf(within, of)
					if err != nil {
						return err
					}
					item.values[itemKey] = jsontext.Value(strconv.Quote(key))
				}
				for _, field := range kind.Inputs {
					if field.Password {
						delete(item.values, field.Field.Column)
					}
				}
			}
			if err := p.hideIn(kind.Inputs, within+".", item.values, of); err != nil {
				return err
			}
		}
		if err := putItems(list, shown, items); err != nil {
			return err
		}
	}

	return nil
}

func (p *Passwords) keyOf(path string, item schema.ResourceRecord) (string, error) {
	encoded, err := json.Marshal(item, json.Deterministic(true), jsontext.ReorderRawObjects(true))
	if err != nil {
		return "", err
	}
	hash := hmac.New(sha256.New, p.secret)
	hash.Write([]byte(path + "\n"))
	hash.Write(encoded)

	return hex.EncodeToString(hash.Sum(nil)[:16]), nil
}

// storedPasswords are the items that hold a password in a record's lists, by their path and key.
type storedPasswords struct {
	keys  *Passwords
	items map[string]map[string]schema.ResourceRecord
	taken map[string]bool
	// The items that leave a password out and that no stored one answers for.
	unknown []unknownItem
}

type unknownItem struct {
	column, within string
	at             int
	fields         []string
}

// Keep returns values, a save's, with the passwords of stored in the items that send their key and leave them blank. The
// failures are of the items that would lose a stored password: one whose item changed since the page showed it, or one
// that a program left out with its key.
func (p *Passwords) Keep(values map[string]jsontext.Value, stored schema.ResourceRecord) (map[string]jsontext.Value, map[string]validation.Rule, error) {
	held := storedPasswords{keys: p, items: map[string]map[string]schema.ResourceRecord{}, taken: map[string]bool{}}
	if err := held.add(p.Inputs, "", stored); err != nil {
		return nil, nil, err
	}
	kept := schema.ResourceRecord(maps.Clone(values))
	if err := held.fill(p.Inputs, "", "", 0, kept, stored); err != nil {
		return nil, nil, err
	}
	lost := map[string]validation.Rule{}
	for _, item := range held.unknown {
		if held.loses(item) && lost[item.column] == nil {
			lost[item.column] = lostPassword{position: item.at + 1}
		}
	}

	return kept, lost, nil
}

func (s *storedPasswords) add(inputs []bind.Input, path string, stored schema.ResourceRecord) error {
	for _, list := range inputs {
		if !takesPassword(list) {
			continue
		}
		for _, item := range itemsIn(list, stored[list.Field.Column]) {
			kind, within, ok := kindOfItem(list, path, item)
			if !ok {
				continue
			}
			if keepsPasswords(list, *kind) && !list.Items.One {
				key, err := s.keys.keyOf(within, item.values)
				if err != nil {
					return err
				}
				if s.items[within] == nil {
					s.items[within] = map[string]schema.ResourceRecord{}
				}
				s.items[within][key] = item.values
			}
			if err := s.add(kind.Inputs, within+".", item.values); err != nil {
				return err
			}
		}
	}

	return nil
}

// column and at are the form's own list and the place in it that the values are under, and column is empty for the
// form's own values.
func (s *storedPasswords) fill(inputs []bind.Input, path, column string, at int, sent, stored schema.ResourceRecord) error {
	for _, list := range inputs {
		name := list.Field.Column
		value, ok := sent[name]
		if !ok || !takesPassword(list) {
			continue
		}
		items, held := itemsIn(list, value), itemsIn(list, stored[name])
		for i, item := range items {
			kind, within, ok := kindOfItem(list, path, item)
			if !ok {
				continue
			}
			top, place := column, at
			if column == "" {
				top, place = name, i
			}
			var of schema.ResourceRecord
			if list.Items.One && len(held) == 1 {
				of = held[0].values
			}
			if keepsPasswords(list, *kind) {
				s.fillItem(*kind, within, top, place, item.values, of, list.Items.One)
			}
			if err := s.fill(kind.Inputs, within+".", top, place, item.values, of); err != nil {
				return err
			}
		}
		if err := putItems(list, sent, items); err != nil {
			return err
		}
	}

	return nil
}

func (s *storedPasswords) fillItem(kind bind.ItemKind, within, column string, at int, sent, of schema.ResourceRecord, one bool) {
	raw, keyed := sent[itemKey]
	delete(sent, itemKey)
	if keyed && !one {
		var key string
		if json.Unmarshal(raw, &key) == nil {
			of = s.items[within][key]
		}
		if of != nil {
			s.taken[within+"\n"+key] = true
		}
	}
	var unknown []string
	for _, field := range kind.Inputs {
		name := field.Field.Column
		value, isSent := sent[name]
		if !field.Password || !isBlankPassword(value) {
			continue
		}
		switch {
		case of != nil:
			if !isBlankPassword(of[name]) {
				sent[name] = of[name]
			}
		case !one && (keyed || !isSent):
			unknown = append(unknown, name)
		}
	}
	if len(unknown) > 0 {
		s.unknown = append(s.unknown, unknownItem{column: column, within: within, at: at, fields: unknown})
	}
}

// loses reports whether the list holds a password for one of item's that no item took.
func (s *storedPasswords) loses(item unknownItem) bool {
	for key, stored := range s.items[item.within] {
		if !s.taken[item.within+"\n"+key] && slices.ContainsFunc(item.fields, func(name string) bool { return !isBlankPassword(stored[name]) }) {
			return true
		}
	}

	return false
}

func isBlankPassword(value jsontext.Value) bool {
	var text string

	return len(value) == 0 || value.Kind() == 'n' || value.Kind() == '"' && json.Unmarshal(value, &text) == nil && strings.TrimSpace(text) == ""
}

// lostPassword fails the list whose item at position leaves out a password that can't be found again.
type lostPassword struct{ position int }

func (l lostPassword) Validate(ctx context.Context, _ validation.Field) error {
	return &validation.Failure{Message: strings.ReplaceAll(messages.Message(ctx, "validation.item"), ":position", strconv.Itoa(l.position))}
}

// passwordItem is an item of a list: its values, which a builder's block holds under its data.
type passwordItem struct {
	raw    jsontext.Value
	block  schema.ResourceRecord
	values schema.ResourceRecord
}

func itemsIn(list bind.Input, value jsontext.Value) []passwordItem {
	raw := []jsontext.Value{value}
	if !list.Items.One {
		raw = nil
		if value.Kind() != '[' || json.Unmarshal(value, &raw) != nil {
			return nil
		}
	}
	items := make([]passwordItem, len(raw))
	for i, value := range raw {
		items[i].raw = value
		var values schema.ResourceRecord
		if value.Kind() != '{' || json.Unmarshal(value, &values) != nil {
			continue
		}
		if !list.Items.Blocks {
			items[i].values = values
			continue
		}
		items[i].block = values
		if data := values["data"]; data.Kind() == '{' {
			_ = json.Unmarshal(data, &items[i].values)
		}
	}

	return items
}

func kindOfItem(list bind.Input, path string, item passwordItem) (*bind.ItemKind, string, bool) {
	if item.values == nil {
		return nil, "", false
	}
	path += list.Field.Column
	block := ""
	if list.Items.Blocks {
		if json.Unmarshal(item.block["type"], &block) != nil {
			return nil, "", false
		}
		path += "." + block
	}
	kind, ok := list.Items.Kind(block)

	return kind, path, ok
}

func putItems(list bind.Input, record schema.ResourceRecord, items []passwordItem) error {
	if len(items) == 0 {
		return nil
	}
	encoded := make([]jsontext.Value, len(items))
	for i, item := range items {
		var err error
		switch {
		case item.values == nil:
			encoded[i] = item.raw
		case item.block == nil:
			encoded[i], err = json.Marshal(item.values, json.Deterministic(true))
		default:
			if item.block["data"], err = json.Marshal(item.values, json.Deterministic(true)); err == nil {
				encoded[i], err = json.Marshal(item.block, json.Deterministic(true))
			}
		}
		if err != nil {
			return err
		}
	}
	if list.Items.One {
		record[list.Field.Column] = encoded[0]
		return nil
	}
	value, err := json.Marshal(encoded)
	record[list.Field.Column] = value

	return err
}
