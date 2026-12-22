package admin

import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// Categories is each title's sections, in a tree, found by their slugs in URLs
// and named by their names, which the list creates and edits in its modal: a
// list that searches and sorts them by name and counts each section's posts,
// in the order of the website's menu, which the editors change by dragging a
// section's row, and the form that names them, nests them and picks their
// accents and their icons in the website's menu. Sections under different
// parents may share a name, as News › Releases and Events › Releases do, so
// only the top-level ones need their own; the slug is the section's URL on the
// website, which no other section holds, and the form checks it as the editor
// leaves the field.
func Categories() *Resource[models.Category] {
	return panels.NewResource[models.Category]().
		ModelLabel(newsroom.Words.Label("categories.model")).
		PluralModelLabel(newsroom.Words.Label("categories.plural")).
		NavigationLabel(newsroom.Words.Label("categories.navigation")).
		TenantOwnershipRelationship(func(c *models.Category) *int64 { return &c.PublicationID }).
		Simple().
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Policy(Policy[models.Category]{
			Owner:   "CategoryPolicy",
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			View:    policies.ViewCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
			Reorder: policies.ReorderCategories,
		}).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).
					Required().
					MaxLength(255).
					UniqueWhere(func(query *model.Builder[models.Category]) *model.Builder[models.Category] {
						return query.WhereNull("parent_id")
					}).
					ValidationMessage(form.RuleKindUnique, newsroom.Words.Label("categories.name_taken")),
				form.NewTextInput(&c.Slug).
					DeriveFrom(&c.Name, schema.DeriveTransformSlug).
					Hint(newsroom.Words.Label("categories.slug_hint")).
					// A renamed section takes a slug of its new name again.
					HintAction(action.NewSetClientAction(newsroom.Words.Label("categories.generate_slug"), &c.Slug, &c.Name, schema.DeriveTransformSlug)).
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
				// An editor picks the parent in the tree of the sections,
				// which leaves out the section itself and refuses those under
				// it.
				form.NewTreeSelect(&c.ParentID, &c.Parent, "name", "parent_id").
					Label(newsroom.Words.Label("categories.parent")).
					IgnoreRecord(),
				// The website's theme holds a palette of accents, which a new
				// section picks from.
				form.NewColorPicker(&c.Color).
					Swatches("#1d4ed8", "#0891b2", "#7c3aed", "#16a34a", "#0d9488", "#ea580c", "#db2777").
					HelperText(newsroom.Words.Label("categories.color_help")),
				form.NewIconPicker(&c.Icon).HelperText(newsroom.Words.Label("categories.icon_help")),
			)
		}).
		// The section's icon leads its row, as in the website's menu. Its
		// accent shows as its swatch, and a designer copies it into the
		// website's theme. The magazine has a handful of sections,
		// so the list shows them all on one page, and the browser sorts and
		// searches them without asking the server. An editor sees which
		// sections went quiet in the last twelve weeks.
		Table(func(c *models.Category) *table.Table {
			return table.New(
				table.NewIconColumn(&c.Icon),
				table.NewTextColumn(&c.Name).Sortable().Searchable(),
				table.NewTextColumn(&c.Slug),
				table.NewColorColumn(&c.Color).Label(newsroom.Words.Label("categories.accent")).Copyable(),
				table.NewCountTextColumn(&c.Posts).Label(newsroom.Words.Label("categories.posts")).Sortable(),
				table.NewSparklineColumn(&c.Posts, "published_at").Per(schema.IntervalWeek).Last(12).Label(newsroom.Words.Label("categories.posts_per_week")),
			).ClientSide().
				DefaultSortBy(table.NewSort(&c.Position, table.SortDirectionAsc)).
				Reorderable(&c.Position)
		})
}
