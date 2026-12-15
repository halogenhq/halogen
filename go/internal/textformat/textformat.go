// Package textformat holds how a text column and a text entry show their
// value: the setters that write a schema.TextFormat, which both embed, and
// the checks of the format against the type of the value it shows.
package textformat

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/markdown"
	"halogenhq.dev/halogen/schema"
)

// rendering is what the text turns into before the page receives it.
type rendering int

const (
	renderNone rendering = iota
	renderMarkdown
	renderHTML
)

// Formatter writes the schema.TextFormat of S, the column or the entry that
// embeds it, which each setter returns.
type Formatter[S any] struct {
	self      S
	format    schema.TextFormat
	rendering rendering
	problems  []error
	// texts are the catalog's labels of the prefix and the suffix by their
	// prop, which each request reads in its locale.
	texts map[string]*i18n.Label
}

// Texts returns the catalog's labels of f's prefix and suffix by their prop,
// nil for words, which the column or the entry reads in each request's
// locale.
func Texts[S any](f *Formatter[S]) map[string]*i18n.Label {
	return f.texts
}

// setText records the text of prop as words, at boot, and as label, which
// a request reads in its locale.
func (f *Formatter[S]) setText(prop string, words *string, label any) {
	switch label := label.(type) {
	case i18n.Label:
		*words = label.Message(context.Background())
		if f.texts == nil {
			f.texts = map[string]*i18n.Label{}
		}
		f.texts[prop] = &label
	case string:
		*words = label
		delete(f.texts, prop)
	}
}

// Init makes self the value that f's setters return.
func Init[S any](f *Formatter[S], self S) {
	f.self = self
}

// Bind returns f's format of a value of type shown, which what names, such
// as "the title column", and the function that turns the text into
// sanitized HTML, or nil. A value that exempt marks, such as a computed
// one, whose type the boot doesn't know, skips the checks of its type.
func Bind[S any](f *Formatter[S], shown reflect.Type, exempt bool, what string) (schema.TextFormat, func(text string) string, error) {
	format := f.format
	var problems []error
	for _, problem := range f.problems {
		problems = append(problems, fmt.Errorf("%s's %w", what, problem))
	}
	for _, color := range format.Colors {
		problems = append(problems, mapped(what, color.Value))
	}
	for _, label := range format.Labels {
		problems = append(problems, mapped(what, label.Value))
	}
	if format.Timezone != nil {
		problems = append(problems, zoneProblem(*format.Timezone, shown, exempt, what))
	}
	if !exempt {
		if format.Format != "" && !isMoment(shown) {
			problems = append(problems, fmt.Errorf("%s, whose type is %s, shows a date, which only a time.Time or a date.Date column holds", what, shown))
		}
		if (format.DateStyle != "" || format.TimeStyle != "" || format.DateTooltip != "") && !isMoment(shown) {
			problems = append(problems, fmt.Errorf("%s's date styles and tooltips are a date's, which only a time.Time or a date.Date column holds", what))
		}
		if (deref(format.Bulleted) || deref(format.ExpandableLimitedList)) && !isList(shown) {
			problems = append(problems, fmt.Errorf("%s, whose type is %s, holds no list, which Bulleted and ExpandableLimitedList show", what, shown))
		}
		if (f.rendering != renderNone || format.Words != nil || format.Separator != nil) && !isText(shown) {
			problems = append(problems, fmt.Errorf("%s, whose type is %s, holds no text, which Markdown, HTML, Words and Separator show", what, shown))
		}
	}
	var render func(text string) string
	switch f.rendering {
	case renderMarkdown:
		render = markdown.HTML
	case renderHTML:
		render = markdown.Sanitize
	}

	return format, render, errors.Join(problems...)
}

// Badge shows the value as a badge, in the color that Colors or Color
// gives it.
func (f *Formatter[S]) Badge() S {
	f.format.Badge = new(true)

	return f.self
}

// Color sets the color of the values that Colors doesn't name.
func (f *Formatter[S]) Color(color schema.Color) S {
	f.format.Color = color

	return f.self
}

// Colors colors the values that colors name, as
// table.ValueColor("published", schema.ColorSuccess) gives one, in place of
// Color. A later color of a value replaces the earlier one.
func (f *Formatter[S]) Colors(colors ...schema.ValueColor) S {
	f.format.Colors = bind.AddColors(f.format.Colors, colors)

	return f.self
}

// Labels shows a label in place of each value that labels name, as
// table.ValueLabel("published", "Live") gives one. A later label of a value
// replaces the earlier one.
func (f *Formatter[S]) Labels(labels ...schema.ValueLabel) S {
	f.format.Labels = bind.AddLabels(f.format.Labels, labels)

	return f.self
}

// Icon shows icon before the value.
func (f *Formatter[S]) Icon(icon schema.Icon) S {
	f.format.Icon = icon

	return f.self
}

