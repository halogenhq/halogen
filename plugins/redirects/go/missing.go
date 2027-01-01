package redirects

import (
	"context"
	"errors"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// The addresses that visitors asked for and that the website has no page at,
// the most wanted first.
func missingPageResource[U User](policies policies[U]) *halogen.Resource[MissingPage, U] {
	return halogen.For[U]().NewResource[MissingPage]().
		Policy(halogen.Policy[MissingPage, U]{Owner: "MissingPagePolicy", ViewAny: policies.viewPages, Create: policies.createPage, Update: policies.updatePage, Delete: policies.deletePage}).
		WithoutTenantScope().
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		ModelLabel("missing page").
		PluralModelLabel("missing pages").
		NavigationLabel("Missing pages").
		NavigationIcon(schema.IconSearchX).
		RecordTitleAttribute(func(p *MissingPage) *string { return &p.Path }).
		Form(func(*MissingPage) *form.Form { return form.New() }).
		Table(func(p *MissingPage) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Path).
					Label("Address").
					Searchable().
					WithoutSearchFolding().
					Sortable().
					SortCollation(table.CollationBinary).
					Copyable(),
				table.NewTextColumn(&p.Hits).Label("Visits").Numeric(0).Sortable(),
				table.NewTextColumn(&p.LinkedFrom).Label("Linked from").Placeholder("Unknown"),
				table.NewTextColumn(&p.LastSeenAt).Label("Last visit").Since().Sortable(),
				table.NewTextColumn(&p.FirstSeenAt).Label("First visit").Since().Sortable().ToggleableHiddenByDefault(),
			).
				Tabs(
					table.NewTab("missing").Label("Missing").Constraint(&p.IgnoredAt, table.IsNull()),
					table.NewTab("ignored").Label("Ignored").Constraint(&p.IgnoredAt, table.IsNotNull()),
				).
				DefaultSort(&p.Hits, table.SortDirectionDesc).
				SearchPlaceholder("Search addresses").
				EmptyStateHeading("No missing pages").
				EmptyStateDescription("An address that the website has no page at comes here once somebody asks for it.").
				EmptyStateIcon(schema.IconCircleCheck)
		}).
		RecordActions(
			action.NewRecordAction(AddRedirect[U]{}),
			action.NewRecordAction(IgnorePage[U]{}),
			action.NewRecordAction(ShowPageAgain[U]{}),
			action.NewDeleteAction(),
		).
		ToolbarActions(action.NewBulkAction(AddRedirects[U]{}), action.NewActionGroup(action.NewDeleteBulkAction())).
		AI(func(*MissingPage) *ai.Access {
			return ai.NewReadAccess().Description("The addresses that visitors asked for and that the website has no page at.")
		})
}

// AddRedirectInput is where the missing pages lead, and for how long.
type AddRedirectInput struct {
	ToPath string `json:"to_path"`
	Status Status `json:"status"`
}

func addFields(d *action.Definition[MissingPage, AddRedirectInput]) *action.Definition[MissingPage, AddRedirectInput] {
	return d.Icon(schema.IconCornerDownRight).
		Schema(func(in *AddRedirectInput) []form.Component {
			return []form.Component{leadsTo(&in.ToPath), statusSelect(&in.Status)}
		}).
		ModalSubmitActionLabel("Add a redirect")
}

// The page leaves the list with the redirect that answers it.
func add(ctx context.Context, page *MissingPage, input AddRedirectInput) error {
	if err := settingsOf(ctx).check(ctx, 0, page.Path, input.ToPath); err != nil {
		return err
	}
	taken, err := model.Query[Redirect]().WhereEq("from_path", page.Path).Exists(ctx)
	if err != nil {
		return err
	}
	if taken {
		return refused("to_path", lang.Get(ctx, "This address has a redirect already."))
	}
	redirect := Redirect{FromPath: page.Path, ToPath: input.ToPath, Status: input.Status}
	if err := model.Create(ctx, &redirect); err != nil {
		return err
	}

	return redirect.settle(ctx)
}

