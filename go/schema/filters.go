package schema

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
)

// Filter is a table filter, read from `filter[name]=value`, as a table carries it: Component names
// the renderer, such as "SelectFilter", and every other key is a prop. The model is open, as
// [Column] is, so that a host's and a plugin's filters fit it as a built-in does; [BuiltinFilter]
// holds a built-in's typed props, and [FilterOf] converts one.
type Filter struct {
	// Component is the name of the renderer, such as `SelectFilter`.
	Component string `json:"component"`
	// Label is the filter's label.
	Label string `json:"label"`
	// Name is the filter's key in `filter[name]`.
	Name string `json:"name"`
	// Props is the filter's other props, by their camelCase names.
	Props map[string]jsontext.Value `json:",embed"`
}

// FilterBase is the props every built-in filter has.
type FilterBase struct {
	// AlwaysOn is whether the filter shows whatever the user chose, which AlwaysVisible sets. Once
	// one of a table's filters does, each of the others shows as the user adds it, or while it
	// filters the list.
	AlwaysOn *bool `json:"alwaysOn,omitzero"`
	// Label is the filter's label.
	Label string `json:"label"`
	// Name is the filter's key in `filter[name]`.
	Name string `json:"name"`
	// Promoted is whether the list shows the filter as a button of its own beside its search, which
	// applies as it changes. A table has at most three.
	Promoted *bool `json:"promoted,omitzero"`
}

// TernaryFilter is a filter of three choices: the records whose column is true, or holds a value,
// those whose column is false, or holds none, and all of them, `filter[name]=1`, `0` or nothing.
type TernaryFilter struct {
	FilterBase

	// Default is the choice that the list keeps while its query string sets none of the table's
	// filters, `1` for true and `0` for false.
	Default string `json:"default,omitzero"`
	// FalseLabel is the label of the choice that keeps the false records. It defaults to "No".
	FalseLabel *string `json:"falseLabel,omitzero"`
	// Placeholder is the label of the choice that keeps every record. It defaults to "All".
	Placeholder *string `json:"placeholder,omitzero"`
	// TrueLabel is the label of the choice that keeps the true records. It defaults to "Yes".
	TrueLabel *string `json:"trueLabel,omitzero"`
}

// TrashedFilter is the filter of a soft-deleting resource's trash: the list without its deleted
// records, with them, `filter[name]=1`, or only them, `0`.
type TrashedFilter struct {
	FilterBase
}

// SelectFilter is a filter of the records whose column holds the chosen option, or one of the
// chosen options, or that relate the chosen record, `filter[name]=value` or
// `filter[name][]=value`.
type SelectFilter struct {
	FilterBase

	// Default is the option that the list keeps while its query string sets none of the table's
	// filters, or a multiple filter's options.
	Default *FilterValue `json:"default,omitzero"`
	// EmptyOption is whether the filter offers a choice that keeps the records without a value,
	// `filter[name]=__empty`.
	EmptyOption *bool `json:"emptyOption,omitzero"`
	// EmptyOptionLabel is the label of the choice that EmptyOption adds. It defaults to "None".
	EmptyOptionLabel *string `json:"emptyOptionLabel,omitzero"`
	// Multiple is whether the user chooses several options, which keep the records that hold one
	// of them.
	Multiple *bool `json:"multiple,omitzero"`
	// Options is the options, in the order the filter shows them. A relationship filter without
	// them searches the related records as the user types.
	Options FilterOptions `json:"options,omitzero"`
	// Placeholder is the text of the filter's select while it keeps every record.
	Placeholder *string `json:"placeholder,omitzero"`
	// Preload is whether a relationship filter's first options load with the list, rather than as
	// the user types.
	Preload *bool `json:"preload,omitzero"`
	// Relationship is the belongs-to relationship whose related record the filter chooses.
	Relationship *FilterRelationship `json:"relationship,omitzero"`
	// SearchResults is whether the server finds the options as the user types, from the
	// filter-options endpoint's `?search=`, and labels the chosen ones from its `?values[]=`, rather
	// than the filter holding them.
	SearchResults *bool `json:"searchResults,omitzero"`
	// Searchable is whether the user types to narrow the options.
	Searchable *bool `json:"searchable,omitzero"`
}

