package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"
)

type feedItem struct {
	SKU     string           `json:"sku"`
	Price   numeric.Decimal  `json:"price"`
	Sale    *numeric.Decimal `json:"sale"`
	Updated time.Time        `json:"updated"`
	Extra   *jsontext.Value  `json:"extra"`
}

type gatewayKey struct {
	Key form.Secret `json:"key"`
}

func TestASecretIsDescribedAsTextThatNoReadReturns(t *testing.T) {
	properties, _ := typeSchema(reflect.TypeFor[gatewayKey]())["properties"].(map[string]any)
	described, err := json.Marshal(properties["key"], json.Deterministic(true))
	if err != nil || string(described) != `{"type":"string","writeOnly":true}` {
		t.Errorf("a secret reads %s: %v", described, err)
	}
}

func TestAProgramNeitherReadsNorRunsWhatAsksForAFile(t *testing.T) {
	type handover struct {
		Signature string   `json:"signature"`
		Note      string   `json:"note"`
		Photos    []string `json:"photos"`
	}
	action := func(build func(in *handover) []form.Component) *bind.Action {
		probe, in := bind.NewProbe[handover]()
		probe.AllowUploads()
		bound, err := form.New(build(in)...).BindForm(probe)
		if err != nil {
			t.Fatal(err)
		}
		return &bind.Action{Inputs: bound.Inputs}
	}
	signature := func(in *handover) *form.CustomField {
		return form.NewCustomField(&in.Signature, "SignaturePad").Uploads(form.NewFileRules().Image())
	}

	signed := action(func(in *handover) []form.Component {
		return []form.Component{signature(in).Required(), form.NewTextInput(&in.Note)}
	})
	write, _ := writeSchemaOf(signed.Inputs, nil, bind.Access{}, nil, schema.OperationCreate)
	if _, ok := write.properties["note"]; !ok || len(write.properties) != 1 || len(write.required) != 0 {
		t.Errorf("the action takes %v and requires %v", write.properties, write.required)
	}
	for name, test := range map[string]struct {
		action *bind.Action
		runs   bool
	}{
		"a required custom field": {signed, false},
		"a required file": {action(func(in *handover) []form.Component {
			return []form.Component{form.NewFileUpload(&in.Photos).Required()}
		}), false},
		"values to reveal":         {&bind.Action{Reveals: true}, false},
		"an optional custom field": {action(func(in *handover) []form.Component { return []form.Component{signature(in)} }), true},
	} {
		if err := refuseProgramRun(t.Context(), test.action); (err == nil) != test.runs {
			t.Errorf("%s: the run answers %v", name, err)
		}
	}
}

type webhook struct {
	URL        string      `json:"url"`
	SigningKey form.Secret `json:"signing_key"`
}

type payments struct {
	Gateway      gatewayKey             `json:"gateway"`
	FallbackKey  *form.Secret           `json:"fallback_key"`
	Webhooks     []webhook              `json:"webhooks"`
	KeysByRegion map[string]form.Secret `json:"keys_by_region"`
}

// writeOnly collects the paths whose schema is writeOnly, as a store walks them to find the secrets it encrypts.
func writeOnly(schema map[string]any, path string, found map[string]bool) {
	if schema["writeOnly"] == true {
		found[path] = true
	}
	if properties, ok := schema["properties"].(map[string]any); ok {
		for name, property := range properties {
			if nested, ok := property.(map[string]any); ok {
				writeOnly(nested, path+"."+name, found)
			}
		}
	}
	if items, ok := schema["items"].(map[string]any); ok {
		writeOnly(items, path+"[]", found)
	}
	if values, ok := schema["additionalProperties"].(map[string]any); ok {
		writeOnly(values, path+"{}", found)
	}
	if branches, ok := schema["anyOf"].([]any); ok {
		for _, branch := range branches {
			if nested, ok := branch.(map[string]any); ok {
				writeOnly(nested, path, found)
			}
		}
	}
}

func TestASecretIsWriteOnlyAtAnyDepthOfAValue(t *testing.T) {
	found := map[string]bool{}
	writeOnly(typeSchema(reflect.TypeFor[payments]()), "", found)
	for _, path := range []string{".gateway.key", ".fallback_key", ".webhooks[].signing_key", ".keys_by_region{}"} {
		if !found[path] {
			t.Errorf("the schema leaves %s readable: %v", path, found)
		}
	}
}

