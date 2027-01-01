package staff

import (
	"context"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A manager that writes from the View page, which The Forge places nowhere:
// its staff records are edited on their Edit page. A desk panel of this
// test's own lets anyone view a colleague and none edit them, while it lets
// them edit the colleague's posts.
func TestAManagerWithoutReadOnlyWritesFromTheViewPage(t *testing.T) {
	allow := func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }
	deny := func() auth.Ability[models.User] {
		return func(context.Context, *models.User) error { return auth.Deny("") }
	}
	staff := halogen.For[models.User]()
	manager := staff.NewRelationManager(func(u *models.User) *[]models.Post { return &u.Posts }).
		Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		RecordActions(action.NewEditAction()).
		ToolbarActions(action.NewExportAction(), action.NewBulkAction(admin.PublishSelected{}), action.NewDeleteBulkAction()).
		Export(func(*models.Post) *export.Exporter { return export.New() }).
		WithoutReadOnly()
	members := staff.NewResource[models.User]().Slug("desks").WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[models.User, models.User]{
			Owner:   "DeskPolicy",
			ViewAny: allow,
			View:    func(*models.User) auth.Ability[models.User] { return allow() },
			Create:  deny,
			Update:  func(*models.User) auth.Ability[models.User] { return deny() },
			Delete:  func(*models.User) auth.Ability[models.User] { return deny() },
		}).
		Form(func(u *models.User) *form.Form { return form.New(form.NewTextInput(&u.Name)) }).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) }).
		RelationManagers(manager)
	posts := staff.NewResource[models.Post]().Slug("posts").WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[models.Post, models.User]{
			Owner:   "DeskPostPolicy",
			ViewAny: allow,
			Create:  deny,
			Update:  func(*models.Post) auth.Ability[models.User] { return allow() },
			Delete:  func(*models.Post) auth.Ability[models.User] { return allow() },
		}).
		Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("desks", policies.ViewPanel).Renderer(renderer).Resources(members, posts)
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
	ctx := client.Context()
	member := tests.Hire(t, ctx, models.RoleEditor, "desks@forge.test")
	post, published := draft(t, ctx, member, nil, "Before"), draft(t, ctx, member, nil, "Out")
	published.Published = true
	if err := model.Save(ctx, &published); err != nil {
		t.Fatal(err)
	}
	id, out, base := strconv.FormatInt(post.ID, 10), strconv.FormatInt(published.ID, 10), "/desks/desks/"+strconv.FormatInt(member.ID, 10)
	as := tests.AsUser(client, member)

	as.Get(base+"?relation=posts").AssertOK().
		AssertProp("relationManager:posts.resource.table.recordActions.0.name", "edit").
		AssertProp("relationManager:posts.recordActions."+id+".edit", map[string]any{}).
		// The toolbar shows the export, so the header doesn't, and only the draft publishes, by its version.
		AssertProp("relationManager:posts.resource.table.headerActions", []any{}).
		AssertProp("relationManager:posts.resource.table.toolbarActions.0.name", "export").
		AssertProp("relationManager:posts.bulkActions."+id, []any{"publish-selected", "delete"}).
		AssertProp("relationManager:posts.bulkActions."+out, []any{"delete"}).
		AssertPropCount("relationManager:posts.recordVersions", 1).
		AssertPropMissing("relationManager:posts.recordVersions." + out)
	as.Get(base + "/edit?relation=posts").AssertForbidden()
	tab := halogentest.NewRelationManager(base, "posts")
	version := tab.Edit(as, post.ID).AssertOK().JSON[struct {
		Record struct {
			Version schema.RecordVersion `json:"$version"`
		} `json:"record"`
	}]().Record.Version
	tab.AtVersion(version).Update(as.WithoutRedirects(), post.ID, map[string]any{"title": "After"}).AssertFound()

	saved, err := model.Find[models.Post](ctx, post.ID)
	if err != nil {
		t.Fatal(err)
	}
	if saved.Title != "After" {
		t.Errorf("the post's title is %q", saved.Title)
	}
}
