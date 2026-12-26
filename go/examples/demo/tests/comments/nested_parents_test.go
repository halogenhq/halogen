package comments

import (
	"fmt"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

// The Forge nests no resource whose records another model's page lists.
func TestAManagerOverANestedResourceKeepsToTheParentsInReach(t *testing.T) {
	var reached int64
	titles := func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }
	authors := panels.NewResource[models.User]().Slug("authors").WithoutTenantScope().Policy(open[models.User]()).
		Scope(func(query *model.Builder[models.User]) *model.Builder[models.User] {
			return query.WhereEq("id", reached)
		}).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) })
	sections := panels.NewResource[models.Category]().Slug("sections").WithoutTenantScope().Policy(open[models.Category]()).
		Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
		RelationManagers(panels.NewRelationManager(func(c *models.Category) *[]models.Post { return &c.Posts }).Table(titles))
	posts := panels.NewResource[models.Post]().WithoutTenantScope().Policy(open[models.Post]()).
		ParentResource(authors, func(p *models.Post) **models.User { return &p.User }).
		Table(titles)
	client := fixture(t, authors, sections, posts)
	ctx := client.Context()

	author, editor, forge := tests.Staff(t, ctx, models.RoleAuthor), tests.Staff(t, ctx, models.RoleEditor), tests.Forge(t, ctx)
	reached = author.ID
	section := models.Category{PublicationID: forge.ID, Name: "Field notes", Slug: "field-notes"}
	if err := model.Create(ctx, &section); err != nil {
		t.Fatal(err)
	}
	own := models.Post{PublicationID: forge.ID, UserID: author.ID, CategoryID: &section.ID, Title: "Pinning in practice", Stage: models.StageDraft}
	other := models.Post{PublicationID: forge.ID, UserID: editor.ID, CategoryID: &section.ID, Title: "Pinning without tears", Stage: models.StageDraft}
	for _, post := range []*models.Post{&own, &other} {
		if err := model.Create(ctx, post); err != nil {
			t.Fatal(err)
		}
	}

	admin := tests.As(t, client, models.RoleAdmin)
	admin.Get(fmt.Sprintf("/fixture/authors/%d/posts", editor.ID)).AssertNotFound()
	manager := halogentest.NewRelationManager("/fixture/sections/"+section.Slug, "posts")
	halogentest.ReadRelationManager(t, manager.Page(admin).AssertOK(), "posts").
		AssertCanSeeTableRecords(own.ID).
		AssertCanNotSeeTableRecords(other.ID)
}