func TestARepresentationDescribesTheJSONThatItsTypesWrite(t *testing.T) {
	properties, _ := typeSchema(reflect.TypeFor[feedItem]())["properties"].(map[string]any)
	for name, want := range map[string]string{
		"sku":     `{"type":"string"}`,
		"price":   `{"type":"string"}`,
		"sale":    `{"type":["null","string"]}`,
		"updated": `{"format":"date-time","type":"string"}`,
		"extra":   `{"type":["null","boolean","object","array","number","string"]}`,
	} {
		described, err := json.Marshal(properties[name], json.Deterministic(true))
		if err != nil || string(described) != want {
			t.Errorf("%s reads %s, not %s: %v", name, described, want, err)
		}
	}
}

func TestAnAttributeIsDescribedAsAProgramReadsIt(t *testing.T) {
	for name, test := range map[string]struct {
		described map[string]any
		want      string
	}{
		"a number that JavaScript holds": {readSchema(reflect.TypeFor[int16]()), `{"maximum":32767,"minimum":-32768,"type":"integer"}`},
		"a number past it":               {readSchema(reflect.TypeFor[int64]()), `{"type":["integer","string"]}`},
		"a key that may be null":         {readSchema(reflect.TypeFor[*int64]()), `{"type":["null","integer","string"]}`},
		"one related record's column":    {entrySchema(bind.Entry{Relations: []bind.Relation{{Name: "author"}}, Type: reflect.TypeFor[string]()}), `{"type":["null","string"]}`},
		"related records themselves":     {entrySchema(bind.Entry{Relations: []bind.Relation{{Name: "comments"}}}), `{}`},
		"a count":                        {entrySchema(bind.Entry{Aggregate: &bind.Aggregate{Fn: "count"}}), `{"minimum":0,"type":"integer"}`},
		"a sum":                          {entrySchema(bind.Entry{Aggregate: &bind.Aggregate{Fn: "sum"}}), `{"type":["number","string","null"]}`},
		"a maximum":                      {entrySchema(bind.Entry{Aggregate: &bind.Aggregate{Fn: "max", Field: bind.Field{Type: reflect.TypeFor[*string]()}}}), `{"type":["null","string"]}`},
		"a minimum":                      {entrySchema(bind.Entry{Aggregate: &bind.Aggregate{Fn: "min", Field: bind.Field{Type: reflect.TypeFor[*int64]()}}}), `{"type":["null","integer","string"]}`},
		"a function's value":             {entrySchema(bind.Entry{Name: "word_count"}), `null`},
	} {
		described, err := json.Marshal(test.described, json.Deterministic(true), json.FormatNilMapAsNull(true))
		if err != nil || string(described) != test.want {
			t.Errorf("%s reads %s, not %s: %v", name, described, test.want, err)
		}
	}
}

type shelf struct {
	Plan  string `json:"plan"`
	Stage string `json:"stage"`
}

var shelfWords = langtest.Words{"Plan": "Kế hoạch", "Calendar": "Lịch", "Planned": "Đã lên kế hoạch"}

