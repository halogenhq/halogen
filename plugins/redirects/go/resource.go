package redirects

import (
	"context"
	"strconv"
	"strings"

	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// A path tells case and accents apart, so the addresses are searched and
// sorted as written. Newest first, which puts the last renames on top.
func redirectResource[U User](policies policies[U]) *halogen.Resource[Redirect, U] {
	return halogen.For[U]().NewResource[Redirect]().
		Policy(halogen.Policy[Redirect, U]{Owner: "RedirectPolicy", ViewAny: policies.viewAny, Create: policies.create, Update: policies.update, Delete: policies.delete}).
		WithoutTenantScope().
		ModelLabel("redirect").
		PluralModelLabel("redirects").
		NavigationLabel("Redirects").
		NavigationIcon(schema.IconArrowRightLeft).
		RecordTitleAttribute(func(r *Redirect) *string { return &r.FromPath }).
		Form(func(r *Redirect) *form.Form {
			return form.New(
				form.NewTextInput(&r.FromPath).
					Label("From").
					PrefixIcon(schema.IconLink).
					Placeholder("/an-old-address").
					Required().
					MaxLength(longest).
					Unique().
					// A pasted address is kept as a visitor's is looked up, by its path.
					DehydrateStateFunc(func(state any) any {
						if link, ok := state.(string); ok && strings.TrimSpace(link) != "" {
							return PathOf(link)
						}
						return state
					}).
					HelperText("End it in /* for a whole section, as in /blog/*."),
				leadsTo(&r.ToPath),
				statusSelect(&r.Status),
			)
		}).
		Table(func(r *Redirect) *table.Table {
			return table.New(
				table.NewTextColumn(&r.FromPath).
					Label("From").
					Searchable().
					WithoutSearchFolding().
					Sortable().
					SortCollation(table.CollationBinary).
					Copyable(),
				table.NewTextColumn(&r.ToPath).Label("Leads to").Searchable().WithoutSearchFolding(),
				table.NewTextColumn(&r.Status).Label("Type").Badge().EnumLabels(statuses...).Colors(table.ValueColor(StatusTemporary, schema.ColorWarning)),
				table.NewTextColumn(&r.Hits).Label("Visits").Numeric(0).Sortable(),
				table.NewTextColumn(&r.LastHitAt).Label("Last visit").Since().Placeholder("None yet").Sortable(),
				table.NewTextColumn(&r.CreatedAt).Label("Added").Since().Sortable().ToggleableHiddenByDefault(),
			).
				Tabs(
					table.NewTab("all").Label("All"),
					table.NewTab("renames").Label("Kept from renames").Constraint(&r.OwnerType, table.IsNotNull()),
					table.NewTab("by_hand").Label("Added by hand").Constraint(&r.OwnerType, table.IsNull()),
				).
				DefaultSort(&r.CreatedAt, table.SortDirectionDesc).
				SearchPlaceholder("Search both addresses").
				EmptyStateHeading("No redirects").
				EmptyStateDescription("A renamed record keeps its old address here.").
				EmptyStateIcon(schema.IconArrowRightLeft)
		}).
		IndexHeaderActions(action.NewResourceAction(CheckLink[U]{})).
		RecordActions(action.NewEditAction(), action.NewDeleteAction()).
		ToolbarActions(action.NewActionGroup(action.NewDeleteBulkAction())).
		MutateBeforeCreate(func(ctx context.Context, data *form.FormData[Redirect]) error {
			return checkForm(ctx, data, &Redirect{})
		}).
		MutateBeforeSave(checkForm).
		AfterCreate(func(ctx context.Context, redirect *Redirect) error { return redirect.settle(ctx) }).
		AfterSave(func(ctx context.Context, redirect *Redirect) error { return redirect.settle(ctx) }).
		AI(func(*Redirect) *ai.Access {
			return ai.NewReadAccess().Description("The website's old addresses and where each leads.").Create().Update().Delete()
		})
}

// The field of the address that a redirect leads to, in the form and in a
// missing page's modal.
func leadsTo(to *string) *form.TextInput {
	return form.NewTextInput(to).Label("Leads to").Placeholder("/the-page-that-answers-it").Required().MaxLength(2048)
}

func statusSelect(status *Status) *form.Select {
	return form.NewSelect(status).
		Label("Type").
		EnumOptions(statuses...).
		Required().
		Default(StatusPermanent).
		HelperText("Temporary if the old address comes back.")
}

func checkForm(ctx context.Context, data *form.FormData[Redirect], redirect *Redirect) error {
	// A write over the API may leave a field out.
	from, ok := data.Get(&data.Record().FromPath)
	if !ok {
		from = redirect.FromPath
	}
	to, ok := data.Get(&data.Record().ToPath)
	if !ok {
		to = redirect.ToPath
	}
	if from == "" || to == "" {
		return nil
	}

	return settingsOf(ctx).check(ctx, redirect.ID, from, to)
}

// The title of the record that kept each of the redirects whose keys are
// keys, or its kind and key for a user who may not view it.
func owners[U User](ctx context.Context, _ string, keys []string, _ *U) (map[string]any, error) {
	var ids []int64
	for _, key := range keys {
		if id, err := strconv.ParseInt(key, 10, 64); err == nil {
			ids = append(ids, id)
		}
	}
	redirects, err := model.Query[Redirect]().WhereIn("id", ids).WhereNotNull("owner_type").WhereNotNull("owner_id").Get(ctx)
	if err != nil {
		return nil, err
	}
	kept := map[string][]Redirect{}
	for _, redirect := range redirects {
		kept[*redirect.OwnerType] = append(kept[*redirect.OwnerType], redirect)
	}
	titles := map[string]any{}
	for kind, redirects := range kept {
		owners := make([]string, len(redirects))
		for i, redirect := range redirects {
			owners[i] = *redirect.OwnerID
		}
		links, err := halogen.RecordLinks(ctx, kind, owners)
		if err != nil {
			return nil, err
		}
		for _, redirect := range redirects {
			title := kind + " " + *redirect.OwnerID
			if link, ok := links[*redirect.OwnerID]; ok {
				title = link.Title
			}
			titles[strconv.FormatInt(redirect.ID, 10)] = title
		}
	}

	return titles, nil
}

// CheckLinkInput is the address that CheckLink looks up.
type CheckLinkInput struct {
	Link string `json:"link"`
}

// CheckLink says where an address of the website leads, for whoever answers a
// visitor whose link no longer works. The address may be pasted whole.
type CheckLink[U User] struct{}

// Definition asks for the link.
func (CheckLink[U]) Definition(d *action.Definition[struct{}, CheckLinkInput]) *action.Definition[struct{}, CheckLinkInput] {
	return d.Label("Check a link").
		Icon(schema.IconSearchCheck).
		Schema(func(in *CheckLinkInput) []form.Component {
			return []form.Component{form.NewTextInput(&in.Link).
				Label("Link").
				Placeholder("https://example.com/an-old-address").
				Required().
				MaxLength(2048)}
		}).
		ModalHeading("Check a link").
		ModalSubmitActionLabel("Check")
}

// Authorize lets whoever sees the redirects check a link.
func (CheckLink[U]) Authorize(ctx context.Context, user *U) error { return sees(ctx, user) }

// Handle follows the link's redirects and says where they end.
func (CheckLink[U]) Handle(ctx context.Context, _ *U, input CheckLinkInput) (*action.Result, error) {
	path := PathOf(input.Link)
	leads, err := settingsOf(ctx).lead(ctx, path)
	switch {
	case err != nil:
		return nil, err
	case leads.broken:
		return action.Danger(lang.Get(ctx, ":path has a redirect that leads back to itself", "path", path)), nil
	case leads.address == "":
		return action.Notify(halogen.NewNotification(lang.Get(ctx, ":path has no redirect", "path", path)).Status(schema.StatusInfo)), nil
	}

	return action.Success(lang.Get(ctx, ":path leads to :to, with a :code", "path", path, "to", leads.address, "code", leads.status.Code())), nil
}
