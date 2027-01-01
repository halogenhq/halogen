package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

// Adjustment is what one component of a bound form changes for each
// request: whether the user sees it at all, as a layout's VisibleFor
// decides, and the props that the request gives it, such as a label in
// the request's language or a picker's seconds by the panel's
// FormDefaults. Path is the component's place in the form: its index among
// the form's components, then among its parent's children, and so on down.
type Adjustment struct {
	Path []int
	// VisibleFor, when set, decides who sees the component, which the form
	// leaves out with everything in it otherwise.
	VisibleFor *Ability
	// VisibleOn, when set, reports whether an infolist's component shows on
	// the record that the View page shows, which leaves it out with
	// everything in it otherwise.
	VisibleOn func(record any) bool
	// ReadsRecord is whether VisibleOn holds a VisibleWhen or a HiddenWhen of
	// the component, which only the View page's infolist asks.
	ReadsRecord bool
	// Props, when set, returns the props that the component takes for the
	// request on ctx, or none.
	Props func(ctx context.Context) (map[string]any, error)
	// Header is the record actions that an infolist's section shows in its
	// header, which the View page gives its headerActions on each record.
	Header []HeaderAction
	// Select, when set, is the relationship select that the component draws,
	// whose modals the page opens as its related resource allows them.
	Select *Input
}

// HeaderAction is a record action that an infolist's section shows in its
// header: the resource's action of type Named, one of its record actions,
// or URL, a URL action of the section's own.
type HeaderAction struct {
	Named reflect.Type
	URL   *Action
}

// MessageOf returns the function that reads label in a request's locale, or
// nil for no label, whose words are the same in every locale.
func MessageOf(label *i18n.Label) func(ctx context.Context) string {
	if label == nil {
		return nil
	}

	return label.Message
}

// Adjusted is what a request makes of a form's adjustments, as data: the
// components that it leaves out and the props that it gives the others,
// each by its place in the form. It holds all that the request decides, so
// applying it takes no context.
type Adjusted struct {
	Dropped map[string]bool                      `json:"dropped,omitempty"`
	Props   map[string]map[string]jsontext.Value `json:"props,omitempty"`
}

// ResolveAdjustments returns what adjustments make of their form for the
// request on ctx.
func ResolveAdjustments(ctx context.Context, adjustments []Adjustment) (Adjusted, error) {
	var resolved Adjusted
	for _, adjustment := range adjustments {
		key := pathKey(adjustment.Path)
		if adjustment.VisibleFor != nil {
			visible, err := adjustment.VisibleFor.Allows(ctx)
			if err != nil {
				return Adjusted{}, err
			}
			if !visible {
				if resolved.Dropped == nil {
					resolved.Dropped = map[string]bool{}
				}
				resolved.Dropped[key] = true
				continue
			}
		}
		set, err := adjustment.set(ctx)
		if err != nil {
			return Adjusted{}, err
		}
		for name, value := range set {
			encoded, err := json.Marshal(value, json.Deterministic(true))
			if err != nil {
				return Adjusted{}, err
			}
			if resolved.Props == nil {
				resolved.Props = map[string]map[string]jsontext.Value{}
			}
			if resolved.Props[key] == nil {
				resolved.Props[key] = map[string]jsontext.Value{}
			}
			resolved.Props[key][name] = encoded
		}
	}

	return resolved, nil
}

type modalGrantsKey struct{}

// GrantingModals returns ctx for a page that opens the modals of its
// relationship selects, those that grants allows the user on ctx, by the
// type of a polymorphic relationship or under "".
func GrantingModals(ctx context.Context, grants func(ctx context.Context, input Input) (map[string]SelectModals, error)) context.Context {
	return context.WithValue(ctx, modalGrantsKey{}, grants)
}

func (a Adjustment) set(ctx context.Context) (map[string]any, error) {
	set := map[string]any{}
	if a.Props != nil {
		props, err := a.Props(ctx)
		if err != nil {
			return nil, err
		}
		maps.Copy(set, props)
	}
	grants, ok := ctx.Value(modalGrantsKey{}).(func(context.Context, Input) (map[string]SelectModals, error))
	if a.Select == nil || !ok {
		return set, nil
	}
	granted, err := grants(ctx, *a.Select)
	if err != nil {
		return nil, err
	}
	maps.Copy(set, modalProps(granted))

	return set, nil
}