func TestAWritesChoicesReadInTheRequestsLocale(t *testing.T) {
	probe, s := bind.NewProbe[shelf]()
	bound, err := form.New(
		form.NewSelect(&s.Plan).Label("Plan").
			Options(form.Option("calendar", i18n.LabelOf("Calendar")), form.Option("draft", "Draft")),
		form.NewSelect(&s.Stage).
			OptionGroups(form.NewOptionGroup("Planned", form.Option("calendar", i18n.LabelOf("Calendar")), form.Option("archived", "Archived"))).
			DisabledOptions("archived"),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	described := func(locale string) []string {
		adjusted, err := bind.Adjust(shelfWords.In(t, locale), bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		write, _ := writeSchemaOf(bound.Inputs, fieldProps(adjusted.Components), bind.Access{}, nil, schema.OperationCreate)
		var words []string
		for _, column := range []string{"plan", "stage"} {
			property, _ := write.properties[column].(map[string]any)
			if title, ok := property["title"].(string); ok {
				words = append(words, column+": "+title)
			}
			choices, _ := property["oneOf"].([]any)
			for _, choice := range choices {
				choice, _ := choice.(map[string]any)
				words = append(words, fmt.Sprintf("%v: %v", choice["const"], choice["title"]))
			}
		}
		return words
	}
	if got := described("en"); !slices.Equal(got, []string{"plan: Plan", "calendar: Calendar", "draft: Draft", "stage: Stage", "calendar: Calendar"}) {
		t.Errorf("the write takes %q in en", got)
	}
	if got := described("vi"); !slices.Equal(got, []string{"plan: Kế hoạch", "calendar: Lịch", "draft: Draft", "stage: Stage", "calendar: Lịch"}) {
		t.Errorf("the write takes %q in vi", got)
	}
}

type press struct {
	Country   string             `json:"country"`
	Printed   *string            `json:"printed"`
	Languages db.JSON[[]string]  `json:"languages"`
	Spoken    *db.JSON[[]string] `json:"spoken"`
	Channels  *db.JSON[[]string] `json:"channels"`
	Phone     *string            `json:"phone"`
}

func TestAWriteSaysWhichCodesAndNumbersItTakes(t *testing.T) {
	probe, p := bind.NewProbe[press]()
	bound, err := form.New(
		form.NewCountrySelect(&p.Country).HelperText("Where it prints."),
		form.NewCountrySelect(&p.Printed).Only("VN", "SG"),
		form.NewLanguageSelect(&p.Languages).Multiple().Only("vi", "en"),
		form.NewLanguageSelect(&p.Spoken).Multiple().Only("vi", "en"),
		form.NewCheckboxList(&p.Channels).Options(form.Option("web", "Web")),
		form.NewPhoneInput(&p.Phone).HelperText("The front desk."),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	write, _ := writeSchemaOf(bound.Inputs, fieldProps(bound.Schema.Components), bind.Access{}, nil, schema.OperationCreate)
	for column, want := range map[string]string{
		"country":   `{"description":"Where it prints. An ISO 3166-1 country code, such as VN.","title":"Country","type":"string"}`,
		"printed":   `{"description":"An ISO 3166-1 country code, such as VN.","enum":["VN","SG",null],"title":"Printed","type":["null","string"]}`,
		"languages": `{"default":[],"description":"A BCP 47 language tag, such as vi.","items":{"enum":["vi","en"],"type":"string"},"title":"Languages","type":"array"}`,
		"spoken":    `{"default":[],"description":"A BCP 47 language tag, such as vi.","items":{"enum":["vi","en"],"type":"string"},"title":"Spoken","type":["null","array"]}`,
		"phone":     `{"description":"The front desk. A phone number in E.164, such as +842438260199.","title":"Phone","type":["null","string"]}`,
		"channels":  `{"default":[],"items":{"oneOf":[{"const":"web","title":"Web"}]},"title":"Channels","type":["null","array"]}`,
	} {
		got, err := json.Marshal(write.properties[column], json.Deterministic(true))
		if err != nil || string(got) != want {
			t.Errorf("the write takes %s as %s, not %s: %v", column, got, want, err)
		}
	}
}

func TestAnItemsFieldIsDescribedToThoseWhoSeeItAlone(t *testing.T) {
	deny := &bind.Ability{Allows: func(context.Context) (bool, error) { return false, nil }}
	speakers := bind.Input{Field: bind.Field{Column: "speakers"}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: []bind.Input{
		{Field: bind.Field{Column: "name", Type: reflect.TypeFor[string]()}},
		{Field: bind.Field{Column: "email", Type: reflect.TypeFor[string]()}, VisibleFor: deny},
	}}}}}
	access, err := bind.ResolveAccess(t.Context(), []bind.Input{speakers})
	if err != nil {
		t.Fatal(err)
	}
	for _, seen := range []struct {
		access bind.Access
		email  bool
	}{{bind.Access{}, true}, {access, false}} {
		item, _ := fieldSchema(speakers, nil, seen.access)["items"].(map[string]any)
		fields, _ := item["properties"].(map[string]any)
		if _, email := fields["email"]; email != seen.email || fields["name"] == nil {
			t.Errorf("a speaker is described as %v", fields)
		}
	}
}

func TestADateFilterIsDescribedWithItsRangesAndDays(t *testing.T) {
	shown, err := schema.FilterOf(schema.BuiltinFilter{DateFilter: &schema.DateFilter{FilterBase: schema.FilterBase{Name: "created_at"}}})
	if err != nil {
		t.Fatal(err)
	}
	described, err := exposed{}.filterSchema(bind.Filter{}, shown, nil)
	if err != nil {
		t.Fatal(err)
	}
	encoded, err := json.Marshal(described["anyOf"])
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{`"last_7_days"`, `"this_quarter"`, `\\.\\.`} {
		if !strings.Contains(string(encoded), want) {
			t.Errorf("the filter's schema lacks %s: %s", want, encoded)
		}
	}
}
