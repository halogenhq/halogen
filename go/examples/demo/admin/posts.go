package admin

import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// Posts is each title's articles, from pitch to publication: a list that
// searches them by headline, sorts them, by stage and then the newest
// published until the editor sorts it otherwise, and filters them by stage
// and by whether they are published, and the form that writes the headline
// and the title that search engines show, whose slug the post's hooks keep to
// the headline. Writers reach their own posts alone, and an editor and a writer
// who co-edit a post never overwrite each other's save, which each counts in
// lock_version.
func Posts() *halogen.Resource[models.Post, models.User] {
	return halogen.NewResource[models.Post, models.User]().
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		QueryFunc(func(query *model.Builder[models.Post], user *models.User) *model.Builder[models.Post] {
			if user.Role.IsWriter() {
				return query.Where("user_id", "=", user.ID)
			}
			return query
		}).
		Version(func(p *models.Post) *int64 { return &p.LockVersion }).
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
			).Filters(
				table.NewTernaryFilter(&p.Published),
				table.NewSelectFilter(&p.Stage).Options(stages()...).Multiple().Placeholder("Any stage"),
			).DefaultSortBy(
				table.NewSort(&p.Stage, table.SortDirectionAsc),
				table.NewSort(&p.PublishedAt, table.SortDirectionDesc),
			)
		})
}

// stages returns the options of the posts' stages, in the workflow's order.
func stages() []schema.SelectOption {
	var options []schema.SelectOption
	for _, stage := range []models.Stage{models.StagePitch, models.StageDraft, models.StageInReview, models.StageReady} {
		options = append(options, form.Option(string(stage), stage.Label()))
	}

	return options
}
