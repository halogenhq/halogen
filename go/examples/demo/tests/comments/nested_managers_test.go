package comments

import (
	"fmt"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

// The Forge shows its nested lists through NewResourceRelationManager.
func TestAHandWrittenManagerOverANestedResourceKeepsToItsOwner(t *testing.T) {
	names := func(c *models.Comment) *table.Table { return table.New(table.NewTextColumn(&c.AuthorName)) }
	posts := panels.NewResource[models.Post]().WithoutTenantScope().Policy(open[models.Post]()).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		RelationManagers(panels.NewRelationManager(func(p *models.Post) *[]models.Comment { return &p.Comments }).
			Table(names).RecordActions(action.NewDeleteAction()))
	replies := panels.NewResource[models.Comment]().WithoutTenantScope().Policy(open[models.Comment]()).
		ParentResource(posts, func(c *models.Comment) **models.Post { return &c.Post }).
		Table(names)
	client := fixture(t, posts, replies)

	comments, err := model.Query[models.Comment]().WhereNull("deleted_at").OrderBy("id").Get(client.Context())
	if err != nil || len(comments) == 0 {
		t.Fatalf("the seed has %d comments: %v", len(comments), err)
	}
	own := comments[0]
	manager := halogentest.NewRelationManager(fmt.Sprintf("/fixture/posts/%d", own.PostID), "comments")
	admin := tests.As(t, client, models.RoleAdmin)
	listed := func() *halogentest.RelationManagerTable {
		return halogentest.ReadRelationManager(t, manager.Page(admin).AssertOK(), "comments")
	}

	page := listed().AssertCanSeeTableRecords(own.ID)
	for _, comment := range comments {
		if comment.PostID != own.PostID {
			page.AssertCanNotSeeTableRecords(comment.ID)
		}
	}
	manager.CallAction(admin.WithoutRedirects(), own.ID, "delete", nil).AssertFound()
	listed().AssertCanNotSeeTableRecords(own.ID)
}
