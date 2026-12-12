package schema

import "encoding/json/jsontext"

// EntryBase is the props every built-in entry has. An entry shows a value of the record and writes
// nothing: the record carries the value under its `name`, and [EntryStates] its URL.
type EntryBase struct {
	// Alignment is how the value aligns. It defaults to the start.
	Alignment Alignment `json:"alignment,omitzero"`
	// ColumnOrder is where the component sits in its grid's order: before the others below zero, after
	// them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its grid's columns the component spans, which defaults to what its
	// grid sets.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its grid that the component starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// HelperText is text shown under the value.
	HelperText *string `json:"helperText,omitzero"`
	// HiddenLabel is whether the label is only read out to screen readers.
	HiddenLabel *bool `json:"hiddenLabel,omitzero"`
	// HiddenOn is the pages that leave the entry out.
	HiddenOn []Operation `json:"hiddenOn,omitzero"`
	// InlineLabel is whether the label sits beside the value rather than above it.
	InlineLabel *bool `json:"inlineLabel,omitzero"`
	// Label is the label, above the value or beside it.
	Label string `json:"label"`
	// Name is the key of the entry's value in the record.
	Name string `json:"name"`
	// Placeholder is text shown when the entry has no value, as on the create page.
	Placeholder *string `json:"placeholder,omitzero"`
	// ShouldOpenURLInNewTab is whether the entry's URL, when the record gives it one, opens in a new
	// tab.
	ShouldOpenURLInNewTab *bool `json:"shouldOpenUrlInNewTab,omitzero"`
	// SuffixAction is the action whose button follows the value.
	SuffixAction *EntryAction `json:"suffixAction,omitzero"`
	// Tooltip is text shown on hover or focus of the value.
	Tooltip *string `json:"tooltip,omitzero"`
}

// EntryAction is an action that an entry shows beside its value, with what it is on the record that
// the page shows. The View page receives its state; anywhere else, it has none, and the action
// doesn't show.
type EntryAction struct {
	// Action is the action, as the user may see it.
	Action Action `json:"action"`
	// State is what the action is on the record. None when the record hides it.
	State *RecordActionState `json:"state,omitzero"`
}

// TextEntry is read-only text under a label, which writes nothing. The record carries its value
// under its `name`: an attribute of the record, a state that the server computes from it, or a
// column of a related record. It shows as text, or as a badge, a number in the viewer's locale and a
// timestamp as a date, as a [TextColumn] does. A list shows its items, separated by commas or one
// per line.
type TextEntry struct {
	EntryBase

	// Badge is whether the value shows as a badge.
	Badge *bool `json:"badge,omitzero"`
	// Bulleted is whether a list's items show as bullet points, one per line.
	Bulleted *bool `json:"bulleted,omitzero"`
	// Color is the color of the values that `colors` doesn't name. A badge without one is gray.
	Color Color `json:"color,omitzero"`
	// Colors is the colors of the values, which win over `color`.
	Colors []ValueColor `json:"colors,omitzero"`
	// Copyable is whether a button copies the value to the clipboard.
	Copyable *bool `json:"copyable,omitzero"`
	// DateStyle is how long the date of a `format` is written, medium without one.
	DateStyle DateStyle `json:"dateStyle,omitzero"`
	// DateTooltip is the moment shown on hover or focus of a timestamp, in this format.
	DateTooltip DateFormat `json:"dateTooltip,omitzero"`
	// ExpandableLimitedList is whether a list that `limitList` cuts offers to show its other items,
	// and to hide them again.
	ExpandableLimitedList *bool `json:"expandableLimitedList,omitzero"`
	// FontFamily is the font of the text. It defaults to the panel's sans-serif.
	FontFamily FontFamily `json:"fontFamily,omitzero"`
	// Format shows a timestamp or a date in the viewer's locale and time zone.
	Format DateFormat `json:"format,omitzero"`
	// HTML is whether the value is HTML that the server rendered from Markdown or sanitized, which the
	// entry shows as rich content.
	HTML *bool `json:"html,omitzero"`
	// Icon is an icon before the value.
	Icon Icon `json:"icon,omitzero"`
	// IconColor is the color of the icon. It defaults to the muted text's.
	IconColor Color `json:"iconColor,omitzero"`
	// IconPosition is where the icon sits: before the value by default, or after it.
	IconPosition IconPosition `json:"iconPosition,omitzero"`
	// Labels is the text shown for each value, in place of the value.
	Labels []ValueLabel `json:"labels,omitzero"`
	// Limit is how many characters show before the text is cut, with the whole text on hover.
	Limit *int64 `json:"limit,omitzero"`
	// LimitList is how many items of a list show, followed by how many more there are.
	LimitList *int64 `json:"limitList,omitzero"`
	// LineClamp is how many lines the text shows before it is cut.
	LineClamp *int `json:"lineClamp,omitzero"`
	// List is whether a list shows one item per line, rather than separated by commas.
	List *bool `json:"list,omitzero"`
	// Numeric shows a number in the viewer's locale, or an amount of money in a currency.
	Numeric *NumberFormat `json:"numeric,omitzero"`
	// Prefix is text before the value, such as a currency sign.
	Prefix *string `json:"prefix,omitzero"`
	// Separator is the text that splits a text value into the items of a list, as in `","`.
	Separator *string `json:"separator,omitzero"`
	// Size is the size of the text. It defaults to small.
	Size TextSize `json:"size,omitzero"`
	// Suffix is text after the value, such as a unit.
	Suffix *string `json:"suffix,omitzero"`
	// TimeStyle is how long the time of a `format` is written, short without one.
	TimeStyle DateStyle `json:"timeStyle,omitzero"`
	// Timezone is the IANA time zone that a timestamp shows in, rather than the panel's.
	Timezone *string `json:"timezone,omitzero"`
	// Weight is the weight of the text. It defaults to normal.
	Weight FontWeight `json:"weight,omitzero"`
	// Words is how many words show before the text is cut, with the whole text on hover.
	Words *int64 `json:"words,omitzero"`
	// Wrap is `false` when the text stays on one line, cut at the entry's edge, rather than wrapping
	// onto more.
	Wrap *bool `json:"wrap,omitzero"`
}

