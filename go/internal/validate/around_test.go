package validate_test

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

type cabin struct {
	Bed  string `json:"bed"`
	Note string `json:"note"`
}

type passenger struct {
	Name   string           `json:"name"`
	Cabins db.JSON[[]cabin] `json:"cabins"`
	Seat   string           `json:"seat"`
}

type sailing struct {
	Ship       string               `json:"ship"`
	Insured    bool                 `json:"insured"`
	Port       string               `json:"port"`
	Passengers db.JSON[[]passenger] `json:"passengers"`
}

// Each seat and bed is of the ship, the passengers of an insured sailing leave their names, and the beds read the
// passenger beside them.
func sailings(t *testing.T) []bind.Input {
	t.Helper()
	ofShip := func(_ context.Context, parents []string) ([]schema.SelectOption, error) {
		return []schema.SelectOption{{Value: strings.Join(parents, "-") + "-1"}}, nil
	}
	probe, s := bind.NewProbe[sailing]()
	bound, err := form.New(
		form.NewTextInput(&s.Ship),
		form.NewToggle(&s.Insured).VisibleWhen(form.Field(&s.Ship).Filled()),
		form.NewRepeater(&s.Passengers).Schema(func(p *passenger) []form.Component {
			return []form.Component{
				form.NewTextInput(&p.Name).RequiredWhen(form.Field(&s.Insured).IsTrue()),
				form.NewSelect(&p.Seat).OptionsFunc(ofShip, &s.Ship),
				form.NewRepeater(&p.Cabins).Schema(func(c *cabin) []form.Component {
					return []form.Component{
						form.NewSelect(&c.Bed).OptionsFunc(ofShip, &s.Ship, &p.Name),
						form.NewTextInput(&c.Note).RequiredWhen(form.Field(&s.Insured).IsTrue().And(form.Field(&p.Name).Eq("Ann"))),
					}
				}),
			}
		}),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}

	return bound.Inputs
}

func TestAnItemReadsTheFormAroundIt(t *testing.T) {
	inputs := sailings(t)
	seat, bed := inputs[2].Items.Kinds[0].Inputs[1], inputs[2].Items.Kinds[0].Inputs[2].Items.Kinds[0].Inputs[0]
	if !slices.Equal(seat.Parents, []string{"../ship"}) || !slices.Equal(bed.Parents, []string{"../../ship", "../name"}) {
		t.Errorf("the seat reads %v, and the bed %v", seat.Parents, bed.Parents)
	}
	stored := schema.ResourceRecord{
		"ship": jsontext.Value(`"Aurora"`), "insured": jsontext.Value(`true`),
		"passengers": jsontext.Value(`[{"name":"Bo","seat":"Aurora-1","cabins":[]},{"name":"Cy","seat":"gone","cabins":[]}]`),
	}
	for name, test := range map[string]struct {
		body    string
		stored  schema.ResourceRecord
		invalid []string
	}{
		"the ship's own seats": {
			`{"ship":"Aurora","passengers":[{"name":"","seat":"Aurora-1"}]}`, nil, nil,
		},
		"another ship's seat": {
			`{"ship":"Borealis","passengers":[{"name":"Bo","seat":"Aurora-1"}]}`, nil, []string{"passengers.0.seat"},
		},
		"an insured sailing": {
			`{"ship":"Aurora","insured":true,"passengers":[{"name":""}]}`, nil, []string{"passengers.0.name"},
		},
		"a field that a condition hides, whatever the item sends": {
			`{"ship":"","insured":true,"passengers":[{"name":"","../insured":true}]}`, nil, nil,
		},
		"an item of an item": {
			`{"ship":"Aurora","insured":true,"passengers":[{"name":"Ann","cabins":[{"bed":"Aurora-Ann-1","note":""}]}]}`, nil, []string{"passengers.0.cabins.0.note"},
		},
		"a bed of another passenger": {
			`{"ship":"Aurora","passengers":[{"name":"Bo","cabins":[{"bed":"Aurora-Ann-1"}]}]}`, nil, []string{"passengers.0.cabins.0.bed"},
		},
		"the record's ship": {
			`{"passengers":[{"name":"Bo","seat":"Aurora-1"}]}`, stored, nil,
		},
		"the record's insurance": {
			`{"passengers":[{"name":""}]}`, stored, []string{"passengers.0.name"},
		},
		"a seat that the record keeps": {
			`{"passengers":[{"name":"Cy","seat":"gone"}]}`, stored, nil,
		},
		"another ship under the record's seats": {
			`{"ship":"Borealis"}`, stored, []string{"passengers.0.seat", "passengers.1.seat"},
		},
	} {
		operation := schema.OperationCreate
		if test.stored != nil {
			operation = schema.OperationEdit
		}
		_, err := validate.Check(run("").Context(), validate.Form{Inputs: inputs, Operation: operation, Values: sent(t, test.body), Stored: test.stored, EveryChoice: true})
		var fields []string
		if invalid, ok := errors.AsType[*web.InputError](err); ok {
			for _, failure := range invalid.Fields {
				fields = append(fields, failure.Field)
			}
		} else if err != nil {
			t.Fatalf("%s fails with %v", name, err)
		}
		if !slices.Equal(fields, test.invalid) {
			t.Errorf("%s fails %v, not %v", name, fields, test.invalid)
		}
	}
}

func TestAnItemReadsAFieldThatTheFormAroundItHas(t *testing.T) {
	for want, build := range map[string]func(s *sailing) form.Component{
		"an item reads sailing's port column of the form around it, which has no such field": func(s *sailing) form.Component {
			return form.NewRepeater(&s.Passengers).Schema(func(p *passenger) []form.Component {
				return []form.Component{form.NewTextInput(&p.Name).VisibleWhen(form.Field(&s.Port).Filled())}
			})
		},
		"reads the passengers field of the form around it, which holds the item itself": func(s *sailing) form.Component {
			return form.NewRepeater(&s.Passengers).Schema(func(p *passenger) []form.Component {
				return []form.Component{form.NewTextInput(&p.Name).VisibleWhen(form.Field(&s.Passengers).CountGt(1))}
			})
		},
		"isn't a column of passenger": func(s *sailing) form.Component {
			return form.NewRepeater(&s.Passengers).Schema(func(p *passenger) []form.Component {
				other := &sailing{}
				return []form.Component{form.NewTextInput(&p.Name).VisibleWhen(form.Field(&other.Ship).Filled())}
			})
		},
	} {
		probe, s := bind.NewProbe[sailing]()
		if _, err := form.New(build(s)).BindForm(probe); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the error is %v, not %q", err, want)
		}
	}
}