// AddRedirect leads a missing page to another address.
type AddRedirect[U User] struct{}

// Definition asks where the page leads.
func (AddRedirect[U]) Definition(d *action.Definition[MissingPage, AddRedirectInput]) *action.Definition[MissingPage, AddRedirectInput] {
	return addFields(d.Label("Add a redirect")).ModalHeading("Add a redirect")
}

// Authorize lets whoever manages the redirects add one.
func (AddRedirect[U]) Authorize(ctx context.Context, user *U, _ *MissingPage) error {
	return manages(ctx, user)
}

// Handle adds the redirect.
func (AddRedirect[U]) Handle(ctx context.Context, page *MissingPage, _ *U, input AddRedirectInput) (*action.Result, error) {
	if err := add(ctx, page, input); err != nil {
		return nil, err
	}

	return action.Success(lang.Get(ctx, ":path leads to :to", "path", page.Path, "to", input.ToPath)), nil
}

// AddRedirects leads the selected missing pages to one address.
type AddRedirects[U User] struct{}

// Definition asks where the pages lead.
func (AddRedirects[U]) Definition(d *action.Definition[MissingPage, AddRedirectInput]) *action.Definition[MissingPage, AddRedirectInput] {
	return addFields(d.Label("Add redirects")).
		ModalHeading("Add redirects").
		ModalDescription("Every selected address leads to the same one.")
}

// Authorize lets whoever manages the redirects add them.
func (AddRedirects[U]) Authorize(ctx context.Context, user *U, _ *MissingPage) error {
	return manages(ctx, user)
}

// Handle adds the redirect of one selected page.
func (AddRedirects[U]) Handle(ctx context.Context, page *MissingPage, _ *U, input AddRedirectInput) error {
	err := add(ctx, page, input)
	if invalid, ok := errors.AsType[*web.InputError](err); ok {
		return action.Fail(invalid.Fields[0].Messages[0])
	}

	return err
}

// IgnorePage hides a missing page that no redirect should answer, such as a
// scanner's, in a tab of its own.
type IgnorePage[U User] struct{}

// Definition offers the action on the pages of the list.
func (IgnorePage[U]) Definition(d *action.Definition[MissingPage, struct{}]) *action.Definition[MissingPage, struct{}] {
	return d.Label("Ignore").Icon(schema.IconEyeOff).VisibleFunc(func(page *MissingPage) bool { return page.IgnoredAt == nil })
}

// Authorize lets whoever manages the redirects ignore a page.
func (IgnorePage[U]) Authorize(ctx context.Context, user *U, _ *MissingPage) error {
	return manages(ctx, user)
}

// Handle ignores the page.
func (IgnorePage[U]) Handle(ctx context.Context, page *MissingPage, _ *U, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, page, db.Values{"ignored_at": date.Now(ctx)}); err != nil {
		return nil, err
	}

	return action.Success(lang.Get(ctx, "The page is ignored.")), nil
}

// ShowPageAgain puts an ignored page back among the missing ones.
type ShowPageAgain[U User] struct{}

// Definition offers the action on the ignored pages.
func (ShowPageAgain[U]) Definition(d *action.Definition[MissingPage, struct{}]) *action.Definition[MissingPage, struct{}] {
	return d.Label("Stop ignoring").Icon(schema.IconEye).VisibleFunc(func(page *MissingPage) bool { return page.IgnoredAt != nil })
}

// Authorize lets whoever manages the redirects show a page again.
func (ShowPageAgain[U]) Authorize(ctx context.Context, user *U, _ *MissingPage) error {
	return manages(ctx, user)
}

// Handle shows the page again.
func (ShowPageAgain[U]) Handle(ctx context.Context, page *MissingPage, _ *U, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, page, db.Values{"ignored_at": nil}); err != nil {
		return nil, err
	}

	return action.Success(lang.Get(ctx, "The page is back in the list.")), nil
}
