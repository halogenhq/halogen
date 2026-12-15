package redirects

import (
	"strings"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// redirectResource is the website's old links and where each leads: those
// that the plugin keeps as posts are renamed, and those that the editors
// add, such as the old feed's. The newest come first, which puts the links
// of the posts renamed last on top. A path tells case and accents apart, so
// the links are searched and sorted as written. A kept link shows its post's
// key, since a column can't read the title of another resource's record.
func redirectResource[U User]() *halogen.Resource[Redirect, U] {
	labels := make([]schema.ValueLabel, len(statuses))
	for i, status := range statuses {
		labels[i] = table.ValueLabel(status, status.Label())
	}

	return halogen.NewResource[Redirect, U]().
		Policy(halogen.Policy[Redirect, U]{ViewAny: ViewAny[U], Create: Create[U], Update: Update[U], Delete: Delete[U]}).
		WithoutTenantScope().
		NavigationIcon(schema.IconArrowRightLeft).
		RecordTitleAttribute(func(r *Redirect) *string { return &r.FromPath }).
		Form(func(r *Redirect) *form.Form {
			return form.New(
				// Kept as Check a link reads a link, so that a reader's link
				// finds it with its host, its query string or a trailing
				// slash.
				form.NewTextInput(&r.FromPath).
					Label("Old link").
					PrefixIcon(schema.IconLink).
					Placeholder("/posts/an-old-headline").
					Required().
					MaxLength(512).
					Unique().
					DehydrateStateFunc(func(state any) any {
						if link, ok := state.(string); ok && strings.TrimSpace(link) != "" {
							return PathOf(link)
						}
						return state
					}),
				form.NewTextInput(&r.ToPath).
					Label("Leads to").
					Placeholder("/posts/the-new-headline").
					Required().
					MaxLength(512).
					StartsWith("/"),
				form.NewSelect(&r.Status).
					EnumOptions(statuses...).
					Required().
					Default(StatusMovedPermanently).
					HelperText("301 unless the old link comes back."),
			)
		}).
		Table(func(r *Redirect) *table.Table {
			return table.New(
				table.NewTextColumn(&r.FromPath).
					Label("Old link").
					Searchable().
					WithoutSearchFolding().
					Sortable().
					SortCollation(table.CollationBinary).
					Copyable(),
				table.NewTextColumn(&r.ToPath).Label("Leads to").Searchable().WithoutSearchFolding(),
				table.NewTextColumn(&r.Status).Badge().Labels(labels...).Colors(table.ValueColor(StatusFound, schema.ColorWarning)),
				table.NewTextColumn(&r.PostID).Label("Post").Placeholder("Added by an editor"),
				table.NewTextColumn(&r.CreatedAt).Label("Kept").Since().Sortable(),
			).DefaultSort(&r.CreatedAt, table.SortDirectionDesc)
		})
}