// Copyable adds a button that copies the value to the clipboard.
func (f *Formatter[S]) Copyable() S {
	f.format.Copyable = new(true)

	return f.self
}

// Date shows a timestamp or a date as a date, in the viewer's locale.
func (f *Formatter[S]) Date() S {
	f.format.Format = schema.DateFormatDate

	return f.self
}

// DateTime shows a timestamp as a date and a time, in the viewer's locale
// and the panel's time zone.
func (f *Formatter[S]) DateTime() S {
	f.format.Format = schema.DateFormatDateTime

	return f.self
}

// Time shows a timestamp's time without its date, as in "2:30 PM", in the
// viewer's locale and the panel's time zone.
func (f *Formatter[S]) Time() S {
	f.format.Format = schema.DateFormatTime

	return f.self
}

// Since shows how long ago a timestamp was, as in "3 days ago".
func (f *Formatter[S]) Since() S {
	f.format.Format = schema.DateFormatSince

	return f.self
}

// DateStyle sets how long the date of a date's format is written, such as
// schema.DateStyleLong for "November 2, 2026".
func (f *Formatter[S]) DateStyle(style schema.DateStyle) S {
	f.format.DateStyle = style

	return f.self
}

// TimeStyle sets how long the time of a date's format is written, such as
// schema.DateStyleShort for "9:30 AM".
func (f *Formatter[S]) TimeStyle(style schema.DateStyle) S {
	f.format.TimeStyle = style

	return f.self
}

// DateTooltip shows a timestamp's date on hover or focus.
func (f *Formatter[S]) DateTooltip() S {
	f.format.DateTooltip = schema.DateFormatDate

	return f.self
}

// DateTimeTooltip shows a timestamp's date and time on hover or focus, as
// beside Since's "3 days ago".
func (f *Formatter[S]) DateTimeTooltip() S {
	f.format.DateTooltip = schema.DateFormatDateTime

	return f.self
}

// TimeTooltip shows a timestamp's time on hover or focus.
func (f *Formatter[S]) TimeTooltip() S {
	f.format.DateTooltip = schema.DateFormatTime

	return f.self
}

// SinceTooltip shows how long ago a timestamp was on hover or focus.
func (f *Formatter[S]) SinceTooltip() S {
	f.format.DateTooltip = schema.DateFormatSince

	return f.self
}

// Timezone shows a timestamp in the IANA time zone zone, such as
// America/New_York, rather than the request's, which the panel's Timezone
// or TimezoneFunc chose. The panel fails to boot when zone isn't a zone of
// the IANA database, or the value is a date, which no time zone shifts.
func (f *Formatter[S]) Timezone(zone string) S {
	f.format.Timezone = &zone

	return f.self
}

// Numeric shows a number with decimalPlaces decimals in the viewer's
// locale.
func (f *Formatter[S]) Numeric(decimalPlaces int) S {
	Number(f).DecimalPlaces = new(decimalPlaces)

	return f.self
}

// Money shows a number as an amount of currency, an ISO 4217 code such as
// "USD", in any case, in the viewer's locale.
func (f *Formatter[S]) Money(currency string) S {
	code, err := i18n.CheckCurrency(currency)
	if err != nil {
		f.problems = append(f.problems, fmt.Errorf("currency: %w", err))
	}
	Number(f).Currency = new(code)

	return f.self
}

// Locale writes the number in the BCP 47 locale locale, such as vi-VN,
// rather than in the viewer's, as for an amount that its readers know in
// one country's form. The panel fails to boot when locale isn't a BCP 47
// language tag.
func (f *Formatter[S]) Locale(locale string) S {
	if err := i18n.CheckTag(locale); err != nil {
		f.problems = append(f.problems, fmt.Errorf("locale: %w", err))
	}
	Number(f).Locale = new(locale)

	return f.self
}

// Prefix shows prefix before the value, such as a currency sign: words, or
// a catalog's label, which reads in the request's locale.
func (f *Formatter[S]) Prefix[T i18n.Words](prefix T) S {
	var words string
	f.setText("prefix", &words, any(prefix))
	f.format.Prefix = textOrNil(words)

	return f.self
}

// Suffix shows suffix after the value, such as a unit: words, or a
// catalog's label.
func (f *Formatter[S]) Suffix[T i18n.Words](suffix T) S {
	var words string
	f.setText("suffix", &words, any(suffix))
	f.format.Suffix = textOrNil(words)

	return f.self
}

// List shows a list's items one per line, rather than separated by commas.
func (f *Formatter[S]) List() S {
	f.format.List = new(true)

	return f.self
}

// Bulleted shows a list's items as bullet points, one per line.
func (f *Formatter[S]) Bulleted() S {
	f.format.Bulleted = new(true)

	return f.self
}

// LimitList shows a list's first count items, followed by how many more it
// holds.
func (f *Formatter[S]) LimitList(count int) S {
	f.format.LimitList = countOrNil(count)

	return f.self
}

