package wire_test

import (
	"encoding/json/jsontext"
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

func TestAMapsKeysReachTheBrowserInOrder(t *testing.T) {
	type access struct {
		Abilities map[string]string `json:"abilities"`
	}
	abilities := map[string]string{}
	for _, name := range []string{"tags", "posts", "comments", "Archived posts", "categories", "staff", "The Forge"} {
		abilities[name+" · view_any"] = "Allowed"
	}
	const want = `{"Archived posts · view_any":"Allowed","The Forge · view_any":"Allowed","categories · view_any":"Allowed","comments · view_any":"Allowed","posts · view_any":"Allowed","staff · view_any":"Allowed","tags · view_any":"Allowed"}`
	record, err := wire.Record(access{abilities})
	if err != nil {
		t.Fatal(err)
	}
	if got := string(record["abilities"]); got != want {
		t.Errorf("the keys reach the browser as %s, not %s", got, want)
	}
	written, err := wire.NewWriter().Attribute(access{abilities}, "abilities")
	if err != nil {
		t.Fatal(err)
	}
	if string(written) != want {
		t.Errorf("a list's row writes the keys as %s, not %s", written, want)
	}
}
