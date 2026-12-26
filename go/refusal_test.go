package halogen_test

import (
	"context"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

func TestTheErrorPageNamesThePolicyToCheckInDebugAlone(t *testing.T) {
	refused := func() auth.Ability[staffer] {
		return func(context.Context, *staffer) error { return auth.Allow(false) }
	}
	panel := func(viewAny func() auth.Ability[staffer]) *halogen.Panel[staffer] {
		posts := halogen.For[staffer]().NewResource[post]().
			Policy(halogen.Policy[post, staffer]{ViewAny: viewAny, Create: writePosts, Update: editPost, Delete: editPost}).
			Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
			Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })

		return halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).Resources(posts)
	}
	client := func(panel *halogen.Panel[staffer], debug string) *laraveltest.Client {
		return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.Env(map[string]string{"APP_DEBUG": debug}))
	}

	client(panel(refused), "true").ActingAs(&staffer{ID: 1}).Get("/admin/posts").AssertForbidden().
		AssertProp("denial.label", "Posts").AssertProp("denial.policyMethod", "PostPolicy::view_any")
	client(panel(staffersOnly), "true").ActingAs(&staffer{ID: 1}).Get("/admin/posts/create").AssertForbidden().
		AssertProp("denial.policyMethod", "PostPolicy::create").AssertPropMissing("denial.label")
	client(panel(refused), "false").ActingAs(&staffer{ID: 1}).Get("/admin/posts").AssertForbidden().
		AssertPropMissing("denial")
	hooked := panel(staffersOnly).AuthorizeFunc(func(_ context.Context, _ *staffer, ability halogen.PolicyAbility) (*bool, error) {
		if ability.Name != "PostPolicy::view_any" {
			return nil, nil
		}
		return new(false), nil
	})
	client(hooked, "true").ActingAs(&staffer{ID: 1}).Get("/admin/posts").AssertForbidden().
		AssertProp("denial.policyMethod", "PostPolicy::view_any")
}

func TestARefusalNamesTheResourceOfItsPage(t *testing.T) {
	policy := halogen.Policy[post, staffer]{
		ViewAny: func() auth.Ability[staffer] {
			return func(context.Context, *staffer) error { return auth.Allow(false) }
		},
		Create: func() auth.Ability[staffer] {
			return func(context.Context, *staffer) error { return auth.DenyAsNotFound() }
		},
		Update: editPost, Delete: editPost,
	}
	resource := func() *halogen.Resource[post, staffer] {
		return halogen.For[staffer]().NewResource[post]().Policy(policy).
			Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
			Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	}
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).
		Resources(resource(), resource().Slug("drafts").NavigationLabel("Drafts"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.Env(map[string]string{"APP_DEBUG": "true"})).
		ActingAs(&staffer{ID: 1})

	client.Get("/admin/posts").AssertForbidden().AssertProp("denial.label", "Posts")
	client.Get("/admin/drafts").AssertForbidden().AssertProp("denial.label", "Drafts")
	client.Get("/admin/posts/create").AssertNotFound().AssertPropMissing("denial")
}
