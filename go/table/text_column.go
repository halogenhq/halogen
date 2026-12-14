package table

import (
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/markdown"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// TextColumn shows a column's value as text: as it is, as a date, a sum of
// money or a number in the page's locale, as a badge, or as a list.
type TextColumn struct {
	column[*TextColumn]

	description any
	wrap        bool
	lineClamp   int
	badge       bool
	colors      []schema.ValueColor
	labels      []schema.ValueLabel
	format      schema.DateFormat
	timezone    string
	placeholder string
	numeric     *schema.NumberFormat
	prefix      string
	suffix      string
	list        bool
	limitList   int
	limit       int
	copyable    bool
	color       schema.Color
	icon        schema.Icon
	tooltip     string
	defaultText any

	cells                 cells
	action                reflect.Type
	withoutClick          bool
	rendering             rendering
	words                 int
	size                  schema.TextSize
	weight                schema.FontWeight
	fontFamily            schema.FontFamily
	dateStyle             schema.DateStyle
	timeStyle             schema.DateStyle
	dateTooltip           schema.DateFormat
	bulleted              bool
	expandableLimitedList bool
	separator             string
	summaries             []summary
	lazy                  bool
	newTab                bool
}

// rendering is what a text column makes of its text before the page
// receives it.
type rendering int

const (
	renderNone rendering = iota
	renderMarkdown
	renderHTML
)

// NewTextColumn returns a column that shows the column of field, a pointer
// to a field of the probe that the resource's table function receives:
//
//	table.NewTextColumn(&p.Name)
//
// Its label derives from the column's name, "Name" for name.
func NewTextColumn[V any](field *V) *TextColumn {
	c := &TextColumn{}
	c.column = newColumn(c, field)

	return c
}

// NewRelationshipTextColumn returns a column that shows column, a column of
// the record that relation, a pointer to the probe's field of a
// relationship, relates to each record, or nothing when it relates none:
//
//	table.NewRelationshipTextColumn(&p.Author, "name")
//
// The column is named after the relationship and the column, author__name.
// The list sorts and searches it through a belongs_to relationship, with
// the records that relate none last in both directions, unless it pages by
// cursor.
func NewRelationshipTextColumn[R any](relation **R, column string) *TextColumn {
	c := &TextColumn{}
	c.column = newColumn(c, relation)
	c.kind, c.relatedColumn = kindRelated, column

	return c
}

// NewCountTextColumn returns a column that shows how many records relation,
// a pointer to the probe's field of a relationship, relates to each record:
//
//	table.NewCountTextColumn(&p.Comments)
//
// The column is named after the relationship and _count, comments_count,
// which the model holds in its field tagged model:"count" and named for the
// relationship and Count, as Laravel for Go loads a count:
//
//	CommentsCount *int64 `json:"comments_count,omitzero" model:"count"`
//
// A list sorts by the count, with no related records as 0, unless it pages
// by cursor.
func NewCountTextColumn[R any](relation *R) *TextColumn {
	c := &TextColumn{}
	c.column = newColumn(c, relation)
	c.kind = kindCount

	return c
}

// NewExistsTextColumn returns a column that shows whether relation, a
// pointer to the probe's field of a relationship, relates any record to
// each record, as Yes or No in the viewer's language. The column is named
// after the relationship and _exists, comments_exists, which the model holds
// in its field tagged model:"exists=comments":
//
//	CommentsExists *bool `json:"comments_exists,omitzero" model:"exists=comments"`
//
// [NewExistsIconColumn] shows it as a check or a cross.
func NewExistsTextColumn[R any](relation *R) *TextColumn {
	c := &TextColumn{}
	c.column = newColumn(c, relation)
	c.kind = kindExists

	return c
}

// NewSumTextColumn returns a column that shows the sum of column over the
// records that relation, a pointer to the probe's field of a relationship,
// relates to each record, which is 0 when there are none. The column is
// named after the relationship, _sum_ and the column, comments_sum_votes,
// which the model holds in its field tagged model:"sum=comments.votes":
//
//	CommentsSumVotes *int64 `json:"comments_sum_votes,omitzero" model:"sum=comments.votes"`
func NewSumTextColumn[R any](relation *R, column string) *TextColumn {
	c := &TextColumn{}
	c.column = newColumn(c, relation)
	c.kind, c.relatedColumn = kindSum, column

	return c
}

// NewAvgTextColumn returns a column that shows the average of column over
// the records that relation, a pointer to the probe's field of a
// relationship, relates to each record, or nothing when none has a value.
// The column is named after the relationship, _avg_ and the column,
// comments_avg_rating, which the model holds in its field tagged
// model:"avg=comments.rating":
//
//	CommentsAvgRating *float64 `json:"comments_avg_rating,omitzero" model:"avg=comments.rating"`
func NewAvgTextColumn[R any](relation *R, column string) *TextColumn {
	c := &TextColumn{}
	c.column = newColumn(c, relation)
	c.kind, c.relatedColumn = kindAvg, column

	return c
}

// NewComputedTextColumn returns a column named name that shows what state
// computes from each record, which the list sorts by the columns that
// SortableBy names and searches through those that SearchableBy names:
//
//	table.NewComputedTextColumn("words", func(p *models.Post) any { return wordCount(p.Content) })
//
// A value that doesn't encode as JSON shows nothing.
func NewComputedTextColumn[M any](name string, state func(record *M) any) *TextColumn {
	c := &TextColumn{}
	c.column = newColumn[*TextColumn](c, nil)
	c.kind, c.name, c.model = kindComputed, name, reflect.TypeFor[M]()
	c.state = func(record any) any { return state(record.(*M)) }

	return c
}

// SortableBy lets a computed column's header sort the table by it, which
// orders the records by the model's columns of fields, pointers to fields
// of the probe, in turn.
func (c *TextColumn) SortableBy(fields ...any) *TextColumn {
	c.sortableBy(fields)

	return c
}

// SearchableBy makes the table's search look in a computed column through
// the model's columns of fields, pointers to fields of the probe, that it
// is computed from, such as a name from the first and the last name.
func (c *TextColumn) SearchableBy(fields ...any) *TextColumn {
	c.searchableBy(fields)

	return c
}

// Description shows the value of the column of field, another field of the
// probe, under the cell's text, such as a post's excerpt under its title.
func (c *TextColumn) Description(field any) *TextColumn {
	c.description = field

	return c
}

// Wrap wraps the cell's text onto more lines rather than cutting it.
func (c *TextColumn) Wrap() *TextColumn {
	c.wrap = true

	return c
}

// LineClamp wraps long text, and cuts it after lines lines.
func (c *TextColumn) LineClamp(lines int) *TextColumn {
	if lines < 1 || lines > 255 {
		c.problems = append(c.problems, fmt.Errorf("LineClamp needs 1 to 255 lines, got %d", lines))
	}
	c.wrap, c.lineClamp = true, lines

	return c
}

// Badge shows the value as a badge, in the color that Colors gives it.
func (c *TextColumn) Badge() *TextColumn {
	c.badge = true

	return c
}

// Colors colors the cells by their value, as table.ValueColor("published",
// schema.ColorSuccess) gives it. A later color of a value replaces the
// earlier one.
func (c *TextColumn) Colors(colors ...schema.ValueColor) *TextColumn {
	c.colors = bind.AddColors(c.colors, colors)

	return c
}

// Labels shows a label in place of each value that labels name, as
// table.ValueLabel("published", "Live") gives it. A later label of a value
// replaces the earlier one.
func (c *TextColumn) Labels(labels ...schema.ValueLabel) *TextColumn {
	c.labels = bind.AddLabels(c.labels, labels)

	return c
}

// DateTime shows an instant's date and time in the page's locale and the
// panel's time zone.
func (c *TextColumn) DateTime() *TextColumn {
	c.format = schema.DateFormatDateTime

	return c
}

// Date shows a date, or an instant's date, in the page's locale.
func (c *TextColumn) Date() *TextColumn {
	c.format = schema.DateFormatDate

	return c
}

// Time shows an instant's time without its date, as in "2:30 PM", in the
// page's locale and the panel's time zone.
func (c *TextColumn) Time() *TextColumn {
	c.format = schema.DateFormatTime

	return c
}

// Timezone shows an instant in the IANA time zone zone, such as
// America/New_York, rather than in the request's, which the panel's
// Timezone or TimezoneFunc chose. The panel fails to boot when zone isn't a
// zone of the IANA database, or the column holds a date, which no time zone
// shifts.
func (c *TextColumn) Timezone(zone string) *TextColumn {
	c.timezone = zone

	return c
}

// Since shows how long ago an instant was, such as "3 days ago".
func (c *TextColumn) Since() *TextColumn {
	c.format = schema.DateFormatSince

	return c
}

// Placeholder sets the text of a cell without a value.
func (c *TextColumn) Placeholder(placeholder string) *TextColumn {
	c.placeholder = placeholder

	return c
}

// Money shows a number as a sum of currency, an ISO 4217 code such as
// "USD", in any case, in the page's locale, aligned to the cell's end.
func (c *TextColumn) Money(currency string) *TextColumn {
	code, err := i18n.CheckCurrency(currency)
	if err != nil {
		c.problems = append(c.problems, fmt.Errorf("the column's currency: %w", err))
	}
	c.number().Currency = new(code)

	return c
}

// Numeric shows a number with decimalPlaces decimals in the page's locale,
// aligned to the cell's end.
func (c *TextColumn) Numeric(decimalPlaces int) *TextColumn {
	c.number().DecimalPlaces = new(decimalPlaces)

	return c
}

// DivideBy divides the value by divisor before it shows, as 100 for an
// amount stored in cents.
func (c *TextColumn) DivideBy(divisor int64) *TextColumn {
	if divisor <= 0 {
		c.problems = append(c.problems, fmt.Errorf("a column can't divide by %d", divisor))
	}
	c.number().DivideBy = new(divisor)

	return c
}

// Locale writes the number in the BCP 47 locale locale, such as vi-VN,
// rather than in the panel's. The panel fails to boot when locale isn't a
// BCP 47 language tag.
func (c *TextColumn) Locale(locale string) *TextColumn {
	if err := i18n.CheckTag(locale); err != nil {
		c.problems = append(c.problems, fmt.Errorf("the column's locale: %w", err))
	}
	c.number().Locale = new(locale)

	return c
}

// Compact shows the number in its short form, as in "1.2K".
func (c *TextColumn) Compact() *TextColumn {
	c.number().Compact = new(true)

	return c
}

// number returns the column's number format, which a number setter sets a
// part of.
func (c *TextColumn) number() *schema.NumberFormat {
	if c.numeric == nil {
		c.numeric = &schema.NumberFormat{}
	}

	return c.numeric
}

// Prefix shows text before the value.
func (c *TextColumn) Prefix(prefix string) *TextColumn {
	c.prefix = prefix

	return c
}

// Suffix shows text after the value, such as a unit.
func (c *TextColumn) Suffix(suffix string) *TextColumn {
	c.suffix = suffix

	return c
}

// List shows a list column's items one under the other.
func (c *TextColumn) List() *TextColumn {
	c.list = true

	return c
}

// LimitList shows a list's first count items, and how many more it holds.
func (c *TextColumn) LimitList(count int) *TextColumn {
	c.limitList = count

	return c
}

// Limit cuts the text after characters characters, with an ellipsis.
func (c *TextColumn) Limit(characters int) *TextColumn {
	c.limit = characters

	return c
}

// Copyable adds a button that copies the value to the clipboard.
func (c *TextColumn) Copyable() *TextColumn {
	c.copyable = true

	return c
}

// Color sets the color of every cell's text.
func (c *TextColumn) Color(color schema.Color) *TextColumn {
	c.color = color

	return c
}

// Icon shows an icon before every cell's text.
func (c *TextColumn) Icon(icon schema.Icon) *TextColumn {
	c.icon = icon

	return c
}

// Tooltip sets the tooltip of every cell.
func (c *TextColumn) Tooltip(tooltip string) *TextColumn {
	c.tooltip = tooltip

	return c
}

// Action runs the record action A, one of the resource's RecordActions, on
// a click on the cell, in place of the row's link. The panel fails to boot
// when the resource's rows don't offer A:
//
//	table.NewTextColumn(&p.Title).Action[Publish]()
func (c *TextColumn) Action[A any]() *TextColumn {
	action := reflect.TypeFor[A]()
	for action.Kind() == reflect.Pointer {
		action = action.Elem()
	}
	c.action = action

	return c
}

// WithoutClick leaves the cell out of the row's link, so that a click on
// it, such as to select its text, opens nothing.
func (c *TextColumn) WithoutClick() *TextColumn {
	c.withoutClick = true

	return c
}

// TooltipFunc sets each record's tooltip to what tooltip returns for it, or
// none for "", in place of Tooltip's. The list runs it on the server, for
// each row.
func (c *TextColumn) TooltipFunc[M any](tooltip func(record *M) string) *TextColumn {
	c.cells.over(reflect.TypeFor[M](), "TooltipFunc")
	c.cells.tooltip = func(record any) string { return tooltip(record.(*M)) }

	return c
}

// ColorFunc colors each record's value with the color that color returns
// for it, or none for "", in place of Colors and Color, as for a meetup
// that is full:
//
//	table.NewTextColumn(&m.Seats).ColorFunc(func(m *models.Meetup) schema.Color { ... })
func (c *TextColumn) ColorFunc[M any](color func(record *M) schema.Color) *TextColumn {
	c.cells.over(reflect.TypeFor[M](), "ColorFunc")
	c.cells.color = func(record any) schema.Color { return color(record.(*M)) }

	return c
}

// IconFunc shows the icon that icon returns for each record before its
// value, or none for "", in place of Icon's.
func (c *TextColumn) IconFunc[M any](icon func(record *M) schema.Icon) *TextColumn {
	c.cells.over(reflect.TypeFor[M](), "IconFunc")
	c.cells.icon = func(record any) schema.Icon { return icon(record.(*M)) }

	return c
}

// DescriptionFunc shows the text that description returns for each record
// below its value, smaller and muted, or none for "", in place of
// Description's column.
func (c *TextColumn) DescriptionFunc[M any](description func(record *M) string) *TextColumn {
	c.cells.over(reflect.TypeFor[M](), "DescriptionFunc")
	c.cells.description = func(record any) string { return description(record.(*M)) }

	return c
}

// URLFunc links each record's value to the URL that url returns for it, in
// place of the row's link, or to none for "" or a URL that isn't safe to
// follow. The list runs it on the server, for each row. A URL into the
// panel opens as a visit of the panel, and any other in place of it, unless
// OpenURLInNewTab.
func (c *TextColumn) URLFunc[M any](url func(record *M) string) *TextColumn {
	c.cells.over(reflect.TypeFor[M](), "URLFunc")
	c.cells.url = func(record any) string { return url(record.(*M)) }

	return c
}

// OpenURLInNewTab opens the URL of URLFunc in a new tab.
func (c *TextColumn) OpenURLInNewTab() *TextColumn {
	c.newTab = true

	return c
}

// Markdown renders the text as Markdown: the server turns it into HTML and
// sanitizes it before any page receives it, so a <script> in it never runs.
func (c *TextColumn) Markdown() *TextColumn {
	c.rendering = renderMarkdown

	return c
}

// HTML renders the text as HTML, which the server sanitizes before any page
// receives it.
func (c *TextColumn) HTML() *TextColumn {
	c.rendering = renderHTML

	return c
}

// Words cuts the text after words words, with an ellipsis.
func (c *TextColumn) Words(words int) *TextColumn {
	c.words = words

	return c
}

// Size sets the size of the text, such as schema.TextSizeLG.
func (c *TextColumn) Size(size schema.TextSize) *TextColumn {
	c.size = size

	return c
}

// Weight sets the weight of the text, such as schema.FontWeightBold.
func (c *TextColumn) Weight(weight schema.FontWeight) *TextColumn {
	c.weight = weight

	return c
}

// FontFamily sets the family of the text's font, such as
// schema.FontFamilyMono for a code or a slug.
func (c *TextColumn) FontFamily(family schema.FontFamily) *TextColumn {
	c.fontFamily = family

	return c
}

// DateStyle sets how long a date that the column shows is written, such as
// schema.DateStyleLong for "November 2, 2026".
func (c *TextColumn) DateStyle(style schema.DateStyle) *TextColumn {
	c.dateStyle = style

	return c
}

// TimeStyle sets how long a time that the column shows is written, such as
// schema.DateStyleShort for "9:30 AM".
func (c *TextColumn) TimeStyle(style schema.DateStyle) *TextColumn {
	c.timeStyle = style

	return c
}

// DateTooltip shows the instant's date in a tooltip on the cell.
func (c *TextColumn) DateTooltip() *TextColumn {
	c.dateTooltip = schema.DateFormatDate

	return c
}

// DateTimeTooltip shows the instant's date and time in a tooltip on the
// cell, as beside Since's "3 days ago".
func (c *TextColumn) DateTimeTooltip() *TextColumn {
	c.dateTooltip = schema.DateFormatDateTime

	return c
}

// TimeTooltip shows the instant's time in a tooltip on the cell.
func (c *TextColumn) TimeTooltip() *TextColumn {
	c.dateTooltip = schema.DateFormatTime

	return c
}

// SinceTooltip shows how long ago the instant was in a tooltip on the cell.
func (c *TextColumn) SinceTooltip() *TextColumn {
	c.dateTooltip = schema.DateFormatSince

	return c
}

// Bulleted shows a list column's items as a bulleted list.
func (c *TextColumn) Bulleted() *TextColumn {
	c.bulleted = true

	return c
}

// ExpandableLimitedList lets the user show the items past LimitList's.
func (c *TextColumn) ExpandableLimitedList() *TextColumn {
	c.expandableLimitedList = true

	return c
}

// Separator shows the text as a list of the parts that separator divides
// it into, such as "," for "rust, ops".
func (c *TextColumn) Separator(separator string) *TextColumn {
	c.separator = separator

	return c
}

// Default sets the value a cell shows when the record has none.
func (c *TextColumn) Default(value any) *TextColumn {
	c.defaultText = value

	return c
}

func (c *TextColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolve(probe)
	if err != nil {
		return bound{}, err
	}
	field := shown.field
	var problems []error
	text := &schema.TextColumn{
		ColumnBase: base,
		Colors:     c.colors,
		Labels:     c.labels,
		Format:     c.format,
		Numeric:    c.numeric,
		Color:      c.color,
		Icon:       c.icon,
	}
	if c.description != nil {
		description, err := probe.Resolve(c.description)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s column's description: %w", field.Column, err))
		} else {
			text.Description = new(description.Column)
		}
	}
	if c.format != "" && c.kind != kindComputed && !isMoment(field.Type) {
		problems = append(problems, fmt.Errorf("the %s column, whose type is %s, shows a date, which only a time.Time or a date.Date column holds", field.Column, field.Type))
	}
	if c.timezone != "" {
		problems = append(problems, c.checkTimezone(field))
		text.Timezone = new(c.timezone)
	}
	if c.numeric != nil && text.Alignment == "" {
		text.Alignment = schema.AlignmentEnd
	}
	for _, color := range c.colors {
		problems = append(problems, checkValues(field.Column, color.Value))
	}
	for _, label := range c.labels {
		problems = append(problems, checkValues(field.Column, label.Value))
	}
	for value, set := range map[**bool]bool{
		&text.Wrap:     c.wrap,
		&text.Badge:    c.badge,
		&text.List:     c.list,
		&text.Copyable: c.copyable,
	} {
		if set {
			*value = new(true)
		}
	}
	for value, set := range map[**string]string{
		&text.Placeholder: c.placeholder,
		&text.Prefix:      c.prefix,
		&text.Suffix:      c.suffix,
		&text.Tooltip:     c.tooltip,
	} {
		if set != "" {
			*value = new(set)
		}
	}
	if c.lineClamp > 0 {
		text.LineClamp = new(c.lineClamp)
	}
	if c.limitList > 0 {
		text.LimitList = new(int64(c.limitList))
	}
	if c.limit > 0 {
		text.Limit = new(int64(c.limit))
	}
	if c.defaultText != nil {
		encoded, err := json.Marshal(c.defaultText)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s column's default: %w", field.Column, err))
		}
		text.Default = encoded
	}

	text.Size, text.Weight, text.FontFamily = c.size, c.weight, c.fontFamily
	text.DateStyle, text.TimeStyle, text.DateTooltip = c.dateStyle, c.timeStyle, c.dateTooltip
	computed := c.kind == kindComputed
	if (c.dateStyle != "" || c.timeStyle != "" || c.dateTooltip != "") && !computed && !isMoment(field.Type) {
		problems = append(problems, fmt.Errorf("the %s column's date styles and tooltips are a date's, which only a time.Time or a date.Date column holds", field.Column))
	}
	if (c.bulleted || c.expandableLimitedList) && !computed && !isList(field.Type) {
		problems = append(problems, fmt.Errorf("the %s column, whose type is %s, holds no list, which Bulleted and ExpandableLimitedList show", field.Column, field.Type))
	}
	if (c.rendering != renderNone || c.words > 0 || c.separator != "") && !computed && !isText(field.Type) {
		problems = append(problems, fmt.Errorf("the %s column, whose type is %s, holds no text, which Markdown, HTML, Words and Separator show", field.Column, field.Type))
	}
	for value, set := range map[**bool]bool{
		&text.WithoutClick:          c.withoutClick,
		&text.Bulleted:              c.bulleted,
		&text.ExpandableLimitedList: c.expandableLimitedList,
		&text.HTML:                  c.rendering != renderNone,
		&text.OpenURLInNewTab:       c.newTab,
	} {
		if set {
			*value = new(true)
		}
	}
	if c.words > 0 {
		text.Words = new(int64(c.words))
	}
	if c.separator != "" {
		text.Separator = new(c.separator)
	}
	if c.action != nil {
		// The resource puts the action's own name in place at boot.
		text.Action = new(names.Kebab(bind.TypeName(c.action)))
	}
	cell, err := c.cells.state(probe, field.Column)
	problems = append(problems, err, c.lazyColumn(text, shown))
	summarizers, summaries, err := c.bindSummaries(field)
	problems = append(problems, err)
	text.Summarizers = summarizers
	column := bound{base: &text.ColumnBase, text: true, badge: c.badge, label: c.labelKey, source: shown, builtin: schema.BuiltinColumn{TextColumn: text}, cell: cell, action: c.action, summaries: summaries}
	switch c.rendering {
	case renderMarkdown:
		column.render = markdown.HTML
	case renderHTML:
		column.render = markdown.Sanitize
	}

	return column, errors.Join(problems...)
}

// isText reports whether t, a column's type, holds text.
func isText(t reflect.Type) bool {
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return t.Kind() == reflect.String
}

// checkTimezone returns the problem of the column's time zone over field.
func (c *TextColumn) checkTimezone(field bind.Field) error {
	shown := field.Type
	if shown.Kind() == reflect.Pointer {
		shown = shown.Elem()
	}
	switch {
	case shown == reflect.TypeFor[date.Date]():
		return fmt.Errorf("the %s column holds a date, which no time zone shifts: drop Timezone", field.Column)
	case shown != reflect.TypeFor[time.Time]():
		return fmt.Errorf("the %s column, whose type is %s, shows a time in a time zone, which only a time.Time column holds", field.Column, field.Type)
	}
	if _, err := i18n.LoadZone(c.timezone); err != nil {
		return fmt.Errorf("the %s column's time zone: %w", field.Column, err)
	}

	return nil
}

// isMoment reports whether a column of type t holds an instant or a date.
func isMoment(t reflect.Type) bool {
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return t == reflect.TypeFor[time.Time]() || t == reflect.TypeFor[date.Date]()
}
