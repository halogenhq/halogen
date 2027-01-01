package bind

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"os"
	"reflect"
	"strconv"
	"testing"
	"time"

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
	if value, writes, err := importer.Columns[2].Value(" 42 ", schema.Component{}, time.UTC); string(value) != `"42"` || !writes || err != nil {
		t.Errorf("a locale's cell reads as %s (%v, %v), not its text", value, writes, err)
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
		{ImportColumn{Type: reflect.TypeFor[[]*reader]()}, `null, """x"""`, `["null","\"x\""]`, true},
		{ImportColumn{Type: reflect.TypeFor[*string]()}, "  ", `null`, true},
		{ImportColumn{Type: reflect.TypeFor[*string](), IgnoreBlank: true}, "", `null`, false},
		{ImportColumn{Type: reflect.TypeFor[db.JSON[[]string]]()}, "weekly, events,", `["weekly","events"]`, true},
		{ImportColumn{Type: reflect.TypeFor[[]int](), Separator: new(";")}, "1; 2", `[1,2]`, true},
		{ImportColumn{Type: reflect.TypeFor[string](), Cast: func(text string) string { return text + "!" }}, "hi", `"hi!"`, true},
		{ImportColumn{Type: reflect.TypeFor[*int64](), Related: &RelatedTitle{}}, "Rust", `"Rust"`, true},
		{ImportColumn{Related: &RelatedTitle{Several: true}}, `Rust, "Tea, coffee"`, `["Rust","Tea, coffee"]`, true},
		{ImportColumn{Related: &RelatedTitle{Several: true}}, " ", `[]`, true},
		{ImportColumn{Related: &RelatedTitle{Several: true}, IgnoreBlank: true}, "", `[]`, false},
		{ImportColumn{Type: reflect.TypeFor[*bool]()}, "Yes", `true`, true},
	} {
		value, writes, err := test.column.Value(test.cell, schema.Component{}, time.UTC)
		if string(value) != test.want || writes != test.writes || err != nil {
			t.Errorf("%s read %q as %s (%v, %v), want %s (%v)", test.column.Type, test.cell, value, writes, err, test.want, test.writes)
		}
	}
}

func TestABooleanReadsByTheLabelsOfItsField(t *testing.T) {
	radio := schema.Component{Component: "Radio", Props: map[string]jsontext.Value{
		"options": jsontext.Value(`[{"value":"true","label":"Live"},{"value":"false","label":"Draft"}]`),
	}}
	column := ImportColumn{Type: reflect.TypeFor[bool]()}
	for cell, want := range map[string]string{"live": "true", "Draft": "false", "no": "false"} {
		if value, _, err := column.Value(cell, radio, time.UTC); string(value) != want || err != nil {
			t.Errorf("%q reads as %s, %v, not %s", cell, value, err, want)
		}
	}
}

func TestAKeyValueFieldReadsThePairsThatEveryLanguageReads(t *testing.T) {
	var vector struct {
		Pairs []struct {
			Name  string           `json:"name"`
			Field schema.Component `json:"field"`
			Cell  string           `json:"cell"`
			Reads any              `json:"reads"`
		} `json:"pairs"`
	}
	importVectors(t, &vector)
	for _, test := range vector.Pairs {
		column := ImportColumn{Type: reflect.TypeFor[db.JSON[map[string]string]]()}
		if string(test.Field.Props["reorderable"]) == "true" {
			column.Type = reflect.TypeFor[db.JSON[[][2]string]]()
		}
		value, _, err := column.Value(test.Cell, test.Field, time.UTC)
		if err != nil {
			t.Errorf("%s: %v", test.Name, err)
			continue
		}
		var read any
		if err := json.Unmarshal(value, &read); err != nil || !reflect.DeepEqual(read, test.Reads) {
			t.Errorf("%s: %q reads as %s (%v), not %v", test.Name, test.Cell, value, err, test.Reads)
		}
	}
}

func importVectors(t *testing.T, into any) {
	t.Helper()
	raw, err := os.ReadFile("../../../conformance/vectors/imports.json")
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(raw, into); err != nil {
		t.Fatal(err)
	}
}

func TestAHeaderMapsAsEveryLanguageMapsIt(t *testing.T) {
	var vector struct {
		Headers []struct {
			Name   string   `json:"name"`
			Header []string `json:"header"`
			Column struct {
				Name    string   `json:"name"`
				Label   string   `json:"label"`
				Guesses []string `json:"guesses"`
			} `json:"column"`
			Chosen *string `json:"chosen"`
			Reads  any     `json:"reads"`
		} `json:"headers"`
	}
	importVectors(t, &vector)
	for _, test := range vector.Headers {
		column := ImportColumn{Name: test.Column.Name, Label: i18n.LabelOf(test.Column.Label), Guesses: test.Column.Guesses}
		chosen := map[string]*string{}
		if test.Chosen != nil {
			chosen[column.Name] = test.Chosen
		}
		positions, unmapped := (&Importer{Columns: []ImportColumn{column}}).Map(t.Context(), test.Header, chosen)
		var reads any
		if at, ok := positions[column.Name]; ok {
			reads = float64(at)
		}
		if len(unmapped) > 0 && unmapped[0].Repeated != "" {
			reads = "repeated"
		}
		if reads != test.Reads {
			t.Errorf("%s: reads %v, not %v", test.Name, reads, test.Reads)
		}
	}
}

func TestACellReadsAsEveryLanguageReadsIt(t *testing.T) {
	var vector struct {
		Timezone string `json:"timezone"`
		Booleans []struct {
			Cell  string `json:"cell"`
			Reads *bool  `json:"reads"`
		} `json:"booleans"`
		Cells []struct {
			Name    string           `json:"name"`
			Field   schema.Component `json:"field"`
			Cell    string           `json:"cell"`
			Reads   string           `json:"reads"`
			Refused string           `json:"refused"`
		} `json:"cells"`
	}
	importVectors(t, &vector)
	for _, test := range vector.Booleans {
		want := test.Cell
		if test.Reads != nil {
			want = strconv.FormatBool(*test.Reads)
		}
		if got := booleanText(test.Cell); got != want {
			t.Errorf("%q reads as %s, not %s", test.Cell, got, want)
		}
	}
	zone, err := i18n.LoadZone(vector.Timezone)
	if err != nil {
		t.Fatal(err)
	}
	refusals := map[string]string{"amount": "imports.row.not_an_amount", "options": "imports.row.several_options"}
	for _, test := range vector.Cells {
		got, err := CellText(test.Field, test.Cell, zone)
		var key string
		if refused, ok := errors.AsType[*CellRefusal](err); ok {
			key = refused.Key
		} else if err != nil {
			t.Errorf("%s: %v", test.Name, err)
		}
		if got != test.Reads || key != refusals[test.Refused] {
			t.Errorf("%s: %q reads as %q (%s), not %q (%s)", test.Name, test.Cell, got, key, test.Reads, test.Refused)
		}
	}
}
