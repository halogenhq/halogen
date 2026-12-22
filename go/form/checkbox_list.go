package form

import (
	"context"
	"errors"
	"fmt"
	"slices"
	"strconv"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// CheckboxList is a field that chooses several of its options, shown as
// checkboxes, for a list column, several records of a related model for a
// belongs-to-many relationship, or several options of a related value for
// each record.
type CheckboxList struct {
	field[*CheckboxList]
	choices

	groups         []schema.OptionGroup
	groupKeys      messages.Labels
	descriptions   optionTexts
	disabledFor    func(ctx context.Context, value string) bool
	bulkToggleable bool
	searchable     bool
	minItems       int
	maxItems       int
	processing     int
	relationship   func(probe *bind.Probe) (linked, error)
	titleColumn    string
	// The related value whose options the list offers for each record.
	related         bind.RelatedValue
	recordOptions   func(ctx context.Context, record any) (schema.CheckboxListOptions, error)
	relatedProblems func() []string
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

// NewRelatedCheckboxList returns a choice of the options that value, a
// [RelatedValue] over records of the model M that is a [RelatedOptioner],
// offers for each record and request, over field, a pointer to a field of
// the probe that no column holds, tagged db:"-", such as a role's abilities
// that a plugin keeps in rows of its own:
//
//	form.NewRelatedCheckboxList[models.Role](&r.Permissions, abilities)
//
// The value loads, checks and saves the field as for
// [NewRelatedCustomField], in the save's transaction. The page loads the
// options from the field-options endpoint, for the record that it shows,
// and the View page shows the list with its checkboxes disabled. A save
// refuses a value that is neither an option nor held by the record, or a
// disabled option that the record doesn't hold, before the value's Check.
// The options are the value's alone, so the list takes no Options,
// EnumOptions, OptionGroups, Descriptions or DisabledOptionsFunc.
func NewRelatedCheckboxList[M, V any](field *V, value RelatedValue[M, V]) *CheckboxList {
	c := &CheckboxList{processing: maxItemsForProcessing, related: relatedOf[M, V]{value}}
	c.field = newField(c, field)
	c.column = func(probe *bind.Probe) (bind.Field, error) { return probe.ResolveRelated(field) }
	if optioner, ok := value.(RelatedOptioner[M]); ok {
		c.recordOptions = func(ctx context.Context, record any) (schema.CheckboxListOptions, error) {
			var model *M
			if record != nil {
				if model, ok = record.(*M); !ok {
					return schema.CheckboxListOptions{}, fmt.Errorf("halogen: a related value over %T offers options for a %T", new(M), record)
				}
			}
			return optioner.Options(ctx, model)
		}
	}
	if checked, ok := value.(interface{ Problems() []string }); ok {
		c.relatedProblems = checked.Problems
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

// OptionGroups adds options in groups under their headings, as
// NewOptionGroup("Email", form.Option("newsletter", "Newsletter")) gives
// them, after the groups that the list has and shown after its options
// without a group, as [Select.OptionGroups] does. A catalog's heading and
// enum options read in the request's locale.
func (c *CheckboxList) OptionGroups(groups ...*OptionGroup) *CheckboxList {
	for _, group := range groups {
		label := c.groupKeys.Add(strconv.Itoa(len(c.groups)), group.label)
		c.groups = append(c.groups, schema.OptionGroup{Label: label, Options: slices.Clone(group.options)})
		for value, key := range group.keys {
			c.optionKeys.Add(value, key)
		}
	}
	c.fixed = true

	return c
}

// Descriptions shows a line under the labels of the options of their
// values: words, or a catalog's label, which reads in the request's locale.
func (c *CheckboxList) Descriptions[T i18n.Words](given map[string]T) *CheckboxList {
	c.descriptions = optionTextsOf("descriptions", given)

	return c
}

// The descriptions, the groups and the disabled options as a request reads
// them: the groups' headings and options in its locale, and the options that
// DisabledOptionsFunc keeps its user from checking.
func (c *CheckboxList) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	described := c.descriptions.requestOwnProps()
	worded := len(c.groups) > 0 && (len(c.groupKeys) > 0 || len(c.optionKeys) > 0)
	if described == nil && !worded && c.disabledFor == nil {
		return nil
	}
	groups, headings, options, values, disabledFor := c.groups, c.groupKeys, c.optionKeys, c.allValues(), c.disabledFor

	return func(ctx context.Context) (map[string]any, error) {
		props := map[string]any{}
		if described != nil {
			own, err := described(ctx)
			if err != nil {
				return nil, err
			}
			props = own
		}
		if worded {
			words, headingWords := options.In(ctx), headings.In(ctx)
			shown := make([]schema.OptionGroup, len(groups))
			for i, group := range groups {
				shown[i] = schema.OptionGroup{Label: group.Label, Options: bind.LabelOptions(group.Options, words)}
				if heading, ok := headingWords[strconv.Itoa(i)]; ok {
					shown[i].Label = heading
				}
			}
			props["optionGroups"] = shown
		}
		if disabledFor != nil {
			if disabled := disabledIn(ctx, values, disabledFor); len(disabled) > 0 {
				props["disabledOptions"] = disabled
			}
		}
		return props, nil
	}
}

// allValues returns the values of the options with and without a group.
func (c *CheckboxList) allValues() []string {
	values := c.values()
	for _, group := range c.groups {
		for _, option := range group.Options {
			values = append(values, option.Value)
		}
	}

	return values
}

func disabledIn(ctx context.Context, values []string, disabledFor func(ctx context.Context, value string) bool) []string {
	return slices.DeleteFunc(slices.Clone(values), func(value string) bool { return !disabledFor(ctx, value) })
}

// The options that a request's DisabledOptionsFunc keeps its user from
// checking, among those that the list offers.
type requestIn struct {
	values      []string
	disabledFor func(ctx context.Context, value string) bool
}

// Validate checks the field's value against the options that ctx's user may
// check, as In does.
func (r requestIn) Validate(ctx context.Context, field validation.Field) error {
	disabled := disabledIn(ctx, r.values, r.disabledFor)

	return in(slices.DeleteFunc(slices.Clone(r.values), func(value string) bool { return slices.Contains(disabled, value) })...).Validate(ctx, field)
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
// without letting the user check them, which the panel refuses too. The
// panel asks it on each request, with the request's ctx, which carries its
// user and locale, for the page's schema and for the save:
//
//	DisabledOptionsFunc(func(ctx context.Context, value string) bool {
//		return value == "print" && !auth.User[models.User](ctx).IsEditor()
//	})
func (c *CheckboxList) DisabledOptionsFunc(disabled func(ctx context.Context, value string) bool) *CheckboxList {
	c.disabledFor = disabled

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
	loads := c.relationship != nil || c.related != nil
	if !loads && !c.fixed {
		problems = append(problems, fmt.Errorf("the %s checkbox list names no source of options: call Options, EnumOptions or OptionGroups", column.Column))
	}
	if c.relationship != nil && (c.fixed || c.disabledFor != nil) {
		problems = append(problems, fmt.Errorf("the %s checkbox list offers a relationship's records, which take no Options or DisabledOptionsFunc", column.Column))
	}
	if c.related != nil {
		if c.recordOptions == nil {
			problems = append(problems, fmt.Errorf("the %s checkbox list offers the options of its related value, which offers none: implement form.RelatedOptioner, its Options method", column.Column))
		}
		if c.fixed || c.disabledFor != nil || len(c.descriptions.words) > 0 {
			problems = append(problems, fmt.Errorf("the %s checkbox list offers its related value's options, with their descriptions and disabled ones: drop Options, EnumOptions, OptionGroups, Descriptions and DisabledOptionsFunc", column.Column))
		}
		if c.relatedProblems != nil {
			for _, problem := range c.relatedProblems() {
				problems = append(problems, fmt.Errorf("the %s field: %s", column.Column, problem))
			}
		}
	}
	values := c.allValues()
	fixed := slices.Clone(c.options)
	for _, group := range c.groups {
		fixed = append(fixed, group.Options...)
	}
	offered := choices{options: fixed}
	problems = append(problems, offered.check(column.Column, column.Type, map[string]map[string]bool{"description": keysOf(c.descriptions.words)})...)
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
	switch {
	case loads:
	case c.disabledFor != nil:
		own = append(own, requestIn{values: values, disabledFor: c.disabledFor})
	default:
		own = append(own, in(values...))
	}
	if bind.IsList(column.Type) {
		c.defaultUnlessSet([]string{})
	}
	resolved, err := c.resolve(probe, own...)
	if err != nil {
		problems = append(problems, err)
	}
	if resolved.base.Default, err = bind.OptionValue(resolved.base.Default); err != nil {
		problems = append(problems, err)
	}
	if !loads {
		problems = append(problems, defaultProblem(column.Column, resolved.base.Default, values))
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	list := &schema.CheckboxList{
		FieldBase:     resolved.base,
		Columns:       c.columns,
		Descriptions:  c.descriptions.words,
		GridDirection: c.gridDirection,
		OptionGroups:  c.groups,
		Options:       c.options,
	}
	if c.minItems > 0 {
		list.MinItems = new(c.minItems)
	}
	if c.maxItems > 0 {
		list.MaxItems = new(c.maxItems)
	}
	setFlags(map[**bool]bool{&list.BulkToggleable: c.bulkToggleable, &list.Searchable: c.searchable, &list.RecordOptions: c.related != nil})
	input := resolved.input
	input.Choice = true
	switch {
	case c.relationship != nil:
		link, _ := c.relationship(probe)
		input = link.input(input)
		list.Relationship = relationshipOf(c.titleColumn)
	case c.related != nil:
		input.RelatedValue, input.RecordOptions = c.related, c.recordOptions
		input.Wire, input.Dehydrate = unwrapped(column.Type)
	default:
		input.Wire, input.Dehydrate = unwrapped(column.Type)
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{CheckboxList: list})

	return component, []bind.Input{input}, err
}
