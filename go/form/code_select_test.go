package form_test

import (
	"encoding/json/v2"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

func TestASelectOfCodesTakesThoseThatItOffers(t *testing.T) {
	for name, test := range map[string]struct {
		build          func(i *issue) *form.Select
		taken, refused []string
	}{
		"time zones": {
			func(i *issue) *form.Select { return form.NewTimeZoneSelect(&i.Status) },
			[]string{"Asia/Ho_Chi_Minh", "Asia/Saigon"}, []string{"Mars/Olympus", "Local", "asia/ho_chi_minh"},
		},
		"countries": {
			func(i *issue) *form.Select { return form.NewCountrySelect(&i.Status) },
			[]string{"VN", "TL"}, []string{"vn", "XX"},
		},
		"currencies": {
			func(i *issue) *form.Select { return form.NewCurrencySelect(&i.Status) },
			[]string{"VND", "VED"}, []string{"vnd", "HRK"},
		},
		"languages": {
			func(i *issue) *form.Select { return form.NewLanguageSelect(&i.Status) },
			[]string{"vi", "en"}, []string{"VI", "pt-BR"},
		},
		"languages that the host names": {
			func(i *issue) *form.Select { return form.NewLanguageSelect(&i.Status).Only("pt-BR", "vi") },
			[]string{"pt-BR", "vi"}, []string{"en", "pt"},
		},
	} {
		bound := mustBindIssue(t, func(i *issue) *form.Form { return form.New(test.build(i)) })
		for _, code := range test.taken {
			if got := messages(t, bound.Inputs[0], code); len(got) != 0 {
				t.Errorf("a select of %s refuses %s: %q", name, code, got)
			}
		}
		for _, code := range test.refused {
			if got := messages(t, bound.Inputs[0], code); len(got) == 0 {
				t.Errorf("a select of %s takes %s", name, code)
			}
		}
	}
}

func TestASelectOfCodesSearchesUnlessTheHostNamesThem(t *testing.T) {
	for name, test := range map[string]struct {
		build     func(i *issue) *form.Select
		searches  bool
		preferred []string
	}{
		"every country": {func(i *issue) *form.Select { return form.NewCountrySelect(&i.Keywords).Preferred("VN") }, true, []string{"VN"}},
		"two countries": {func(i *issue) *form.Select { return form.NewCountrySelect(&i.Keywords).Only("VN", "SG") }, false, nil},
		"two of them, searched": {
			func(i *issue) *form.Select { return form.NewCountrySelect(&i.Keywords).Searchable().Only("VN", "SG") }, true, nil,
		},
		"several languages": {func(i *issue) *form.Select { return form.NewLanguageSelect(&i.Channels).Multiple() }, true, nil},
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