// FilterOptions is a select filter's options, which the wire carries as labels keyed by value, in
// their order.
type FilterOptions []SelectOption

// MarshalJSONTo writes each option's label under its value, in order.
func (o FilterOptions) MarshalJSONTo(enc *jsontext.Encoder) error {
	if err := enc.WriteToken(jsontext.BeginObject); err != nil {
		return err
	}
	for _, option := range o {
		if err := enc.WriteToken(jsontext.String(option.Value)); err != nil {
			return err
		}
		if err := enc.WriteToken(jsontext.String(option.Label)); err != nil {
			return err
		}
	}

	return enc.WriteToken(jsontext.EndObject)
}

// UnmarshalJSONFrom reads labels keyed by value, in their order.
func (o *FilterOptions) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	token, err := dec.ReadToken()
	if err != nil {
		return err
	}
	if token.Kind() != jsontext.KindBeginObject {
		return fmt.Errorf("schema: a filter's options are labels keyed by value, not %s", token.Kind())
	}
	options := FilterOptions{}
	for dec.PeekKind() != jsontext.KindEndObject {
		name, err := dec.ReadToken()
		if err != nil {
			return err
		}
		// The next read voids name, so its text is kept first.
		value := name.String()
		label, err := dec.ReadToken()
		if err != nil {
			return err
		}
		if label.Kind() != jsontext.KindString {
			return fmt.Errorf("schema: the label of the filter's option %q isn't a string", value)
		}
		options = append(options, SelectOption{Value: value, Label: label.String()})
	}
	if _, err := dec.ReadToken(); err != nil {
		return err
	}
	*o = options

	return nil
}

// FilterRelationship is the belongs-to relationship of a [SelectFilter], whose related records it
// offers.
type FilterRelationship struct {
	// Name is the relationship's name, which the options endpoint reads.
	Name string `json:"name"`
	// TitleAttribute is the related model's column that labels each option.
	TitleAttribute string `json:"titleAttribute"`
}

// QueryFilter is a filter of a query of its own: a checkbox, or a toggle, that keeps the records
// of its query while `filter[name]=1`, or with Form, the values of a form of its own,
// `filter[name][field]=value`, which its fields' rules validate.
type QueryFilter struct {
	FilterBase

	// Default is "1" when the filter is on while the list's query string sets none of the table's
	// filters.
	Default string `json:"default,omitzero"`
	// Form is the form whose values the filter takes, in place of a checkbox.
	Form *Form `json:"form,omitzero"`
	// Toggle is whether the filter shows a toggle rather than a checkbox.
	Toggle *bool `json:"toggle,omitzero"`
}

// QueryBuilder is a filter of the records that a tree of rules keeps, each over one of its
// constraints.
type QueryBuilder struct {
	FilterBase
	QueryBuilderProps
}

// DateFilter is a filter of the records whose date or instant column falls in a range of days,
// `filter[name]=from..until`, either end of which may be open, or with Time, of minutes, or the
// name of a DateRange, `filter[name]=last_7_days`.
type DateFilter struct {
	FilterBase

	// Default is the range that the list keeps while its query string sets none of the table's
	// filters.
	Default DateRange `json:"default,omitzero"`
	// Time is whether either end takes a time of day, to the minute, beside its day.
	Time *bool `json:"time,omitzero"`
}

// DateRange is a range of days by its name, which moves with the calendar: the server works out its
// days on each request, in the time zone that the page shows its dates in.
type DateRange string