// ExpandableLimitedList lets the user show the items that LimitList cuts,
// and hide them again.
func (f *Formatter[S]) ExpandableLimitedList() S {
	f.format.ExpandableLimitedList = new(true)

	return f.self
}

// Separator shows a text value as the list of the parts that separator
// divides it into, such as "," for "rust, ops".
func (f *Formatter[S]) Separator(separator string) S {
	f.format.Separator = textOrNil(separator)

	return f.self
}

// Limit cuts the text after characters characters, with the whole text on
// hover.
func (f *Formatter[S]) Limit(characters int) S {
	f.format.Limit = countOrNil(characters)

	return f.self
}

// Words cuts the text after words words, with the whole text on hover.
func (f *Formatter[S]) Words(words int) S {
	f.format.Words = countOrNil(words)

	return f.self
}

// LineClamp cuts the text after lines lines.
func (f *Formatter[S]) LineClamp(lines int) S {
	if lines < 1 || lines > 255 {
		f.problems = append(f.problems, fmt.Errorf("LineClamp needs 1 to 255 lines, got %d", lines))
	}
	f.format.LineClamp = new(lines)

	return f.self
}

// Markdown renders the text, Markdown, as HTML: the server turns it into
// HTML and sanitizes it before any page receives it, so that a <script> in
// it never runs.
func (f *Formatter[S]) Markdown() S {
	f.rendering, f.format.HTML = renderMarkdown, new(true)

	return f.self
}

// HTML shows the text, HTML, as rich content, which the server sanitizes
// before any page receives it.
func (f *Formatter[S]) HTML() S {
	f.rendering, f.format.HTML = renderHTML, new(true)

	return f.self
}

// Size sets the size of the text, such as schema.TextSizeLG.
func (f *Formatter[S]) Size(size schema.TextSize) S {
	f.format.Size = size

	return f.self
}

// Weight sets the weight of the text, such as schema.FontWeightBold.
func (f *Formatter[S]) Weight(weight schema.FontWeight) S {
	f.format.Weight = weight

	return f.self
}

// FontFamily sets the family of the text's font, such as
// schema.FontFamilyMono for a code or a slug.
func (f *Formatter[S]) FontFamily(family schema.FontFamily) S {
	f.format.FontFamily = family

	return f.self
}

// Number returns f's number format, which a number setter sets a part of,
// such as a column's DivideBy.
func Number[S any](f *Formatter[S]) *schema.NumberFormat {
	if f.format.Numeric == nil {
		f.format.Numeric = &schema.NumberFormat{}
	}

	return f.format.Numeric
}

// mapped returns the problem of a value of colors or labels that didn't
// encode as JSON.
func mapped(what string, value []byte) error {
	if len(value) == 0 {
		return fmt.Errorf("%s maps a value that isn't text, a number or a boolean", what)
	}

	return nil
}

// zoneProblem returns the problem of the time zone zone of a value of type
// shown.
func zoneProblem(zone string, shown reflect.Type, exempt bool, what string) error {
	if !exempt {
		switch valueOf(shown) {
		case reflect.TypeFor[time.Time]():
		case reflect.TypeFor[date.Date]():
			return fmt.Errorf("%s holds a date, which no time zone shifts: drop Timezone", what)
		default:
			return fmt.Errorf("%s, whose type is %s, shows a time in a time zone, which only a time.Time column holds", what, shown)
		}
	}
	if _, err := i18n.LoadZone(zone); err != nil {
		return fmt.Errorf("%s's time zone: %w", what, err)
	}

	return nil
}

// valueOf returns t, a column's type, without its pointer and without
// Laravel for Go's db.JSON around the value it holds.
func valueOf(t reflect.Type) reflect.Type {
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	if t.Kind() == reflect.Struct && t.PkgPath() == "go.laravel.com/db" && strings.HasPrefix(t.Name(), "JSON[") {
		if value, ok := t.FieldByName("V"); ok {
			t = value.Type
		}
	}

	return t
}

// isMoment reports whether a value of type t is a time.Time or a date.Date.
func isMoment(t reflect.Type) bool {
	t = valueOf(t)

	return t == reflect.TypeFor[time.Time]() || t == reflect.TypeFor[date.Date]()
}

// isList reports whether a value of type t is a list, such as a []string or
// a db.JSON[[]string].
func isList(t reflect.Type) bool {
	t = valueOf(t)

	return t.Kind() == reflect.Slice || t.Kind() == reflect.Array
}

// isText reports whether a value of type t is text.
func isText(t reflect.Type) bool {
	return valueOf(t).Kind() == reflect.String
}

func deref(flag *bool) bool {
	return flag != nil && *flag
}

func textOrNil(text string) *string {
	if text == "" {
		return nil
	}

	return &text
}

func countOrNil(count int) *int64 {
	if count <= 0 {
		return nil
	}

	return new(int64(count))
}