// Form returns form with what the request made of its components: without
// those that it leaves out, and with the props that the others take. It
// reads the form as it was bound, so it runs before anything that leaves
// fields out.
func (a Adjusted) Form(form schema.Form) (schema.Form, error) {
	if len(a.Dropped) == 0 && len(a.Props) == 0 {
		return form, nil
	}
	within := map[string]bool{}
	for key := range a.Dropped {
		markWithin(within, key)
	}
	for key := range a.Props {
		markWithin(within, key)
	}
	components, err := adjusted(form.Components, nil, a.Dropped, a.Props, within)
	form.Components = components

	return form, err
}

// Adjust returns form with its adjustments for the request on ctx.
func Adjust(ctx context.Context, adjustments []Adjustment, form schema.Form) (schema.Form, error) {
	resolved, err := ResolveAdjustments(ctx, adjustments)
	if err != nil {
		return schema.Form{}, err
	}

	return resolved.Form(form)
}

// TablePart is a kind of a table's parts that a [TableAdjustment] changes.
type TablePart int

// The parts of a table.
const (
	TableColumn TablePart = iota
	TableFilter
	TableTab
	TableGroup
	// TableSelf is the table's own texts, such as its heading.
	TableSelf
	// TableColumnGroup is a heading over some of the columns, whose label is
	// its text.
	TableColumnGroup
	// TableFiltersForm is a section of the filters form, whose text is its
	// description.
	TableFiltersForm
	// TableBoard is the table's board, whose options are its columns.
	TableBoard
)

// TableAdjustment is what one of a table's columns, filters, tabs or groups, the
// one at Index among the table's of its Part, changes for each request: its
// label in the request's language, and a filter's form's
// adjustments, as a resource's form takes its own.
type TableAdjustment struct {
	Part  TablePart
	Index int
	// Label, when set, returns the label for the request on ctx.
	Label func(ctx context.Context) string
	// Texts, when set, return the column's, the filter's or the table's
	// words by their prop, such as a placeholder, for the
	// request on ctx.
	Texts map[string]func(ctx context.Context) string
	// Summaries are the column's summaries with a label.
	Summaries []Summary
	// Constraints, when set, return the labels of the
	// constraints of a query builder, by their name.
	Constraints map[string]func(ctx context.Context) string
	// ConstraintOptions, when set, return the labels of the
	// options of a query builder's select constraints, by the constraint's
	// name and the option's value.
	ConstraintOptions map[string]map[string]func(ctx context.Context) string
	// Options, when set, return the labels of a select
	// column's or a select filter's options, by their value.
	Options map[string]func(ctx context.Context) string
	// DisabledOptions, when set, returns the options of a select column that
	// the user on ctx may not choose.
	DisabledOptions func(ctx context.Context) []string
	// Labels, when set, return the labels of a column's
	// values, by the value's JSON.
	Labels map[string]func(ctx context.Context) string
	// HostProps, when set, returns a custom column's or filter's own props
	// for the request on ctx, whose labels read in its language.
	HostProps func(ctx context.Context) (jsontext.Value, error)
	// Form are what the components of the filter's form change.
	Form []Adjustment
	// Fields are those of the filter's form, whose abilities each request asks.
	Fields []Input
}

// AdjustedTable is what a request makes of a table's adjustments, as data,
// in their order.
type AdjustedTable []AdjustedPart

// AdjustedPart is what a request makes of one [TableAdjustment]: its words,
// and what it makes of a filter's form, whose fields its user may not all see.
type AdjustedPart struct {
	Part              TablePart                     `json:"part"`
	Index             int                           `json:"index"`
	Label             *string                       `json:"label,omitzero"`
	Texts             map[string]string             `json:"texts,omitempty"`
	Summaries         map[schema.SummaryKind]string `json:"summaries,omitempty"`
	Constraints       map[string]string             `json:"constraints,omitempty"`
	ConstraintOptions map[string]map[string]string  `json:"constraintOptions,omitempty"`
	Options           map[string]string             `json:"options,omitempty"`
	DisabledOptions   []string                      `json:"disabledOptions,omitempty"`
	Labels            map[string]string             `json:"labels,omitempty"`
	HostProps         jsontext.Value                `json:"hostProps,omitzero"`
	Form              *Adjusted                     `json:"form,omitzero"`
	Access            Access                        `json:"access,omitzero"`
}

