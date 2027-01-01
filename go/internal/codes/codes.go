// Package codes holds the codes of the standards that a select offers: the
// time zones of the IANA database, the countries of ISO 3166-1, the
// currencies of ISO 4217 and the languages of BCP 47.
package codes

import (
	_ "embed"
	"encoding/json/v2"
	"fmt"
	"regexp"
	"slices"
	"strings"
	"sync"
	"time"

	"golang.org/x/text/language"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

//go:embed codes.json
var source []byte

type lists struct {
	Countries  []string `json:"countries"`
	Currencies []string `json:"currencies"`
	Languages  []string `json:"languages"`
	// LongerLanguages is the languages of three letters, the last two of each
	// under its first, with a space between two languages.
	LongerLanguages map[string]string `json:"longerLanguages"`
	// MinorUnits is the digits of each currency's minor unit that aren't two.
	MinorUnits    map[string]int `json:"minorUnits"`
	TimeZones     []string       `json:"timeZones"`
	TimeZoneLinks []string       `json:"timeZoneLinks"`
	// WeekStarts is the regions and languages whose weeks start on each day,
	// from 0 for Sunday, with a space between two. The others start on Monday.
	WeekStarts map[string]string `json:"weekStarts"`
}

var standard = sync.OnceValue(func() lists {
	var all lists
	if err := json.Unmarshal(source, &all); err != nil {
		panic(fmt.Errorf("codes: %w", err))
	}
	// The server's own database of time zones may be older than the list.
	unknown := func(zone string) bool {
		_, err := i18n.LoadZone(zone)
		return err != nil
	}
	all.TimeZones = slices.DeleteFunc(all.TimeZones, unknown)
	all.TimeZoneLinks = slices.DeleteFunc(all.TimeZoneLinks, unknown)

	return all
})

// MinorUnits returns the digits of the minor unit that ISO 4217 gives
// currency: 2 for USD, 0 for JPY.
func MinorUnits(currency string) int {
	if digits, ok := standard().MinorUnits[currency]; ok {
		return digits
	}

	return 2
}

var plainAmount = regexp.MustCompile(`^(-?)(\d+)(?:\.(\d+))?$`)

// InMinorUnits returns amount, a plain number such as 19.99, in the minor
// unit of currency, such as 1999, or false for what is no exact amount of it.
func InMinorUnits(amount, currency string) (string, bool) {
	parts := plainAmount.FindStringSubmatch(amount)
	if parts == nil {
		return "", false
	}
	places, decimals := MinorUnits(currency), strings.TrimRight(parts[3], "0")
	if len(decimals) > places {
		return "", false
	}
	value := strings.TrimLeft(parts[2]+decimals+strings.Repeat("0", places-len(decimals)), "0")
	if value == "" {
		return "0", true
	}

	return parts[1] + value, true
}

// Amount returns value, a number in the minor unit of currency, as the amount
// with its currency, such as "19.99 USD" for 1999, or false for what isn't a
// plain number.
func Amount(value, currency string) (string, bool) {
	digits, isNegative := strings.CutPrefix(value, "-")
	whole, fraction, _ := strings.Cut(digits, ".")
	isDigits := func(text string) bool { return strings.Trim(text, "0123456789") == "" }
	if whole == "" || !isDigits(whole) || !isDigits(fraction) {
		return "", false
	}
	places := MinorUnits(currency)
	whole = strings.Repeat("0", max(0, places+1-len(whole))) + whole
	amount := whole[:len(whole)-places]
	if decimals := whole[len(whole)-places:] + strings.TrimRight(fraction, "0"); decimals != "" {
		amount += "." + decimals
	}
	if isNegative {
		amount = "-" + amount
	}

	return amount + " " + currency, true
}

// WeekStart returns the day that the calendars of a formatting locale start a
// week on: that of its region, or of the likely region of its language.
func WeekStart(locale string) time.Weekday {
	tag, err := language.Parse(locale)
	if err != nil {
		return time.Monday
	}
	if day := slices.Index([]string{"sun", "mon", "tue", "wed", "thu", "fri", "sat"}, tag.TypeForKey("fw")); day >= 0 {
		return time.Weekday(day)
	}
	base, script, region := tag.Raw()
	found := []string{base.String() + "-" + script.String(), base.String()}
	if region != (language.Region{}) {
		found = []string{region.String()}
	}
	for _, code := range found {
		for day, codes := range standard().WeekStarts {
			if slices.Contains(strings.Fields(codes), code) {
				return time.Weekday(day[0] - '0')
			}
		}
	}

	return time.Monday
}

// Unique returns codes in their order, each once.
func Unique(codes []string) []string {
	var unique []string
	for _, code := range codes {
		if !slices.Contains(unique, code) {
			unique = append(unique, code)
		}
	}

	return unique
}

// Options is the codes of a standard that a select offers: all of them, or
// those that the host names.
type Options struct {
	Kind schema.CodeKind
	// Only is the codes that the host narrows the options to, nil for none.
	Only []string
	// Preferred is the codes that show first.
	Preferred []string
}

// Offered returns the codes that the select offers.
func (o *Options) Offered() []string {
	switch {
	case o.Only != nil:
		return o.Only
	case o.Kind == schema.CodeKindTimeZone:
		return standard().TimeZones
	case o.Kind == schema.CodeKindCountry:
		return standard().Countries
	case o.Kind == schema.CodeKindCurrency:
		return standard().Currencies
	}

	return standard().Languages
}

// Accepted returns the codes that a write may choose: those that the select
// offers, and the former names of time zones, which a browser may still
// report as its own.
func (o *Options) Accepted() []string {
	if o.Only != nil || o.Kind != schema.CodeKindTimeZone {
		return o.Offered()
	}

	return slices.Concat(o.Offered(), standard().TimeZoneLinks)
}

// Check fails when the select offers a code that its standard doesn't have, or
// prefers one that it doesn't offer.
func (o *Options) Check() error {
	accepted := (&Options{Kind: o.Kind}).Accepted()
	for _, code := range o.Only {
		known := slices.Contains(accepted, code)
		if o.Kind == schema.CodeKindLanguage {
			known = isLanguage(code)
		}
		if !known {
			return fmt.Errorf("offers %q, which isn't %s", code, o.standard())
		}
	}
	for _, code := range o.Preferred {
		if !slices.Contains(o.Offered(), code) {
			return fmt.Errorf("prefers %q, which it doesn't offer", code)
		}
	}

	return nil
}

// A language, then its script, its region and its variants, in the case that
// BCP 47 writes them in.
var languageTag = regexp.MustCompile(`^([a-z]{2,3})(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?(-([a-z0-9]{5,8}|[0-9][a-z0-9]{3}))*$`)

// isLanguage reports whether code is a tag of a language that the IANA
// registry holds.
func isLanguage(code string) bool {
	parts := languageTag.FindStringSubmatch(code)
	if parts == nil {
		return false
	}
	language, all := parts[1], standard()

	return slices.Contains(all.Languages, language) ||
		slices.Contains(strings.Fields(all.LongerLanguages[language[:1]]), language[1:])
}

func (o *Options) standard() string {
	switch o.Kind {
	case schema.CodeKindTimeZone:
		return "a time zone of the IANA database"
	case schema.CodeKindCountry:
		return "an ISO 3166-1 country code"
	case schema.CodeKindCurrency:
		return "an ISO 4217 currency code"
	}

	return "a BCP 47 language tag"
}

// Description says what the value is, for a program that fills in the field.
func (o *Options) Description() string {
	switch o.Kind {
	case schema.CodeKindTimeZone:
		return "A time zone of the IANA database, such as Asia/Ho_Chi_Minh."
	case schema.CodeKindCountry:
		return "An ISO 3166-1 country code, such as VN."
	case schema.CodeKindCurrency:
		return "An ISO 4217 currency code, such as VND."
	}

	return "A BCP 47 language tag, such as vi."
}

// Source returns what the renderer reads of the options.
func (o *Options) Source() *schema.OptionsSource {
	return &schema.OptionsSource{Kind: o.Kind, Codes: o.Offered(), Preferred: o.Preferred}
}
