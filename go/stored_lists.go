package halogen

import (
	"context"
	"encoding/json/jsontext"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/itempasswords"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// hideItemPasswords leaves the passwords in the lists of inputs out of attributes, which shows them of record.
func (r *resource) hideItemPasswords(ctx context.Context, inputs []bind.Input, attributes schema.ResourceRecord, record any) error {
	passwords, err := itempasswords.Of(ctx, inputs)
	if err != nil || passwords == nil {
		return err
	}
	stored, err := r.storedLists(ctx, passwords.Inputs, record)
	if err != nil {
		return err
	}

	return passwords.Hide(attributes, stored)
}

// keepItemPasswords is values with the passwords that they leave blank in record's lists, and the rules of the lists
// that would lose one.
func (r *resource) keepItemPasswords(ctx context.Context, values map[string]jsontext.Value, record any) (map[string]jsontext.Value, map[string]validation.Rule, error) {
	passwords, err := itempasswords.Of(ctx, r.resolved.inputs)
	if err != nil || passwords == nil || record == nil {
		return values, nil, err
	}
	stored, err := r.storedLists(ctx, passwords.Inputs, record)
	if err != nil {
		return nil, nil, err
	}

	return passwords.Keep(values, stored)
}

// storedLists are the lists of inputs as record holds them, with their passwords.
func (r *resource) storedLists(ctx context.Context, inputs []bind.Input, record any) (schema.ResourceRecord, error) {
	lists, err := wire.Record(record)
	if err != nil {
		return nil, err
	}
	for _, input := range inputs {
		column := input.Field.Column
		switch {
		case input.JoinRow:
			lists[column], err = r.joinRowValues(ctx, record)
		case input.JoinRows != nil:
			lists[column], err = joinRowItems(ctx, input.JoinRows, record)
		case input.Children != nil:
			lists[column], err = input.Children.Items(lists[column], true)
		}
		if err != nil {
			return nil, err
		}
	}

	return lists, nil
}
