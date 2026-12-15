package bind

import (
	"reflect"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/i18n"
)

func TestAnImportMapsTheFilesHeadersToItsColumns(t *testing.T) {
	importer := &Importer{Columns: []ImportColumn{
		{Name: "email", Label: i18n.LabelOf("Email"), Required: true, Guesses: []string{"E-mail"}},
		{Name: "first_name", Label: i18n.LabelOf("First name"), Required: true},
		{Name: "locale", Label: i18n.LabelOf("Locale")},
	}}
	header := []string{" e-mail ", "Locale", "Name"}

	positions, missing := importer.Map(t.Context(), header, nil)
	if want := map[string]int{"email": 0, "locale": 1}; !reflect.DeepEqual(positions, want) {
		t.Errorf("guessed %v, want %v", positions, want)
	}
	if len(missing) != 1 || missing[0].Name != "first_name" {
		t.Errorf("missing %v, want first_name", missing)
	}

	name := "Name"
	positions, missing = importer.Map(t.Context(), header, map[string]*string{"first_name": &name, "locale": nil})
	if want := map[string]int{"email": 0, "first_name": 2}; !reflect.DeepEqual(positions, want) || len(missing) != 0 {
		t.Errorf("mapped %v and missed %v, want %v", positions, missing, want)
	}
}

func TestAnImportColumnReadsACellAsItsFieldsValue(t *testing.T) {
	semicolon := ";"
	for _, test := range []struct {
		column ImportColumn
		cell   string
		want   string
		writes bool
	}{
		{ImportColumn{Type: reflect.TypeFor[string]()}, " Ann ", `"Ann"`, true},
		{ImportColumn{Type: reflect.TypeFor[*int]()}, "42", `42`, true},
		{ImportColumn{Type: reflect.TypeFor[int]()}, "forty", `"forty"`, true},
		{ImportColumn{Type: reflect.TypeFor[*string]()}, "  ", `null`, true},
		{ImportColumn{Type: reflect.TypeFor[*string](), IgnoreBlank: true}, "", `null`, false},
		{ImportColumn{Type: reflect.TypeFor[db.JSON[[]string]]()}, "weekly, events,", `["weekly","events"]`, true},
		{ImportColumn{Type: reflect.TypeFor[[]int](), Separator: &semicolon}, "1; 2", `[1,2]`, true},
		{ImportColumn{Type: reflect.TypeFor[string](), Cast: func(text string) string { return text + "!" }}, "hi", `"hi!"`, true},
		{ImportColumn{Type: reflect.TypeFor[*int64](), Related: &RelatedTitle{}}, "Rust", `"Rust"`, true},
	} {
		value, writes := test.column.Value(test.cell)
		if string(value) != test.want || writes != test.writes {
			t.Errorf("%s read %q as %s (%v), want %s (%v)", test.column.Type, test.cell, value, writes, test.want, test.writes)
		}
	}
}
