package schema

// ToggleColumn is a column whose cell is an on/off switch that writes the record's boolean column,
// through the column-update endpoint, as it is flipped.
type ToggleColumn struct {
	ColumnBase

	// OffColor is the switch's color while it is off. It defaults to gray.
	OffColor Color `json:"offColor,omitzero"`
	// OffIcon is the icon in the switch's thumb while it is off.
	OffIcon Icon `json:"offIcon,omitzero"`
	// OnColor is the switch's color while it is on. It defaults to primary.
	OnColor Color `json:"onColor,omitzero"`
	// OnIcon is the icon in the switch's thumb while it is on.
	OnIcon Icon `json:"onIcon,omitzero"`
	// WithoutOptimistic is whether the cell shows the new value only once the server saved it.
	WithoutOptimistic *bool `json:"withoutOptimistic,omitzero"`
}

// CheckboxColumn is a column whose cell is a checkbox that writes the record's boolean column,
// through the column-update endpoint, as it is checked.
type CheckboxColumn struct {
	ColumnBase

	// WithoutOptimistic is whether the cell shows the new value only once the server saved it.
	WithoutOptimistic *bool `json:"withoutOptimistic,omitzero"`
}

// SelectColumn is a column whose cell is a select that writes the record's column, through the
// column-update endpoint, as an option is chosen.
type SelectColumn struct {
	ColumnBase

	// DisabledOptions is the values of the options that are shown but can't be chosen.
	DisabledOptions []string `json:"disabledOptions,omitzero"`
	// Nullable is whether the column takes null, which the cell sends when the choice is cleared.
	Nullable *bool `json:"nullable,omitzero"`
	// Options is the options, in the order they are shown.
	Options []SelectOption `json:"options,omitzero"`
	// Placeholder is the text shown while nothing is chosen, in place of the catalog's.
	Placeholder  *string       `json:"placeholder,omitzero"`
	Relationship *Relationship `json:"relationship,omitzero"`
	// SearchableOptions is whether the user can filter the options by typing.
	SearchableOptions *bool `json:"searchableOptions,omitzero"`
	// WithoutOptimistic is whether the cell shows the new value only once the server saved it.
	WithoutOptimistic *bool `json:"withoutOptimistic,omitzero"`
	// WithoutSelectablePlaceholder is whether the user can't go back to no choice once one is
	// made, even on a nullable column.
	WithoutSelectablePlaceholder *bool `json:"withoutSelectablePlaceholder,omitzero"`
}

// TextInputColumn is a column whose cell is a single-line input that writes the record's column,
// through the column-update endpoint, as the input is left or Enter is pressed. A number input's
// value is a JSON number, or null for an empty input.
type TextInputColumn struct {
	ColumnBase

	// InputMode is the keyboard that the browser shows.
	InputMode InputMode `json:"inputMode,omitzero"`
	// Nullable is whether the column takes null, which the cell sends for an empty input.
	Nullable *bool `json:"nullable,omitzero"`
	// Placeholder is the text shown while the input is empty.
	Placeholder *string `json:"placeholder,omitzero"`
	// Prefix is text shown before the input, such as a currency's sign.
	Prefix *string `json:"prefix,omitzero"`
	// PrefixIcon is an icon shown before the input, after the prefix.
	PrefixIcon Icon `json:"prefixIcon,omitzero"`
	// PrefixIconColor is the color of the prefix icon.
	PrefixIconColor Color `json:"prefixIconColor,omitzero"`
	// Step is the interval a number input's arrows step by.
	Step *float64 `json:"step,omitzero"`
	// Suffix is text shown after the input, such as a unit.
	Suffix *string `json:"suffix,omitzero"`
	// SuffixIcon is an icon shown after the input, before the suffix.
	SuffixIcon Icon `json:"suffixIcon,omitzero"`
	// SuffixIconColor is the color of the suffix icon.
	SuffixIconColor Color `json:"suffixIconColor,omitzero"`
	// Summarizers is the summaries of the column that the table's footer and its group rows show, in
	// order.
	Summarizers []Summarizer `json:"summarizers,omitzero"`
	// Type is the input's type. It defaults to text.
	Type TextInputType `json:"type,omitzero"`
	// WithoutOptimistic is whether the cell shows the new value only once the server saved it.
	WithoutOptimistic *bool `json:"withoutOptimistic,omitzero"`
}
