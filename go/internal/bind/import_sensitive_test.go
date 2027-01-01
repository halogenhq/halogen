package bind

import (
	"encoding/json/jsontext"
	"reflect"
	"testing"
	"time"

	"halogenhq.dev/halogen/schema"
)

func TestAReasonLeavesOutWhatASensitiveColumnHolds(t *testing.T) {
	amount := schema.Component{Component: "TextInput", Props: map[string]jsontext.Value{"currency": jsontext.Value(`"USD"`), "minorUnits": jsontext.Value("true")}}
	texts := ImportColumn{}.Spellings(" 12.50", amount, time.UTC)
	texts = append(texts, ImportColumn{}.Spellings("2026-12-07 16:05Z", schema.Component{Component: "DateTimePicker"}, time.UTC)...)
	texts = append(texts, ImportColumn{Type: reflect.TypeFor[[]string]()}.Spellings(`go, rust, "c, d"`, schema.Component{Component: "TagsInput"}, time.UTC)...)
	texts = append(texts, ImportColumn{}.Spellings("", amount, time.UTC)...)
	for reason, want := range map[string]string{
		`"12.50" in the Reads column isn't an amount`:     `"•••" in the Reads column isn't an amount`,
		"It must be more than 12.50 USD.":                 "It must be more than •••.",
		"It must be more than 1250, or 12.5.":             "It must be more than •••, or •••.",
		"c, d is taken.":                                  "••• is taken.",
		"2026-12-07 can't be picked.":                     "••• can't be picked.",
		"rust is taken, and Ann keeps 112.50 rusty tags.": "••• is taken, and Ann keeps 112.50 rusty tags.",
	} {
		if got := Conceal(reason, texts); got != want {
			t.Errorf("%q reads %q, not %q", reason, got, want)
		}
	}
}
