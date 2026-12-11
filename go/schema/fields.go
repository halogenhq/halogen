package schema

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
)

// Checkbox is a box that the user checks or unchecks, which writes `true` or `false`.
type Checkbox struct {
	FieldBase

	// Accepted is whether the box must be checked, as Laravel's `accepted` rule checks, such as for
	// terms.
	Accepted *bool `json:"accepted,omitzero"`
}

// DateTimePicker is an input of a date and a time, or a date alone, which the browser shows in the
// viewer's time zone.
type DateTimePicker struct {
	FieldBase

	// CloseOnDateSelection is whether picking a date closes the calendar, which it does unless this is
	// `false`.
	CloseOnDateSelection *bool `json:"closeOnDateSelection,omitzero"`
	// DefaultFocusedDate is the date the calendar opens on while the input is empty, as `YYYY-MM-DD`,
	// rather than today.
	DefaultFocusedDate *string `json:"defaultFocusedDate,omitzero"`
	// DisabledDates is the dates that can't be picked, as `YYYY-MM-DD`.
	DisabledDates []string `json:"disabledDates,omitzero"`
	// FirstDayOfWeek is the day the calendar's weeks start on, from 0 for Sunday to 6 for Saturday,
	// or the locale's.
	FirstDayOfWeek *int `json:"firstDayOfWeek,omitzero"`
	// HoursStep is the step of the hours: the time's hour is a multiple of it.
	HoursStep *int `json:"hoursStep,omitzero"`
	// InputWidth is how wide the date's input is at most, a CSS length that fits a date rather than
	// the whole column.
	InputWidth string `json:"inputWidth"`
	// MaxDate is the latest date the input accepts, as `YYYY-MM-DD`.
	MaxDate *string `json:"maxDate,omitzero"`
	// MinDate is the earliest date the input accepts, as `YYYY-MM-DD`.
	MinDate *string `json:"minDate,omitzero"`
	// MinutesStep is the step of the minutes: the time's minute is a multiple of it.
	MinutesStep *int `json:"minutesStep,omitzero"`
	// Native is whether the input is the browser's own date and time input rather than the calendar.
	Native *bool `json:"native,omitzero"`
	// PrefixIcon is the icon before the input.
	PrefixIcon Icon `json:"prefixIcon,omitzero"`
	// SecondsStep is the step of the seconds: the time's second is a multiple of it.
	SecondsStep *int `json:"secondsStep,omitzero"`
	// SuffixIcon is the icon after the input.
	SuffixIcon Icon `json:"suffixIcon,omitzero"`
	// Timezone is the IANA time zone, such as `Asia/Ho_Chi_Minh`, that the input shows an instant in,
	// rather than the viewer's.
	Timezone *string `json:"timezone,omitzero"`
	// WithoutSeconds is whether the input picks hours and minutes only, without seconds.
	WithoutSeconds *bool `json:"withoutSeconds,omitzero"`
	// WithoutTime is whether the input picks a date only. Its value is then the date itself, which no
	// time zone shifts.
	WithoutTime *bool `json:"withoutTime,omitzero"`
	// WithoutTimezone is whether the input picks a wall time, a date and a time of day that no time
	// zone shifts.
	WithoutTimezone *bool `json:"withoutTimezone,omitzero"`
}

// Hidden is a field that shows nothing and submits its value.
type Hidden struct {
	FieldBase
}

// IconColumn is a column that shows its value as an icon: a check or a cross for a yes or no
// value, or the icon of each value.
type IconColumn struct {
	ColumnBase

	// Boolean is whether `true` shows `trueIcon` in `trueColor` and `false` shows `falseIcon` in
	// `falseColor`.
	Boolean *bool `json:"boolean,omitzero"`
	// Colors is the colors of the cells by their value, unless the column is `boolean`.
	Colors []ValueColor `json:"colors,omitzero"`
	// FalseColor is the color of `false`. It defaults to danger.
	FalseColor Color `json:"falseColor,omitzero"`
	// FalseIcon is the icon of `false`. It defaults to a cross.
	FalseIcon Icon `json:"falseIcon,omitzero"`
	// Icons is the icons of the cells by their value, unless the column is `boolean`.
	Icons []ValueIcon `json:"icons,omitzero"`
	// Size is the size of each icon. It defaults to large.
	Size IconSize `json:"size,omitzero"`
	// TrueColor is the color of `true`. It defaults to success.
	TrueColor Color `json:"trueColor,omitzero"`
	// TrueIcon is the icon of `true`. It defaults to a check.
	TrueIcon Icon `json:"trueIcon,omitzero"`
	// Wrap is whether the icons of a list wrap onto more lines, rather than staying on one.
	Wrap *bool `json:"wrap,omitzero"`
}

// IconSize is the size of an [IconColumn]'s icons.
type IconSize string

