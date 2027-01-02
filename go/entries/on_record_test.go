package entries_test

import (
	"context"
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

func TestARepeatedItemsColorIconAndTooltipAreItsRecords(t *testing.T) {
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewRelationshipRepeatableEntry(&p.Comments).
			Schema(func(c *comment) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&c.PostID).
						ColorFunc(func(c *comment) schema.Color {
							if c.AuthorID == 7 {
								return schema.ColorDanger
							}
							return ""
						}).
						IconFunc(func(c *comment) schema.Icon {
							if c.AuthorID == 7 {
								return "pin"
							}
							return ""
						}).
						TooltipFunc(func(_ context.Context, c *comment) string {
							if c.AuthorID == 7 {
								return "Pinned"
							}
							return ""
						}),
				}
			}))
	})

	value, err := shown.Entries[0].State(t.Context(), &post{Comments: []comment{{ID: 1, PostID: 5, AuthorID: 7}, {ID: 2, PostID: 20}}}, nil)
	if err != nil {
		t.Fatal(err)
	}
	states, _ := json.Marshal(value, json.Deterministic(true))
	if want := `[{"urls":{},"values":{"$entries":{"post_id":{"color":"danger","icon":"pin","tooltip":"Pinned"}},"post_id":5}},{"urls":{},"values":{"post_id":20}}]`; string(states) != want {
		t.Errorf("the items are %s, want %s", states, want)
	}
	if nodes := icons.OfRecord(shown.Icons, schema.ResourceRecord{shown.Entries[0].Name: states}); len(nodes["pin"]) == 0 {
		t.Errorf("the drawings are %v, want the pin's", nodes)
	}
}

func TestAnEntrysFunctionsTakeItsRecordAndItsIconAnInfolist(t *testing.T) {
	_, err := infolist(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewTextEntry(&p.ID).ColorFunc(func(*comment) schema.Color { return "" }))
	})
	wantProblem(t, err, "ColorFunc takes a *comment, but it shows the records of post")

	probe, p := bind.NewProbe[post]()
	_, err = form.New(entries.NewTextEntry(&p.Title).IconFunc(func(*post) schema.Icon { return "pin" })).BindForm(probe)
	wantProblem(t, err, "the title entry's IconFunc applies on the View page: put it in the resource's Infolist")
}
