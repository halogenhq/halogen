// Package codes holds the codes of the standards that a select offers: the
// time zones of the IANA database, the countries of ISO 3166-1, the
// currencies of ISO 4217 and the languages of BCP 47.
package codes

import (
	_ "embed"
	"encoding/json/v2"
	"fmt"
	"slices"
	"sync"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/schema"
)

//go:embed codes.json
var source []byte

type lists struct {
	Countries     []string `json:"countries"`
	Currencies    []string `json:"currencies"`
	Languages     []string `json:"languages"`
	TimeZones     []string `json:"timeZones"`
	TimeZoneLinks []string `json:"timeZoneLinks"`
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

// Check fails when the select offers a code that its standard doesn't have,
// or prefers one that it doesn't offer.
func (o *Options) Check() error {
	accepted := (&Options{Kind: o.Kind}).Accepted()
	for _, code := range o.Only {
		known := slices.Contains(accepted, code)
		if o.Kind == schema.CodeKindLanguage {
			known = localize.CheckTag(code) == nil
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
