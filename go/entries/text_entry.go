package entries

import (
	"context"
	"fmt"
	"time"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/markdown"
	"halogenhq.dev/halogen/schema"
)

// rendering is how a TextEntry's text turns into the HTML it shows.
type rendering int

const (
	renderingNone rendering = iota
	renderingMarkdown
	renderingHTML
)

// TextEntry shows a value as text under its label: a column of the record,
// a column of the records that a relationship relates to it, or what a
// function computes from it. It shows a timestamp as a date, a number in
// the viewer's locale and a list's items, as a table's TextColumn does.
type TextEntry struct {
	entry[*TextEntry]

	text      schema.TextEntry
	rendering rendering
	problems  []error
}

// NewTextEntry returns an entry of the column of field, a pointer to a field
// of the probe:
//
//	entries.NewTextEntry(&p.Title)
func NewTextEntry[V any](field *V) *TextEntry {
	e := &TextEntry{}
	e.of(e, e, field)

	return e
}

// NewRelationshipTextEntry returns an entry of column of the record that
// relation, a pointer to a relationship's field of the probe, relates to the
// record, or of each record it relates, as a list. Its name is the
// relationship's and the column's, joined by two underscores, and the View
// page loads the relationship with the record:
//
//	entries.NewRelationshipTextEntry(&p.Author, "name")
func NewRelationshipTextEntry[R any](relation *R, column string) *TextEntry {
	e := &TextEntry{}
	e.ofRelationship(e, e, relation, column)

	return e
}

// NewCountTextEntry returns an entry of how many records relation, a
// pointer to the probe's field of a relationship, relates to the record,
// which the View page counts with the record. It is named after the
// relationship and _count, meetups_count, which the model holds in its field
// tagged model:"count", as table.NewCountTextColumn's:
//
//	MeetupsCount *int64 `json:"meetups_count,omitzero" model:"count"`
//
// It counts the records of the related model's resource in the panel, of
// its scope outside its trash, and shows no value to a user whom that
// resource doesn't let list them. An infolist alone holds it.
func NewCountTextEntry[R any](relation *R) *TextEntry {
	e := &TextEntry{}
	e.ofAggregate(e, e, relation, "count", "")

	return e
}

// NewExistsTextEntry returns an entry of whether relation relates any
// record to the record, named after the relationship and _exists, held in
// the field tagged model:"exists=comments", as NewCountTextEntry counts
// them.
func NewExistsTextEntry[R any](relation *R) *TextEntry {
	e := &TextEntry{}
	e.ofAggregate(e, e, relation, "exists", "")

	return e
}

// NewSumTextEntry returns an entry of the sum of column over the records
// that relation relates to the record, 0 when there are none, named after
// the relationship, _sum_ and the column, held in the field tagged
// model:"sum=meetups.price", as NewCountTextEntry counts them.
func NewSumTextEntry[R any](relation *R, column string) *TextEntry {
	e := &TextEntry{}
	e.ofAggregate(e, e, relation, "sum", column)

	return e
}

// NewAvgTextEntry returns an entry of the average of column over the
// records that relation relates to the record, or the placeholder when none
// has a value, named after the relationship, _avg_ and the column, held in
// the field tagged model:"avg=meetups.price", as NewCountTextEntry counts
// them.
func NewAvgTextEntry[R any](relation *R, column string) *TextEntry {
	e := &TextEntry{}
	e.ofAggregate(e, e, relation, "avg", column)

	return e
}

// NewComputedTextEntry returns an entry named name, which also gives its
// default label, of what state computes from a record of M. Name it apart
// from the form's fields:
//
//	entries.NewComputedTextEntry("words", func(p *models.Post) any { return wordCount(p.Content) })
func NewComputedTextEntry[M any](name string, state func(record *M) any) *TextEntry {
	e := &TextEntry{}
	ofComputed(&e.entry, e, e, name, state)

	return e
}

// Limit cuts the text after characters, with the whole text on hover.
func (e *TextEntry) Limit(characters int) *TextEntry {
	e.text.Limit = new(int64(characters))

	return e
}

// Words cuts the text after words, with the whole text on hover.
func (e *TextEntry) Words(words int) *TextEntry {
	e.text.Words = new(int64(words))

	return e
}

