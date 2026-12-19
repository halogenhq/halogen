package halogen

import (
	"context"
	"fmt"
	"reflect"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func TestAPanelFilterKeepsTheRecordsWhoseKeyItsQuerySelectsForTheValuesThatItOffers(t *testing.T) {
	var asked []string
	selected := db.Table("story_roles").Select("story_id")
	roles := NewPanelFilter("roles", func(_ context.Context, slug string, values []string, user *storyUser) *db.Query {
		asked = append(asked, fmt.Sprintf("%s %v %d", slug, values, user.ID))
		return selected
	}).Multiple().Options(form.Option("editor", "Editor"), form.Option("writer", "Writer"))
	everyone := func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }
	each := func(*story) auth.Ability[storyUser] { return everyone() }
	stories := For[storyUser]().NewResource[story]().
		Policy(Policy[story, storyUser]{ViewAny: everyone, Create: everyone, Update: each, Delete: each}).
		Table(func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title)) })
	admin := NewPanel("admin", everyone).Resources(stories).
		ResourcesFunc(func(_ PanelResource[storyUser], additions *ResourceAdditions[storyUser]) *ResourceAdditions[storyUser] {
			return additions.AddFilter(roles)
		}).engine
	write := NewPanel("write", everyone).Resources(stories).engine
	res := stories.engine
	if err := res.boot(); err != nil {
		t.Fatal(err)
	}
	booted := map[*resource]bool{res: true}
	for _, p := range []*panel{admin, write} {
		if problems := p.bindAdditions(booted); len(problems) > 0 {
			t.Fatal(problems)
		}
	}
	in := func(p *panel) context.Context {
		return context.WithValue(auth.WithUser(t.Context(), &storyUser{ID: 7}), panelKey{}, p)
	}

	if list := res.listIn(in(write)); list != &res.resolved.list {
		t.Errorf("the write panel, which adds no filter, lists with %d filters of its own", len(list.Filters))
	}
	list := res.listIn(in(admin))
	if len(list.Filters) != len(res.resolved.list.Filters)+1 || len(list.Schema.Filters) != len(list.Filters) {
		t.Fatalf("the admin panel's list has the filters %+v", list.Filters)
	}
	filter := list.Filters[len(list.Filters)-1]
	constraints, err := filter.Constrain(in(admin), schema.FilterValue{Values: []string{"writer", "owner", "editor"}})
	if err != nil {
		t.Fatal(err)
	}
	if len(constraints) != 1 || constraints[0].Column != "id" || constraints[0].Op != bind.ConstraintInSub {
		t.Fatalf("the filter keeps the records by %+v", constraints)
	}
	if sub := constraints[0].Sub(in(admin)); sub != selected {
		t.Errorf("the records' keys are in %v, not the filter's query", sub)
	}
	if want := []string{"stories [writer editor] 7"}; !reflect.DeepEqual(asked, want) {
		t.Errorf("the filter's query was asked for %q, not %q", asked, want)
	}
	if kept, err := filter.Constrain(in(admin), schema.FilterValue{Value: "owner"}); err != nil || kept != nil {
		t.Errorf("a value that the filter doesn't offer keeps the records to %+v: %v", kept, err)
	}

	shown, err := res.additions(in(admin))
	if err != nil {
		t.Fatal(err)
	}
	if len(shown.Filters) != 1 || shown.Filters[0].Component != "SelectFilter" || shown.Filters[0].Label != "Roles" ||
		string(shown.Filters[0].Props["multiple"]) != "true" || string(shown.Filters[0].Props["options"]) != `{"editor":"Editor","writer":"Writer"}` {
		t.Errorf("the list shows the filter as %+v", shown.Filters)
	}
}