// IconEntry is an entry that shows its value as an icon, as an [IconColumn] does: a check or a cross
// for a yes or no value, or the icon that `icons` names for the value.
type IconEntry struct {
	EntryBase

	// Boolean is whether `true` shows `trueIcon` in `trueColor` and `false` shows `falseIcon` in
	// `falseColor`.
	Boolean *bool `json:"boolean,omitzero"`
	// Colors is the colors of the values, unless the entry is `boolean`.
	Colors []ValueColor `json:"colors,omitzero"`
	// FalseColor is the color of `false`. It defaults to danger.
	FalseColor Color `json:"falseColor,omitzero"`
	// FalseIcon is the icon of `false`. It defaults to a cross.
	FalseIcon Icon `json:"falseIcon,omitzero"`
	// IconOnly is whether an icon shows alone, with its value's label on hover and focus.
	IconOnly *bool `json:"iconOnly,omitzero"`
	// Icons is the icons of the values, unless the entry is `boolean`.
	Icons []ValueIcon `json:"icons,omitzero"`
	// Labels is the words of the values, which show beside their icons, or with `iconOnly`, on hover
	// and focus of them. They also name the icons to assistive technology.
	Labels []ValueLabel `json:"labels,omitzero"`
	// Size is the size of the icons. It defaults to large.
	Size IconSize `json:"size,omitzero"`
	// TrueColor is the color of `true`. It defaults to success.
	TrueColor Color `json:"trueColor,omitzero"`
	// TrueIcon is the icon of `true`. It defaults to a check.
	TrueIcon Icon `json:"trueIcon,omitzero"`
	// Wrap is whether the icons of a list wrap onto more lines, rather than staying on one.
	Wrap *bool `json:"wrap,omitzero"`
}

