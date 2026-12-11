package form

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Option returns a select's option, which writes value and shows label.
func Option(value, label string) schema.SelectOption {
	return schema.SelectOption{Value: value, Label: label}
}

// OptionGroup returns a group of a select's options under label.
func OptionGroup(label string, options ...schema.SelectOption) schema.OptionGroup {
	return schema.OptionGroup{Label: label, Options: options}
}

// Labeled is a value with a label, such as a constant of an enum type,
// which a select offers with [Select.EnumOptions]: the option writes the
// value and shows its label.
type Labeled interface {
	comparable
	Label() string
}

// Select is a field that chooses its column's value from options: fixed
// ones, the values of an enum type, the records of a related model, or ones
// that the server finds from other fields' values.
type Select struct {
	field[*Select]

	options         []schema.SelectOption
	groups          []schema.OptionGroup
	disabledOptions []string
	disabledFunc    func(value string) bool
	boolean         bool
	multiple        bool
	searchable      bool
	preload         bool
	minItems        int
	maxItems        int
	relationship    func(probe *bind.Probe, column bind.Field) (selectSource, error)
	optionsFrom     []any
	optionsFunc     func(ctx context.Context, parents []string) ([]schema.SelectOption, error)
}

// selectSource is where a select's options come from when the server finds
// them: its relationship, if any, with the rule that its value exists, and
// the queries of the field-options endpoint and of the chosen options'
// labels.
type selectSource struct {
	relationship *schema.Relationship
	related      reflect.Type
	exists       validation.Rule
	options      func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error)
	labels       func(ctx context.Context, values []string) ([]schema.SelectOption, error)
}

// NewSelect returns a field that chooses the value of the column of field,
// a pointer to a field of the probe that the resource's form function
// receives, from options that a setter gives:
//
//	form.NewSelect(&p.Status).Options(form.Option("draft", "Draft"), form.Option("published", "Published"))
func NewSelect[V any](field *V) *Select {
	s := &Select{}
	s.field = newField(s, field)

	return s
}

// Options sets the options, in the order the select shows them.
func (s *Select) Options(options ...schema.SelectOption) *Select {
	s.options = append(s.options, options...)

	return s
}

// EnumOptions offers values, such as each constant of an enum type, labelled
// by their Label method.
func (s *Select) EnumOptions[E Labeled](values ...E) *Select {
	for _, value := range values {
		s.options = append(s.options, Option(fmt.Sprint(value), value.Label()))
	}

	return s
}

// OptionGroups sets the options in groups under their labels, as
// form.OptionGroup("Engineering", form.Option("go", "Go")) gives them.
func (s *Select) OptionGroups(groups ...schema.OptionGroup) *Select {
	s.groups = append(s.groups, groups...)

	return s
}

// DisabledOptions shows the options of values without letting the user
// choose them, which the panel rejects too.
func (s *Select) DisabledOptions(values ...string) *Select {
	s.disabledOptions = append(s.disabledOptions, values...)

	return s
}

// DisabledOptionsFunc disables each fixed option whose value disabled
// reports, when the panel registers.
func (s *Select) DisabledOptionsFunc(disabled func(value string) bool) *Select {
	s.disabledFunc = disabled

	return s
}

// Boolean chooses Yes or No for a bool column.
func (s *Select) Boolean() *Select {
	s.boolean = true

	return s
}

// Multiple chooses several options, which a list column holds.
func (s *Select) Multiple() *Select {
	s.multiple = true

	return s
}

// Searchable lets the user type to narrow the options: in the browser for
// fixed options, and through the server for a relationship's records.
func (s *Select) Searchable() *Select {
	s.searchable = true

	return s
}

// Preload loads a relationship's first options when the page opens, rather
// than as the user types.
func (s *Select) Preload() *Select {
	s.preload = true

	return s
}

// MinItems requires a multiple select to choose at least count options.
func (s *Select) MinItems(count int) *Select {
	s.minItems = count

	return s
}

// MaxItems lets a multiple select choose at most count options.
func (s *Select) MaxItems(count int) *Select {
	s.maxItems = count

	return s
}

