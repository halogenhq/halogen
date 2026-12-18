package form

import (
	"context"
	"errors"
	"fmt"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/schema"
)

// CheckboxList is a field that chooses several of its options, shown as
// checkboxes, for a list column, or several records of a related model for
// a belongs-to-many relationship.
type CheckboxList struct {
	field[*CheckboxList]
	choices

	descriptions   descriptions
	bulkToggleable bool
	searchable     bool
	minItems       int
	maxItems       int
	processing     int
	relationship   func(probe *bind.Probe) (linked, error)
	titleColumn    string
}

// NewCheckboxList returns a choice of the values that the list column of
// field holds, a pointer to a field of the probe that the resource's form
// function receives, such as a db.JSON[[]string], among options that a
// setter gives:
//
//	form.NewCheckboxList(&p.Channels).Options(form.Option("web", "Website"), form.Option("newsletter", "Newsletter"))
func NewCheckboxList[V any](field *V) *CheckboxList {
	c := &CheckboxList{processing: maxItemsForProcessing}
	c.field = newField(c, field)

	return c
}

// NewBelongsToManyCheckboxList returns a choice of the records that the
// belongs-to-many relationship of relation links, a pointer to the probe's
// field of it, shown by their titleColumn, whose join rows a write syncs:
//
//	form.NewBelongsToManyCheckboxList(&p.Tags, "name")
//
// The options come from the field-options endpoint, within the scope of the
// related model's resource in the panel, and a write chooses among them.
func NewBelongsToManyCheckboxList[R any](relation *[]R, titleColumn string) *CheckboxList {
	c := &CheckboxList{processing: maxItemsForProcessing, relationship: linkTo(relation, titleColumn), titleColumn: titleColumn}
	c.field = newField(c, relation)
	c.column = func(probe *bind.Probe) (bind.Field, error) {
		link, err := c.relationship(probe)
		return link.field, err
	}

	return c
}

// Options adds options after those that the list offers, in the order the
// list shows them.
func (c *CheckboxList) Options(options ...SelectOption) *CheckboxList {
	c.options = append(c.options, shownOptions(options, &c.optionKeys)...)
	c.fixed = true

	return c
}

// EnumOptions adds an option for each of values, such as each constant of
// an enum type, labelled by their Label method.
func (c *CheckboxList) EnumOptions[E Labeled[T], T i18n.Words](values ...E) *CheckboxList {
	for _, value := range values {
		c.options = append(c.options, enumOption(value, &c.optionKeys))
	}
	c.fixed = true

	return c
}

// Descriptions shows a line under the labels of the options of their
// values: words, or a catalog's label, which reads in the request's locale.
func (c *CheckboxList) Descriptions[T i18n.Words](given map[string]T) *CheckboxList {
	c.descriptions = descriptionsOf(given)

	return c
}

func (c *CheckboxList) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	return c.descriptions.requestOwnProps()
}

// BulkToggleable offers to check or uncheck every option at once.
func (c *CheckboxList) BulkToggleable() *CheckboxList {
	c.bulkToggleable = true

	return c
}

// Searchable shows a search box above the options, which shows only those
// whose label holds what is typed.
func (c *CheckboxList) Searchable() *CheckboxList {
	c.searchable = true

	return c
}

// Columns lays the checkboxes out in as many of columns as their container
// fits, each at least 14rem wide.
func (c *CheckboxList) Columns(columns int) *CheckboxList {
	c.columns = columnsOf(columns)

	return c
}

// ResponsiveColumns lays the checkboxes out in columns that follow their
// container's size.
func (c *CheckboxList) ResponsiveColumns(columns schema.Responsive[int]) *CheckboxList {
	c.columns = new(grid.Counts(columns))

	return c
}

// GridDirection fills the columns down, column by column, with
// schema.GridDirectionColumn, rather than across.
func (c *CheckboxList) GridDirection(direction schema.GridDirection) *CheckboxList {
	c.gridDirection = direction

	return c
}

// DisabledOptionsFunc shows the options whose values disabled reports
// without letting the user check them, which the panel refuses too.
func (c *CheckboxList) DisabledOptionsFunc(disabled func(value string) bool) *CheckboxList {
	c.disabledFunc = disabled

	return c
}

// MinItems requires at least count options checked, when any is.
func (c *CheckboxList) MinItems(count int) *CheckboxList {
	c.minItems = count

	return c
}

// MaxItems lets the user check at most count options.
func (c *CheckboxList) MaxItems(count int) *CheckboxList {
	c.maxItems = count

	return c
}

// MaxItemsForProcessing refuses a request that checks more than count
// options before any other rule reads them, in place of 500.
func (c *CheckboxList) MaxItemsForProcessing(count int) *CheckboxList {
	c.processing = count

	return c
}

// WithoutMaxItemsForProcessing reads a request however many options it
// checks.
func (c *CheckboxList) WithoutMaxItemsForProcessing() *CheckboxList {
	c.processing = 0

	return c
}

// Default sets the values the create page starts with, a list of the
// options, which a create also writes when the request leaves the field
// out.
func (c *CheckboxList) Default(values ...string) *CheckboxList {
	c.setDefault(values)

	return c
}

func (c *CheckboxList) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := c.columnOf(probe)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	if !bind.IsList(column.Type) {
		problems = append(problems, fmt.Errorf("the %s checkbox list chooses several values, which its column, of type %s, can't hold: use a list column, such as a db.JSON[[]string]", column.Column, column.Type))
	}
	if c.relationship == nil && !c.fixed {
		problems = append(problems, fmt.Errorf("the %s checkbox list names no source of options: call Options or EnumOptions", column.Column))
	}
	if c.relationship != nil && (c.fixed || c.disabledFunc != nil) {
		problems = append(problems, fmt.Errorf("the %s checkbox list offers a relationship's records, which take no Options or DisabledOptionsFunc", column.Column))
	}
	problems = append(problems, c.check(column.Column, column.Type, map[string]map[string]bool{"description": keysOf(c.descriptions.words)})...)
	var own []validation.Rule
	if c.processing > 0 {
		own = append(own, itemsCap{max: c.processing})
	}
	own = append(own, rule.List)
	if c.minItems > 0 {
		own = append(own, rule.Min(c.minItems))
	}
	if c.maxItems > 0 {
		own = append(own, rule.Max(c.maxItems))
	}
	if c.relationship == nil {
		own = append(own, c.rule())
	}
	if bind.IsList(column.Type) {
		c.defaultUnlessSet([]string{})
	}
	resolved, err := c.resolve(probe, own...)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	list := &schema.CheckboxList{
		FieldBase:       resolved.base,
		Columns:         c.columns,
		Descriptions:    c.descriptions.words,
		DisabledOptions: c.disabledValues(),
		GridDirection:   c.gridDirection,
		Options:         c.options,
	}
	if c.minItems > 0 {
		list.MinItems = new(c.minItems)
	}
	if c.maxItems > 0 {
		list.MaxItems = new(c.maxItems)
	}
	setFlags(map[**bool]bool{&list.BulkToggleable: c.bulkToggleable, &list.Searchable: c.searchable})
	input := resolved.input
	if c.relationship != nil {
		link, _ := c.relationship(probe)
		input = link.input(input)
		list.Relationship = relationshipOf(c.titleColumn)
	} else {
		input.Wire, input.Dehydrate = unwrapped(column.Type)
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{CheckboxList: list})

	return component, []bind.Input{input}, err
}
