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

// Categories is each title's sections, found by their slugs in URLs and
// named by their names, which the list creates and edits in its modal: a
// list that searches and sorts them by name and counts each section's
// posts, and the form that names them and picks their accents. Sections
// under different parents may share a name, as News › Releases and Events ›
// Releases do, so only the top-level ones need their own; the slug is the
// section's URL on the website, which no other section holds, and the form
// checks it as the editor leaves the field.
func Categories() *halogen.Resource[models.Category, models.User] {
	return halogen.NewResource[models.Category, models.User]().
		TenantOwnershipRelationship(func(c *models.Category) *int64 { return &c.PublicationID }).
		Simple().
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Policy(halogen.Policy[models.Category, models.User]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			View:    policies.ViewCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).
					Required().
					MaxLength(255).
					UniqueWhere(func(query *model.Builder[models.Category]) *model.Builder[models.Category] {
						return query.WhereNull("parent_id")
					}).
					ValidationMessage(form.RuleKindUnique, "A top-level category already has this :attribute."),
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
					NotOneOf("feed", "search", "admin").
					Unique().
					LiveValidation(),
				// The website's theme holds a palette of accents, which a new
				// section picks from.
				form.NewColorPicker(&c.Color).
					Swatches("#1d4ed8", "#0891b2", "#7c3aed", "#16a34a", "#0d9488", "#ea580c", "#db2777").
					HelperText("The section's accent on the website."),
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
