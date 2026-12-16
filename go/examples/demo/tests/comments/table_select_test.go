package comments

import (
	"net/url"
	"slices"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

func optionLabels(table schema.SelectTable) []string {
	var labels []string
	for _, option := range table.Options {
		labels = append(labels, option.Label)
	}

	return labels
}

func TestAModeratorPicksACommentsPostFromThePostsOwnTable(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	writer := tests.Staff(t, ctx, models.RoleAuthor)
	forge := tests.Forge(t, ctx)
	for _, post := range []models.Post{{Title: "Pinning without tears", Stage: models.StageDraft}, {Title: "Pinning in practice", Stage: models.StageReady}} {
		post.PublicationID, post.UserID = forge.ID, writer.ID
		if err := model.Create(ctx, &post); err != nil {
			t.Fatal(err)
		}
	}

	field := halogentest.ReadFormPage(t, moderator.Get("/admin/forge/comments/create").AssertOK()).Field("post_id")
	if field["tableSelect"] != true {
		t.Errorf("the post select opens its table: %v", field["tableSelect"])
	}

	picked := func(query url.Values) schema.SelectTable {
		return halogentest.ReadSelectTable(t, moderator.GetJSON("/admin/forge/comments/fields/post_id/table?"+query.Encode()))
	}
	// The table is the posts' own, without what it does beside finding one.
	posts := picked(url.Values{"sort": {"-id"}})
	if posts.Resource.Slug != "posts" || len(posts.Resource.Table.RecordActions)+len(posts.Resource.Table.ToolbarActions)+len(posts.Resource.Table.Groups) != 0 {
		t.Errorf("the table of %s keeps its actions or its groups", posts.Resource.Slug)
	}
	if labels := optionLabels(posts); len(labels) < 2 || !slices.Equal(labels[:2], []string{"Pinning in practice", "Pinning without tears"}) {
		t.Errorf("the table offers %v", labels)
	}
	// Its filters narrow what it offers.
	ready := picked(url.Values{"sort": {"-id"}, "filter[stage][]": {string(models.StageReady)}})
	if labels := optionLabels(ready); !slices.Contains(labels, "Pinning in practice") || slices.Contains(labels, "Pinning without tears") {
		t.Errorf("the ready posts are %v", labels)
	}
}

func TestASelectsTableLeavesOutTheRecordBeingEdited(t *testing.T) {
	client := fixture(t, forgeSections(panels.NewResource[models.Category]()).
		Form(func(c *models.Category) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required(), form.NewSelect(&c.ParentID).Relationship(&c.Parent, "name").IgnoreRecord().TableSelect())
		}).
		Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }))
	editor := tests.As(t, client, models.RoleEditor)

	offered := halogentest.ReadSelectTable(t, editor.GetJSON("/fixture/categories/fields/parent_id/table?record=news"))
	if labels := optionLabels(offered); slices.Contains(labels, "News") || !slices.Contains(labels, "Opinion") {
		t.Errorf("the table for News offers %v", labels)
	}
}
