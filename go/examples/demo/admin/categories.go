package admin

import (
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// Categories is each title's sections, found by their slugs in URLs, which
// the list creates and edits in its modal: a list that searches and sorts
// them by name and counts each section's posts, and the form that names
// them, whose slug is the section's URL on the website, which no other
// section holds.
func Categories() *halogen.Resource[models.Category, models.User] {
	return halogen.NewResource[models.Category, models.User]().
		TenantOwnershipRelationship(func(c *models.Category) *int64 { return &c.PublicationID }).
		Simple().
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			View:    policies.ViewCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).
					DeriveFrom(&c.Name, schema.DeriveTransformSlug).
					Hint("Follows the name until you edit it").
					Prefix("/categories/").
					Required().
					MaxLength(255).
					// What a name's slug writes: the lowercase letters, marks
					// and digits of any script.
					Regex(`^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$`).
					// The website's own paths.
					Rules(rule.NotIn("feed", "search", "admin")).
					Unique(),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Sortable().Searchable(),
				table.NewTextColumn(&c.Slug),
				table.NewCountTextColumn(&c.Posts).Label("Posts").Sortable(),
			)
		})
}
