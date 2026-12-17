package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

// FormWithExtra sets the resource's create and edit form as Form does, with
// fields that no column of the model stores, such as whether to email the
// customer or a value typed twice. build receives a probe of the extra
// input I beside the model's, and its fields may point into either:
//
//	type OrderInput struct {
//		SendConfirmation bool `json:"send_confirmation"`
//	}
//
//	resource.FormWithExtra(func(o *models.Order, in *OrderInput) *form.Form {
//		return form.New(
//			form.NewTextInput(&o.Number).Required(),
//			form.NewToggle(&in.SendConfirmation).VisibleOn(schema.OperationCreate),
//		)
//	})
//
// The form validates the extra fields as its others and writes none of
// them. The create, save and fill hooks read what the user entered with
// form.Extra[OrderInput](ctx). The View page leaves the extra fields out.
func (r *Resource[M, U]) FormWithExtra[I any, F FormSchema](build func(p *M, in *I) F) *Resource[M, U] {
	extra := reflect.TypeFor[I]()
	r.engine.newExtra = func() any { return new(I) }
	r.engine.form = resolvedOver(func(probe *bind.Probe, p *M) (bind.Form, error) {
		if extra.Kind() != reflect.Struct {
			return bind.Form{}, fmt.Errorf("its extra input is a %s: take a struct that holds the fields no column stores", extra)
		}
		probe.AllowStepHooks()
		probe.AllowChildren()
		probe.AllowRelated()
		in := new(I)
		probe.WithExtra(bind.ProbeOf(in))
		return build(p, in).BindForm(probe)
	})

	return r
}

func extraProblems(model reflect.Type, inputs []bind.Input) []error {
	var problems []error
	for _, input := range inputs {
		if !input.Field.Extra {
			continue
		}
		column := input.Field.Column
		switch {
		case slices.ContainsFunc(db.Fields(model), func(field db.Field) bool { return field.Column == column }):
			problems = append(problems, fmt.Errorf("its form: the extra input's %s field has the name of a column of %s: give the field another name, and write the column from the field of %s", column, model, model))
		case input.Unique:
			problems = append(problems, fmt.Errorf("its form: the extra input's %s field can't be unique, which only a model's column can be", column))
		case upload.TakesUploads(input):
			problems = append(problems, fmt.Errorf("its form: the extra input's %s field takes files, which no column of %s would name: upload to a column, or through an action's modal", column, model))
		case isCollaborative(input):
			problems = append(problems, fmt.Errorf("its form: the extra input's %s field can't be collaborative, whose document belongs to a column of the record", column))
		}
	}

	return problems
}

// recordInputs returns the fields of inputs that a column or a relation of the record holds.
func recordInputs(inputs []bind.Input) []bind.Input {
	isExtra := func(input bind.Input) bool { return input.Field.Extra }
	if !slices.ContainsFunc(inputs, isExtra) {
		return inputs
	}

	return slices.DeleteFunc(slices.Clone(inputs), isExtra)
}

// Only what MutateBeforeFill set has a value to show.
func (r *resource) addExtra(attributes schema.ResourceRecord, values *bind.FormValues) error {
	for _, input := range r.inputs {
		if !input.Field.Extra || !slices.Contains(values.Filled, input.Field.Column) {
			continue
		}
		encoded, err := json.Marshal(input.Field.In(reflect.ValueOf(values.Extra)))
		if err != nil {
			return err
		}
		attributes[input.Field.Column] = encoded
		if input.Format == nil {
			continue
		}
		formatted, err := input.Format(encoded)
		if err != nil {
			return err
		}
		if formatted == nil {
			delete(attributes, input.Field.Column)
		} else {
			attributes[input.Field.Column] = formatted
		}
	}

	return nil
}

// The hooks of a write receive the extra input through their context.
func (w *written) hooked(req *web.Request) *web.Request {
	if w.extra == nil {
		return req
	}

	return req.WithContext(bind.WithExtra(req.Context(), w.extra))
}

type formlessKey struct{}

// An import's rows and Replicate write no form, so nobody filled an extra input that the form requires, but for what the
// import's own fills send.
func formless(ctx context.Context) bool {
	return ctx.Value(importedKey{}) != nil || ctx.Value(formlessKey{}) != nil
}
