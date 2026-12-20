package codes

import (
	"bytes"
	"os"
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
		"a code twice":           {Options{Kind: schema.CodeKindCountry, Only: []string{"VN", "VN"}}, `offers "VN" twice`},
		"a preferred code twice": {Options{Kind: schema.CodeKindCountry, Preferred: []string{"VN", "VN"}}, `prefers "VN" twice`},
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
