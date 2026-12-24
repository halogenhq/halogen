package schema

// TextFormat is how a text column or entry formats its value, which [TextColumn] and [TextEntry]
// share.
type TextFormat struct {
	// Avatar is whether the initials of the person that the value names show before it, in a tone that
	// the name picks.
	Avatar *bool `json:"avatar,omitzero"`
	// Badge is whether the value shows as a badge.
	Badge *bool `json:"badge,omitzero"`
	// Bulleted is whether a list shows one item per line, each after a bullet.
	Bulleted *bool `json:"bulleted,omitzero"`
	// Color is the color of the values that `colors` doesn't name. A badge without one is gray.
	Color Color `json:"color,omitzero"`
	// Colors is the colors by value. A match takes precedence over `color`.
	Colors []ValueColor `json:"colors,omitzero"`
	// Copyable is whether a button copies the value to the clipboard.
	Copyable *bool `json:"copyable,omitzero"`
	// DateStyle is how long the date of a `format` is written, medium without one, as in "Mar 4,
	// 2026".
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
	// HTML is whether to show the value as rich content. The server sanitizes the HTML or renders it
	// from Markdown.
	HTML *bool `json:"html,omitzero"`
	// Icon is an icon before the value.
	Icon Icon `json:"icon,omitzero"`
	// Labels is the text shown for each value, in place of the value.
	Labels []ValueLabel `json:"labels,omitzero"`
	// Limit is how many characters show before the text is cut, with the whole text on hover.
	Limit *int64 `json:"limit,omitzero"`
	// LimitList is how many items of a list show, followed by how many more there are.
	LimitList *int64 `json:"limitList,omitzero"`
	// LineClamp is how many lines wrapped text shows before it is cut.
	LineClamp *int `json:"lineClamp,omitzero"`
	// List is whether a list shows one item per line, rather than separated by commas.
	List *bool `json:"list,omitzero"`
	// NameOf shows the name of the code that the value holds, such as "Vietnam" for `VN`.
	NameOf CodeKind `json:"nameOf,omitzero"`
	// Numeric shows a number in the viewer's locale, or an amount of money in a currency.
	Numeric *NumberFormat `json:"numeric,omitzero"`
	// Phone shows a phone number that the value holds in E.164 in this format, with a link that calls it.
	Phone PhoneFormat `json:"phone,omitzero"`
	// Prefix is text before the value, such as a currency sign.
	Prefix *string `json:"prefix,omitzero"`
	// Separator is the text that splits a text value into the items of a list, as in `","`.
	Separator *string `json:"separator,omitzero"`
	// Size is the size of the text. It defaults to small, the table's own.
	Size TextSize `json:"size,omitzero"`
	// Suffix is text after the value, such as a unit.
	Suffix *string `json:"suffix,omitzero"`
	// TimeStyle is how long the time of a `format` is written, short without one, as in "2:30 PM".
	TimeStyle DateStyle `json:"timeStyle,omitzero"`
	// Timezone is the IANA time zone that a timestamp shows in, rather than the panel's.
	Timezone *string `json:"timezone,omitzero"`
	// Weight is the weight of the text. It defaults to normal.
	Weight FontWeight `json:"weight,omitzero"`
	// Words is how many words show before the text is cut, with the whole text on hover.
	Words *int64 `json:"words,omitzero"`
	// Wrap is whether long text wraps onto more lines.
	Wrap *bool `json:"wrap,omitzero"`
}
