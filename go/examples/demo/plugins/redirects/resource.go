package redirects

import (
	"strings"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// A path tells case and accents apart, so the links are searched and sorted as written. The plugin adds the column of the
// post that kept the link, whose title the application reads.
func redirectResource[U User](policy policy[U]) *halogen.Resource[Redirect, U] {
	labels := make([]i18n.ValueLabel, len(statuses))
	for i, status := range statuses {
		labels[i] = table.ValueLabel(status, status.Label())
	}

	return halogen.For[U]().NewResource[Redirect]().
		Policy(halogen.Policy[Redirect, U]{Owner: "RedirectPolicy", ViewAny: policy.viewAny, Create: policy.create, Update: policy.update, Delete: policy.delete}).
		WithoutTenantScope().
		ModelLabel(Text.Label("redirects.model")).
		PluralModelLabel(Text.Label("redirects.plural")).
		NavigationLabel(Text.Label("redirects.navigation")).
		NavigationIcon(schema.IconArrowRightLeft).
		RecordTitleAttribute(func(r *Redirect) *string { return &r.FromPath }).
		Form(func(r *Redirect) *form.Form {
			return form.New(
				// Kept as Check a link reads a link, so that a reader's link
				// finds it with its host, its query string or a trailing
				// slash.
				form.NewTextInput(&r.FromPath).
					Label(Text.Label("redirects.old_link")).
					PrefixIcon(schema.IconLink).
					Placeholder(Text.Label("redirects.old_link_placeholder")).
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
					Label(Text.Label("redirects.leads_to")).
					Placeholder(Text.Label("redirects.leads_to_placeholder")).
					Required().
					MaxLength(512).
					StartsWith("/"),
				form.NewSelect(&r.Status).
					Label(Text.Label("redirects.status")).
					EnumOptions(statuses...).
					Required().
					Default(StatusMovedPermanently).
					HelperText(Text.Label("redirects.status_help")),
			)
		}).
		Table(func(r *Redirect) *table.Table {
			return table.New(
				table.NewTextColumn(&r.FromPath).
					Label(Text.Label("redirects.old_link")).
					Searchable().
					WithoutSearchFolding().
					Sortable().
					SortCollation(table.CollationBinary).
					Copyable(),
				table.NewTextColumn(&r.ToPath).Label(Text.Label("redirects.leads_to")).Searchable().WithoutSearchFolding(),
				table.NewTextColumn(&r.Status).Label(Text.Label("redirects.status")).Badge().Labels(labels...).Colors(table.ValueColor(StatusFound, schema.ColorWarning)),
				table.NewTextColumn(&r.CreatedAt).Label(Text.Label("redirects.kept")).Since().Sortable(),
			).DefaultSort(&r.CreatedAt, table.SortDirectionDesc)
		})
}