// ResolveTable returns what adjustments make of their table for the request
// on ctx.
func ResolveTable(ctx context.Context, adjustments []TableAdjustment) (AdjustedTable, error) {
	resolved := make(AdjustedTable, 0, len(adjustments))
	for _, adjustment := range adjustments {
		part := AdjustedPart{
			Part: adjustment.Part, Index: adjustment.Index,
			Texts: wordsOf(ctx, adjustment.Texts), Constraints: wordsOf(ctx, adjustment.Constraints),
			Options: wordsOf(ctx, adjustment.Options), Labels: wordsOf(ctx, adjustment.Labels),
		}
		if len(adjustment.ConstraintOptions) > 0 {
			part.ConstraintOptions = make(map[string]map[string]string, len(adjustment.ConstraintOptions))
			for name, options := range adjustment.ConstraintOptions {
				part.ConstraintOptions[name] = wordsOf(ctx, options)
			}
		}
		if adjustment.Label != nil {
			part.Label = new(adjustment.Label(ctx))
		}
		if adjustment.DisabledOptions != nil {
			part.DisabledOptions = adjustment.DisabledOptions(ctx)
		}
		if adjustment.HostProps != nil {
			props, err := adjustment.HostProps(ctx)
			if err != nil {
				return nil, err
			}
			part.HostProps = props
		}
		for _, summary := range adjustment.Summaries {
			if part.Summaries == nil {
				part.Summaries = map[schema.SummaryKind]string{}
			}
			part.Summaries[summary.Kind] = summary.Label(ctx)
		}
		if len(adjustment.Form) > 0 {
			form, err := ResolveAdjustments(ctx, adjustment.Form)
			if err != nil {
				return nil, err
			}
			part.Form = &form
		}
		if len(adjustment.Fields) > 0 {
			access, err := ResolveAccess(ctx, adjustment.Fields)
			if err != nil {
				return nil, err
			}
			if access.isRestricted() {
				part.Access = access
			}
		}
		resolved = append(resolved, part)
	}

	return resolved, nil
}

func wordsOf(ctx context.Context, texts map[string]func(ctx context.Context) string) map[string]string {
	if len(texts) == 0 {
		return nil
	}
	words := make(map[string]string, len(texts))
	for name, text := range texts {
		words[name] = text(ctx)
	}

	return words
}

// Table returns table with what the request made of its columns, filters
// and tabs. It copies what it changes, so the table as it was bound stays
// the same for every request.
func (a AdjustedTable) Table(table schema.Table) (schema.Table, error) {
	if len(a) == 0 {
		return table, nil
	}
	table.Columns = slices.Clone(table.Columns)
	table.Filters = slices.Clone(table.Filters)
	table.Tabs = slices.Clone(table.Tabs)
	table.Groups = slices.Clone(table.Groups)
	table.ColumnGroups = slices.Clone(table.ColumnGroups)
	table.FiltersFormSchema = slices.Clone(table.FiltersFormSchema)
	for _, part := range a {
		switch part.Part {
		case TableColumn:
			if err := part.column(&table.Columns[part.Index]); err != nil {
				return schema.Table{}, err
			}
		case TableFilter:
			if err := part.filter(&table.Filters[part.Index]); err != nil {
				return schema.Table{}, err
			}
		case TableTab:
			if part.Label != nil {
				table.Tabs[part.Index].Label = *part.Label
			}
		case TableGroup:
			if part.Label != nil {
				table.Groups[part.Index].Label = *part.Label
			}
		case TableColumnGroup:
			if part.Label != nil {
				table.ColumnGroups[part.Index].Label = *part.Label
			}
		case TableFiltersForm:
			if description, ok := part.Texts["description"]; ok {
				table.FiltersFormSchema[part.Index].Description = &description
			}
			if heading, ok := part.Texts["heading"]; ok {
				table.FiltersFormSchema[part.Index].Heading = &heading
			}
		case TableBoard:
			board := *table.Board
			board.Columns = slices.Clone(board.Columns)
			for i, column := range board.Columns {
				if label, ok := part.Options[column.Value]; ok {
					board.Columns[i].Label = label
				}
			}
			table.Board = &board
		case TableSelf:
			for prop, words := range part.Texts {
				switch prop {
				case "heading":
					table.Heading = &words
				case "description":
					table.Description = &words
				case "searchPlaceholder":
					table.SearchPlaceholder = &words
				case "emptyStateHeading":
					table.EmptyStateHeading = &words
				case "emptyStateDescription":
					table.EmptyStateDescription = &words
				}
			}
		}
	}

	return table, nil
}