// LineClamp cuts the text after lines.
func (e *TextEntry) LineClamp(lines int) *TextEntry {
	if lines < 1 || lines > 255 {
		e.problems = append(e.problems, fmt.Errorf("LineClamp needs 1 to 255 lines, got %d", lines))
	}
	e.text.LineClamp = new(lines)

	return e
}

// Copyable adds a button that copies the value to the clipboard.
func (e *TextEntry) Copyable() *TextEntry {
	e.text.Copyable = new(true)

	return e
}

// Badge shows the value as a badge.
func (e *TextEntry) Badge() *TextEntry {
	e.text.Badge = new(true)

	return e
}

// Color sets the color of the values that Colors doesn't name.
func (e *TextEntry) Color(color schema.Color) *TextEntry {
	e.text.Color = color

	return e
}

// Colors sets the colors of the values, which win over Color. A later color
// of a value replaces the earlier one.
func (e *TextEntry) Colors(colors ...schema.ValueColor) *TextEntry {
	e.text.Colors = bind.AddColors(e.text.Colors, colors)

	return e
}

// Labels sets the text shown for each value, in place of the value. A later
// label of a value replaces the earlier one.
func (e *TextEntry) Labels(labels ...schema.ValueLabel) *TextEntry {
	e.text.Labels = bind.AddLabels(e.text.Labels, labels)

	return e
}

// Date shows a timestamp or a date as a date, in the viewer's locale.
func (e *TextEntry) Date() *TextEntry {
	e.text.Format = schema.DateFormatDate

	return e
}

// DateTime shows a timestamp as a date and a time, in the viewer's locale
// and time zone.
func (e *TextEntry) DateTime() *TextEntry {
	e.text.Format = schema.DateFormatDateTime

	return e
}

// Time shows a timestamp or a time of day as a time.
func (e *TextEntry) Time() *TextEntry {
	e.text.Format = schema.DateFormatTime

	return e
}

// Since shows a timestamp as how long ago it was, as in "3 days ago".
func (e *TextEntry) Since() *TextEntry {
	e.text.Format = schema.DateFormatSince

	return e
}

// DateStyle sets how long the date of a date's format is written.
func (e *TextEntry) DateStyle(style schema.DateStyle) *TextEntry {
	e.text.DateStyle = style

	return e
}

// TimeStyle sets how long the time of a date's format is written.
func (e *TextEntry) TimeStyle(style schema.DateStyle) *TextEntry {
	e.text.TimeStyle = style

	return e
}

// DateTooltip shows the date on hover or focus of a timestamp.
func (e *TextEntry) DateTooltip() *TextEntry {
	e.text.DateTooltip = schema.DateFormatDate

	return e
}

// DateTimeTooltip shows the date and the time on hover or focus of a
// timestamp.
func (e *TextEntry) DateTimeTooltip() *TextEntry {
	e.text.DateTooltip = schema.DateFormatDateTime

	return e
}

// TimeTooltip shows the time on hover or focus of a timestamp.
func (e *TextEntry) TimeTooltip() *TextEntry {
	e.text.DateTooltip = schema.DateFormatTime

	return e
}

// SinceTooltip shows how long ago it was on hover or focus of a timestamp.
func (e *TextEntry) SinceTooltip() *TextEntry {
	e.text.DateTooltip = schema.DateFormatSince

	return e
}

// Timezone shows a timestamp in zone, an IANA time zone, rather than the
// panel's.
func (e *TextEntry) Timezone(zone string) *TextEntry {
	if _, err := time.LoadLocation(zone); err != nil || zone == "" {
		e.problems = append(e.problems, fmt.Errorf("%q isn't a time zone", zone))
	}
	e.text.Timezone = &zone

	return e
}

// Numeric shows a number in the viewer's locale, with decimalPlaces digits
// after its separator.
func (e *TextEntry) Numeric(decimalPlaces int) *TextEntry {
	if e.text.Numeric == nil {
		e.text.Numeric = &schema.NumberFormat{}
	}
	e.text.Numeric.DecimalPlaces = new(decimalPlaces)

	return e
}

// Money shows a number as an amount of currency, an ISO 4217 code such as
// "EUR", in any case.
func (e *TextEntry) Money(currency string) *TextEntry {
	code, err := i18n.CheckCurrency(currency)
	if err != nil {
		e.problems = append(e.problems, fmt.Errorf("the entry's currency: %w", err))
	}
	if e.text.Numeric == nil {
		e.text.Numeric = &schema.NumberFormat{}
	}
	e.text.Numeric.Currency = &code

	return e
}

