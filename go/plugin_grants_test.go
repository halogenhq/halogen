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
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

func writePosts() auth.Ability[staffer] {
	return func(context.Context, *staffer) error { return auth.Deny("No.") }
}

func editPost(*post) auth.Ability[staffer] { return staffersOnly() }

func seeTitles() auth.Ability[staffer] {
	return func(context.Context, *staffer) error { return auth.Deny("No.") }
}

func TestAGrantHookAnswersBeforeEachNamedAbility(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	posts := halogen.For[staffer]().NewResource[post]().
		Policy(halogen.Policy[post, staffer]{ViewAny: staffersOnly, Create: writePosts, Update: editPost, Delete: editPost}).
		Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title).VisibleFor(seeTitles),
				table.NewTextColumn(&p.Body).VisibleFor(func() auth.Ability[staffer] { return writePosts() }),
			)
		})
	var asked []halogen.PolicyAbility
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(renderer).Resources(posts).
		AuthorizeFunc(func(_ context.Context, user *staffer, ability halogen.PolicyAbility) (*bool, error) {
			asked = append(asked, ability)
			if ability.Name != "PostPolicy::create" && ability.Name != "halogen_test::see_titles" {
				return nil, nil
			}
			return new(user.ID == 2), nil
		}).
		AuthorizeFunc(func(_ context.Context, _ *staffer, ability halogen.PolicyAbility) (*bool, error) {
			if ability.Name == "PostPolicy::create" {
				t.Error("a later hook runs once an earlier one answered")
			}
			return nil, nil
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	as := func(id int64) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: id}) })
	}

	as(1).Get("/admin/posts/create").AssertForbidden()
	as(2).Get("/admin/posts/create").AssertOK()
	if !slices.Contains(asked, halogen.PolicyAbility{Name: "PostPolicy::create"}) {
		t.Errorf("the hook was asked %v", asked)
	}

	abilities := panel.Abilities(t.Context())
	var named []string
	for _, ability := range abilities {
		named = append(named, ability.Name)
	}
	want := []string{"halogen_test::staffers_only", "PostPolicy::view_any", "PostPolicy::create", "PostPolicy::update", "PostPolicy::delete", "halogen_test::see_titles"}
	if !slices.Equal(named, want) {
		t.Errorf("the inventory lists %v, want %v: the panel's access, then the posts' policy and the column's named ability, and no anonymous one", named, want)
	}
	for _, name := range []string{"PostPolicy::create", "halogen_test::see_titles"} {
		listed := slices.IndexFunc(abilities, func(ability halogen.PanelAbility) bool { return ability.Name == name })
		if listed < 0 || abilities[listed].Subject != halogen.AbilitySubjectResource || abilities[listed].Slug != "posts" || abilities[listed].Label != "posts" {
			t.Fatalf("the inventory lists %+v", abilities)
		}
		for id, want := range map[int64]bool{1: false, 2: true} {
			allowed, err := panel.Allows(context.Background(), &staffer{ID: id}, abilities[listed])
			if err != nil || allowed == nil || *allowed != want {
				t.Errorf("Allows answers %v, %v for %s and staffer %d, want %v", allowed, err, name, id, want)
			}
		}
	}
	update := slices.IndexFunc(abilities, func(ability halogen.PanelAbility) bool { return ability.Name == "PostPolicy::update" })
	if allowed, err := panel.Allows(context.Background(), &staffer{ID: 1}, abilities[update]); allowed != nil || err != nil || !abilities[update].TakesRecord {
		t.Errorf("Allows answers %v, %v for an ability over a record", allowed, err)
	}
}

func readsNotes(*clipping) auth.Ability[staffer] {
	return func(context.Context, *staffer) error { return auth.Deny("No.") }
}

func TestAGrantHookAnswersARecordPagesOwnAbility(t *testing.T) {
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}, versions: map[string]string{"hanoi.png": "7:1024"}}
	note := halogen.For[staffer]().NewRecordPage[clippingNote, clipping]("Note").VisibleFor(readsNotes).
		Form(func(n *clippingNote) *form.Form { return form.New(form.NewTextInput(&n.Note)) }).
		MountFunc(func(_ context.Context, _ *staffer, c *clipping) (*clippingNote, error) {
			return &clippingNote{Note: c.Note}, nil
		})
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().
			RecordSubNavigation(halogen.For[staffer]().NewSubNavigation[clipping]().View().Edit().Page(note))).
		AuthorizeFunc(func(_ context.Context, user *staffer, ability halogen.PolicyAbility) (*bool, error) {
			if ability.Name != "halogen_test::reads_notes" || !ability.TakesRecord {
				return nil, nil
			}
			return new(user.ID == 1), nil
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	client.ActingAs(&staffer{ID: 1}).Get("/admin/clippings/hanoi.png/note").AssertOK()
	client.ActingAs(&staffer{ID: 2}).Get("/admin/clippings/hanoi.png/note").AssertForbidden()
	if !slices.ContainsFunc(panel.Abilities(t.Context()), func(ability halogen.PanelAbility) bool {
		return ability.Subject == halogen.AbilitySubjectResource && ability.Slug == "clippings" && ability.Name == "halogen_test::reads_notes" && ability.TakesRecord
	}) {
		t.Errorf("the inventory lists %+v", panel.Abilities(t.Context()))
	}
}