// The values of IconSize.
const (
	// 12 pixels.
	IconSizeXS IconSize = "xs"
	// 16 pixels.
	IconSizeSM IconSize = "sm"
	// 18 pixels.
	IconSizeMD IconSize = "md"
	// 20 pixels, the default.
	IconSizeLG IconSize = "lg"
	// 24 pixels.
	IconSizeXL IconSize = "xl"
	// 32 pixels.
	IconSize2XL IconSize = "2xl"
)

// OptionGroup is options of a [Select] shown under a heading.
type OptionGroup struct {
	// Label is the group's heading in the list of options.
	Label string `json:"label"`
	// Options is the options in the group, in order.
	Options []SelectOption `json:"options"`
}

// OptionsFrom is the fields whose values the options of a [Select] depend on: one field, sent to
// the field-options endpoint as `?parent=3`, or several, sent as `?parent[]=3&parent[]=en` in their
// order. One field writes its name; several, the list of their names.
type OptionsFrom struct {
	// Fields is the names of the fields, in order.
	Fields []string
}

// MarshalJSONTo writes the one field's name, or the list of the fields' names.
func (o OptionsFrom) MarshalJSONTo(enc *jsontext.Encoder) error {
	if len(o.Fields) == 1 {
		return enc.WriteToken(jsontext.String(o.Fields[0]))
	}

	return json.MarshalEncode(enc, o.Fields)
}

// UnmarshalJSONFrom reads one field's name, or a list of names.
func (o *OptionsFrom) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	if dec.PeekKind() == jsontext.KindString {
		token, err := dec.ReadToken()
		if err != nil {
			return err
		}
		*o = OptionsFrom{Fields: []string{token.String()}}

		return nil
	}
	var fields []string
	if err := json.UnmarshalDecode(dec, &fields); err != nil {
		return fmt.Errorf("schema: optionsFrom is neither a name nor a list of names: %w", err)
	}
	*o = OptionsFrom{Fields: fields}

	return nil
}

// NewResponsive returns value at every container size, which From changes from a size up:
//
//	schema.NewResponsive(1).From(schema.ContainerSizeMD, 2).From(schema.ContainerSizeXL, 3)
func NewResponsive[T any](value T) Responsive[T] {
	return Responsive[T]{Default: &value}
}

// From returns r with value from the container size size up.
func (r Responsive[T]) From(size ContainerSize, value T) Responsive[T] {
	at := make(map[ContainerSize]T, len(r.At)+1)
	for known, v := range r.At {
		at[known] = v
	}
	at[size] = value
	r.At = at

	return r
}

// Relationship is the related model that a [Select] chooses a record of.
type Relationship struct {
	// IgnoreRecord is whether the options leave out the record being edited, whose route key the
	// renderer sends as `record`.
	IgnoreRecord *bool `json:"ignoreRecord,omitzero"`
	// Preload is whether the renderer loads the first options as the field mounts, rather than when
	// it opens.
	Preload *bool `json:"preload,omitzero"`
	// TitleAttribute is the related model's column that labels each option.
	TitleAttribute string `json:"titleAttribute"`
}

