package staff

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// fileUnderInput is the section that fileUnder files a post under.
type fileUnderInput struct {
	CategoryID int64            `json:"category_id"`
	Category   *models.Category `json:"category,omitzero" model:"belongs_to"`
}

// fileUnder files a post under the section that its modal's relationship
// select chooses, among those that the post form's category select offers.
type fileUnder struct{}

func (fileUnder) Definition(d *action.Definition[models.Post, fileUnderInput]) *action.Definition[models.Post, fileUnderInput] {
	return d.Schema(func(in *fileUnderInput) []form.Component {
		return []form.Component{form.NewSelect(&in.CategoryID).Relationship(&in.Category, "name").Label("Category").Required()}
	})
}

func (fileUnder) Authorize(context.Context, *models.User, *models.Post) error {
	return nil
}

func (fileUnder) Handle(ctx context.Context, post *models.Post, _ *models.User, input fileUnderInput) (*action.Result, error) {
	return action.Success("Filed."), model.Update(ctx, post, db.Values{"category_id": input.CategoryID})
}

// filing is a panel whose posts' record action files a post under a section
// from its modal, beside the categories, which each title owns.
func filing(modal action.Item, categories bool) *halogen.Panel[models.User] {
	resources := []halogen.PanelResource[models.User]{halogen.NewResource[models.Post, models.User]().
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		Policy(halogen.Policy[models.Post, models.User]{
			ViewAny: policies.ViewAnyPosts,
			Create:  policies.CreatePost,
			View:    policies.ViewPost,
			Update:  policies.UpdatePost,
			Delete:  policies.DeletePost,
		}).
		Form(func(p *models.Post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title).Required(),
				form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Label("Category"),
			)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title))
		}).
		RecordActions(modal)}
	if categories {
		resources = append(resources, halogen.NewResource[models.Category, models.User]().
			TenantOwnershipRelationship(func(c *models.Category) *int64 { return &c.PublicationID }).
			Policy(halogen.Policy[models.Category, models.User]{
				ViewAny: policies.ViewAnyCategories,
				Create:  policies.CreateCategory,
				View:    policies.ViewCategory,
				Update:  policies.UpdateCategory,
				Delete:  policies.DeleteCategory,
			}).
			Form(func(c *models.Category) *form.Form { return form.New(form.NewTextInput(&c.Name).Required()) }).
			Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }))
	}

	return halogen.NewPanel("filing", policies.ViewPanel()).
		Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(resources...)
}

func TestAModalsRelationshipSelectChoosesWithinTheRelatedResourcesScope(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, filing(action.NewRecordAction(fileUnder{}), true))
	}))
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")

	// Category 8 is The Anvil's News, another title's section of the name of
	// The Forge's.
	halogentest.CallAction(editor.WithoutRedirects(), "/filing/forge/posts/5", "file-under", map[string]any{"category_id": 8}).
		AssertUnprocessable().
		AssertInvalidMessage("category_id", "The selected category is invalid.")
	if post := postWithID(t, ctx, 5); post.CategoryID == nil || *post.CategoryID != 1 {
		t.Fatalf("a run out of the categories' scope moved the post from category 1 to %v", post.CategoryID)
	}

	halogentest.CallAction(editor.WithoutRedirects(), "/filing/forge/posts/5", "file-under", map[string]any{"category_id": 4}).
		AssertFound()
	if post := postWithID(t, ctx, 5); post.CategoryID == nil || *post.CategoryID != 4 {
		t.Fatalf("a run within the categories' scope didn't file the post under category 4: %v", post.CategoryID)
	}
}

func TestAPrecognitiveRunChecksTheModalsRelationshipSelect(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, filing(action.NewRecordAction(fileUnder{}), true))
	}))
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor").
		WithHeader("Precognition", "true")

	editor.PostJSON("/filing/forge/posts/5/actions/file-under", map[string]any{"category_id": 8}).
		AssertUnprocessable().
		AssertInvalid("category_id")
	editor.PostJSON("/filing/forge/posts/5/actions/file-under", map[string]any{"category_id": 4}).
		AssertNoContent().
		AssertHeader("Precognition-Success", "true")
}

func TestAModalsRelationshipSelectNeedsTheFormsSelectAndTheRelatedResource(t *testing.T) {
	err := filing(action.NewRecordAction(fileUnder{}), false).Check()
	if err == nil || !strings.Contains(err.Error(), "posts resource's file-under action's category_id select: the panel has no resource of Category") {
		t.Fatalf("a modal's select of a model without a resource booted: %v", err)
	}

	err = filing(action.NewRecordAction(byName{}), true).Check()
	if err == nil || !strings.Contains(err.Error(), "its form has no relationship select of the same column and title as the by-name action's category_id") {
		t.Fatalf("a modal's select that no form select stands for booted: %v", err)
	}
}

// byName files a post under a section chosen by its slug, which no select
// of the post form shows.
type byName struct{ fileUnder }

func (byName) Definition(d *action.Definition[models.Post, fileUnderInput]) *action.Definition[models.Post, fileUnderInput] {
	return d.Schema(func(in *fileUnderInput) []form.Component {
		return []form.Component{form.NewSelect(&in.CategoryID).Relationship(&in.Category, "slug")}
	})
}

// postWithID returns the post whose key is id, as stored.
func postWithID(t *testing.T, ctx context.Context, id int64) models.Post {
	t.Helper()
	post, err := model.Find[models.Post](ctx, id)
	if err != nil {
		t.Fatal(err)
	}

	return post
}
