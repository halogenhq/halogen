package schema

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
)

// AspectRatio is a shape, as its width over its height, such as 16:9.
type AspectRatio struct {
	// Height is the height's share.
	Height int64 `json:"height"`
	// Width is the width's share.
	Width int64 `json:"width"`
}

// CellState is what a column's functions, such as a text column's TooltipFunc or an editable
// column's DisabledFunc, give one record's cell. The list's row carries it under [CellStates], and it wins over the column's own props.
type CellState struct {
	Label *string `json:"label,omitzero"`
	// Color is the color of the cell's value.
	Color Color `json:"color,omitzero"`
	// Currency is the ISO 4217 code of the currency of the record's own amount, which wins over
	// the column's.
	Currency string `json:"currency,omitzero"`
	// Description is the text shown, smaller, below the value.
	Description *string `json:"description,omitzero"`
	// Disabled is whether an editable column's control is disabled in this record's cell, whose
	// write the server refuses.
	Disabled *bool `json:"disabled,omitzero"`
	// Icon is the icon of the cell's value.
	Icon Icon `json:"icon,omitzero"`
	// Peek is the URL that answers the [RecordPeek] of the cell's related record, which a card beside
	// the value shows. Absent where the user may not view the record.
	Peek *string `json:"peek,omitzero"`
	// Tooltip is the text shown on hover or focus of the cell.
	Tooltip *string `json:"tooltip,omitzero"`
	// URL is the URL that the cell's value links to, in place of the row's link.
	URL *string `json:"url,omitzero"`
}

// CellStates is the key of a list's row that holds its cells' states, by column.
const CellStates = "$cells"

// RecordColor is the key of a list's row that holds the [Color] that its table's RecordColorFunc
// gives the record, which tints the row and the card. No model column can be named so.
const RecordColor = "$color"

// LayoutColor is the key of a row of a list laid out as a calendar that holds the [Color] that the
// calendar gives the record. No model column can be named so.
const LayoutColor = "$layoutColor"

// Checkbox is a box that the user checks or unchecks, which writes `true` or `false`.
type Checkbox struct {
	FieldBase

	// Accepted is whether the box must be checked, as Laravel's `accepted` rule checks, such as for
	// terms.
	Accepted *bool `json:"accepted,omitzero"`
}

// CheckboxList is a choice of several options shown as checkboxes, or of several records of a
// related model. The wire carries the chosen options' values as a list.
type CheckboxList struct {
	FieldBase

	// BulkToggleable is whether the list offers to check or uncheck every option at once, and those
	// of each group.
	BulkToggleable *bool `json:"bulkToggleable,omitzero"`
	// Cards is whether each option is drawn as a card, with its icon beside its label and its
	// description under it.
	Cards *bool `json:"cards,omitzero"`
	// Columns is how many columns the checkboxes are laid out in at each size of their container.
	Columns *Responsive[int] `json:"columns,omitzero"`
	// Descriptions is the text shown under an option's label, keyed by the option's value.
	Descriptions map[string]string `json:"descriptions,omitzero"`
	// DisabledOptions is the values of the options that show but can't be checked, which the server
	// refuses too.
	DisabledOptions []string `json:"disabledOptions,omitzero"`
	// GridDirection is the order the options fill the columns in. It defaults to across, row by row.
	GridDirection GridDirection `json:"gridDirection,omitzero"`
	// Icons is the icon on an option's card, keyed by the option's value.
	Icons map[string]Icon `json:"icons,omitzero"`
	// MaxItems is the most options that may be checked.
	MaxItems *int `json:"maxItems,omitzero"`
	// MinItems is the fewest options to check. An empty list falls short of it
	// too.
	MinItems *int `json:"minItems,omitzero"`
	// OptionGroups is the options shown under a heading, after Options, in the order they are shown.
	OptionGroups []OptionGroup `json:"optionGroups,omitzero"`
	// Options is the options, in the order they are shown, before those of the groups. A
	// relationship's, and those of RecordOptions and OptionsFrom, are loaded from the field-options
	// endpoint instead.
	Options []SelectOption `json:"options,omitzero"`
	// OptionsFrom is the fields whose values the options depend on, which the renderer loads them for
	// from the field-options endpoint.
	OptionsFrom *OptionsFrom `json:"optionsFrom,omitzero"`
	// RecordOptions is whether the options are those of a related value, which the server decides for
	// each record and request: the field-options endpoint answers them as [CheckboxListOptions], for
	// the record that `?record=` names, or for a new one without it.
	RecordOptions *bool `json:"recordOptions,omitzero"`
	// Relationship is the relationship whose related records are the options, when the field edits
	// one.
	Relationship *Relationship `json:"relationship,omitzero"`
	// Searchable is whether a search box above the options shows only those whose label, description
	// or heading holds each word that is typed.
	Searchable *bool `json:"searchable,omitzero"`
}