// Relationship chooses a record of the model that relation, a pointer to
// the probe's field of a belongs-to relationship, points to, shown by its
// titleColumn, and writes its key to the field's column, the relationship's
// foreign key:
//
//	form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Searchable()
//
// The options come from the field-options endpoint, which searches the
// title column as the user types, within the scope of the related model's
// resource in the panel, and a write chooses one of them, or keeps the
// record's value.
func (s *Select) Relationship[R any](relation **R, titleColumn string) *Select {
	s.relationship = func(probe *bind.Probe, column bind.Field) (selectSource, error) {
		found, err := probe.Relation(relation)
		if err != nil {
			return selectSource{}, err
		}
		if found.Kind != "belongs_to" {
			return selectSource{}, fmt.Errorf("the %s relationship is a %s, which a select of the %s column can't write: Relationship takes a belongs_to", found.Name, found.Kind, column.Column)
		}
		if found.ForeignKey != column.Column {
			return selectSource{}, fmt.Errorf("the %s relationship's foreign key is %s, not the select's %s column", found.Name, found.ForeignKey, column.Column)
		}
		records, err := bind.NewRecords[R](titleColumn)
		if err != nil {
			return selectSource{}, err
		}

		return selectSource{
			relationship: &schema.Relationship{TitleAttribute: titleColumn},
			related:      reflect.TypeFor[R](),
			exists:       model.Exists[R](),
			options:      records.Options,
			labels:       records.Labels,
		}, nil
	}

	return s
}

// OptionsFunc finds the options from the values of fields, other fields of
// the form, which the browser sends to the field-options endpoint as the
// user changes them, in order:
//
//	form.NewSelect(&p.City).OptionsFunc(func(ctx context.Context, parents []string) ([]schema.SelectOption, error) {
//		return citiesOf(ctx, parents[0])
//	}, &p.Country)
func (s *Select) OptionsFunc(options func(ctx context.Context, parents []string) ([]schema.SelectOption, error), fields ...any) *Select {
	s.optionsFunc = options
	s.optionsFrom = fields

	return s
}

// Default sets the value the create page starts with, a value of the
// field's column, which a create also writes when the request leaves the
// field out.
func (s *Select) Default(value any) *Select {
	s.setDefault(value)

	return s
}

