// Package phone reads phone numbers by the numbering plans of
// libphonenumber.
package phone

import (
	"slices"
	"strings"

	"github.com/nyaruka/phonenumbers/v2"
)

// The keys of the messages that word why a text is refused.
const (
	Invalid   = "validation.phone"
	Country   = "validation.phone_country"
	Extension = "validation.phone_extension"
)

// Numbers is the numbers that an input takes.
type Numbers struct {
	// DefaultCountry is the ISO 3166-1 alpha-2 code of the country of a number
	// without a calling code, or empty.
	DefaultCountry string
	// Only is the countries whose numbers the input takes, or none for any.
	Only []string
}

// Read returns the number of text in E.164, or the key of the message that
// words why the input refuses it.
func (n Numbers) Read(text string) (number, refusal string) {
	read, err := phonenumbers.Parse(text, n.DefaultCountry)
	switch {
	case err != nil || !phonenumbers.IsValidNumber(read):
		return "", Invalid
	case read.GetExtension() != "":
		return "", Extension
	case len(n.Only) > 0 && !slices.Contains(n.Only, phonenumbers.GetRegionCodeForNumber(read)):
		return "", Country
	}

	return phonenumbers.Format(read, phonenumbers.E164), ""
}

// Normalize returns the number of text in E.164. A text that the input
// refuses stays as it is but for the whitespace around it, for the input's
// rule to refuse.
func (n Numbers) Normalize(text string) string {
	if number, refusal := n.Read(text); refusal == "" {
		return number
	}

	return strings.TrimSpace(text)
}

// IsCountry reports whether code is the ISO 3166-1 alpha-2 code of a country
// with phone numbers.
func IsCountry(code string) bool {
	return phonenumbers.GetSupportedRegions()[code]
}