// ImageEntry is an entry that shows the image at its value's URL, or the images of a list of URLs,
// as an image column does. Each image has `alt` as its text alternative, or is `decorative` and has
// none.
type ImageEntry struct {
	EntryBase

	// Alt is the text alternative of each image.
	Alt *string `json:"alt,omitzero"`
	// Circular is whether the images are cropped to circles.
	Circular *bool `json:"circular,omitzero"`
	// Decorative is whether the images are decorative, with an empty `alt`, so assistive technology
	// skips them.
	Decorative *bool `json:"decorative,omitzero"`
	// DefaultURL is the URL of the image shown for a missing value.
	DefaultURL *string `json:"defaultUrl,omitzero"`
	// ImageWidth is the width of each image, in CSS pixels. It follows the image's own proportions by
	// default.
	ImageWidth *uint16 `json:"imageWidth,omitzero"`
	// Limit is how many images of a list show, followed by how many more there are.
	Limit *int64 `json:"limit,omitzero"`
	// Overlap is how far each stacked image overlaps the one before it, in CSS pixels.
	Overlap *uint8 `json:"overlap,omitzero"`
	// Ring is the width of the ring that sets stacked images apart, in CSS pixels.
	Ring *uint8 `json:"ring,omitzero"`
	// Size is the height of each image, in CSS pixels. It defaults to 128.
	Size *uint16 `json:"size,omitzero"`
	// Square is whether the images are cropped to squares.
	Square *bool `json:"square,omitzero"`
	// Stacked is whether the images of a list overlap.
	Stacked *bool `json:"stacked,omitzero"`
	// Wrap is whether the images of a list wrap onto more lines, rather than staying on one.
	Wrap *bool `json:"wrap,omitzero"`
}

// ColorEntry is an entry that shows its value, a CSS color such as `#2563eb`, as a swatch named by
// the color, as a color column does. A list shows a swatch per color.
type ColorEntry struct {
	EntryBase

	// Copyable is whether a button copies the color to the clipboard.
	Copyable *bool `json:"copyable,omitzero"`
	// Wrap is whether the swatches of a list wrap onto more lines, rather than staying on one.
	Wrap *bool `json:"wrap,omitzero"`
}

// CodeEntry is an entry that shows its value as code, highlighted in its `language`, in the panel's
// monospace font. A JSON value that isn't text shows indented.
type CodeEntry struct {
	EntryBase

	// Copyable is whether a button copies the code to the clipboard.
	Copyable *bool `json:"copyable,omitzero"`
	// Language is the language that the code is highlighted as, or none for plain text.
	Language Language `json:"language,omitzero"`
}

// KeyValueEntry is an entry that shows a JSON object of text as a table, one row per key.
type KeyValueEntry struct {
	EntryBase

	// KeyLabel is the heading of the keys' column. The renderer's default is the catalog's.
	KeyLabel *string `json:"keyLabel,omitzero"`
	// ValueLabel is the heading of the values' column. The renderer's default is the catalog's.
	ValueLabel *string `json:"valueLabel,omitzero"`
}

// RepeatableEntry is an entry that repeats its `children`, entries and layouts of them, once for
// each item: each record that a relation relates, or each item of a list column. The record
// carries, under its `name`, the [EntryStates] of the children for each item, in order. With
// `table`, the items are the rows of a table, whose cells are the children.
type RepeatableEntry struct {
	EntryBase

	// Children is the entries and layouts that each item shows.
	Children []Component `json:"children"`
	// Columns is the columns that each item lays its children out in.
	Columns Responsive[int] `json:"columns"`
	// Contained is `false` when the items show without the card around each of them.
	Contained *bool `json:"contained,omitzero"`
	// Grid is the columns that the items are laid out in. Without any, they stack.
	Grid *Responsive[int] `json:"grid,omitzero"`
	// Table is the columns of the table that the items are the rows of, one for each child in order.
	// Without any, each item is a card of its own.
	Table []RepeatableEntryColumn `json:"table,omitzero"`
}

// RepeatableEntryColumn is a column of a [RepeatableEntry]'s table, which heads the cells of one of
// its children.
type RepeatableEntryColumn struct {
	// Alignment is how the header and its cells align. It defaults to the start.
	Alignment Alignment `json:"alignment,omitzero"`
	// HiddenHeaderLabel is whether the header is only read out to screen readers.
	HiddenHeaderLabel *bool `json:"hiddenHeaderLabel,omitzero"`
	// Label is the column's header.
	Label string `json:"label"`
	// Width is the column's width, as a CSS length such as `12rem`.
	Width *string `json:"width,omitzero"`
	// WrapHeader is whether a long header wraps onto more lines.
	WrapHeader *bool `json:"wrapHeader,omitzero"`
}

// CustomEntry is an entry that a component of the host's asset module renders, as a custom field is
// a field.
type CustomEntry struct {
	EntryBase

	// Component is the name that the host's asset module registers the component under.
	Component string `json:"component"`
	// Custom is always "entry".
	Custom string `json:"custom"`
	// Props is the host's own props, as the component's `<name>.schema.json` describes them.
	Props jsontext.Value `json:"props"`
}
