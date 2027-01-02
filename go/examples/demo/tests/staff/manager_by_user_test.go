package staff

import (
	"context"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The Forge shows its managers by their owner alone, so the panel is this
// test's: a colleague's drafts are on their own page for them alone.
func TestAManagerShowsToTheUsersWhomItsVisibleFuncAccepts(t *testing.T) {
	allow := func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }
	deny := func() auth.Ability[models.User] {
		return func(context.Context, *models.User) error { return auth.Deny("") }
	}
	staff := halogen.For[models.User]()
	titles := func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }
	title := func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }
	members := staff.NewResource[models.User]().Slug("desks").WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[models.User, models.User]{
			Owner:   "DeskPolicy",
			ViewAny: allow,
			View:    func(*models.User) auth.Ability[models.User] { return allow() },
			Create:  deny,
			Update:  func(*models.User) auth.Ability[models.User] { return allow() },
			Delete:  func(*models.User) auth.Ability[models.User] { return deny() },
		}).
		Form(func(u *models.User) *form.Form { return form.New(form.NewTextInput(&u.Name)) }).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) }).
		RelationManagers(staff.NewRelationManager(func(u *models.User) *[]models.Post { return &u.Posts }).
			Form(title).
			Table(titles).
			VisibleFunc(func(owner, user *models.User) bool { return owner.ID == user.ID }))
	posts := staff.NewResource[models.Post]().Slug("posts").WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[models.Post, models.User]{
			Owner:   "DeskPostPolicy",
			ViewAny: allow,
			Create:  deny,
			Update:  func(*models.Post) auth.Ability[models.User] { return deny() },
			Delete:  func(*models.Post) auth.Ability[models.User] { return deny() },
		}).
		Form(title).
		Table(titles)
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("desks", policies.ViewPanel).Renderer(renderer).Resources(members, posts)
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
	ctx := client.Context()
	member := tests.Hire(t, ctx, models.RoleEditor, "desks@forge.test")
	colleague := tests.Hire(t, ctx, models.RoleEditor, "next-desk@forge.test")
	base := "/desks/desks/" + strconv.FormatInt(member.ID, 10)

	manager, input := halogentest.NewRelationManager(base, "posts"), map[string]any{"title": "Mine"}
	self := tests.AsUser(client, member)
	self.Get(base).AssertOK().
		AssertPropCount("relationManagers", 1).
		AssertProp("relationManagers.0.name", "posts")
	manager.Store(self, input).AssertForbidden()

	other := tests.AsUser(client, colleague)
	other.Get(base).AssertOK().AssertPropCount("relationManagers", 0)
	manager.Store(other, input).AssertNotFound()
}
