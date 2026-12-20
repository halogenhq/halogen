package codes

import (
	"bytes"
	"os"
	"slices"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestTheCodesAreTheEditionsCommonOnes(t *testing.T) {
	want, err := os.ReadFile("../../../conformance/vectors/codes.json")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(source, want) {
		t.Error("copy conformance/vectors/codes.json to go/internal/codes/codes.json")
	}
}

func TestASelectTakesTheCodesThatItOffersAndATimeZonesFormerNames(t *testing.T) {
	for kind, test := range map[schema.CodeKind]struct{ taken, refused []string }{
		schema.CodeKindTimeZone: {
			[]string{"Asia/Ho_Chi_Minh", "Asia/Saigon", "Europe/Kiev", "UTC"},
			[]string{"", "Mars/Olympus", "asia/ho_chi_minh", "Local", "Factory", "+07:00"},
		},
		schema.CodeKindCountry:  {[]string{"VN", "TL"}, []string{"", "vn", "XX", "VNM", "Vietnam"}},
		schema.CodeKindCurrency: {[]string{"VND", "VED"}, []string{"", "vnd", "XXX", "HRK"}},
		schema.CodeKindLanguage: {[]string{"vi", "en"}, []string{"", "VI", "xx", "pt-BR"}},
	} {
		accepted := (&Options{Kind: kind}).Accepted()
		for _, code := range test.taken {
			if !slices.Contains(accepted, code) {
				t.Errorf("a %s select refuses %q", kind, code)
			}
		}
		for _, code := range test.refused {
			if slices.Contains(accepted, code) {
				t.Errorf("a %s select takes %q", kind, code)
			}
		}
	}
}

func TestANarrowedSelectTakesItsOwnCodesAlone(t *testing.T) {
	zones := &Options{Kind: schema.CodeKindTimeZone, Only: []string{"Asia/Saigon"}}
	if got := zones.Accepted(); !slices.Equal(got, zones.Only) {
		t.Errorf("it takes %q", got)
	}
	if err := zones.Check(); err != nil {
		t.Error(err)
	}
}

func TestASelectNamesTheStandardsCodes(t *testing.T) {
	for name, test := range map[string]struct {
		options Options
		want    string
	}{
		"a regional language":    {Options{Kind: schema.CodeKindLanguage, Only: []string{"pt-BR", "fil"}}, ""},
		"another form of a tag":  {Options{Kind: schema.CodeKindLanguage, Only: []string{"pt_BR"}}, `offers "pt_BR", which isn't a BCP 47 language tag`},
		"a country in lowercase": {Options{Kind: schema.CodeKindCountry, Only: []string{"vn"}}, `offers "vn", which isn't an ISO 3166-1 country code`},
		"no time zone":           {Options{Kind: schema.CodeKindTimeZone, Only: []string{"Hanoi"}}, `offers "Hanoi", which isn't a time zone of the IANA database`},
		"a preferred code":       {Options{Kind: schema.CodeKindCurrency, Preferred: []string{"VND"}}, ""},
		"another preferred one":  {Options{Kind: schema.CodeKindCountry, Only: []string{"VN"}, Preferred: []string{"SG"}}, `prefers "SG", which it doesn't offer`},
	} {
		got := ""
		if err := test.options.Check(); err != nil {
			got = err.Error()
		}
		if got != test.want {
			t.Errorf("%s: %q, not %q", name, got, test.want)
		}
	}
}