// Locale writes the number in the BCP 47 locale locale, such as vi-VN,
// rather than in the page's, as for an amount that its readers know in one
// country's form. The panel fails to boot when locale isn't a BCP 47
// language tag.
func (e *TextEntry) Locale(locale string) *TextEntry {
	if err := i18n.CheckTag(locale); err != nil {
		e.problems = append(e.problems, fmt.Errorf("the entry's locale: %w", err))
	}
	if e.text.Numeric == nil {
		e.text.Numeric = &schema.NumberFormat{}
	}
	e.text.Numeric.Locale = &locale

	return e
}

// Prefix sets the text before the value, such as a currency sign.
func (e *TextEntry) Prefix(prefix string) *TextEntry {
	e.text.Prefix = &prefix

	return e
}

// Suffix sets the text after the value, such as a unit.
func (e *TextEntry) Suffix(suffix string) *TextEntry {
	e.text.Suffix = &suffix

	return e
}

// Icon shows icon before the value.
func (e *TextEntry) Icon(icon schema.Icon) *TextEntry {
	e.text.Icon = icon

	return e
}

// IconColor sets the icon's color.
func (e *TextEntry) IconColor(color schema.Color) *TextEntry {
	e.text.IconColor = color

	return e
}

// IconPosition puts the icon before or after the value.
func (e *TextEntry) IconPosition(position schema.IconPosition) *TextEntry {
	e.text.IconPosition = position

	return e
}

// List shows a list's items one per line, rather than separated by commas.
func (e *TextEntry) List() *TextEntry {
	e.text.List = new(true)

	return e
}

// Bulleted shows a list's items as bullet points, one per line.
func (e *TextEntry) Bulleted() *TextEntry {
	e.text.Bulleted = new(true)

	return e
}

// LimitList shows items of a list, followed by how many more there are.
func (e *TextEntry) LimitList(items int) *TextEntry {
	e.text.LimitList = new(int64(items))

	return e
}

// ExpandableLimitedList lets the user show the items that LimitList cuts,
// and hide them again.
func (e *TextEntry) ExpandableLimitedList() *TextEntry {
	e.text.ExpandableLimitedList = new(true)

	return e
}

// Separator splits a text value into the items of a list at separator.
func (e *TextEntry) Separator(separator string) *TextEntry {
	e.text.Separator = &separator

	return e
}

// Markdown renders the text, Markdown, to sanitized HTML on the server.
func (e *TextEntry) Markdown() *TextEntry {
	e.rendering, e.text.HTML = renderingMarkdown, new(true)

	return e
}

// HTML shows the text, HTML, as rich content, sanitized on the server.
func (e *TextEntry) HTML() *TextEntry {
	e.rendering, e.text.HTML = renderingHTML, new(true)

	return e
}

// Size sets the size of the text.
func (e *TextEntry) Size(size schema.TextSize) *TextEntry {
	e.text.Size = size

	return e
}

// Weight sets the weight of the text.
func (e *TextEntry) Weight(weight schema.FontWeight) *TextEntry {
	e.text.Weight = weight

	return e
}

// FontFamily sets the font of the text.
func (e *TextEntry) FontFamily(family schema.FontFamily) *TextEntry {
	e.text.FontFamily = family

	return e
}

// WithoutWrap keeps the text on one line, cut at the entry's edge.
func (e *TextEntry) WithoutWrap() *TextEntry {
	e.text.Wrap = new(false)

	return e
}

// BindEntry binds the entry over probe in place.
func (e *TextEntry) BindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	text := e.text
	text.EntryBase = b.base
	problems := append([]error{err}, e.problems...)
	if text.Format != "" && b.field != nil && !isMoment(b.field) {
		problems = append(problems, fmt.Errorf("the %s entry shows a value of type %s as a date, which only a time.Time or a date.Date column holds", b.entry.Name, b.field))
	}
	if e.rendering != renderingNone {
		state, rendering := b.entry.State, e.rendering
		b.entry.State = func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error) {
			value, err := state(ctx, record, attributes)
			if err != nil {
				return nil, err
			}
			source, ok := textOf(value)
			if !ok {
				return value, nil
			}
			if rendering == renderingMarkdown {
				return markdown.HTML(source), nil
			}
			return markdown.Sanitize(source), nil
		}
	}

	return e.finish(probe, b, schema.BuiltinComponent{TextEntry: &text}, joinErrors(problems))
}
