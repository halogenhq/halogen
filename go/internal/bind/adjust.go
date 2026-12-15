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
// decides, and the props that the request gives it, such as a label from a
// catalog in the request's locale or a picker's seconds by the panel's
// FormDefaults. Path is the component's place in the form: its index among
// the form's components, then among its parent's children, and so on down.
type Adjustment struct {
	Path []int
	// VisibleFor, when set, reports whether the user on ctx sees the
	// component, which the form leaves out with everything in it otherwise.
	VisibleFor func(ctx context.Context) (bool, error)
	// VisibleOn, when set, reports whether an infolist's component shows on
	// the record that the View page shows, which leaves it out with
	// everything in it otherwise.
	VisibleOn func(record any) bool
	// Props, when set, returns the props that the component takes for the
	// request on ctx, or none.
	Props func(ctx context.Context) (map[string]any, error)
	// Header is the record actions that an infolist's section shows in its
	// header, which the View page gives its headerActions on each record.
	Header []HeaderAction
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

// Adjust returns form with the adjustments of its components for the
// request on ctx: without the components that their VisibleFor leaves out,
// and with the props that the others take. It reads the form as it was
// bound, so it runs before anything that leaves fields out.
func Adjust(ctx context.Context, adjustments []Adjustment, form schema.Form) (schema.Form, error) {
	dropped := map[string]bool{}
	props := map[string]map[string]jsontext.Value{}
	for _, adjustment := range adjustments {
		key := pathKey(adjustment.Path)
		if adjustment.VisibleFor != nil {
			visible, err := adjustment.VisibleFor(ctx)
			if err != nil {
				return schema.Form{}, err
			}
			if !visible {
				dropped[key] = true
				continue
			}
		}
		if adjustment.Props == nil {
			continue
		}
		set, err := adjustment.Props(ctx)
		if err != nil {
			return schema.Form{}, err
		}
		for name, value := range set {
			encoded, err := json.Marshal(value)
			if err != nil {
				return schema.Form{}, err
			}
			if props[key] == nil {
				props[key] = map[string]jsontext.Value{}
			}
			props[key][name] = encoded
		}
	}
	if len(dropped) == 0 && len(props) == 0 {
		return form, nil
	}
	within := map[string]bool{}
	for key := range dropped {
		markWithin(within, key)
	}
	for key := range props {
		markWithin(within, key)
	}
	components, err := adjusted(form.Components, nil, dropped, props, within)
	form.Components = components

	return form, err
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
	// TableFiltersForm is a section of the filters form, whose text is its
	// description.
	TableFiltersForm
)

// TableAdjustment is what one of a table's columns, filters, tabs or groups, the
// one at Index among the table's of its Part, changes for each request: its
// label from a catalog in the request's locale, and a filter's form's
// adjustments, as a resource's form takes its own.
type TableAdjustment struct {
	Part  TablePart
	Index int
	// Label, when set, returns the label for the request on ctx.
	Label func(ctx context.Context) string
	// Texts, when set, return the column's, the filter's or the table's
	// words by their prop, such as a placeholder from a catalog, for the
	// request on ctx.
	Texts map[string]func(ctx context.Context) string
	// Summaries are the column's that a catalog labels.
	Summaries []Summary
	// Constraints, when set, return the labels that a catalog gives the
	// constraints of a query builder, by their name.
	Constraints map[string]func(ctx context.Context) string
	// Form are what the components of the filter's form change.
	Form []Adjustment
}

// AdjustTable returns table with the adjustments of its columns, filters
// and tabs for the request on ctx. It copies what it changes, so the table
// as it was bound stays the same for every request.
func AdjustTable(ctx context.Context, adjustments []TableAdjustment, table schema.Table) (schema.Table, error) {
	if len(adjustments) == 0 {
		return table, nil
	}
	table.Columns = slices.Clone(table.Columns)
	table.Filters = slices.Clone(table.Filters)
	table.Tabs = slices.Clone(table.Tabs)
	table.Groups = slices.Clone(table.Groups)
	table.FiltersFormSchema = slices.Clone(table.FiltersFormSchema)
	for _, adjustment := range adjustments {
		switch adjustment.Part {
		case TableColumn:
			column := &table.Columns[adjustment.Index]
			texts := adjustment.Texts
			if adjustment.Label != nil {
				texts = maps.Clone(texts)
				if texts == nil {
					texts = map[string]func(ctx context.Context) string{}
				}
				texts["label"] = adjustment.Label
			}
			props, err := textProps(ctx, column.Props, texts)
			if err != nil {
				return schema.Table{}, err
			}
			column.Props = props
			if len(adjustment.Summaries) == 0 {
				continue
			}
			if column.Props, err = entryProps(column.Props, "summarizers", func(summarizer *schema.Summarizer) {
				for _, summary := range adjustment.Summaries {
					if summary.Kind == summarizer.Kind {
						summarizer.Label = new(summary.Label(ctx))
					}
				}
			}); err != nil {
				return schema.Table{}, err
			}
		case TableFilter:
			filter := &table.Filters[adjustment.Index]
			if adjustment.Label != nil {
				filter.Label = adjustment.Label(ctx)
			}
			props, err := textProps(ctx, filter.Props, adjustment.Texts)
			if err != nil {
				return schema.Table{}, err
			}
			filter.Props = props
			if len(adjustment.Constraints) > 0 {
				if filter.Props, err = entryProps(filter.Props, "constraints", func(constraint *schema.QueryConstraint) {
					if label, ok := adjustment.Constraints[constraint.Name]; ok {
						constraint.Label = label(ctx)
					}
				}); err != nil {
					return schema.Table{}, err
				}
			}
			if len(adjustment.Form) == 0 {
				continue
			}
			var form schema.Form
			if err := json.Unmarshal(filter.Props["form"], &form); err != nil {
				return schema.Table{}, fmt.Errorf("the %s filter's form: %w", filter.Name, err)
			}
			form, err = Adjust(ctx, adjustment.Form, form)
			if err != nil {
				return schema.Table{}, err
			}
			encoded, err := json.Marshal(form)
			if err != nil {
				return schema.Table{}, err
			}
			filter.Props = maps.Clone(filter.Props)
			filter.Props["form"] = encoded
		case TableTab:
			if adjustment.Label != nil {
				table.Tabs[adjustment.Index].Label = adjustment.Label(ctx)
			}
		case TableGroup:
			if adjustment.Label != nil {
				table.Groups[adjustment.Index].Label = adjustment.Label(ctx)
			}
		case TableFiltersForm:
			if description, ok := adjustment.Texts["description"]; ok {
				table.FiltersFormSchema[adjustment.Index].Description = new(description(ctx))
			}
		case TableSelf:
			for prop, text := range adjustment.Texts {
				words := text(ctx)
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

// textProps returns props with each of texts in the locale of ctx, a copy
// when it changes any.
func textProps(ctx context.Context, props map[string]jsontext.Value, texts map[string]func(ctx context.Context) string) (map[string]jsontext.Value, error) {
	if len(texts) == 0 {
		return props, nil
	}
	props = maps.Clone(props)
	if props == nil {
		props = map[string]jsontext.Value{}
	}
	for prop, text := range texts {
		encoded, err := json.Marshal(text(ctx))
		if err != nil {
			return nil, err
		}
		props[prop] = encoded
	}

	return props, nil
}

// entryProps returns a copy of props whose list prop, of T, has each entry
// as change leaves it.
func entryProps[T any](props map[string]jsontext.Value, prop string, change func(entry *T)) (map[string]jsontext.Value, error) {
	var entries []T
	if err := json.Unmarshal(props[prop], &entries); err != nil {
		return nil, fmt.Errorf("the %s: %w", prop, err)
	}
	for i := range entries {
		change(&entries[i])
	}
	encoded, err := json.Marshal(entries)
	if err != nil {
		return nil, err
	}
	props = maps.Clone(props)
	props[prop] = encoded

	return props, nil
}

// adjusted returns components, at path in the form, without the dropped ones
// and with their props set, going down only into the components that hold
// an adjusted one.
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

// markWithin marks each component above the one at key, whose children
// hold an adjusted component.
func markWithin(within map[string]bool, key string) {
	for i := strings.LastIndexByte(key, '/'); i > 0; i = strings.LastIndexByte(key, '/') {
		key = key[:i]
		within[key] = true
	}
}

// pathKey writes path as text, such as /0/3/1.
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
		if !a.hidden[input.Field.Column] {
			readOnly[input.Field.Column] = true
		}
	}
	a.readOnly = readOnly

	return a
}

// AttributeIn returns what the validation messages of the request on ctx
// name the field by: its AttributeFunc's, for a field labelled from a
// catalog, or else its Attribute.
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

// formDefaultsKey is the context key of a request's FormDefaults.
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
