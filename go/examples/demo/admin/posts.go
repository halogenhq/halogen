package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// Posts is the magazine's articles, from pitch to publication: a list that
// searches them by headline and sorts them, and the form that writes the
// headline and the title that search engines show, whose slug the post's
// hooks keep to the headline.
func Posts() *halogen.Resource[models.Post, models.User] {
	return halogen.NewResource[models.Post, models.User]().
		Policy(halogen.Policy[models.Post, models.User]{
			ViewAny: policies.ViewAnyPosts,
			Create:  policies.CreatePost,
			View:    policies.ViewPost,
			Update:  policies.UpdatePost,
			Delete:  policies.DeletePost,
		}).
		Form(func(p *models.Post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title).Required().MaxLength(255),
				form.NewTextInput(&p.SEOTitle).Label("SEO title").MaxLength(255),
			)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.ID).Label("ID").Sortable(),
				table.NewTextColumn(&p.Title).Sortable().Searchable(),
				table.NewTextColumn(&p.Slug),
				table.NewTextColumn(&p.Stage),
				table.NewTextColumn(&p.PublishedAt).Sortable(),
				table.NewTextColumn(&p.CreatedAt).Label("Created").Sortable(),
			)
		})
}
