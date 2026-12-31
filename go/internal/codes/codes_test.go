package codes

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"os"
	"strings"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestTheCodesAreTheSharedOnes(t *testing.T) {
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

func TestAnAmountInMinorUnitsHasItsCurrencysDigits(t *testing.T) {
	raw, err := os.ReadFile("../../../conformance/vectors/minor-amounts.json")
	if err != nil {
		t.Fatal(err)
	}
	var vector struct {
		Cases []struct {
			Currency string         `json:"currency"`
			Value    jsontext.Value `json:"value"`
			Amount   string         `json:"amount"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(raw, &vector); err != nil {
		t.Fatal(err)
	}
	for _, test := range vector.Cases {
		value, want := strings.Trim(string(test.Value), `"`), test.Amount+" "+test.Currency
		if got, _ := Amount(value, test.Currency); got != want {
			t.Errorf("%s of %s is %q, not %q", value, test.Currency, got, want)
		}
		if got, ok := InMinorUnits(test.Amount, test.Currency); got != value || !ok {
			t.Errorf("%s %s is %q in the minor unit, not %q", test.Amount, test.Currency, got, value)
		}
	}
	for value, want := range map[string]string{"1999.50": "19.995 USD", "1e3": "", "abc": "", "": ""} {
		if got, ok := Amount(value, "USD"); got != want || ok != (want != "") {
			t.Errorf("%q is %q, not %q", value, got, want)
		}
	}
}