// CheckboxListOptions is the options of a [CheckboxList] with RecordOptions, which the
// field-options endpoint answers for one record and request, in the order they are shown. A value
// that the record holds and that no option shows stays checked.
type CheckboxListOptions struct {
	// DisabledOptions is the values of the options that show but can't be checked, which the server
	// refuses unless the record holds them.
	DisabledOptions []string `json:"disabledOptions,omitzero"`
	// OptionGroups is the options shown under a heading, after Options.
	OptionGroups []OptionGroup `json:"optionGroups,omitzero"`
	// Options is the options without a heading.
	Options []SelectOption `json:"options,omitzero"`
}

// CodeEditor is an editor of code, which highlights its Language and keeps the text as written. The
// wire carries the text, which the server parses into the column's JSON on a JSON column.
type CodeEditor struct {
	FieldBase

	// Language is the language that the editor highlights, or none for plain text.
	Language Language `json:"language,omitzero"`
	// Nullable is whether the column takes `null`, which the renderer sends for an empty editor.
	Nullable *bool `json:"nullable,omitzero"`
}

// ColorColumn is a column that shows its value, a CSS color such as `#2563eb`, as a swatch named by
// the color. A list shows a swatch per color.
type ColorColumn struct {
	ColumnBase

	// Copyable is whether a button copies the color to the clipboard.
	Copyable *bool `json:"copyable,omitzero"`
	// Wrap is whether the swatches of a list wrap onto more lines, rather than staying on one.
	Wrap *bool `json:"wrap,omitzero"`
}

// ColorFormat is how a [ColorPicker] writes its color: as CSS text in one of these notations.
type ColorFormat string

// The values of ColorFormat.
const (
	// `#f59e0b`, or with transparency, `#f59e0b80`.
	ColorFormatHex ColorFormat = "hex"
	// `rgb(245 158 11)`, or with transparency, `rgb(245 158 11 / 0.5)`.
	ColorFormatRGB ColorFormat = "rgb"
	// `hsl(37.69 92.13% 50.2%)`.
	ColorFormatHSL ColorFormat = "hsl"
	// `oklch(0.7686 0.1647 70.08)`.
	ColorFormatOKLCH ColorFormat = "oklch"
)

// ColorPicker is a color input. The wire carries the color as CSS text in the picker's Format: hex by
// default, such as `#f59e0b`.
type ColorPicker struct {
	FieldBase

	// Alpha is whether the color may be transparent, which a slider then sets.
	Alpha *bool `json:"alpha,omitzero"`
	// Format is how the color is written. It defaults to hex.
	Format ColorFormat `json:"format,omitzero"`
	// Nullable is whether the column takes `null`, which an empty input then sends, and which a button
	// clears the color to.
	Nullable *bool `json:"nullable,omitzero"`
	// Swatches is colors that the picker offers to choose at once, as CSS colors.
	Swatches []string `json:"swatches,omitzero"`
}

// IconPicker is an input that picks one of the panel's icons by its drawing. The wire carries the
// icon's name, as [Icon] spells it, and the field-options endpoint finds the icons.
type IconPicker struct {
	FieldBase

	// Nullable is whether the column takes `null`, which a button clears the icon to.
	Nullable *bool `json:"nullable,omitzero"`
}

// IconOptions is the icons that an [IconPicker] finds for a search, which the field-options endpoint
// answers a page at a time.
type IconOptions struct {
	// Icons is the icons, the closest matches first.
	Icons []Icon `json:"icons"`
	// IconNodes is the drawings of the icons.
	IconNodes IconNodes `json:"iconNodes"`
	// Total is how many icons the search finds over every page.
	Total int `json:"total"`
}

// PhoneFormat is how a phone number is written. The value itself stays in E.164, as in
// `+842438260199`.
type PhoneFormat string

// The values of PhoneFormat.
const (
	// With the country's calling code, as in `+84 24 3826 0199`.
	PhoneFormatInternational PhoneFormat = "international"
	// As its own country dials it, as in `024 3826 0199`.
	PhoneFormatNational PhoneFormat = "national"
)

// PhoneInput is a phone number input. The wire carries the number in E.164, as in `+842438260199`,
// and the text as typed where it isn't a number, which the server refuses.
type PhoneInput struct {
	FieldBase

	// Autocomplete is what the browser may fill the input with. It defaults to `tel`.
	Autocomplete Autocomplete `json:"autocomplete,omitzero"`
	// Countries is the ISO 3166-1 alpha-2 codes of the countries whose numbers the input takes, in the
	// order that it offers them. Without it, the input takes any country's.
	Countries []string `json:"countries,omitzero"`
	// DefaultCountry is the ISO 3166-1 alpha-2 code of the country that a number without a calling code
	// belongs to.
	DefaultCountry *string `json:"defaultCountry,omitzero"`
	// Format is how the input shows a number. It defaults to PhoneFormatInternational.
	Format PhoneFormat `json:"format,omitzero"`
	// Nullable is whether the column takes `null`, which an empty input then sends.
	Nullable *bool `json:"nullable,omitzero"`
}

