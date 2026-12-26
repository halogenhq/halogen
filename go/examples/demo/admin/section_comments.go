package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
)

// SectionComments is the readers' comments on a section's posts, on the
// section's Comments page, where the section's editor moderates the whole
// section at once. The comments belong to the posts, so the page creates
// none: a has_many_through relation only reads, and its header stays empty. A
// row leads to the page of its comment among comments, where the rest of its
// thread is.
func SectionComments(comments *Resource[models.Comment]) *halogen.RelationManager[models.Category, models.Comment, models.User] {
	return panels.NewRelationManager(func(c *models.Category) *[]models.Comment { return &c.Comments }).
		Title("Comments").
		Icon(schema.IconMessageSquare).
		RecordTitleAttribute(func(c *models.Comment) *string { return &c.AuthorName }).
		Form(func(c *models.Comment) *form.Form {
			return form.New(
				form.NewTextInput(&c.AuthorName).Label("Author").Required().MaxLength(255),
				form.NewMarkdownEditor(&c.Body).Required(),
			)
		}).
		Table(func(c *models.Comment) *table.Table {
			return table.New(
				table.NewTextColumn(&c.AuthorName).Label("Author").Searchable(),
				table.NewTextColumn(&c.Post.Title).Label("Post").Limit(40),
				table.NewTextColumn(&c.Body).Searchable().Markdown().LineClamp(2).Grow(),
				table.NewTextColumn(&c.Status).Badge().EnumLabels(moderation...).EnumColors(moderation...),
				table.NewTextColumn(&c.CreatedAt).Label("Received").Since().Sortable(),
			).Filters(table.NewSelectFilter(&c.Status).EnumOptions(moderation...)).
				DefaultSort(&c.CreatedAt, table.SortDirectionDesc).
				RecordURLFunc(comments.ViewURL)
		}).
		RecordActions(action.NewRecordAction(Approve{}), action.NewRecordAction(MarkAsSpam{}), action.NewDeleteAction())
}

// withSectionComments gives each section its Comments page, beside its own,
// and a row action that leads there. A panel that lists no comments takes
// Categories alone.
func withSectionComments(categories *Resource[models.Category], comments *Resource[models.Comment]) *Resource[models.Category] {
	sectionComments := SectionComments(comments)

	return categories.
		RecordActions(action.NewActionGroup(
			action.NewViewAction().InModal(),
			action.NewURLAction[models.Category]("Comments").
				Icon(schema.IconMessageSquare).
				URLFunc(func(ctx context.Context, c *models.Category) (string, error) {
					return categories.RelationURL(ctx, c, sectionComments)
				}),
			action.NewEditAction(),
			action.NewDeleteAction(),
		)).
		RecordSubNavigation(panels.NewSubNavigation[models.Category]().View().Relation(sectionComments))
}
