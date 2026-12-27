package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/itempasswords"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

func (pg *resourcePages) replicate(r *web.Request, trace trace, action *bind.Action, record any) *web.Response {
	var created any
	var left []string
	err := trace.write(r, func(r *web.Request) error {
		return pg.transaction(r, func(r *web.Request) (err error) {
			created, left, err = pg.resource.replicate(r, action, record)
			return err
		})
	})
	if err != nil {
		return pg.failed(r, err)
	}
	if err := pg.savedToast(r, created, true, left); err != nil {
		return web.Fail(err)
	}
	if pg.resource.isSimple() {
		return web.Back()
	}

	return pg.savedRedirect(r, created, true, true)
}

// replicate returns the copy of record that action makes, and the labels of the repeaters whose items it goes without,
// since the user on ctx may not create them.
func (r *resource) replicate(ctx context.Context, action *bind.Action, record any) (any, []string, error) {
	if err := r.authorizeCreate(ctx); err != nil {
		return nil, nil, err
	}
	copied := r.model.Copy(record)
	var inputs []bind.Input
	for _, input := range r.resolved.inputs {
		if action.Replicates(input) {
			inputs = append(inputs, input)
		}
	}
	ownChildren(inputs, reflect.ValueOf(copied).Elem())
	// The save takes a path only from the record that holds it, which the copy isn't.
	if err := upload.Detach(ctx, slices.DeleteFunc(slices.Clone(inputs), func(input bind.Input) bool { return input.JoinRows != nil }), reflect.ValueOf(copied)); err != nil {
		return nil, nil, err
	}
	if action.Mutate != nil {
		values := &bind.FormValues{Written: inputs, Field: func(column string) (bind.Input, bool) {
			input, ok := r.input(column, schema.OperationCreate)
			return input, ok && input.Link == nil && input.Children == nil
		}}
		action.Mutate(copied, values, record)
		if values.Err != nil {
			return nil, nil, values.Err
		}
		inputs = values.Written
	}
	attributes, err := r.formAttributes(copied)
	if err != nil {
		return nil, nil, err
	}
	for _, input := range inputs {
		if input.JoinRows == nil {
			continue
		}
		if attributes[input.Field.Column], err = joinRowItems(ctx, input.JoinRows, record); err != nil {
			return nil, nil, err
		}
	}
	if err := itempasswords.WithoutPasswords(inputs, attributes); err != nil {
		return nil, nil, err
	}
	access, err := r.fieldAccess(ctx)
	if err != nil {
		return nil, nil, err
	}
	var left []string
	values := map[string]jsontext.Value{}
	for _, input := range inputs {
		column := input.Field.Column
		value, ok := attributes[column]
		if !ok {
			continue
		}
		if input.JoinRows != nil || input.Children != nil {
			if value, err = newItems(ctx, input, access, value, &left); err != nil {
				return nil, nil, err
			}
		}
		values[column] = value
	}
	created, err := r.store(ctx, write{kind: writeReplica, values: values, source: record, excludedRelatedValues: action.ExcludedRelatedValues})

	return created, left, err
}

// ownChildren gives record lists of its own for the related records of inputs, which it shares with the record that it is
// a copy of.
func ownChildren(inputs []bind.Input, record reflect.Value) {
	for _, input := range inputs {
		if input.Children == nil {
			continue
		}
		held := record.FieldByIndex(input.Children.Relation.Index)
		own := reflect.MakeSlice(held.Type(), held.Len(), held.Len())
		reflect.Copy(own, held)
		for i := range own.Len() {
			ownChildren(input.Children.Inputs, own.Index(i))
		}
		held.Set(own)
	}
}

// newItems returns the items of value, the JSON of input's list, as those of a new record: without their keys and their
// passwords, and without the lists that the user on ctx, whose access is to the fields beside input, may not write or
// whose records they may not create, which left names.
func newItems(ctx context.Context, input bind.Input, access bind.Access, value jsontext.Value, left *[]string) (jsontext.Value, error) {
	none := jsontext.Value("[]")
	var items []schema.ResourceRecord
	if len(value) > 0 {
		if err := json.Unmarshal(value, &items); err != nil {
			return nil, err
		}
	}
	column := input.Field.Column
	if len(items) == 0 || access.IsHidden(column) {
		return none, nil
	}
	writes := input.Writes(schema.OperationCreate) && !access.IsLocked(column)
	if writes && input.Children != nil {
		related, err := childResource(ctx, input.Children)
		if err != nil {
			return nil, err
		}
		if writes, err = isAllowed(related.authorizeChildCreate(ctx)); err != nil {
			return nil, err
		}
	}
	if !writes {
		if label := message(ctx, input.Label, input.LabelKey); !slices.Contains(*left, label) {
			*left = append(*left, label)
		}
		return none, nil
	}
	kind := input.Items.Kinds[0]
	within := access.Items(column, kind.Block)
	for _, item := range items {
		if input.Children != nil {
			delete(item, input.Children.Key.Column)
		}
		for _, field := range kind.Inputs {
			nested := field.Field.Column
			switch {
			case field.Password:
				delete(item, nested)
			case field.Children != nil:
				var err error
				if item[nested], err = newItems(ctx, field, within, item[nested], left); err != nil {
					return nil, err
				}
			}
		}
	}

	return json.Marshal(items)
}