// The values of DateRange.
const (
	// Today.
	DateRangeToday DateRange = "today"
	// Yesterday.
	DateRangeYesterday DateRange = "yesterday"
	// Seven days, of which today is the last.
	DateRangeLast7Days DateRange = "last_7_days"
	// Thirty days, of which today is the last.
	DateRangeLast30Days DateRange = "last_30_days"
	// Seven days, of which today is the first.
	DateRangeNext7Days DateRange = "next_7_days"
	// Thirty days, of which today is the first.
	DateRangeNext30Days DateRange = "next_30_days"
	// The whole week that holds today, which starts on the day that the panel's calendars start it on, by its
	// formatting locale.
	DateRangeThisWeek DateRange = "this_week"
	// The whole week before this one.
	DateRangeLastWeek DateRange = "last_week"
	// The whole month that holds today.
	DateRangeThisMonth DateRange = "this_month"
	// The whole month before this one.
	DateRangeLastMonth DateRange = "last_month"
	// The whole quarter that holds today, the first of which starts in January.
	DateRangeThisQuarter DateRange = "this_quarter"
	// The whole quarter before this one.
	DateRangeLastQuarter DateRange = "last_quarter"
	// The whole year that holds today.
	DateRangeThisYear DateRange = "this_year"
	// Every day before today.
	DateRangeBeforeToday DateRange = "before_today"
	// Every day after today.
	DateRangeAfterToday DateRange = "after_today"
)

// BuiltinFilter is a filter that Halogen ships, with typed props, which the renderer tells apart
// by its "component". It holds one of its fields.
type BuiltinFilter struct {
	DateFilter    *DateFilter
	QueryBuilder  *QueryBuilder
	QueryFilter   *QueryFilter
	SelectFilter  *SelectFilter
	TernaryFilter *TernaryFilter
	TrashedFilter *TrashedFilter
}

// FilterOf converts a built-in into the open filter that a table carries.
func FilterOf(builtin BuiltinFilter) (Filter, error) {
	var filter Filter
	data, err := json.Marshal(builtin)
	if err != nil {
		return filter, err
	}

	return filter, json.Unmarshal(data, &filter)
}

// MarshalJSONTo writes the built-in's props with its "component".
func (b BuiltinFilter) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case b.DateFilter != nil:
		return encodeTagged(enc, "DateFilter", b.DateFilter)
	case b.QueryBuilder != nil:
		return encodeTagged(enc, "QueryBuilder", b.QueryBuilder)
	case b.QueryFilter != nil:
		return encodeTagged(enc, "QueryFilter", b.QueryFilter)
	case b.SelectFilter != nil:
		return encodeTagged(enc, "SelectFilter", b.SelectFilter)
	case b.TernaryFilter != nil:
		return encodeTagged(enc, "TernaryFilter", b.TernaryFilter)
	case b.TrashedFilter != nil:
		return encodeTagged(enc, "TrashedFilter", b.TrashedFilter)
	default:
		return errEmptyUnion
	}
}

// UnmarshalJSONFrom reads a built-in by its "component".
func (b *BuiltinFilter) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	name, value, err := readTagged(dec, "component")
	if err != nil {
		return err
	}
	switch name {
	case "DateFilter":
		*b = BuiltinFilter{DateFilter: new(DateFilter)}
		return decodeTagged(value, b.DateFilter)
	case "QueryBuilder":
		*b = BuiltinFilter{QueryBuilder: new(QueryBuilder)}
		return decodeTagged(value, b.QueryBuilder)
	case "QueryFilter":
		*b = BuiltinFilter{QueryFilter: new(QueryFilter)}
		return decodeTagged(value, b.QueryFilter)
	case "SelectFilter":
		*b = BuiltinFilter{SelectFilter: new(SelectFilter)}
		return decodeTagged(value, b.SelectFilter)
	case "TernaryFilter":
		*b = BuiltinFilter{TernaryFilter: new(TernaryFilter)}
		return decodeTagged(value, b.TernaryFilter)
	case "TrashedFilter":
		*b = BuiltinFilter{TrashedFilter: new(TrashedFilter)}
		return decodeTagged(value, b.TrashedFilter)
	default:
		return fmt.Errorf("schema: %q is no built-in filter that Go types", name)
	}
}
