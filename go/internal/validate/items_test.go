package validate_test

import (
	"encoding/json/jsontext"
	"errors"
	"net/http"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
)

func TestAListOverTheItemsItProcessesIsA413(t *testing.T) {
	inputs := []bind.Input{
		{Field: bind.Field{Column: "title"}},
		{Field: bind.Field{Column: "speakers"}, Items: &bind.Items{MaxItemsForProcessing: new(2)}},
		{Field: bind.Field{Column: "agenda"}, Items: &bind.Items{}},
	}
	two := []any{map[string]any{}, map[string]any{}}
	if err := validate.ItemsForProcessing(inputs, map[string]any{"speakers": two, "agenda": append(two, two...)}); err != nil {
		t.Errorf("a list at its cap and one without a cap fail with %v", err)
	}

	err := validate.ItemsForProcessing(inputs, map[string]any{"speakers": append(two, "third")})
	failure, ok := errors.AsType[*web.Error](err)
	if !ok || failure.Status != http.StatusRequestEntityTooLarge || failure.Message != "The `speakers` field processes at most 2 items." {
		t.Errorf("a list past its cap fails with %#v", err)
	}
}

func TestAListInAnotherListsItemsKeepsItsOwnCap(t *testing.T) {
	links := []bind.Input{{Field: bind.Field{Column: "links"}, Items: &bind.Items{MaxItemsForProcessing: new(1)}}}
	inputs := []bind.Input{
		{Field: bind.Field{Column: "speakers"}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: links}}}},
		{Field: bind.Field{Column: "sections"}, Items: &bind.Items{Blocks: true, Kinds: []bind.ItemKind{{Block: "sponsor", Inputs: links}}}},
	}
	one := map[string]any{"links": []any{"a"}}
	two := map[string]any{"links": []any{"a", "b"}}
	for name, test := range map[string]struct {
		values map[string]any
		fits   bool
	}{
		"a link each":               {map[string]any{"speakers": []any{one, one}}, true},
		"two links of a speaker":    {map[string]any{"speakers": []any{one, two}}, false},
		"two links of a sponsor":    {map[string]any{"sections": []any{map[string]any{"type": "sponsor", "data": two}}}, false},
		"a block of another type":   {map[string]any{"sections": []any{map[string]any{"type": "quote", "data": two}}}, true},
		"items that aren't objects": {map[string]any{"speakers": []any{"one"}, "sections": []any{nil}}, true},
	} {
		err := validate.ItemsForProcessing(inputs, test.values)
		if failure, ok := errors.AsType[*web.Error](err); test.fits != (err == nil) || err != nil && (!ok || failure.Status != http.StatusRequestEntityTooLarge) {
			t.Errorf("%s: the cap fails with %v", name, err)
		}
	}
}

func TestTheErrorOverABlocksMostNamesItInTheRequestsLocale(t *testing.T) {
	type sponsor struct {
		Name string `json:"name"`
	}
	type block struct {
		Type string         `json:"type"`
		Data jsontext.Value `json:"data"`
	}
	type letter struct {
		Sections db.JSON[[]block] `json:"sections"`
	}
	catalog := i18n.NewCatalog("forge", "sponsor").
		Messages("en", []byte(`{"sponsor": "Sponsor"}`)).
		Messages("vi", []byte(`{"sponsor": "Nhà tài trợ"}`))
	probe, l := bind.NewProbe[letter]()
	bound, err := form.New(form.NewBuilder(&l.Sections).
		Block(form.NewBuilderBlock("sponsor", func(s *sponsor) []form.Component {
			return []form.Component{form.NewTextInput(&s.Name)}
		}).Label(catalog.Label("sponsor")).MaxItems(1))).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	for locale, want := range map[string]string{
		"en": "The sections field holds at most 1 Sponsor block.",
		"vi": "The sections field holds at most 1 Nhà tài trợ block.",
	} {
		values := sent(t, `{"sections":[{"type":"sponsor","data":{"name":"Ferris"}},{"type":"sponsor","data":{"name":"Gopher"}}]}`)
		_, err := modal[letter](i18n.WithLocale(run("").Context(), locale), values, bound.Inputs)
		invalid, ok := errors.AsType[*web.InputError](err)
		if !ok {
			t.Fatalf("a second sponsor answers %v", err)
		}
		if len(invalid.Fields) != 1 || invalid.Fields[0].Field != "sections" || invalid.Fields[0].Messages[0] != want {
			t.Errorf("a second sponsor fails with %+v in %s", invalid.Fields, locale)
		}
	}
}
