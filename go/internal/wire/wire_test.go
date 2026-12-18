package wire_test

import (
	"encoding/json/jsontext"
	"fmt"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/wire"
)

func TestAnIntegerPastJavaScriptsExactRangeReachesTheBrowserAsItsText(t *testing.T) {
	for value, want := range map[string]string{
		`9007199254740991`:                  `9007199254740991`,
		`-9007199254740991`:                 `-9007199254740991`,
		`9007199254740992`:                  `"9007199254740992"`,
		`-9007199254740993`:                 `"-9007199254740993"`,
		`18446744073709551616`:              `"18446744073709551616"`,
		`1.5`:                               `1.5`,
		`1e300`:                             `1e300`,
		`"9007199254740993"`:                `"9007199254740993"`,
		`null`:                              `null`,
		`[1,9007199254740993]`:              `[1,"9007199254740993"]`,
		`{"id":9007199254740993,"views":3}`: `{"id":"9007199254740993","views":3}`,
	} {
		got, err := wire.Value(jsontext.Value(value))
		if err != nil {
			t.Fatalf("%s: %v", value, err)
		}
		if string(got) != want {
			t.Errorf("%s reaches the browser as %s, not %s", value, got, want)
		}
	}
}

func TestAMapsKeysReachTheBrowserInOneOrder(t *testing.T) {
	type access struct {
		Abilities map[string]string `json:"abilities"`
	}
	abilities := map[string]string{}
	for i := range 40 {
		abilities[fmt.Sprintf("ability %02d", i)] = "Allowed"
	}
	record, err := wire.Record(access{Abilities: abilities})
	if err != nil {
		t.Fatal(err)
	}
	var names []string
	decoder := jsontext.NewDecoder(strings.NewReader(string(record["abilities"])))
	if _, err := decoder.ReadToken(); err != nil {
		t.Fatal(err)
	}
	for decoder.PeekKind() != '}' {
		name, err := decoder.ReadToken()
		if err != nil {
			t.Fatal(err)
		}
		names = append(names, name.String())
		if err := decoder.SkipValue(); err != nil {
			t.Fatal(err)
		}
	}
	if len(names) != 40 || !slices.IsSorted(names) {
		t.Errorf("the abilities reach the browser as %v, not in their keys' order", names)
	}
}