// DateRangePicker is a range of dates, or of dates and times, that one calendar picks from its start
// to its end: one control over two fields, the two [DateTimePicker]s of its Children, each of which
// writes its own column as a picker does. Its fields carry its conditions too, so that a range it
// hides submits neither of them.
type DateRangePicker struct {
	// Children is the picker of the start, then the picker of the end.
	Children []Component `json:"children"`
	// ColumnOrder is where the range sits in its parent's grid's order: before the others below zero,
	// after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the range spans.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the range starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// HelperText is text shown under the inputs.
	HelperText *string `json:"helperText,omitzero"`
	// HiddenLabel is whether the label is only read out to screen readers.
	HiddenLabel *bool `json:"hiddenLabel,omitzero"`
	// HiddenOn is the pages that leave the range out.
	HiddenOn []Operation `json:"hiddenOn,omitzero"`
	// HiddenWhen hides the range while the condition holds.
	HiddenWhen *Expr `json:"hiddenWhen,omitzero"`
	// Label is the label of the range, which names its group of inputs.
	Label string `json:"label"`
	// VisibleWhen shows the range only while the condition holds.
	VisibleWhen *Expr `json:"visibleWhen,omitzero"`
}

// DateTimePicker is an input of a date and a time, or a date alone, which the browser shows in the
// viewer's time zone.
type DateTimePicker struct {
	FieldBase

	// DisabledDates is the dates that can't be picked, as `YYYY-MM-DD`.
	DisabledDates []string `json:"disabledDates,omitzero"`
	// FirstDayOfWeek is the day the calendar's weeks start on, from 0 for Sunday to 6 for Saturday,
	// or the locale's.
	FirstDayOfWeek *int `json:"firstDayOfWeek,omitzero"`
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

// FileUpload is a drop zone that uploads files as they are chosen. Each upload answers an opaque
// token, which the field submits in the file's place; a file the record already holds is submitted
// as its stored path. The value is a path or a token, or `null`, or with Multiple, a list of them.
type FileUpload struct {
	FieldBase

	// AcceptedFileTypes is the MIME types or the extensions that the file picker offers, which the
	// server checks each upload's content against.
	AcceptedFileTypes []string `json:"acceptedFileTypes,omitzero"`
	// AppendFiles is whether new files join the end of a list rather than its start.
	AppendFiles *bool `json:"appendFiles,omitzero"`
	// AutomaticallyCropTo is the shape that the browser crops an image to, about its middle, before it
	// uploads.
	AutomaticallyCropTo *AspectRatio `json:"automaticallyCropTo,omitzero"`
	// AutomaticallyResizeToWidth is the width that the browser scales a wider image down to before it
	// uploads, in pixels.
	AutomaticallyResizeToWidth *int64 `json:"automaticallyResizeToWidth,omitzero"`
	// Avatar is whether the field is a round portrait: one image, shown in a circle, which a square
	// crop fills.
	Avatar *bool `json:"avatar,omitzero"`
	// CircleCropper is whether the image editor crops a circle.
	CircleCropper *bool `json:"circleCropper,omitzero"`
	// Downloadable is whether each stored file offers a link that downloads it.
	Downloadable *bool `json:"downloadable,omitzero"`
	// FileNamesField is the field of the form whose value holds the names that the files had on the
	// user's computer.
	FileNamesField *string `json:"fileNamesField,omitzero"`
	// Image is whether the files are images, which the field previews.
	Image *bool `json:"image,omitzero"`
	// ImageAspectRatio is the shape that an image must have.
	ImageAspectRatio *AspectRatio `json:"imageAspectRatio,omitzero"`
	// ImageDimensions is the bounds of an image's width and height, in pixels.
	ImageDimensions *ImageDimensions `json:"imageDimensions,omitzero"`
	// ImageEditor is whether the user crops, turns and flips an image before it uploads.
	ImageEditor *bool `json:"imageEditor,omitzero"`
	// ImageEditorAspectRatios is the shapes that the image editor offers, the first chosen at first.
	ImageEditorAspectRatios []AspectRatio `json:"imageEditorAspectRatios,omitzero"`
	// MaxFiles is the most files that a list holds.
	MaxFiles *int64 `json:"maxFiles,omitzero"`
	// MaxParallelUploads is how many files upload at once at most.
	MaxParallelUploads *int64 `json:"maxParallelUploads,omitzero"`
	// MaxSize is the largest file the field takes, in kilobytes.
	MaxSize *int64 `json:"maxSize,omitzero"`
	// MinFiles is the fewest files that a list holds.
	MinFiles *int64 `json:"minFiles,omitzero"`
	// MinSize is the smallest file the field takes, in kilobytes.
	MinSize *int64 `json:"minSize,omitzero"`
	// Multiple is whether the field holds a list of files.
	Multiple *bool `json:"multiple,omitzero"`
	// Openable is whether each stored file opens over the page, as `fileDetails` says, or downloads when
	// it has no viewer.
	Openable *bool `json:"openable,omitzero"`
	// PanelLayout is how the field lays out its files.
	PanelLayout PanelLayout `json:"panelLayout,omitzero"`
	// Reorderable is whether the user reorders the files of a list.
	Reorderable *bool `json:"reorderable,omitzero"`
	// WithoutReorderingButtons is whether the handle alone moves a file, without the buttons that move
	// it up and down.
	WithoutReorderingButtons *bool `json:"withoutReorderingButtons,omitzero"`
	// WithoutDeleting prevents removing a chosen file.
	WithoutDeleting *bool `json:"withoutDeleting,omitzero"`
	// WithoutPasting is whether a file pasted into the drop zone is left alone.
	WithoutPasting *bool `json:"withoutPasting,omitzero"`
	// WithoutPreviews is whether the files show by name alone, without an image's preview.
	WithoutPreviews *bool `json:"withoutPreviews,omitzero"`
}

// GridDirection is the order in which a choice's options fill its columns.
type GridDirection string

// The values of GridDirection.
const (
	// Across, row by row, as text reads.
	GridDirectionRow GridDirection = "row"
	// Down, column by column.
	GridDirectionColumn GridDirection = "column"
)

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
	// FalseColor is the color of `false`. It defaults to gray.
	FalseColor Color `json:"falseColor,omitzero"`
	// FalseIcon is the icon of `false`. It defaults to a cross.
	FalseIcon Icon `json:"falseIcon,omitzero"`
	// IconOnly is whether an icon shows alone, with its value's label on hover and focus.
	IconOnly *bool `json:"iconOnly,omitzero"`
	// Icons is the icons of the cells by their value, unless the column is `boolean`.
	Icons []ValueIcon `json:"icons,omitzero"`
	// Labels is the words of the values, which show beside their icons, or with `iconOnly`, on hover
	// and focus of them. They also name the icons to assistive technology.
	Labels []ValueLabel `json:"labels,omitzero"`
	// OpenURLInNewTab is whether the URL that a row carries for the cell opens in a new tab.
	OpenURLInNewTab *bool `json:"openUrlInNewTab,omitzero"`
	// Size is the size of each icon. It defaults to large.
	Size IconSize `json:"size,omitzero"`
	// Summarizers is the summaries of the column that the table's footer and its group rows show, in
	// order: a `count`, which may count each icon apart.
	Summarizers []Summarizer `json:"summarizers,omitzero"`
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

// ImageColumn is a column that shows the image at its value's URL, or a stack of the images of a
// list of URLs. Each image has Alt as its text alternative, or is Decorative and has none. The value
// may be a list of [NamedImage], whose own names describe them.
type ImageColumn struct {
	ColumnBase

	// Alt is the text alternative of each image.
	Alt *string `json:"alt,omitzero"`
	// Circular is whether the images are cropped to circles.
	Circular *bool `json:"circular,omitzero"`
	// Decorative is whether the images are decorative, with an empty `alt`.
	Decorative *bool `json:"decorative,omitzero"`
	// DefaultURL is the URL of the image shown for a missing value.
	DefaultURL *string `json:"defaultUrl,omitzero"`
	// ImageWidth is the width of each image, in CSS pixels.
	ImageWidth *int64 `json:"imageWidth,omitzero"`
	// Lazy is whether the images are ones that the server loads apart from the record, which the cell
	// shows a placeholder for until the page's `lazyStates` holds them.
	Lazy *bool `json:"lazy,omitzero"`
	// Limit is how many images of a list show, followed by how many more there are.
	Limit *int64 `json:"limit,omitzero"`
	// Openable is whether an image opens over the page. The images whose bytes the server found to be
	// one are then FileDetails in place of their URLs.
	Openable *bool `json:"openable,omitzero"`
	// OpenURLInNewTab is whether the URL that a row carries for the cell opens in a new tab.
	OpenURLInNewTab *bool `json:"openUrlInNewTab,omitzero"`
	// Overlap is how far each stacked image overlaps the one before it, in CSS pixels.
	Overlap *int64 `json:"overlap,omitzero"`
	// Ring is the width of the ring around each stacked image, in CSS pixels.
	Ring *int64 `json:"ring,omitzero"`
	// Size is the height of each image, in CSS pixels. It defaults to 40.
	Size *int64 `json:"size,omitzero"`
	// Square is whether the images are cropped to squares.
	Square *bool `json:"square,omitzero"`
	// Stacked is whether the images of a list overlap.
	Stacked *bool `json:"stacked,omitzero"`
	// Wrap is whether the images of a list wrap onto more lines, rather than staying on one.
	Wrap *bool `json:"wrap,omitzero"`
}

// ImageDimensions is the bounds of an image's width and height, in pixels, each optional.
type ImageDimensions struct {
	// MaxHeight is how tall the image is at most.
	MaxHeight *int64 `json:"maxHeight,omitzero"`
	// MaxWidth is how wide the image is at most.
	MaxWidth *int64 `json:"maxWidth,omitzero"`
	// MinHeight is how tall the image is at least.
	MinHeight *int64 `json:"minHeight,omitzero"`
	// MinWidth is how wide the image is at least.
	MinWidth *int64 `json:"minWidth,omitzero"`
}

// KeyValue is an editor of pairs of text, one row per key. The wire carries them as a JSON object of
// strings, or as a list of [key, value] pairs in their order where the field is Reorderable.
type KeyValue struct {
	FieldBase

	// WithoutAdding prevents adding to the list.
	WithoutAdding *bool `json:"withoutAdding,omitzero"`
	// WithoutDeleting prevents deleting from the list.
	WithoutDeleting *bool `json:"withoutDeleting,omitzero"`
	// WithoutEditingKeys locks the keys of existing rows.
	WithoutEditingKeys *bool `json:"withoutEditingKeys,omitzero"`
	// WithoutEditingValues locks row values.
	WithoutEditingValues *bool `json:"withoutEditingValues,omitzero"`
	// Reorderable is whether the pairs keep the order that the user gives them, by dragging a row's
	// handle or with the keyboard, as a column that holds a list of pairs does. The value is then a
	// list of [key, value] pairs rather than an object.
	Reorderable *bool `json:"reorderable,omitzero"`
	// WithoutReorderingButtons is whether the handle alone moves a row, without the buttons that move
	// it up and down.
	WithoutReorderingButtons *bool `json:"withoutReorderingButtons,omitzero"`
	// KeyLabel is the heading of the keys' column. The renderer's default is the catalog's.
	KeyLabel *string `json:"keyLabel,omitzero"`
	// KeyPlaceholder is text shown in an empty key input.
	KeyPlaceholder *string `json:"keyPlaceholder,omitzero"`
	// ValueLabel is the heading of the values' column. The renderer's default is the catalog's.
	ValueLabel *string `json:"valueLabel,omitzero"`
	// ValuePlaceholder is text shown in an empty value input.
	ValuePlaceholder *string `json:"valuePlaceholder,omitzero"`
}

// Language is a language that a [CodeEditor] highlights and checks.
type Language string

// The values of Language.
const (
	// JSON, which the server also requires the text to be.
	LanguageJSON Language = "json"
)

// OptionGroup is options of a [Select] or a [CheckboxList] shown under a heading.
type OptionGroup struct {
	// Label is the group's heading in the list of options.
	Label string `json:"label"`
	// Options is the options in the group, in order.
	Options []SelectOption `json:"options"`
}

// OptionsFrom is the fields whose values the options of a choice field depend on: one field, sent to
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

// OptionsSource is the codes of a standard that a [Select] offers. The renderer names each in the
// viewer's language and sorts them by name.
type OptionsSource struct {
	// Codes is the codes that the select offers. The value may be another that the server takes, such
	// as a time zone's former name, which the renderer names too.
	Codes []string `json:"codes"`
	// Kind is the standard that the codes come from.
	Kind CodeKind `json:"kind"`
	// Preferred is those of Codes that show first, in this order.
	Preferred []string `json:"preferred,omitzero"`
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

// PanelLayout is how a [FileUpload] lays out its files.
type PanelLayout string

// The values of PanelLayout.
const (
	// One file a row, with its name beside its thumbnail.
	PanelLayoutList PanelLayout = "list"
	// Large thumbnails side by side, for photos.
	PanelLayoutGrid PanelLayout = "grid"
)

// OneTimeCodeInput is a code of exactly Length digits.
type OneTimeCodeInput struct {
	FieldBase
	Length             uint8 `json:"length"`
	Nullable           *bool `json:"nullable,omitzero"`
	SubmitOnCompletion *bool `json:"submitOnCompletion,omitzero"`
}

// ProgressColumn is a column that shows a number as a bar that fills as the value nears its maximum,
// beside both as text, as "6 of 80". A value above the maximum fills the bar and one below zero leaves
// it empty, and the text keeps the value as it is.
type ProgressColumn struct {
	ColumnBase

	// Color is the color of the bar, or with `thresholds`, of the bar below the lowest. Without either,
	// the bar is `primary`, and `success` once it is full.
	Color Color `json:"color,omitzero"`
	// MaxValue is the value that fills the bar, when every record has the same. A maximum of the
	// record's own arrives in its `$maxValues`, which wins. Without a maximum above zero, the column
	// shows its value and no bar.
	MaxValue *float64 `json:"maxValue,omitzero"`
	// Placeholder is the text shown for a blank value.
	Placeholder *string `json:"placeholder,omitzero"`
	// Summarizers is the summaries of the column that the table's footer and its group rows show, in
	// order.
	Summarizers []Summarizer `json:"summarizers,omitzero"`
	// Thresholds is the colors of the bar from a share of its maximum up, where the highest that the
	// value reaches wins.
	Thresholds []ProgressThreshold `json:"thresholds,omitzero"`
}

// ProgressThreshold is the color of a progress bar from a share of its maximum up.
type ProgressThreshold struct {
	// Color is the color of the bar.
	Color Color `json:"color"`
	// From is the share of the maximum, in percent, from which the bar takes the color.
	From int64 `json:"from"`
}

// SparklineColumn is a column that draws the record's values, an array of numbers in the order of time,
// such as a section's posts per week, as a line without axes. Its text alternative gives the lowest, the
// highest and the last value. `null` and an empty array show the placeholder.
type SparklineColumn struct {
	ColumnBase

	// Color is the color of the line, `primary` unless set.
	Color Color `json:"color,omitzero"`
	// Lazy is whether the values are ones that the server loads apart from the record, which the cell
	// shows a placeholder for until the page's `lazyStates` holds them.
	Lazy *bool `json:"lazy,omitzero"`
	// Placeholder is the text shown for a record without values.
	Placeholder *string `json:"placeholder,omitzero"`
}

// Radio is a choice of one option among radio buttons, all shown at once.
type Radio struct {
	FieldBase

	// Boolean is whether the options are `true` and `false`, which the renderer sends as booleans
	// rather than as the text of their values.
	Boolean *bool `json:"boolean,omitzero"`
	// Cards is whether each option is drawn as a card, with its icon beside its label and its
	// description under it.
	Cards *bool `json:"cards,omitzero"`
	// Columns is how many columns the options are laid out in at each size of their container.
	Columns *Responsive[int] `json:"columns,omitzero"`
	// Descriptions is the text shown under an option's label, keyed by the option's value.
	Descriptions map[string]string `json:"descriptions,omitzero"`
	// DisabledOptions is the values of the options that show but can't be chosen, which the server
	// refuses too.
	DisabledOptions []string `json:"disabledOptions,omitzero"`
	// GridDirection is the order the options fill the columns in. It defaults to across, row by row.
	GridDirection GridDirection `json:"gridDirection,omitzero"`
	// Icons is the icon on an option's card, keyed by the option's value.
	Icons map[string]Icon `json:"icons,omitzero"`
	// Inline is whether the options are laid out in a row rather than stacked.
	Inline *bool `json:"inline,omitzero"`
	// Nullable is whether the column takes `null`, which the renderer sends when no option is chosen.
	Nullable *bool `json:"nullable,omitzero"`
	// Options is the options, in the order they are shown. A Boolean radio without options offers
	// `true` and `false`.
	Options []SelectOption `json:"options,omitzero"`
	// OptionsFrom is the fields whose values the options depend on, which the renderer loads them for
	// from the field-options endpoint.
	OptionsFrom *OptionsFrom `json:"optionsFrom,omitzero"`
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
	// DistinctSiblingOptions disables choices taken by other items in the list.
	DistinctSiblingOptions *bool `json:"distinctSiblingOptions,omitzero"`
	// DisabledOptions is the values of the options that are shown but can't be chosen.
	DisabledOptions []string `json:"disabledOptions,omitzero"`
	// EditOptionForm is whether the user may edit the chosen related record in a modal, through the
	// related resource's form.
	EditOptionForm *bool `json:"editOptionForm,omitzero"`
	// EmptyMessage is the text shown when there is no option to choose, or a search finds none, in
	// place of the catalog's.
	EmptyMessage *string `json:"emptyMessage,omitzero"`
	// MaxItems is the most options that a multiple select takes.
	MaxItems *int `json:"maxItems,omitzero"`
	// MinItems is the fewest options that a multiple select takes.
	MinItems *int `json:"minItems,omitzero"`
	// Multiple is whether the user chooses several options, which the field writes as a list.
	Multiple *bool `json:"multiple,omitzero"`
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
	// OptionsSource is the codes that are the options, such as every country's.
	OptionsSource *OptionsSource `json:"optionsSource,omitzero"`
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
	// SearchResults is whether the server finds the options as the user types, from the
	// field-options endpoint's `?search=`. With OptionsFrom, each search carries the values of those
	// fields as `parent`, the select offers nothing while one of them has no value, and a change of
	// one clears the choice, as the type of a polymorphic relation does its record.
	SearchResults *bool `json:"searchResults,omitzero"`
	// Searchable is whether the user can filter the options by typing.
	Searchable *bool `json:"searchable,omitzero"`
	// Suffix is text shown after the select.
	Suffix *string `json:"suffix,omitzero"`
	// SuffixIcon is an icon shown after the select, before the suffix.
	SuffixIcon Icon `json:"suffixIcon,omitzero"`
	// TableSelect is whether the user may choose from the related resource's table in a modal, with its
	// search, sort, filters and tabs, which the field's table endpoint serves.
	TableSelect *bool `json:"tableSelect,omitzero"`
	// TypeModals are the modals that the record select of a polymorphic relation opens for each of its
	// types, by the morph name that the type field holds: the select offers the chosen type's alone,
	// and its option-form and table endpoints take the type as `parent`. A type that offers the user
	// none is left out.
	TypeModals map[string]OptionModals `json:"typeModals,omitzero"`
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

// Slider is a slider over a number, or with Range, over a pair of numbers from a low end to a high
// end, whose thumbs move from MinValue to MaxValue by Step. The wire carries the number, or the pair
// as a JSON array.
type Slider struct {
	FieldBase

	// MaxValue is the highest value.
	MaxValue float64 `json:"maxValue"`
	// MinValue is the lowest value.
	MinValue float64 `json:"minValue"`
	// Nullable is whether the column takes `null`, which a slider never sends, so that an empty value
	// shows the thumbs at the lowest value.
	Nullable *bool `json:"nullable,omitzero"`
	// Range is whether the value is a pair, a low end and a high end, each with a thumb of its own.
	Range *bool `json:"range,omitzero"`
	// Step is the amount each move adds or takes away: the value is MinValue plus a multiple of it.
	Step *float64 `json:"step,omitzero"`
}

// SplitKey is a key that adds the tag typed so far, written as the `KeyboardEvent.key` it matches.
type SplitKey string

// The values of SplitKey.
const (
	// The Tab key, which adds the tag rather than moving on while the input holds text.
	SplitKeyTab SplitKey = "Tab"
	// The space bar, for tags of one word.
	SplitKeySpace SplitKey = " "
	// A comma.
	SplitKeyComma SplitKey = ","
	// A semicolon.
	SplitKeySemicolon SplitKey = ";"
)

// TagsInput is an input that collects tags, each typed and added on its own. The wire carries them as
// a list of strings, which a text column stores joined by the Separator.
type TagsInput struct {
	FieldBase

	// Color is the color of the tags' chips. It defaults to the neutral one.
	Color Color `json:"color,omitzero"`
	// EmptyMessage is the text shown when no suggested tag matches, in place of the catalog's, while
	// the input takes no new tags.
	EmptyMessage *string `json:"emptyMessage,omitzero"`
	// MaxItems is the most tags that may be added.
	MaxItems *int `json:"maxItems,omitzero"`
	// MinItems is the fewest tags to add. An empty list falls short of it too.
	MinItems *int `json:"minItems,omitzero"`
	// Reorderable is whether the user may reorder the tags, by dragging their chips or with the
	// keyboard.
	Reorderable *bool `json:"reorderable,omitzero"`
	// WithoutReorderingButtons is whether the handle alone moves a chip, without the buttons that move
	// it back and forth.
	WithoutReorderingButtons *bool `json:"withoutReorderingButtons,omitzero"`
	// SearchDebounce is how long, in milliseconds, the user's typing pauses before a search goes to
	// the server.
	SearchDebounce *int64 `json:"searchDebounce,omitzero"`
	// SearchResults is whether the server finds more tags to suggest as the user types, from the
	// field-options endpoint's ?search=. An option's value is the tag.
	SearchResults *bool `json:"searchResults,omitzero"`
	// Separator is the text that joins the tags in a text column. Typing or pasting it also adds the
	// tags typed so far. A list column has none.
	Separator *string `json:"separator,omitzero"`
	// SplitKeys is the keys that add the tag typed so far, besides Enter.
	SplitKeys []SplitKey `json:"splitKeys,omitzero"`
	// Suggestions is tags that the input offers as the user types. The user may add others too,
	// unless WithoutNewTags.
	Suggestions []string `json:"suggestions,omitzero"`
	// TagPrefix is text shown before each tag in its chip, which the value doesn't hold.
	TagPrefix *string `json:"tagPrefix,omitzero"`
	// TagSuffix is text shown after each tag in its chip, which the value doesn't hold.
	TagSuffix *string `json:"tagSuffix,omitzero"`
	// WithoutNewTags is whether the user adds only the tags that the input suggests. Those that the
	// record holds stay.
	WithoutNewTags *bool `json:"withoutNewTags,omitzero"`
}

// Textarea is an input of several lines of text.
type Textarea struct {
	FieldBase

	// Autosize is whether the input grows with its text.
	Autosize *bool `json:"autosize,omitzero"`
	// Cols is how many characters wide the input is. Without it, the input fills its column.
	Cols *int `json:"cols,omitzero"`
	// WithoutGrammarly is whether the input asks Grammarly's extension to leave it alone, as for code
	// or a log.
	WithoutGrammarly *bool `json:"withoutGrammarly,omitzero"`
	// MaxLength is the most characters the value may have.
	MaxLength *int64 `json:"maxLength,omitzero"`
	// MinLength is the fewest characters the value may have.
	MinLength *int64 `json:"minLength,omitzero"`
	// Nullable is whether the column takes `null`, which the renderer sends for an empty input.
	Nullable *bool `json:"nullable,omitzero"`
	// Rows is how many lines of text the input shows. It defaults to the browser's.
	Rows *int `json:"rows,omitzero"`
}

// TimePicker is a time of day input. The wire carries the time as `HH:MM:SS`, or `HH:MM` without
// seconds, which no time zone shifts. An empty input sends `null`.
type TimePicker struct {
	FieldBase

	// MaxTime is the latest time the input accepts, as `HH:MM:SS`.
	MaxTime *string `json:"maxTime,omitzero"`
	// MinTime is the earliest time the input accepts, as `HH:MM:SS`.
	MinTime *string `json:"minTime,omitzero"`
	// MinutesStep is the step of the minutes: the time's minute is a multiple of it, and the input
	// lists only the times it allows.
	MinutesStep *int `json:"minutesStep,omitzero"`
	// Native is whether the input is the browser's own time input.
	Native *bool `json:"native,omitzero"`
	// WithoutSeconds is whether the input picks hours and minutes only, without seconds.
	WithoutSeconds *bool `json:"withoutSeconds,omitzero"`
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

// ToggleButtons is a choice among options shown as buttons, each with its own color and icon. On a
// list column it chooses several.
type ToggleButtons struct {
	FieldBase

	// Boolean is whether the options are `true` and `false`, which the renderer sends as booleans
	// rather than as the text of their values.
	Boolean *bool `json:"boolean,omitzero"`
	// Colors is the color of a chosen option's button, keyed by the option's value. It defaults to
	// `primary`.
	Colors map[string]Color `json:"colors,omitzero"`
	// Columns is how many columns the buttons are laid out in at each size of their container.
	// Without any, they sit in a row that wraps.
	Columns *Responsive[int] `json:"columns,omitzero"`
	// DisabledOptions is the values of the options whose buttons show but can't be pressed, which the
	// server refuses too.
	DisabledOptions []string `json:"disabledOptions,omitzero"`
	// FullWidth is whether the buttons stretch to fill the field's width.
	FullWidth *bool `json:"fullWidth,omitzero"`
	// GridDirection is the order the buttons fill the columns in. It defaults to across, row by row.
	GridDirection GridDirection `json:"gridDirection,omitzero"`
	// Grouped is whether the buttons are joined into one control rather than spaced apart.
	Grouped *bool `json:"grouped,omitzero"`
	// HiddenButtonLabels is whether the buttons show their icons alone, each named by its label and
	// explained by its tooltip.
	HiddenButtonLabels *bool `json:"hiddenButtonLabels,omitzero"`
	// Icons is the icon on an option's button, keyed by the option's value.
	Icons map[string]Icon `json:"icons,omitzero"`
	// Multiple is whether the user chooses several options, which the renderer sends as a list of
	// their values.
	Multiple *bool `json:"multiple,omitzero"`
	// Nullable is whether the column takes `null`, which the renderer sends when no option is chosen.
	Nullable *bool `json:"nullable,omitzero"`
	// Options is the options, in the order they are shown. A Boolean field without options offers
	// `true` and `false`.
	Options []SelectOption `json:"options,omitzero"`
	// OptionsFrom is the fields whose values the options depend on, which the renderer loads them for
	// from the field-options endpoint.
	OptionsFrom *OptionsFrom `json:"optionsFrom,omitzero"`
	// Size is the buttons' size. It defaults to a form control's, `md`.
	Size ActionSize `json:"size,omitzero"`
	// Tooltips is the tooltip of an option's button, keyed by the option's value.
	Tooltips map[string]string `json:"tooltips,omitzero"`
}

// TreeSelect is a choice of a record of a related model whose records nest, such as a category under
// its parent, shown as a tree. The field-options endpoint serves every option with the parent it sits
// under.
type TreeSelect struct {
	FieldBase

	// Expanded is whether every branch starts expanded, rather than only those above the chosen
	// record.
	Expanded *bool `json:"expanded,omitzero"`
	// Nullable is whether the column takes `null`, which the renderer sends when the choice is
	// cleared.
	Nullable *bool `json:"nullable,omitzero"`
	// Relationship is the relationship whose related records are the tree's items.
	Relationship Relationship `json:"relationship"`
}

// ValueIcon is the icon of the cells whose value is `value`, the column's value as the record
// carries it.
type ValueIcon struct {
	// Icon is the icon shown for the value.
	Icon Icon `json:"icon"`
	// Value is the value, as the record carries it.
	Value jsontext.Value `json:"value"`
}

// OptionModals are the modals that a [Select] opens for one type of a
// polymorphic relation, as its own CreateOptionForm, EditOptionForm and
// TableSelect do for its one related model.
type OptionModals struct {
	// CreateOptionForm is whether the user may create a record of the type in a modal, through its
	// resource's form, and choose it.
	CreateOptionForm *bool `json:"createOptionForm,omitzero"`
	// EditOptionForm is whether the user may edit the chosen record of the type in a modal, through
	// its resource's form.
	EditOptionForm *bool `json:"editOptionForm,omitzero"`
	// TableSelect is whether the user may choose from the type's resource's table in a modal.
	TableSelect *bool `json:"tableSelect,omitzero"`
}
