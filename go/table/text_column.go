package table

import (
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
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
}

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

// LineClamp cuts the wrapped text after lines lines.
func (c *TextColumn) LineClamp(lines int) *TextColumn {
	c.lineClamp = lines

	return c
}

// Badge shows the value as a badge, in the color that Colors gives it.
func (c *TextColumn) Badge() *TextColumn {
	c.badge = true

	return c
}

// Colors colors the cells by their value, as table.ValueColor("published",
// schema.ColorSuccess) gives it.
func (c *TextColumn) Colors(colors ...schema.ValueColor) *TextColumn {
	c.colors = append(c.colors, colors...)

	return c
}

// Labels shows a label in place of each value that labels name, as
// table.ValueLabel("published", "Live") gives it.
func (c *TextColumn) Labels(labels ...schema.ValueLabel) *TextColumn {
	c.labels = append(c.labels, labels...)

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
// "USD", in the page's locale, aligned to the cell's end.
func (c *TextColumn) Money(currency string) *TextColumn {
	if len(currency) != 3 || strings.ToUpper(currency) != currency {
		c.problems = append(c.problems, fmt.Errorf("the currency %q isn't an ISO 4217 code, such as \"EUR\"", currency))
	}
	c.numeric = &schema.NumberFormat{Currency: new(currency)}

	return c
}

// Numeric shows a number with decimalPlaces decimals in the page's locale,
// aligned to the cell's end.
func (c *TextColumn) Numeric(decimalPlaces int) *TextColumn {
	c.numeric = &schema.NumberFormat{DecimalPlaces: new(decimalPlaces)}

	return c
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
	c.list, c.limitList = true, count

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
		problems = append(problems, fmt.Errorf("the %s column shows a %s as a date, which only a time.Time or a date.Date column holds", field.Column, field.Type))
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

	return bound{base: &text.ColumnBase, text: true, badge: c.badge, label: c.labelKey, source: shown, builtin: schema.BuiltinColumn{TextColumn: text}}, errors.Join(problems...)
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
		return fmt.Errorf("the %s column shows a %s in a time zone, which only a time.Time column holds", field.Column, field.Type)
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