func (p AdjustedPart) column(column *schema.Column) error {
	texts := p.Texts
	if p.Label != nil {
		texts = maps.Clone(texts)
		if texts == nil {
			texts = map[string]string{}
		}
		texts["label"] = *p.Label
	}
	var err error
	if column.Props, err = textProps(column.Props, texts); err != nil {
		return err
	}
	column.Props = withHostProps(column.Props, p.HostProps)
	if len(p.Options) > 0 {
		if column.Props, err = listProp(column.Props, "options", func(options []schema.SelectOption) []schema.SelectOption {
			return LabelOptions(options, p.Options)
		}); err != nil {
			return err
		}
	}
	if len(p.DisabledOptions) > 0 {
		encoded, err := json.Marshal(p.DisabledOptions)
		if err != nil {
			return err
		}
		column.Props = maps.Clone(column.Props)
		column.Props["disabledOptions"] = encoded
	}
	if len(p.Labels) > 0 {
		if column.Props, err = listProp(column.Props, "labels", func(labels []schema.ValueLabel) []schema.ValueLabel {
			return LabelValues(labels, p.Labels)
		}); err != nil {
			return err
		}
	}
	if len(p.Summaries) == 0 {
		return nil
	}
	column.Props, err = entryProps(column.Props, "summarizers", func(summarizer *schema.Summarizer) {
		if label, ok := p.Summaries[summarizer.Kind]; ok {
			summarizer.Label = &label
		}
	})

	return err
}

func (p AdjustedPart) filter(filter *schema.Filter) error {
	if p.Label != nil {
		filter.Label = *p.Label
	}
	var err error
	if filter.Props, err = textProps(filter.Props, p.Texts); err != nil {
		return err
	}
	filter.Props = withHostProps(filter.Props, p.HostProps)
	if len(p.Options) > 0 {
		var options schema.FilterOptions
		if err := json.Unmarshal(filter.Props["options"], &options); err != nil {
			return fmt.Errorf("the %s filter's options: %w", filter.Name, err)
		}
		encoded, err := json.Marshal(schema.FilterOptions(LabelOptions(options, p.Options)))
		if err != nil {
			return err
		}
		filter.Props = maps.Clone(filter.Props)
		filter.Props["options"] = encoded
	}
	if len(p.Constraints) > 0 || len(p.ConstraintOptions) > 0 {
		if filter.Props, err = entryProps(filter.Props, "constraints", func(constraint *schema.QueryConstraint) {
			if label, ok := p.Constraints[constraint.Name]; ok {
				constraint.Label = label
			}
			if words, ok := p.ConstraintOptions[constraint.Name]; ok {
				constraint.Options = LabelOptions(constraint.Options, words)
			}
		}); err != nil {
			return err
		}
	}
	if p.Form == nil && !p.Access.isRestricted() {
		return nil
	}
	var form schema.Form
	if err := json.Unmarshal(filter.Props["form"], &form); err != nil {
		return fmt.Errorf("the %s filter's form: %w", filter.Name, err)
	}
	if p.Form != nil {
		if form, err = p.Form.Form(form); err != nil {
			return err
		}
	}
	encoded, err := json.Marshal(p.Access.Form(form))
	if err != nil {
		return err
	}
	filter.Props = maps.Clone(filter.Props)
	filter.Props["form"] = encoded

	return nil
}

// AdjustTable returns table with its adjustments for the request on ctx.
func AdjustTable(ctx context.Context, adjustments []TableAdjustment, table schema.Table) (schema.Table, error) {
	resolved, err := ResolveTable(ctx, adjustments)
	if err != nil {
		return schema.Table{}, err
	}

	return resolved.Table(table)
}

func textProps(props map[string]jsontext.Value, texts map[string]string) (map[string]jsontext.Value, error) {
	if len(texts) == 0 {
		return props, nil
	}
	props = maps.Clone(props)
	if props == nil {
		props = map[string]jsontext.Value{}
	}
	for prop, text := range texts {
		encoded, err := json.Marshal(text)
		if err != nil {
			return nil, err
		}
		props[prop] = encoded
	}

	return props, nil
}

// withHostProps returns props with a custom component's own, host, as a
// request encoded them, or as they are without.
func withHostProps(props map[string]jsontext.Value, host jsontext.Value) map[string]jsontext.Value {
	if host == nil {
		return props
	}
	props = maps.Clone(props)
	if props == nil {
		props = map[string]jsontext.Value{}
	}
	props["props"] = host

	return props
}

func entryProps[T any](props map[string]jsontext.Value, prop string, change func(entry *T)) (map[string]jsontext.Value, error) {
	return listProp(props, prop, func(entries []T) []T {
		for i := range entries {
			change(&entries[i])
		}
		return entries
	})
}