func (s *Select) bind(probe *bind.Probe) (schema.Component, bind.Input, error) {
	column, err := probe.Resolve(s.ptr)
	if err != nil {
		return schema.Component{}, bind.Input{}, err
	}
	var problems []error
	kind := valueType(column.Type).Kind()
	list := kind == reflect.Slice || kind == reflect.Array || isJSONList(valueType(column.Type))
	if s.multiple && !list {
		problems = append(problems, fmt.Errorf("the %s select chooses several options, which its column, a %s, can't hold: use a list column", column.Column, column.Type))
	}
	if s.boolean && kind != reflect.Bool {
		problems = append(problems, fmt.Errorf("the %s select chooses Yes or No, which its column, a %s, can't hold: use a bool column", column.Column, column.Type))
	}
	if (s.minItems > 0 || s.maxItems > 0) && !s.multiple {
		problems = append(problems, fmt.Errorf("the %s select bounds how many options it chooses: call Multiple", column.Column))
	}

	var source selectSource
	if s.relationship != nil {
		source, err = s.relationship(probe, column)
		if err != nil {
			problems = append(problems, err)
		}
	}
	var optionsFrom *schema.OptionsFrom
	if s.optionsFunc != nil {
		parents, err := s.parents(probe)
		if err != nil {
			problems = append(problems, err)
		}
		optionsFrom = &schema.OptionsFrom{Fields: parents}
		source.options = func(ctx context.Context, query bind.OptionsQuery) ([]schema.SelectOption, error) {
			// A parent that the request leaves out has no value yet.
			values := make([]string, len(parents))
			copy(values, query.Parents)
			return s.optionsFunc(ctx, values)
		}
	}
	sources := 0
	for _, set := range []bool{len(s.options) > 0 || len(s.groups) > 0, s.boolean, s.relationship != nil, s.optionsFunc != nil} {
		if set {
			sources++
		}
	}
	if sources != 1 {
		problems = append(problems, fmt.Errorf("the %s select needs one source of options: Options, EnumOptions, OptionGroups, Boolean, Relationship or OptionsFunc", column.Column))
	}

	fixed := slices.Clone(s.options)
	for _, group := range s.groups {
		fixed = append(fixed, group.Options...)
	}
	disabled := slices.Clone(s.disabledOptions)
	if s.disabledFunc != nil {
		for _, option := range fixed {
			if s.disabledFunc(option.Value) && !slices.Contains(disabled, option.Value) {
				disabled = append(disabled, option.Value)
			}
		}
	}

	var own []validation.Rule
	switch {
	case s.multiple:
		own = append(own, rule.List)
		if s.minItems > 0 {
			own = append(own, rule.Min(s.minItems))
		}
		if s.maxItems > 0 {
			own = append(own, rule.Max(s.maxItems))
		}
	case s.boolean:
		own = append(own, rule.Boolean)
	}
	if len(fixed) > 0 {
		var allowed []string
		for _, option := range fixed {
			if !slices.Contains(disabled, option.Value) {
				allowed = append(allowed, option.Value)
			}
		}
		own = append(own, rule.In(allowed...))
	}
	if s.optionsFunc != nil {
		own = append(own, optionsRule{options: s.optionsFunc, parents: optionsFrom.Fields})
	}

	resolved, err := s.resolve(probe, own...)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, bind.Input{}, err
	}
	sel := &schema.Select{
		FieldBase:       resolved.base,
		Options:         s.options,
		OptionGroups:    s.groups,
		DisabledOptions: disabled,
		Relationship:    source.relationship,
		OptionsFrom:     optionsFrom,
	}
	if s.preload && sel.Relationship != nil {
		sel.Relationship.Preload = new(true)
	}
	if s.multiple {
		if sel.Default == nil {
			sel.Default = []byte("[]")
		}
		if s.minItems > 0 {
			sel.MinItems = new(s.minItems)
		}
		if s.maxItems > 0 {
			sel.MaxItems = new(s.maxItems)
		}
	}
	for value, set := range map[**bool]bool{
		&sel.Boolean:    s.boolean,
		&sel.Multiple:   s.multiple,
		&sel.Searchable: s.searchable,
		&sel.Nullable:   isNullable(column.Type),
	} {
		if set {
			*value = new(true)
		}
	}
	input := resolved.input
	input.Related = source.related
	input.Exists = source.exists
	input.Options = source.options
	input.OptionLabels = source.labels
	component, err := schema.ComponentOf(schema.BuiltinComponent{Select: sel})

	return component, input, err
}

// parents returns the columns of the fields that the options depend on.
func (s *Select) parents(probe *bind.Probe) ([]string, error) {
	if len(s.optionsFrom) == 0 {
		return nil, errors.New("OptionsFunc names no field that the options depend on")
	}
	var parents []string
	for _, ptr := range s.optionsFrom {
		column, err := probe.Resolve(ptr)
		if err != nil {
			return nil, err
		}
		parents = append(parents, column.Column)
	}

	return parents, nil
}

// optionsRule requires one of the options that a select's function finds
// from the submitted values of the fields that they depend on.
type optionsRule struct {
	options func(ctx context.Context, parents []string) ([]schema.SelectOption, error)
	parents []string
}

func (r optionsRule) Validate(ctx context.Context, field validation.Field) error {
	if field.Empty() {
		return nil
	}
	parents := make([]string, len(r.parents))
	for i, parent := range r.parents {
		if value := field.Other(parent).Value; value != nil {
			parents[i] = fmt.Sprint(value)
		}
	}
	options, err := r.options(ctx, parents)
	if err != nil {
		return err
	}
	allowed := make([]string, len(options))
	for i, option := range options {
		allowed[i] = option.Value
	}

	return rule.In(allowed...).Validate(ctx, field)
}

// isJSONList reports whether t is Laravel for Go's db.JSON over a list,
// such as db.JSON[[]string], which a multiple select's column may be.
func isJSONList(t reflect.Type) bool {
	if t.Kind() != reflect.Struct || t.PkgPath() != "go.laravel.com/db" || !strings.HasPrefix(t.Name(), "JSON[") {
		return false
	}
	value, ok := t.FieldByName("V")

	return ok && (value.Type.Kind() == reflect.Slice || value.Type.Kind() == reflect.Array)
}
