package entries_test

import (
	"context"
	"encoding/json/v2"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

func TestARepeatedItemsBarKeepsTheMaximumOfAnEntryThatTheUserMayNotSee(t *testing.T) {
	never := func() auth.Ability[user] {
		return func(context.Context, *user) error { return auth.Deny("Moderators alone.") }
	}
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewRelationshipRepeatableEntry(&p.Comments).
			Schema(func(c *comment) []form.Component {
				return []form.Component{
					entries.NewProgressEntry(&c.ID).Max(&c.PostID),
					entries.NewProgressEntry(&c.PostID).Max(&c.AuthorID),
					entries.NewTextEntry(&c.AuthorID).VisibleFor(never),
				}
			}))
	})

	value, err := shown.Entries[0].State(auth.WithUser(t.Context(), &user{ID: 1}), &post{Comments: []comment{{ID: 1, PostID: 4, AuthorID: 7}}}, nil)
	if err != nil {
		t.Fatal(err)
	}
	states, _ := json.Marshal(value, json.Deterministic(true))
	if want := `[{"urls":{},"values":{"$maxValues":{"id":4},"id":1,"post_id":4}}]`; string(states) != want {
		t.Errorf("the items are %s, want %s", states, want)
	}
}

func TestACountsBarIsAnInfolistsAndNamesItsMaximum(t *testing.T) {
	probe, d := bind.NewProbe[desk]()
	shown, err := entries.New(entries.NewCountProgressEntry(&d.Posts).MaxFunc(func(*desk) float64 { return 12 })).BindInfolist(probe)
	if err != nil {
		t.Fatal(err)
	}
	if entry := shown.Entries[0]; entry.Name != "posts_count" || entry.Maximum == nil || entry.Maximum.Name != "posts_count" {
		t.Errorf("the entry is %+v", entry)
	}

	probe, d = bind.NewProbe[desk]()
	_, err = entries.New(entries.NewCountProgressEntry(&d.Posts)).BindInfolist(probe)
	wantProblem(t, err, "nothing says what fills the posts_count bar")
	_, err = infolist(t, func(p *post) *entries.Infolist { return entries.New(entries.NewProgressEntry(&p.Title).MaxValue(10)) })
	wantProblem(t, err, "the title bar shows a number")
}
