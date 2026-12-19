package admin

import (
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// Tags is each title's topics, named by their names, which the editors
// curate and tag posts with. A tag is a name and its hashtag, so the list
// creates and edits them in its modal, with no page of their own: a list
// that searches and sorts them by name, whose handle an editor copies to
// paste the hashtag into a social post, and which counts each tag's posts,
// and the form that names them, deriving the handle from the name.
func Tags() *Resource[models.Tag] {
	return panels.NewResource[models.Tag]().
		ModelLabel(newsroom.Words.Label("tags.model")).
		PluralModelLabel(newsroom.Words.Label("tags.plural")).
		NavigationLabel(newsroom.Words.Label("tags.navigation")).
		TenantOwnershipRelationship(func(t *models.Tag) *int64 { return &t.PublicationID }).
		Simple().
		RecordTitleAttribute(func(t *models.Tag) *string { return &t.Name }).
		Policy(Policy[models.Tag]{
			Owner:   "PostTagPolicy",
			ViewAny: policies.ViewAnyTags,
			Create:  policies.CreateTag,
			Update:  policies.UpdateTag,
			Delete:  policies.DeleteTag,
		}).
		Form(func(t *models.Tag) *form.Form {
			return form.New(
				form.NewTextInput(&t.Name).Label(newsroom.Words.Label("tags.name")).Required().MaxLength(255).Unique(),
				form.NewTextInput(&t.Handle).
					Label(newsroom.Words.Label("tags.handle")).
					DeriveFrom(&t.Name, schema.DeriveTransformLowercase).
					Prefix("#").
					Required().
					MaxLength(255).
					Rules(rule.AlphaNum).
					Unique(),
			)
		}).
		Table(func(t *models.Tag) *table.Table {
			return table.New(
				table.NewTextColumn(&t.Name).Label(newsroom.Words.Label("tags.name")).Sortable().Searchable(),
				table.NewTextColumn(&t.Handle).Label(newsroom.Words.Label("tags.handle")).Prefix("#").Copyable(),
				table.NewCountTextColumn(&t.Posts).Label(newsroom.Words.Label("tags.posts")).Sortable(),
			)
		})
}
