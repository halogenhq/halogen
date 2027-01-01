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
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// It writes the relationship's join rows rather than a column.
type linked struct {
	field   bind.Field
	related reflect.Type
	records bind.Records
	exists  validation.Rule
}

func linkTo[R any](relation *[]R, titleColumn string, problem error) func(probe *bind.Probe) (linked, error) {
	return func(probe *bind.Probe) (linked, error) {
		if problem != nil {
			return linked{}, problem
		}
		found, err := probe.Relation(relation)
		if err != nil {
			return linked{}, err
		}
		if found.Kind != "belongs_to_many" {
			return linked{}, fmt.Errorf("the %s relationship is a %s: a field of its records' keys takes a belongs_to_many", found.Name, found.Kind)
		}
		records, err := bind.NewRecords(bind.Choices{Model: rows.ModelOf[R](), Title: titleColumn})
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

func (l linked) input(input bind.Input, maxItems int) bind.Input {
	input.Wire = l.field.Type
	input.Related = l.related
	input.Exists = l.exists
	input.Options, input.OptionsPage = l.records.Options, l.records.Page
	input.OptionLabels = l.records.Labels
	input.Link = &bind.Link{Relation: l.field.Column, Keys: l.records.Parse, MaxItems: maxItems}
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

func relationshipOf(titleColumn string) *schema.Relationship {
	return &schema.Relationship{TitleAttribute: titleColumn}
}
