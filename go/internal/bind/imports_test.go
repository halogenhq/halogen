package bind

import (
	"reflect"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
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

	positions, missing = importer.Map(t.Context(), header, map[string]*string{"first_name": new("Name"), "locale": nil})
	if want := map[string]int{"email": 0, "first_name": 2}; !reflect.DeepEqual(positions, want) || len(missing) != 0 {
		t.Errorf("mapped %v and missed %v, want %v", positions, missing, want)
	}
}

func TestATranslatableImportColumnReadsAColumnOfTheFileForEachContentLocale(t *testing.T) {
	locales := []schema.ContentLocale{{Code: "en", Label: "English"}, {Code: "vi", Label: "Vietnamese"}}
	importer := (&Importer{Columns: []ImportColumn{
		{Name: "name", Label: i18n.LabelOf("Name")},
		{Name: "summary", Label: i18n.LabelOf("Summary"), Required: true, Example: new("Soft linen"), Translatable: true, Type: reflect.TypeFor[db.JSON[any]]()},
	}}).InLocales(locales)

	var names []string
	var required []bool
	for _, column := range importer.Columns {
		names, required = append(names, column.Name), append(required, column.Required)
	}
	if want := []string{"name", "summary_en", "summary_vi"}; !reflect.DeepEqual(names, want) {
		t.Fatalf("the columns are %v, not %v", names, want)
	}
	if want := []bool{false, true, false}; !reflect.DeepEqual(required, want) {
		t.Errorf("the required columns are %v, not %v: the field requires the first locale", required, want)
	}
	if importer.Columns[2].Example != nil || importer.Columns[1].Field != "summary" || importer.Columns[2].Locale.Code != "vi" {
		t.Errorf("the Vietnamese column is %+v", importer.Columns[2])
	}
	if labels, want := importer.Labels(t.Context()), []string{"Name", "Summary (English)", "Summary (Vietnamese)"}; !reflect.DeepEqual(labels, want) {
		t.Errorf("the labels are %v, not %v", labels, want)
	}

	positions, missing := importer.Map(t.Context(), []string{"Name", "Summary (Vietnamese)", "summary_en"}, nil)
	if want := map[string]int{"name": 0, "summary_en": 2, "summary_vi": 1}; !reflect.DeepEqual(positions, want) || len(missing) != 0 {
		t.Errorf("mapped %v and missed %v, not %v", positions, missing, want)
	}
	if value, writes := importer.Columns[2].Value(" 42 "); string(value) != `"42"` || !writes {
		t.Errorf("a locale's cell reads as %s (%v), not its text", value, writes)
	}
}

type reader string

func TestAnImportColumnReadsACellAsItsFieldsValue(t *testing.T) {
	for _, test := range []struct {
		column ImportColumn
		cell   string
		want   string
		writes bool
	}{
		{ImportColumn{Type: reflect.TypeFor[string]()}, " Ann ", `"Ann"`, true},
		{ImportColumn{Type: reflect.TypeFor[*int]()}, "42", `42`, true},
		{ImportColumn{Type: reflect.TypeFor[int]()}, "forty", `"forty"`, true},
		{ImportColumn{Type: reflect.TypeFor[*int]()}, "null", `"null"`, true},
		{ImportColumn{Type: reflect.TypeFor[string]()}, "null", `"null"`, true},
		{ImportColumn{Type: reflect.TypeFor[*reader]()}, `"Heroes"`, `"\"Heroes\""`, true},
		{ImportColumn{Type: reflect.TypeFor[string]()}, `"a\nb"`, `"\"a\\nb\""`, true},
		{ImportColumn{Type: reflect.TypeFor[[]*reader]()}, `null, "x"`, `["null","\"x\""]`, true},
		{ImportColumn{Type: reflect.TypeFor[*string]()}, "  ", `null`, true},
		{ImportColumn{Type: reflect.TypeFor[*string](), IgnoreBlank: true}, "", `null`, false},
		{ImportColumn{Type: reflect.TypeFor[db.JSON[[]string]]()}, "weekly, events,", `["weekly","events"]`, true},
		{ImportColumn{Type: reflect.TypeFor[[]int](), Separator: new(";")}, "1; 2", `[1,2]`, true},
		{ImportColumn{Type: reflect.TypeFor[string](), Cast: func(text string) string { return text + "!" }}, "hi", `"hi!"`, true},
		{ImportColumn{Type: reflect.TypeFor[*int64](), Related: &RelatedTitle{}}, "Rust", `"Rust"`, true},
	} {
		value, writes := test.column.Value(test.cell)
		if string(value) != test.want || writes != test.writes {
			t.Errorf("%s read %q as %s (%v), want %s (%v)", test.column.Type, test.cell, value, writes, test.want, test.writes)
		}
	}
}
