package admin

import (
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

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
		TenantOwnershipRelationship(func(t *models.Tag) *int64 { return &t.PublicationID }).
		Simple().
		RecordTitleAttribute(func(t *models.Tag) *string { return &t.Name }).
		AI(func(*models.Tag) *ai.Access { return ai.NewReadAccess() }).
		Policy(Policy[models.Tag]{
			Owner:   "PostTagPolicy",
			ViewAny: policies.ViewAnyTags,
			Create:  policies.CreateTag,
			Update:  policies.UpdateTag,
			Delete:  policies.DeleteTag,
		}).
		Form(func(t *models.Tag) *form.Form {
			return form.New(
				form.NewTextInput(&t.Name).Required().MaxLength(255).Unique(),
				form.NewTextInput(&t.Handle).
					DeriveFrom(&t.Name, schema.DeriveTransformLowercase).
					Prefix("#").
					StripCharacters(" ", "-").
					Required().
					MaxLength(255).
					AlphaNum().
					Unique(),
			).MaxWidth(schema.WidthLG)
		}).
		Table(func(t *models.Tag) *table.Table {
			return table.New(
				table.NewTextColumn(&t.Name).Sortable().Searchable(),
				table.NewTextColumn(&t.Handle).Prefix("#").Copyable(),
				table.NewCountTextColumn(&t.Posts).Label("Posts").Sortable(),
			)
		})
}
