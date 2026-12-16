package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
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
					form.NewSelect(&p.ShelfID).Relationship(&p.Shelf, "name").Required().CreateOptionFormWith(build),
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
	refusal := " can't open a modal from the shelf_id select, which only a resource's form does: drop CreateOptionForm, CreateOptionFormWith, EditOptionForm and TableSelect"
	message := boot(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(shelves()).
		Pages(halogen.NewPage[plaque]("Label maker", everyone).
			Form(func(p *plaque) *form.Form {
				return form.New(form.NewSelect(&p.ShelfID).Relationship(&p.Shelf, "name").TableSelect())
			})))
	if want := "its form" + refusal; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}
