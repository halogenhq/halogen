package form_test

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"os"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// Every language's select of codes boots and takes what the shared cases say.
func TestASelectOfCodesAnswersTheSharedCases(t *testing.T) {
	file, err := os.ReadFile("../../conformance/vectors/code-cases.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Cases []struct {
			Name        string          `json:"name"`
			Kind        schema.CodeKind `json:"kind"`
			Only        []string        `json:"only"`
			Preferred   []string        `json:"preferred"`
			Default     *string         `json:"default"`
			DefaultFunc *string         `json:"defaultFunc"`
			Boots       *bool           `json:"boots"`
			Takes       []string        `json:"takes"`
			Refuses     []string        `json:"refuses"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	for _, test := range vectors.Cases {
		bound, err := bindIssue(t, func(i *issue) *form.Form {
			build := map[schema.CodeKind]func(*string) *form.Select{
				schema.CodeKindTimeZone: form.NewTimeZoneSelect[string],
				schema.CodeKindCountry:  form.NewCountrySelect[string],
				schema.CodeKindCurrency: form.NewCurrencySelect[string],
				schema.CodeKindLanguage: form.NewLanguageSelect[string],
			}[test.Kind](&i.Status)
			if len(test.Only) > 0 {
				build.Only(test.Only[0], test.Only[1:]...)
			}
			if len(test.Preferred) > 0 {
				build.Preferred(test.Preferred[0], test.Preferred[1:]...)
			}
			if test.Default != nil {
				build.Default(*test.Default)
			}
			if test.DefaultFunc != nil {
				build.DefaultFunc(func(context.Context) (string, error) { return *test.DefaultFunc, nil })
			}
			return form.New(build)
		})
		if boots := test.Boots == nil || *test.Boots; boots != (err == nil) {
			t.Errorf("%s boots with %v", test.Name, err)
		}
		if err != nil {
			continue
		}
		write := func(operation schema.Operation, values map[string]jsontext.Value) (string, error) {
			checked, err := validate.Check(t.Context(), validate.Form{Inputs: bound.Inputs, Operation: operation, Values: values, Whole: true})
			if err != nil {
				return "", err
			}
			return checked.Wire.Elem().Field(0).String(), nil
		}
		for _, operation := range []schema.Operation{schema.OperationCreate, schema.OperationEdit} {
			for _, code := range test.Takes {
				if got, err := write(operation, map[string]jsontext.Value{"status": mustJSON(t, code)}); err != nil || got != code {
					t.Errorf("%s: %s of %q writes %q, with %v", test.Name, operation, code, got, err)
				}
			}
			for _, code := range test.Refuses {
				if got, err := write(operation, map[string]jsontext.Value{"status": mustJSON(t, code)}); err == nil {
					t.Errorf("%s: %s of %q writes %q", test.Name, operation, code, got)
				}
			}
		}
		start := cmp.Or(test.Default, test.DefaultFunc)
		if start == nil {
			continue
		}
		got, err := write(schema.OperationCreate, map[string]jsontext.Value{})
		if refused := slices.Contains(test.Refuses, *start); refused != (err != nil) || !refused && got != *start {
			t.Errorf("%s: a create that leaves it out writes %q, with %v", test.Name, got, err)
		}
	}
}

func TestASelectOfCodesSearchesUnlessTheHostNamesThem(t *testing.T) {
	for name, test := range map[string]struct {
		build     func(i *issue) *form.Select
		searches  bool
		preferred []string
	}{
		"every country": {func(i *issue) *form.Select { return form.NewCountrySelect(&i.Keywords).Preferred("VN", "VN") }, true, []string{"VN"}},
		"two countries": {func(i *issue) *form.Select { return form.NewCountrySelect(&i.Keywords).Only("VN", "SG") }, false, nil},
		"two of them, searched": {
			func(i *issue) *form.Select { return form.NewCountrySelect(&i.Keywords).Searchable().Only("VN", "SG") }, true, nil,
		},
		"several languages":      {func(i *issue) *form.Select { return form.NewLanguageSelect(&i.Channels).Multiple() }, true, nil},
		"several, by its column": {func(i *issue) *form.Select { return form.NewLanguageSelect(&i.Channels) }, true, nil},
	} {
		bound := mustBindIssue(t, func(i *issue) *form.Form { return form.New(test.build(i)) })
		var shown schema.BuiltinComponent
		if err := json.Unmarshal(mustJSON(t, bound.Schema.Components[0]), &shown); err != nil {
			t.Fatal(err)
		}
		if got := shown.Select.Searchable != nil && *shown.Select.Searchable; got != test.searches {
			t.Errorf("a select of %s searches: %v", name, got)
		}
		if got := shown.Select.OptionsSource.Preferred; !slices.Equal(got, test.preferred) {
			t.Errorf("a select of %s prefers %q", name, got)
		}
		if got := shown.Select.Multiple != nil && *shown.Select.Multiple; got != strings.HasPrefix(name, "several") {
			t.Errorf("a select of %s chooses several: %v", name, got)
		}
	}
}

func TestASelectOfCodesFailsToBindWhatItCantOffer(t *testing.T) {
	for want, build := range map[string]func(i *issue) *form.Select{
		`the status select offers "vn", which isn't an ISO 3166-1 country code`: func(i *issue) *form.Select { return form.NewCountrySelect(&i.Status).Only("vn") },
		`the status select prefers "SG", which it doesn't offer`: func(i *issue) *form.Select {
			return form.NewCountrySelect(&i.Status).Only("VN").Preferred("SG")
		},
		"the track_opens select writes a code, which its column, of type bool, can't hold": func(i *issue) *form.Select { return form.NewCurrencySelect(&i.TrackOpens) },
		"the status select disables options, which are the codes of a standard": func(i *issue) *form.Select {
			return form.NewTimeZoneSelect(&i.Status).DisabledOptions("UTC")
		},
		"the status select needs one source of options": func(i *issue) *form.Select {
			return form.NewLanguageSelect(&i.Status).Options(form.Option("vi", "Vietnamese"))
		},
		"the status select calls Preferred, which names codes of NewTimeZoneSelect": func(i *issue) *form.Select {
			return form.NewSelect(&i.Status).Options(form.Option("VN", "Vietnam")).Preferred("VN")
		},
	} {
		if _, err := bindIssue(t, func(i *issue) *form.Form { return form.New(build(i)) }); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the error doesn't say %q: %v", want, err)
		}
	}
}