func listProp[T any](props map[string]jsontext.Value, prop string, change func(list []T) []T) (map[string]jsontext.Value, error) {
	var list []T
	if err := json.Unmarshal(props[prop], &list); err != nil {
		return nil, fmt.Errorf("the %s: %w", prop, err)
	}
	encoded, err := json.Marshal(change(list))
	if err != nil {
		return nil, err
	}
	props = maps.Clone(props)
	props[prop] = encoded

	return props, nil
}

func adjusted(components []schema.Component, path []int, dropped map[string]bool, props map[string]map[string]jsontext.Value, within map[string]bool) ([]schema.Component, error) {
	changed := make([]schema.Component, 0, len(components))
	for i, component := range components {
		at := append(slices.Clone(path), i)
		key := pathKey(at)
		if dropped[key] {
			continue
		}
		if set, ok := props[key]; ok {
			component.Props = maps.Clone(component.Props)
			maps.Copy(component.Props, set)
		}
		if within[key] {
			var children []schema.Component
			if value, ok := component.Props["children"]; ok && json.Unmarshal(value, &children) == nil {
				kept, err := adjusted(children, at, dropped, props, within)
				if err != nil {
					return nil, err
				}
				encoded, err := json.Marshal(kept)
				if err != nil {
					return nil, err
				}
				setProp(&component, "children", encoded)
			}
		}
		changed = append(changed, component)
	}

	return changed, nil
}

func markWithin(within map[string]bool, key string) {
	for i := strings.LastIndexByte(key, '/'); i > 0; i = strings.LastIndexByte(key, '/') {
		key = key[:i]
		within[key] = true
	}
}

func pathKey(path []int) string {
	var key strings.Builder
	for _, i := range path {
		key.WriteByte('/')
		key.WriteString(strconv.Itoa(i))
	}

	return key.String()
}

// LockAll makes every field of inputs read-only for the user, as a form
// that its DisabledWhen locks is: the pages show each one read-only, and the
// server neither validates nor writes any of them.
func (a Access) LockAll(inputs []Input) Access {
	readOnly := maps.Clone(a.readOnly)
	if readOnly == nil {
		readOnly = map[string]bool{}
	}
	for _, input := range inputs {
		column := input.Field.Column
		if a.hidden[column] {
			continue
		}
		readOnly[column] = true
		// A layout shows its record's fields read-only one by one.
		if input.Items != nil && input.Items.One {
			items := maps.Clone(a.items)
			if items == nil {
				items = map[string]Access{}
			}
			items[column] = items[column].LockAll(input.Items.Kinds[0].Inputs)
			a.items = items
		}
	}
	a.readOnly = readOnly

	return a
}

// LeaveOut locks the fields of inputs for a write of the form's others, whose
// conditions read what the record holds of them.
func (a Access) LeaveOut(inputs []Input) Access {
	leftOut := map[string]bool{}
	maps.Copy(leftOut, a.leftOut)
	for _, input := range inputs {
		if column := input.Field.Column; !a.IsLocked(column) {
			leftOut[column] = true
		}
	}
	a = a.LockAll(inputs)
	a.leftOut = leftOut

	return a
}

// AttributeIn returns what the validation messages of the request on ctx
// name the field by: its AttributeFunc's, or else its
// Attribute.
func (i Input) AttributeIn(ctx context.Context) string {
	if i.AttributeFunc != nil {
		return i.AttributeFunc(ctx)
	}

	return i.Attribute
}

// MessagesIn returns the field's Messages in the locale of the request on
// ctx.
func (i Input) MessagesIn(ctx context.Context) map[string]string {
	messages := make(map[string]string, len(i.Messages))
	for rule, message := range i.Messages {
		messages[rule] = message.Message(ctx)
	}

	return messages
}

// FormDefaults are the settings that a panel's forms give the fields that
// set none of their own, for the request that the panel serves.
type FormDefaults struct {
	// WithoutTrim keeps the whitespace at the ends of a text field's value.
	WithoutTrim bool
	// WithoutSeconds leaves the seconds out of the pickers.
	WithoutSeconds bool
	// LiveValidation validates each field as the user leaves it.
	LiveValidation bool
}

type formDefaultsKey struct{}

// WithFormDefaults returns a copy of ctx whose forms take defaults.
func WithFormDefaults(ctx context.Context, defaults FormDefaults) context.Context {
	return context.WithValue(ctx, formDefaultsKey{}, defaults)
}

// FormDefaultsOf returns the defaults of the forms of ctx's request, or the
// ones that a panel has unless it sets others, outside a panel's request.
func FormDefaultsOf(ctx context.Context) FormDefaults {
	defaults, _ := ctx.Value(formDefaultsKey{}).(FormDefaults)

	return defaults
}
