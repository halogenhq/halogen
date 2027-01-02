package form

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"reflect"
	"slices"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// The one related record that a layout edits in place of showing fields of the form's own.
type relatedRecord struct {
	relation func(probe *bind.Probe) (bind.Relation, error)
	items    itemForm
}

func relatedRecordOf[R any](relation **R, build func(related *R) []Component) *relatedRecord {
	items := newItemForm(build)
	items.ofModel, items.one = true, true

	return &relatedRecord{
		relation: func(probe *bind.Probe) (bind.Relation, error) { return probe.Relation(relation) },
		items:    items,
	}
}

// What a layout holds: its own components, or the fields of its related record as one input of the form.
type layoutContent struct {
	children     []schema.Component
	inputs       []bind.Input
	relationship *schema.LayoutRelationship
	// The related record's fields as each request shows them.
	props func(ctx context.Context) (map[string]any, error)
}

func (r *relatedRecord) bindIn(probe *bind.Probe, shown visibility, what, label string, components []Component) (layoutContent, error) {
	if r == nil {
		children, inputs, err := bindChildren(probe, shown, components)
		return layoutContent{children: children, inputs: inputs}, err
	}
	found, err := r.relation(probe)
	if err != nil {
		return layoutContent{}, fmt.Errorf("%s's Relationship: %w", what, err)
	}
	var problems []error
	switch {
	case !probe.AllowsRelated():
		problems = append(problems, fmt.Errorf("%s edits the %s relationship's record, which only the form of a resource's own create and edit pages can: edit the record there, or in its own resource", what, found.Name))
	case found.Kind != "has_one" && found.Kind != "belongs_to":
		problems = append(problems, fmt.Errorf("%s edits the %s relationship, a %s, but a layout edits the record of a has_one or a belongs_to: edit this one in its own resource", what, found.Name, found.Kind))
	case found.OfMany:
		problems = append(problems, fmt.Errorf("%s edits the %s relationship, which picks its record among several: edit the record in its own resource, or through a has_one without of_many", what, found.Name))
	}
	if len(components) > 0 {
		problems = append(problems, fmt.Errorf("%s edits the %s relationship's record, so it holds that record's fields alone: put the form's own components in another layout", what, found.Name))
	}
	if err := errors.Join(problems...); err != nil {
		return layoutContent{}, err
	}
	form, err := r.items.bind(probe, found.Name, "the "+found.Name+" relationship's record")
	if err != nil {
		return layoutContent{}, err
	}
	for _, input := range form.inputs {
		if input.Distinct {
			problems = append(problems, fmt.Errorf("the %s field of the %s relationship's record is Distinct, which compares the items of a list", input.Field.Column, found.Name))
		}
		if input.UniqueWhere != nil && input.UniqueIn != found.Related {
			problems = append(problems, fmt.Errorf("the %s field of the %s relationship's record has a UniqueWhere that narrows a query of another model than %s: write it over *model.Builder[%[3]s]", input.Field.Column, found.Name, found.Related.Name()))
		}
	}
	children, err := bind.NewChildren(probe.Type(), found)
	if err := errors.Join(append(problems, err)...); err != nil {
		return layoutContent{}, err
	}
	showIn(children, form)
	field := bind.Field{Column: found.Name, Index: found.Index, Type: probe.Type().FieldByIndex(found.Index).Type}
	if label == "" {
		label = field.Label()
	}
	content := layoutContent{
		children:     form.components,
		relationship: &schema.LayoutRelationship{DisabledWhen: shown.disabledWhen, Name: found.Name, Key: children.Key.Column, Label: label},
		inputs: []bind.Input{{
			Field:       field,
			Label:       label,
			Attribute:   attributeOf(label),
			HiddenOn:    shown.hiddenOn,
			Unwritten:   slices.Clone(shown.hiddenOn),
			Conditions:  bind.Conditions{VisibleWhen: shown.visibleWhen, HiddenWhen: shown.hiddenWhen, DisabledWhen: shown.disabledWhen},
			VisibleFor:  bind.AllOf(shown.visibleFor...),
			EditableFor: bind.AllOf(shown.editableFor...),
			Items:       &bind.Items{One: true, Kinds: []bind.ItemKind{{Inputs: form.inputs}}},
			Children:    children,
			Wire:        reflect.TypeFor[any](),
			Dehydrate:   dehydrateRecord,
			Format:      func(stored jsontext.Value) (jsontext.Value, error) { return children.Items(stored, true) },
		}},
	}
	if len(form.adjustments) > 0 {
		content.props = func(ctx context.Context) (map[string]any, error) {
			children, err := form.shown(ctx)
			return map[string]any{"children": children}, err
		}
	}

	return content, nil
}

func (c layoutContent) adjust(component *schema.Component, shown visibility) {
	if c.props != nil {
		shown.adjusting.mark(component, bind.Adjustment{Props: c.props})
	}
}

func dehydrateRecord(wire, value reflect.Value) error {
	bound, ok := wire.Interface().(bind.Item)
	if !ok {
		return errors.New("the related record wasn't validated")
	}
	value.Set(reflect.New(value.Type().Elem()))

	return writeItem(bound, value.Elem())
}
