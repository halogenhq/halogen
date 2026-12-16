package halogen_test

import (
	"context"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

type syndicate[M any] struct{}

func (syndicate[M]) Definition(d *action.Definition[M, destination]) *action.Definition[M, destination] {
	return d.Name("syndicate").Schema(destinationFields)
}

type syndicateAll struct{ syndicate[struct{}] }

func (syndicateAll) Authorize(context.Context, *editor) error { return nil }

func (syndicateAll) Handle(context.Context, *editor, destination) (*action.Result, error) {
	return nil, nil
}

type syndicateSelected[M any] struct{ syndicate[M] }

func (syndicateSelected[M]) Authorize(context.Context, *editor, *M) error { return nil }

func (syndicateSelected[M]) Handle(context.Context, *M, *editor, destination) error { return nil }

// Its list's modals and its record page each have a select whose options the server finds.
func syndicated[M any]() *halogen.Resource[M, editor] {
	page := halogen.For[editor]().NewRecordPage[destination, M]("Syndication").
		Form(func(d *destination) *form.Form { return form.New(destinationFields(d)...) }).
		SubmitFunc(func(context.Context, *editor, *M, destination) (*halogen.Notification, error) { return nil, nil })

	return halogen.For[editor]().NewResource[M]().Policy(openTo[M]()).
		IndexHeaderActions(action.NewResourceAction(syndicateAll{})).
		ToolbarActions(action.NewBulkAction(syndicateSelected[M]{})).
		RecordSubNavigation(halogen.For[editor]().NewSubNavigation[M]().View().Edit().Page(page))
}

// The router refuses two routes that match the same requests as the application starts, so the features whose paths
// have one shape are all in one panel here.
func TestThePanelsRoutesAreToldApartWhereverItsTenantsAre(t *testing.T) {
	columns := func(r *remark) *table.Table { return table.New(table.NewTextColumn(&r.Body)) }
	for name, under := range map[string]func(*halogen.Panel[editor]){
		"no tenants": nil,
		"path":       func(*halogen.Panel[editor]) {},
		"prefix":     func(panel *halogen.Panel[editor]) { panel.TenantRoutePrefix("magazine") },
		"domain":     func(panel *halogen.Panel[editor]) { panel.TenantDomain("{tenant}.example.com") },
	} {
		t.Run(name, func(t *testing.T) {
			articles := syndicated[article]().
				Table(func(a *article) *table.Table { return table.New(table.NewTextColumn(&a.Title)) }).
				Form(func(a *article) *form.Form { return form.New(form.NewTextInput(&a.Title).Required()) }).
				RelationManagers(halogen.For[editor]().NewRelationManager(func(a *article) *[]remark { return &a.Remarks }).Table(columns)).
				Lenses(halogen.For[editor]().NewLens[article]("long-reads").Table(func(a *article) *table.Table { return table.New(table.NewTextColumn(&a.Words)) }))
			remarks := syndicated[remark]().
				Table(columns).
				Form(func(r *remark) *form.Form { return form.New(form.NewTextInput(&r.Body).Required()) }).
				ParentResource(articles, func(r *remark) **article { return &r.Article })
			panel := halogen.NewPanel("admin", editors).Renderer(halogentest.NewFixtureRenderer()).
				Impersonation().PasswordReset().Resources(articles, remarks)
			if under != nil {
				articles.TenantOwnershipRelationship(func(a *article) *int64 { return &a.MagazineID })
				remarks.TenantOwnershipRelationship(func(r *remark) **article { return &r.Article })
				under(panel.Tenant[magazine]())
			}

			laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
		})
	}
}