// Select is a choice among options: fixed ones, an enum's, or the records of a relationship, which
// the server finds.
type Select struct {
	FieldBase

	// Boolean is whether the options are `true` and `false`, which the renderer labels from the
	// catalog.
	Boolean *bool `json:"boolean,omitzero"`
	// CreateOptionForm is whether the user may create a related record in a modal, through the related
	// resource's form.
	CreateOptionForm *bool `json:"createOptionForm,omitzero"`
	// DisableOptionsWhenSelectedInSiblingRepeaterItems is whether, in a list's items, the options that
	// another item of the list chose are shown but can't be chosen.
	DisableOptionsWhenSelectedInSiblingRepeaterItems *bool `json:"disableOptionsWhenSelectedInSiblingRepeaterItems,omitzero"`
	// DisabledOptions is the values of the options that are shown but can't be chosen.
	DisabledOptions []string `json:"disabledOptions,omitzero"`
	// EditOptionForm is whether the user may edit the chosen related record in a modal, through the
	// related resource's form.
	EditOptionForm *bool `json:"editOptionForm,omitzero"`
	// LoadingMessage is the text shown while the first options load, in place of the catalog's.
	LoadingMessage *string `json:"loadingMessage,omitzero"`
	// MaxItems is the most options that a multiple select takes.
	MaxItems *int `json:"maxItems,omitzero"`
	// MinItems is the fewest options that a multiple select takes.
	MinItems *int `json:"minItems,omitzero"`
	// Multiple is whether the user chooses several options, which the field writes as a list.
	Multiple *bool `json:"multiple,omitzero"`
	// NoOptionsMessage is the text shown when there is no option to choose at all, in place of the
	// catalog's.
	NoOptionsMessage *string `json:"noOptionsMessage,omitzero"`
	// NoSearchResultsMessage is the text shown when a search finds no option, in place of the
	// catalog's.
	NoSearchResultsMessage *string `json:"noSearchResultsMessage,omitzero"`
	// Nullable is whether the column takes `null`, which the renderer sends when the choice is
	// cleared.
	Nullable *bool `json:"nullable,omitzero"`
	// OptionGroups is the options shown under a heading, in the order they are shown.
	OptionGroups []OptionGroup `json:"optionGroups,omitzero"`
	// Options is the options, in the order they are shown, before those of the groups.
	Options []SelectOption `json:"options,omitzero"`
	// OptionsFrom is the fields whose values the options depend on, which the renderer loads them for
	// from the field-options endpoint.
	OptionsFrom *OptionsFrom `json:"optionsFrom,omitzero"`
	// Position is the side that the list opens on.
	Position SelectPosition `json:"position,omitzero"`
	// Prefix is text shown before the select.
	Prefix *string `json:"prefix,omitzero"`
	// PrefixIcon is an icon shown before the select, after the prefix.
	PrefixIcon Icon `json:"prefixIcon,omitzero"`
	// Relationship is the relationship whose related records are the options, when the field edits
	// one.
	Relationship *Relationship `json:"relationship,omitzero"`
	// Reorderable is whether the user orders the chosen options of a multiple select, which the field
	// writes in that order.
	Reorderable *bool `json:"reorderable,omitzero"`
	// SearchDebounce is how long, in milliseconds, the user's typing pauses before a search goes to
	// the server.
	SearchDebounce *int64 `json:"searchDebounce,omitzero"`
	// SearchPrompt is the text that invites the user to type, shown while the search is empty, in
	// place of the catalog's.
	SearchPrompt *string `json:"searchPrompt,omitzero"`
	// SearchResults is whether the server finds the options as the user types, from the
	// field-options endpoint's `?search=`.
	SearchResults *bool `json:"searchResults,omitzero"`
	// Searchable is whether the user can filter the options by typing.
	Searchable *bool `json:"searchable,omitzero"`
	// SearchingMessage is the text shown while a search runs, in place of the catalog's.
	SearchingMessage *string `json:"searchingMessage,omitzero"`
	// Suffix is text shown after the select.
	Suffix *string `json:"suffix,omitzero"`
	// SuffixIcon is an icon shown after the select, before the suffix.
	SuffixIcon Icon `json:"suffixIcon,omitzero"`
	// WithoutOptionLabelWrapping is whether an option's label that is wider than the list is cut short
	// rather than wrapped.
	WithoutOptionLabelWrapping *bool `json:"withoutOptionLabelWrapping,omitzero"`
	// WithoutSelectablePlaceholder is whether the user can't go back to no choice once one is made,
	// even on a nullable column.
	WithoutSelectablePlaceholder *bool `json:"withoutSelectablePlaceholder,omitzero"`
}

// SelectPosition is the side that the list of a [Select] opens on.
type SelectPosition string

// The values of SelectPosition.
const (
	// Above the select.
	SelectPositionTop SelectPosition = "top"
	// Below the select.
	SelectPositionBottom SelectPosition = "bottom"
)

// Textarea is an input of several lines of text.
type Textarea struct {
	FieldBase

	// Autosize is whether the input grows with its text.
	Autosize *bool `json:"autosize,omitzero"`
	// Cols is how many characters wide the input is. Without it, the input fills its column.
	Cols *int `json:"cols,omitzero"`
	// DisableGrammarly is whether the input asks Grammarly's extension to leave it alone, as for code
	// or a log.
	DisableGrammarly *bool `json:"disableGrammarly,omitzero"`
	// MaxLength is the most characters the value may have.
	MaxLength *int64 `json:"maxLength,omitzero"`
	// MinLength is the fewest characters the value may have.
	MinLength *int64 `json:"minLength,omitzero"`
	// Nullable is whether the column takes `null`, which the renderer sends for an empty input.
	Nullable *bool `json:"nullable,omitzero"`
	// Rows is how many lines of text the input shows. It defaults to the browser's.
	Rows *int `json:"rows,omitzero"`
}

// Toggle is a switch that the user turns on or off, which writes `true` or `false`.
type Toggle struct {
	FieldBase

	// Accepted is whether the switch must be on, as Laravel's `accepted` rule checks, such as for
	// agreeing to terms.
	Accepted *bool `json:"accepted,omitzero"`
	// Inline is whether the label sits beside the switch, rather than above it as other fields'
	// labels do.
	Inline *bool `json:"inline,omitzero"`
	// OffColor is the switch's color while it is off. It defaults to `gray`.
	OffColor Color `json:"offColor,omitzero"`
	// OffIcon is the icon in the switch's thumb while it is off.
	OffIcon Icon `json:"offIcon,omitzero"`
	// OnColor is the switch's color while it is on. It defaults to `primary`.
	OnColor Color `json:"onColor,omitzero"`
	// OnIcon is the icon in the switch's thumb while it is on.
	OnIcon Icon `json:"onIcon,omitzero"`
}

// ValueIcon is the icon of the cells whose value is `value`, the column's value as the record
// carries it.
type ValueIcon struct {
	// Icon is the icon shown for the value.
	Icon Icon `json:"icon"`
	// Value is the value, as the record carries it.
	Value jsontext.Value `json:"value"`
}
