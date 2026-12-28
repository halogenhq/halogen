package halogen_test

import (
	"context"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

func TestAPanelRefusesACreateOptionFormThatTheRelatedResourceCantSave(t *testing.T) {
	plaques := func(build func(s *shelf) *form.Form) *halogen.Resource[plaque, user] {
		return panels.NewResource[plaque]().
			Policy(open[plaque]()).
			Form(func(p *plaque) *form.Form {
				return form.New(
					form.NewTextInput(&p.Label).Required(),
					form.NewSelect(&p.ShelfID).Relationship(&p.Shelf, &p.Shelf.Name).Required().CreateOptionFormWith(build),
				)
			}).
			Table(func(p *plaque) *table.Table { return table.New(table.NewTextColumn(&p.Label)) })
	}
	named := shelves().Form(func(s *shelf) *form.Form { return form.New(form.NewTextInput(&s.Name).Required()) })
	unnamed := shelves().Form(func(*shelf) *form.Form { return form.New() })
	prefix := "halogen: the admin panel's plaques resource: its shelf_id select creates a record through a form that the shelves resource can't save: "

	for _, tc := range []struct {
		shelves *halogen.Resource[shelf, user]
		build   func(s *shelf) *form.Form
		want    string
	}{
		{unnamed, func(s *shelf) *form.Form { return form.New(form.NewTextInput(&s.Name).Required()) }, "the resource's own form has no field name, which it could save"},
		{named, func(*shelf) *form.Form { return form.New() }, "it leaves out name, whose column the model requires and the resource's own form fills on a create: add the field"},
		{named, func(s *shelf) *form.Form { return form.New(form.NewTextInput(&s.Name)) }, "a create could leave out name, whose column the model requires: make the field Required, or give it a Default"},
	} {
		message := boot(t, halogen.NewPanel("admin", everyone).Resources(plaques(tc.build), tc.shelves))
		if !strings.Contains(message, prefix+tc.want) {
			t.Errorf("the boot error doesn't say %q:\n%s", prefix+tc.want, message)
		}
	}

	booking := func(s *shelf) *form.Form { return form.New(form.NewTextInput(&s.Name).Required().MaxLength(40)) }
	if message := boot(t, halogen.NewPanel("admin", everyone).Resources(plaques(booking), named)); strings.Contains(message, "can't save") {
		t.Errorf("a form that the shelves resource saves fails:\n%s", message)
	}
}

func TestOnlyAResourcesFormOpensAModalFromASelect(t *testing.T) {
	refusal := " can't open a modal from the shelf_id select, which only the form of a resource or of a relation manager does: drop CreateOptionForm, CreateOptionFormWith, EditOptionForm and TableSelect"
	message := boot(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(shelves()).
		Pages(halogen.NewPage[plaque]("Label maker", everyone).
			Form(func(p *plaque) *form.Form {
				return form.New(form.NewSelect(&p.ShelfID).Relationship(&p.Shelf, &p.Shelf.Name).TableSelect())
			})))
	if want := "its form" + refusal; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

type cabinet struct {
	ID      int64    `json:"id"`
	Name    string   `json:"name"`
	Drawers []drawer `json:"drawers,omitzero" model:"has_many"`
}

type drawer struct {
	ID        int64  `json:"id"`
	CabinetID *int64 `json:"cabinet_id"`
	ShelfID   int64  `json:"shelf_id"`
	Shelf     *shelf `json:"shelf,omitzero" model:"belongs_to"`
	Label     string `json:"label"`
}

func TestAPanelRefusesACreateOptionFormOfAManagersFormThatTheRelatedResourceCantSave(t *testing.T) {
	message := func(build func(s *shelf) *form.Form) string {
		t.Helper()
		manager := panels.NewRelationManager(func(c *cabinet) *[]drawer { return &c.Drawers }).
			Form(func(d *drawer) *form.Form {
				return form.New(
					form.NewTextInput(&d.Label).Required(),
					form.NewSelect(&d.ShelfID).Relationship(&d.Shelf, &d.Shelf.Name).Required().CreateOptionFormWith(build),
				)
			}).
			Table(func(d *drawer) *table.Table { return table.New(table.NewTextColumn(&d.Label)) })

		return boot(t, halogen.NewPanel("admin", everyone).Resources(
			shelves().Form(func(s *shelf) *form.Form { return form.New(form.NewTextInput(&s.Name).Required()) }),
			panels.NewResource[drawer]().
				Policy(open[drawer]()).
				Table(func(d *drawer) *table.Table { return table.New(table.NewTextColumn(&d.Label)) }),
			panels.NewResource[cabinet]().
				Policy(open[cabinet]()).
				Table(func(c *cabinet) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
				RelationManagers(manager),
		))
	}

	want := "the admin panel's cabinets resource's drawers relation manager: its shelf_id select creates a record through a form that the shelves resource can't save: it leaves out name"
	if got := message(func(*shelf) *form.Form { return form.New() }); !strings.Contains(got, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, got)
	}
	if got := message(func(s *shelf) *form.Form { return form.New(form.NewTextInput(&s.Name).Required()) }); strings.Contains(got, "drawers relation manager") {
		t.Errorf("a manager's select that creates a shelf fails:\n%s", got)
	}
}

type shelving struct {
	ShelfID int64  `json:"shelf_id"`
	Shelf   *shelf `json:"shelf,omitzero" model:"belongs_to"`
}

type reshelve struct{}

func (reshelve) Definition(d *action.Definition[struct{}, shelving]) *action.Definition[struct{}, shelving] {
	return d.Schema(func(in *shelving) []form.Component {
		return []form.Component{form.NewSelect(&in.ShelfID).Relationship(&in.Shelf, &in.Shelf.Name).CreateOptionForm()}
	})
}

func (reshelve) Authorize(context.Context, *user) error { return nil }

func (reshelve) Handle(context.Context, *user, shelving) (*action.Result, error) { return nil, nil }

func TestAPageRefusesAnOptionFormInItsActionsModal(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(shelves()).
		Pages(halogen.NewPage[plaque]("Label maker", everyone).HeaderActions(action.NewPageAction(reshelve{}))))
	want := "the reshelve action's modal can't open an option form from the shelf_id select, which only the actions of a resource and of a relation manager do: drop CreateOptionForm, CreateOptionFormWith and EditOptionForm"
	if !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}
