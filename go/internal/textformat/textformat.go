// Package textformat holds how a text column and a text entry show their
// value: the setters that write a schema.TextFormat, which both embed, and
// the checks of the format against the type of the value it shows.
package textformat

import (
	"errors"
	"fmt"
	"reflect"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/markdown"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

type rendering int

const (
	renderNone rendering = iota
	renderMarkdown
	renderHTML
)

// Formatter writes the schema.TextFormat of S, the column or the entry that
// embeds it, which each setter returns.
type Formatter[Self any] struct {
	self      Self
	format    schema.TextFormat
	rendering rendering
	problems  []error
	// The labels of the prefix and the suffix by their prop, which each request reads in its locale.
	texts map[string]*i18n.Label
	// The labels of the values, by their JSON.
	labels messages.Labels
}

// Texts returns the labels of f's prefix and suffix by their prop,
// nil for words, which the column or the entry reads in each request's
// locale.
func Texts[S any](f *Formatter[S]) map[string]*i18n.Label {
	return f.texts
}

// ValueLabels returns the labels among those of f's values, by
// their JSON, which the column or the entry reads in each request's locale.
func ValueLabels[S any](f *Formatter[S]) messages.Labels {
	return f.labels
}

// RendersHTML reports whether f shows its text as HTML.
func RendersHTML[S any](f *Formatter[S]) bool {
	return f.rendering == renderHTML
}

func (f *Formatter[Self]) setText(prop string, label i18n.Label) *string {
	words, key := messages.WordsOf(label)
	if f.texts == nil {
		f.texts = map[string]*i18n.Label{}
	}
	f.texts[prop] = key

	return optional.Of(words)
}

// Init makes self the value that f's setters return.
func Init[Self any](f *Formatter[Self], self Self) {
	f.self = self
}

// Bind returns f's format of a value of type shown, which what names, such
// as "the title column", and the function that turns the text into
// sanitized HTML, or nil. A value that exempt marks, such as a computed
// one, whose type the boot doesn't know, skips the checks of its type.
func Bind[Self any](f *Formatter[Self], shown reflect.Type, exempt bool, what string) (schema.TextFormat, func(text string) string, error) {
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
	if number := format.Numeric; number != nil && number.MinorUnits != nil && number.DivideBy != nil {
		problems = append(problems, fmt.Errorf("%s has MinorUnits and DivideBy, which both divide the amount: keep one of the two", what))
	}
	if !exempt {
		// A time of day is text, HH:MM:SS, as a TimePicker writes it, which Time
		// and TimeStyle show.
		clock := isText(shown) && format.Format == schema.DateFormatTime
		if format.Format != "" && !isMoment(shown) && !clock {
			problems = append(problems, fmt.Errorf("%s, whose type is %s, shows a date, which only a time.Time or a date.Date column holds", what, shown))
		}
		if (format.DateStyle != "" || format.DateTooltip != "" || (format.TimeStyle != "" && !clock)) && !isMoment(shown) {
			problems = append(problems, fmt.Errorf("%s's date styles and tooltips are a date's, which only a time.Time or a date.Date column holds", what))
		}
		if (format.Format == schema.DateFormatTime || format.TimeStyle != "") && bind.ValueType(shown) == reflect.TypeFor[date.Date]() {
			problems = append(problems, fmt.Errorf("%s holds a date, which has no time of day that Time and TimeStyle show: show it with Date", what))
		}
		if (optional.Value(format.Bulleted) || optional.Value(format.ExpandableLimitedList)) && !bind.IsList(shown) {
			problems = append(problems, fmt.Errorf("%s, whose type is %s, holds no list, which Bulleted and ExpandableLimitedList show", what, shown))
		}
		if (f.rendering != renderNone || format.Words != nil || format.Separator != nil) && !isText(shown) {
			problems = append(problems, fmt.Errorf("%s, whose type is %s, holds no text, which Markdown, HTML, Words and Separator show", what, shown))
		}
		if format.NameOf != "" && !bind.IsCode(shown) {
			problems = append(problems, fmt.Errorf("%s, whose type is %s, holds no code, which TimeZoneName, CountryName, CurrencyName and LanguageName show the name of: show them over text or a list of it", what, shown))
		}
		if format.Phone != "" && !isText(shown) {
			problems = append(problems, fmt.Errorf("%s, whose type is %s, holds no phone number, which Phone shows: show it over text", what, shown))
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

// Avatar shows the initials of the person that the value names before it,
// in a tone that the name picks:
//
//	table.NewTextColumn(&p.User.Name).Label("Author").Avatar()
func (f *Formatter[Self]) Avatar() Self {
	f.format.Avatar = new(true)

	return f.self
}

// Badge shows the value as a badge, in the color that Colors or Color
// gives it.
func (f *Formatter[Self]) Badge() Self {
	f.format.Badge = new(true)

	return f.self
}

// Color sets the color of the values that Colors doesn't name.
func (f *Formatter[Self]) Color(color schema.Color) Self {
	f.format.Color = color

	return f.self
}

// Colors colors the values that colors name, as
// table.ValueColor("published", schema.ColorSuccess) gives one, in place of
// Color. A later color of a value replaces the earlier one.
func (f *Formatter[Self]) Colors(colors ...schema.ValueColor) Self {
	f.format.Colors = bind.AddColors(f.format.Colors, colors)

	return f.self
}

// EnumColors colors each of values, such as each constant of an enum
// type, by their Color method.
func (f *Formatter[Self]) EnumColors[E schema.Colored](values ...E) Self {
	return f.Colors(bind.EnumColors(values)...)
}

// Labels shows a label in place of each value that labels name, as
// table.ValueLabel("published", "Live") gives one. A later label of a
// value replaces the earlier one.
func (f *Formatter[Self]) Labels(labels ...i18n.ValueLabel) Self {
	f.format.Labels = bind.AddLabels(f.format.Labels, &f.labels, labels)

	return f.self
}

// EnumLabels shows the label of each of values in place of it, such as each
// constant of an enum type, from their Label method:
//
//	table.NewTextColumn(&p.Stage).Badge().EnumLabels(models.Stages...).EnumColors(models.Stages...)
//
// Labels names any other value.
func (f *Formatter[Self]) EnumLabels[E i18n.Labeled[T], T i18n.Words](values ...E) Self {
	return f.Labels(bind.EnumLabels(values)...)
}

// Icon shows icon before the value.
func (f *Formatter[Self]) Icon(icon schema.Icon) Self {
	f.format.Icon = icon

	return f.self
}

// Copyable adds a button that copies the value to the clipboard.
func (f *Formatter[Self]) Copyable() Self {
	f.format.Copyable = new(true)

	return f.self
}

// TimeZoneName shows the name of a time zone of the IANA database with its
// offset from UTC, as in "Asia/Ho Chi Minh (GMT+7)" for Asia/Ho_Chi_Minh. A
// value that the browser knows no name of shows as it is, as with
// CountryName, CurrencyName and LanguageName.
func (f *Formatter[Self]) TimeZoneName() Self {
	f.format.NameOf = schema.CodeKindTimeZone

	return f.self
}

// CountryName shows the name of an ISO 3166-1 country code in the viewer's
// language, as in "Vietnam" for VN.
func (f *Formatter[Self]) CountryName() Self {
	f.format.NameOf = schema.CodeKindCountry

	return f.self
}

// CurrencyName shows the name of an ISO 4217 currency code in the viewer's
// language, as in "Vietnamese Dong (VND)" for VND.
func (f *Formatter[Self]) CurrencyName() Self {
	f.format.NameOf = schema.CodeKindCurrency

	return f.self
}

// LanguageName shows the name of a BCP 47 language tag in the viewer's
// language, as in "Vietnamese" for vi.
func (f *Formatter[Self]) LanguageName() Self {
	f.format.NameOf = schema.CodeKindLanguage

	return f.self
}

// Phone shows a phone number in E.164, as a phone input stores it, in format,
// with a link that calls it. A text that isn't a number shows as it is.
func (f *Formatter[Self]) Phone(format schema.PhoneFormat) Self {
	f.format.Phone = format

	return f.self
}

// Date shows a timestamp or a date as a date, in the viewer's locale.
func (f *Formatter[Self]) Date() Self {
	f.format.Format = schema.DateFormatDate

	return f.self
}

// DateTime shows a timestamp as a date and a time, in the viewer's locale
// and the panel's time zone.
func (f *Formatter[Self]) DateTime() Self {
	f.format.Format = schema.DateFormatDateTime

	return f.self
}

// Time shows a time without its date, as in "2:30 PM", in the viewer's
// locale: a timestamp's in the panel's time zone, and a time of day, as
// "18:30:00", as it is. It leaves out the seconds, which TimeStyle with
// schema.DateStyleMedium shows.
func (f *Formatter[Self]) Time() Self {
	f.format.Format = schema.DateFormatTime

	return f.self
}

// Since shows how long ago a timestamp was, as in "3 days ago".
func (f *Formatter[Self]) Since() Self {
	f.format.Format = schema.DateFormatSince

	return f.self
}

// DateStyle sets how long the date of a date's format is written, such as
// schema.DateStyleLong for "November 2, 2026".
func (f *Formatter[Self]) DateStyle(style schema.DateStyle) Self {
	f.format.DateStyle = style

	return f.self
}

// TimeStyle sets how long the time of a date's format is written, such as
// schema.DateStyleShort for "9:30 AM".
func (f *Formatter[Self]) TimeStyle(style schema.DateStyle) Self {
	f.format.TimeStyle = style

	return f.self
}

// DateTooltip shows a timestamp's date on hover or focus.
func (f *Formatter[Self]) DateTooltip() Self {
	f.format.DateTooltip = schema.DateFormatDate

	return f.self
}

// DateTimeTooltip shows a timestamp's date and time on hover or focus, as
// beside Since's "3 days ago".
func (f *Formatter[Self]) DateTimeTooltip() Self {
	f.format.DateTooltip = schema.DateFormatDateTime

	return f.self
}

// TimeTooltip shows a timestamp's time on hover or focus.
func (f *Formatter[Self]) TimeTooltip() Self {
	f.format.DateTooltip = schema.DateFormatTime

	return f.self
}

// SinceTooltip shows how long ago a timestamp was on hover or focus.
func (f *Formatter[Self]) SinceTooltip() Self {
	f.format.DateTooltip = schema.DateFormatSince

	return f.self
}

// Timezone shows a timestamp in the IANA time zone zone, such as
// America/New_York, rather than the request's, which the panel's Timezone
// or TimezoneFunc chose. The panel fails to boot when zone isn't a zone of
// the IANA database, or the value is a date, which no time zone shifts.
func (f *Formatter[Self]) Timezone(zone string) Self {
	f.format.Timezone = &zone

	return f.self
}

// Numeric shows a number with decimalPlaces decimals in the viewer's
// locale.
func (f *Formatter[Self]) Numeric(decimalPlaces int) Self {
	Number(f).DecimalPlaces = new(decimalPlaces)

	return f.self
}

// Money shows a number as an amount of currency, an ISO 4217 code such as
// "USD", in any case, in the viewer's locale.
func (f *Formatter[Self]) Money(currency string) Self {
	code, err := localize.CheckCurrency(currency)
	if err != nil {
		f.problems = append(f.problems, fmt.Errorf("currency: %w", err))
	}
	Number(f).Currency = new(code)

	return f.self
}

// CurrencyOf returns what gives a record the code that currency does, or "" for
// one that CheckCurrency refuses, which Intl.NumberFormat fails on.
func CurrencyOf[M any](currency func(record *M) string) func(record any) string {
	return func(record any) string {
		code, _ := localize.CheckCurrency(currency(rows.As[M](record)))

		return code
	}
}

// DivideBy divides the value by divisor before it shows, as 1000 for a
// weight in grams that reads in kilograms. The panel fails to boot with a
// divisor below 1, or beside MinorUnits.
func (f *Formatter[Self]) DivideBy(divisor int64) Self {
	if divisor <= 0 {
		f.problems = append(f.problems, fmt.Errorf("DivideBy(%d) needs one at least", divisor))
	}
	Number(f).DivideBy = new(divisor)

	return f.self
}

// Compact shows the number in its short form, as in "1.2K".
func (f *Formatter[Self]) Compact() Self {
	Number(f).Compact = new(true)

	return f.self
}

// MinorUnits reads the amount in the minor unit of its currency, as one
// stored in cents: 500 shows as $5.00 in US dollars and as ¥500 in yen. An
// amount without a currency shows as it is.
func (f *Formatter[Self]) MinorUnits() Self {
	Number(f).MinorUnits = new(true)

	return f.self
}

// Locale writes the number in the BCP 47 locale locale, such as vi-VN,
// rather than in the viewer's, as for an amount that its readers know in
// one country's form. The panel fails to boot when locale isn't a BCP 47
// language tag.
func (f *Formatter[Self]) Locale(locale string) Self {
	tag, err := localize.Tag(locale)
	if err != nil {
		f.problems = append(f.problems, fmt.Errorf("locale: %w", err))
	}
	Number(f).Locale = &tag

	return f.self
}

// Prefix shows prefix before the value, such as a currency sign.
func (f *Formatter[Self]) Prefix[T i18n.Words](prefix T) Self {
	f.format.Prefix = f.setText("prefix", i18n.LabelOf(prefix))

	return f.self
}

// Suffix shows suffix after the value, such as a unit.
func (f *Formatter[Self]) Suffix[T i18n.Words](suffix T) Self {
	f.format.Suffix = f.setText("suffix", i18n.LabelOf(suffix))

	return f.self
}

// List shows a list's items one per line, rather than separated by commas.
func (f *Formatter[Self]) List() Self {
	f.format.List = new(true)

	return f.self
}

// Bulleted shows a list's items as bullet points, one per line.
func (f *Formatter[Self]) Bulleted() Self {
	f.format.Bulleted = new(true)

	return f.self
}

// LimitList shows a list's first count items, followed by how many more it
// holds.
func (f *Formatter[Self]) LimitList(count int) Self {
	f.format.LimitList = f.count("LimitList", "item", count)

	return f.self
}

// ExpandableLimitedList lets the user show the items that LimitList cuts,
// and hide them again.
func (f *Formatter[Self]) ExpandableLimitedList() Self {
	f.format.ExpandableLimitedList = new(true)

	return f.self
}

// Separator shows a text value as the list of the parts that separator
// divides it into, such as "," for "rust, ops".
func (f *Formatter[Self]) Separator(separator string) Self {
	f.format.Separator = optional.Of(separator)

	return f.self
}

// Limit cuts the text after characters characters, with the whole text on
// hover.
func (f *Formatter[Self]) Limit(characters int) Self {
	f.format.Limit = f.count("Limit", "character", characters)

	return f.self
}

// Words cuts the text after words words, with the whole text on hover.
func (f *Formatter[Self]) Words(words int) Self {
	f.format.Words = f.count("Words", "word", words)

	return f.self
}

// LineClamp cuts the text after lines lines.
func (f *Formatter[Self]) LineClamp(lines int) Self {
	if lines < 1 || lines > 255 {
		f.problems = append(f.problems, fmt.Errorf("LineClamp needs 1 to 255 lines, got %d", lines))
	}
	f.format.LineClamp = new(lines)

	return f.self
}

// Markdown renders the text, Markdown, as HTML: the server turns it into
// HTML and sanitizes it before any page receives it, so that a <script> in
// it never runs.
func (f *Formatter[Self]) Markdown() Self {
	f.rendering, f.format.HTML = renderMarkdown, new(true)

	return f.self
}

// HTML shows the text, HTML, as rich content, which the server sanitizes
// before any page receives it.
func (f *Formatter[Self]) HTML() Self {
	f.rendering, f.format.HTML = renderHTML, new(true)

	return f.self
}

// Size sets the size of the text, such as schema.TextSizeLG.
func (f *Formatter[Self]) Size(size schema.TextSize) Self {
	f.format.Size = size

	return f.self
}

// Weight sets the weight of the text, such as schema.FontWeightBold.
func (f *Formatter[Self]) Weight(weight schema.FontWeight) Self {
	f.format.Weight = weight

	return f.self
}

// FontFamily sets the family of the text's font, such as
// schema.FontFamilyMono for a code or a slug.
func (f *Formatter[Self]) FontFamily(family schema.FontFamily) Self {
	f.format.FontFamily = family

	return f.self
}

// Number returns f's number format, which a number setter sets a part of,
// such as a column's DivideBy.
func Number[Self any](f *Formatter[Self]) *schema.NumberFormat {
	if f.format.Numeric == nil {
		f.format.Numeric = &schema.NumberFormat{}
	}

	return f.format.Numeric
}

func mapped(what string, value []byte) error {
	if len(value) == 0 {
		return fmt.Errorf("%s maps a value that isn't text, a number or a boolean", what)
	}

	return nil
}

func zoneProblem(zone string, shown reflect.Type, exempt bool, what string) error {
	if !exempt {
		switch bind.ValueType(shown) {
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

func isMoment(t reflect.Type) bool {
	t = bind.ValueType(t)

	return t == reflect.TypeFor[time.Time]() || t == reflect.TypeFor[date.Date]()
}

func isText(t reflect.Type) bool {
	return bind.ValueType(t).Kind() == reflect.String
}

func (f *Formatter[Self]) count(setter, unit string, count int) *int64 {
	if count < 1 {
		f.problems = append(f.problems, fmt.Errorf("%s needs at least 1 %s, got %d", setter, unit, count))
	}

	return new(int64(count))
}
