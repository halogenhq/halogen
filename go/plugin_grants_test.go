package halogen_test

import (
	"context"
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

func TestAGrantHookAnswersBeforeThePolicy(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	all := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	none := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return auth.Deny("No.") } }
	each := func(*post) auth.Ability[staffer] { return all() }
	posts := halogen.NewResource[post, staffer]().
		Policy(halogen.Policy[post, staffer]{ViewAny: all, Create: none, Update: each, Delete: each}).
		Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	var asked []halogen.PolicyAbility
	panel := halogen.NewPanel("admin", all()).Renderer(renderer).Resources(posts).
		AuthorizeFunc(func(_ context.Context, user *staffer, ability halogen.PolicyAbility) (*bool, error) {
			asked = append(asked, ability)
			if ability.Name != "postPolicy::create" {
				return nil, nil
			}
			return new(user.ID == 2), nil
		}).
		AuthorizeFunc(func(_ context.Context, _ *staffer, ability halogen.PolicyAbility) (*bool, error) {
			if ability.Name == "postPolicy::create" {
				t.Error("a later hook runs once an earlier one answered")
			}
			return nil, nil
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	as := func(id int64) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: id}) })
	}

	as(1).Get("/admin/posts/create").AssertForbidden()
	as(2).Get("/admin/posts/create").AssertOK()
	if !slices.Contains(asked, halogen.PolicyAbility{Name: "postPolicy::create"}) {
		t.Errorf("the hook was asked %v", asked)
	}

	create := slices.IndexFunc(panel.Abilities(), func(ability halogen.PanelAbility) bool { return ability.Name == "postPolicy::create" })
	if create < 0 {
		t.Fatalf("the inventory lists %v", panel.Abilities())
	}
	for id, want := range map[int64]bool{1: false, 2: true} {
		allowed, err := panel.Allows(context.Background(), &staffer{ID: id}, panel.Abilities()[create])
		if err != nil || allowed == nil || *allowed != want {
			t.Errorf("Allows answers %v, %v for staffer %d, want %v", allowed, err, id, want)
		}
	}
}
