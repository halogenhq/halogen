package halogen_test

import (
	"context"
	"encoding/json/jsontext"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

type journey struct {
	Name     string                  `json:"name"`
	Country  string                  `json:"country"`
	Cities   db.JSON[[]string]       `json:"cities"`
	Stays    db.JSON[[]stay]         `json:"stays"`
	Sections db.JSON[[]journeyBlock] `json:"sections"`
}

type stay struct {
	Anywhere bool   `json:"anywhere"`
	Country  string `json:"country"`
	City     string `json:"city"`
}

type journeyBlock struct {
	Type string         `json:"type"`
	Data jsontext.Value `json:"data"`
}

type journeys struct{ rows []journey }

func (*journeys) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}}
}

func (s *journeys) Records(context.Context, halogen.SourceQuery, *staffer) (halogen.SourcePage[journey], error) {
	return halogen.SourcePage[journey]{Rows: s.rows, Total: new(len(s.rows))}, nil
}

func (s *journeys) Find(_ context.Context, key string, _ *staffer) (*journey, error) {
	for i := range s.rows {
		if s.rows[i].Name == key {
			return &s.rows[i], nil
		}
	}

	return nil, nil
}

func (s *journeys) Create(_ context.Context, data *form.FormData[journey], _ *staffer) (*journey, error) {
	s.rows = append(s.rows, *data.Record())

	return data.Record(), nil
}

func (s *journeys) Update(ctx context.Context, key, _ string, data *form.FormData[journey], user *staffer) (halogen.Stored[journey], error) {
	found, err := s.Find(ctx, key, user)
	if found == nil || err != nil {
		return halogen.Stored[journey]{}, err
	}
	if stays, ok := data.Get(&data.Record().Stays); ok {
		found.Stays = stays
	}

	return halogen.Stored[journey]{Record: found}, nil
}

// Each field that chooses a city among those of the item's country.
var cityFields = map[string]func(s *stay) form.Component{
	"Select": func(s *stay) form.Component {
		return form.NewSelect(&s.City).OptionsFunc(citiesOf, &s.Country).HiddenWhen(form.Field(&s.Anywhere).IsTrue())
	},
	"Radio": func(s *stay) form.Component {
		return form.NewRadio(&s.City).OptionsFunc(citiesOf, &s.Country).HiddenWhen(form.Field(&s.Anywhere).IsTrue())
	},
	"ToggleButtons": func(s *stay) form.Component {
		return form.NewToggleButtons(&s.City).OptionsFunc(citiesOf, &s.Country).HiddenWhen(form.Field(&s.Anywhere).IsTrue())
	},
}

// The stored stay in Atlantis is one that the options lack.
func TestADependentChoiceInAnItemTakesTheOptionsOfItsOwnItem(t *testing.T) {
	for name, city := range cityFields {
		t.Run(name, func(t *testing.T) { testDependentItems(t, city) })
	}
}

func testDependentItems(t *testing.T, city func(s *stay) form.Component) {
	stayFields := func(s *stay) []form.Component {
		return []form.Component{form.NewToggle(&s.Anywhere), form.NewTextInput(&s.Country), city(s)}
	}
	store := &journeys{rows: []journey{{Name: "north", Stays: db.JSON[[]stay]{V: []stay{{Country: "vn", City: "han"}, {Country: "vn", City: "atlantis"}}}}}}
	allowed := func(context.Context, *staffer) error { return nil }
	each := func(*journey) auth.Ability[staffer] { return allowed }
	all := func() auth.Ability[staffer] { return allowed }
	panel := halogen.NewPanel("admin", all).Renderer(halogentest.NewFixtureRenderer()).Resources(
		halogen.NewStoreResource[journey, staffer](store, func(j *journey) *string { return &j.Name }).
			Policy(halogen.Policy[journey, staffer]{ViewAny: all, Create: all, Update: each, Delete: each}).
			Form(func(j *journey) *form.Form {
				return form.New(
					form.NewTextInput(&j.Name),
					form.NewTextInput(&j.Country),
					form.NewCheckboxList(&j.Cities).OptionsFunc(citiesOf, &j.Country),
					form.NewRepeater(&j.Stays).Schema(stayFields),
					form.NewBuilder(&j.Sections).Block(form.NewBuilderBlock("stay", stayFields)),
				)
			}).
			Table(func(j *journey) *table.Table { return table.New(table.NewTextColumn(&j.Name)) }).
			WithoutViewPage().RecordActions().EditHeaderActions(),
	)
	editor := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1})
	at := func(country, city string) map[string]any { return map[string]any{"country": country, "city": city} }
	create := func(stay, section map[string]any) map[string]any {
		return map[string]any{"name": "south", "stays": []any{at("vn", "hue"), stay}, "sections": []any{map[string]any{"type": "stay", "data": section}}}
	}

	editor.PostJSON("/admin/journeys", create(at("jp", "hue"), at("vn", "kyo"))).
		AssertUnprocessable().
		AssertInvalidMessage("stays.1.city", "The selected city is invalid.").
		AssertInvalidMessage("sections.0.data.city", "The selected city is invalid.")
	if len(store.rows) != 1 {
		t.Fatalf("a city of another country created %v", store.rows)
	}
	editor.PostJSON("/admin/journeys", create(at("jp", "kyo"), at("vn", "han")))
	if len(store.rows) != 2 {
		t.Error("the cities of their items' countries created nothing")
	}

	visit := map[string]any{"name": "west", "country": "jp", "cities": []any{"kyo", "hue"}}
	editor.PostJSON("/admin/journeys", visit).AssertInvalidMessage("cities", "The selected cities is invalid.")
	visit["cities"] = []any{"kyo"}
	editor.PostJSON("/admin/journeys", visit)
	if len(store.rows) != 3 || len(store.rows[2].Cities.V) != 1 {
		t.Errorf("a city of the journey's country created %v", store.rows)
	}
	store.rows = store.rows[:2]

	// The item hides the city that it sends, so nothing checks or writes it.
	anywhere := at("jp", "hue")
	anywhere["anywhere"] = true
	editor.PostJSON("/admin/journeys", create(anywhere, at("vn", "han")))
	if len(store.rows) != 3 || store.rows[2].Stays.V[1].City != "" {
		t.Errorf("a city that its item hides created %v", store.rows)
	}

	edit := func(stays ...any) map[string]any { return map[string]any{"stays": stays} }
	save := editor.From("/admin/journeys/north/edit")
	save.WithHeader("If-Match", "*").PatchJSON("/admin/journeys/north", edit(at("jp", "atlantis"))).
		AssertInvalidMessage("stays.0.city", "The selected city is invalid.")
	// An item that moved keeps its choice, which the options no longer have.
	save.WithHeader("If-Match", "*").PatchJSON("/admin/journeys/north", edit(at("vn", "atlantis"), at("jp", "kyo"))).AssertOK()
	if stays := store.rows[0].Stays.V; len(stays) != 2 || stays[0].City != "atlantis" || stays[1].City != "kyo" {
		t.Errorf("the save wrote %v", stays)
	}
}
