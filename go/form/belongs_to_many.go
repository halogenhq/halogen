package form

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"

	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// linked is a belongs-to-many relationship that a field chooses the related
// records of, by their keys, which it writes as the relationship's join rows
// rather than as a column.
type linked struct {
	field   bind.Field
	related reflect.Type
	records bind.Records
	exists  validation.Rule
}

// linkTo returns how a field resolves the belongs-to-many relationship of
// relation, a pointer to the probe's field of it, whose records show by
// their titleColumn: as a field named for the relationship, whose value is
// the related records' keys as text.
func linkTo[R any](relation *[]R, titleColumn string) func(probe *bind.Probe) (linked, error) {
	return func(probe *bind.Probe) (linked, error) {
		found, err := probe.Relation(relation)
		if err != nil {
			return linked{}, err
		}
		if found.Kind != "belongs_to_many" {
			return linked{}, fmt.Errorf("the %s relationship is a %s: a field of its records' keys takes a belongs_to_many", found.Name, found.Kind)
		}
		records, err := bind.NewRecords(bind.Choices[R]{Title: titleColumn})
		if err != nil {
			return linked{}, err
		}

		return linked{
			field:   bind.Field{Column: found.Name, Index: found.Index, Type: reflect.TypeFor[[]string]()},
			related: reflect.TypeFor[R](),
			records: records,
			exists:  rule.Each(model.Exists[R]()),
		}, nil
	}
}

// input completes a field's input with the relationship's: its value binds
// as a list of keys, each of a record that the related model's resource
// lets the user reach, which the edit page starts from the keys that the
// record links, and which the write links.
func (l linked) input(input bind.Input) bind.Input {
	input.Wire = l.field.Type
	input.Related = l.related
	input.Exists = l.exists
	input.Options = l.records.Options
	input.OptionLabels = l.records.Labels
	input.Link = &bind.Link{Relation: l.field.Column, Keys: l.records.Parse}
	input.Format = func(stored jsontext.Value) (jsontext.Value, error) {
		keys, err := l.records.KeysOf(stored)
		if err != nil {
			return nil, err
		}
		if keys == nil {
			keys = []string{}
		}
		return json.Marshal(keys)
	}

	return input
}

// relationshipOf returns the schema of a relationship whose records show by
// titleColumn.
func relationshipOf(titleColumn string) *schema.Relationship {
	return &schema.Relationship{TitleAttribute: titleColumn}
}
