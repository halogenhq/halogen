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
