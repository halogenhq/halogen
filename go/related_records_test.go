package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"
)

type crate struct {
	ID        int64    `json:"id"`
	Name      string   `json:"name"`
	CourierID int64    `json:"courier_id"`
	Courier   *courier `json:"courier,omitzero" model:"belongs_to"`
	Seal      *seal    `json:"seal,omitzero" model:"has_one"`
	Latest    *seal    `json:"latest,omitzero" model:"has_one,of_many=latest"`
	Seals     []seal   `json:"seals,omitzero" model:"has_many"`
}

type courier struct {
	ID     int64   `json:"id"`
	Name   string  `json:"name"`
	Phone  *string `json:"phone"`
	Crates []crate `json:"crates,omitzero" model:"has_many"`
}

type seal struct {
	ID      int64  `json:"id"`
	CrateID int64  `json:"crate_id"`
	Motif   string `json:"motif"`
	Crate   *crate `json:"crate,omitzero" model:"belongs_to"`
}

func couriers() *halogen.Resource[courier, user] {
	return panels.NewResource[courier]().Policy(open[courier]()).
		Table(func(c *courier) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })
}

func seals() *halogen.Resource[seal, user] {
	return panels.NewResource[seal]().Policy(open[seal]()).
		Table(func(s *seal) *table.Table { return table.New(table.NewTextColumn(&s.Motif)) })
}

func crates(build func(p *crate) []form.Component) *halogen.Resource[crate, user] {
	return panels.NewResource[crate]().Policy(open[crate]()).
		Form(func(p *crate) *form.Form {
			return form.New(append([]form.Component{form.NewTextInput(&p.Name).Required()}, build(p)...)...)
		}).
		Table(func(p *crate) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
}

func named(c *courier) []form.Component {
	return []form.Component{form.NewTextInput(&c.Name).Required(), form.NewTextInput(&c.Phone)}
}

func motif(s *seal) []form.Component {
	return []form.Component{form.NewTextInput(&s.Motif).Required()}
}

func TestAPanelTakesAFormThatEditsTheRecordsOfABelongsToAndOfAHasOne(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).Resources(couriers(), seals(), crates(func(p *crate) []form.Component {
		return []form.Component{
			form.NewGroup().Relationship(&p.Courier, named),
			form.NewFieldset("Seal").Relationship(&p.Seal, motif),
		}
	})))
	if strings.Contains(message, "crates resource") {
		t.Errorf("the form fails:\n%s", message)
	}
}

func TestAPanelRefusesALayoutThatCantEditItsRelatedRecord(t *testing.T) {
	for _, c := range []struct {
		build func(p *crate) []form.Component
		want  string
	}{
		{
			func(p *crate) []form.Component {
				return []form.Component{form.NewGroup().Relationship(&p.Latest, motif)}
			},
			"a group edits the latest relationship, which picks its record among several: edit the record in its own resource, or through a has_one without of_many",
		},
		{
			func(p *crate) []form.Component {
				return []form.Component{form.NewFieldset("Seal").Schema(form.NewTextInput(&p.Name)).Relationship(&p.Seal, motif)}
			},
			`the "Seal" fieldset edits the seal relationship's record, so it holds that record's fields alone: put the form's own components in another layout`,
		},
		{
			func(p *crate) []form.Component {
				return []form.Component{form.NewGroup().Relationship(&p.Seal, func(s *seal) []form.Component {
					return []form.Component{form.NewTextInput(&s.Motif).Required(), form.NewGroup().Relationship(&s.Crate, func(p *crate) []form.Component {
						return []form.Component{form.NewTextInput(&p.Name)}
					})}
				})}
			},
			"a group edits the crate relationship's record, which only the form of a resource's own create and edit pages can: edit the record there, or in its own resource",
		},
		{
			func(p *crate) []form.Component {
				return []form.Component{form.NewGroup().Relationship(&p.Courier, named), form.NewSelect(&p.CourierID).Relationship(&p.Courier, &p.Courier.Name).Required()}
			},
			"its form edits the courier relationship's record and writes its foreign key courier_id too, which would relate another record: keep the layout or the field",
		},
		{
			func(p *crate) []form.Component {
				return []form.Component{form.NewGroup().Relationship(&p.Seal, motif), form.NewFieldset("Seal").Relationship(&p.Seal, motif)}
			},
			"its form edits the seal relationship's record in two layouts: put its fields in one",
		},
		{
			func(p *crate) []form.Component {
				return []form.Component{form.NewGroup().Relationship(&p.Courier, func(c *courier) []form.Component {
					return []form.Component{form.NewTextInput(&c.Name)}
				})}
			},
			"its form's courier relationship: its record could leave out name, whose column courier requires",
		},
		{
			func(p *crate) []form.Component {
				return []form.Component{form.NewGroup().VisibleWhen(form.Field(&p.Name).Filled()).Relationship(&p.Courier, named)}
			},
			"its form: a create could leave out courier_id, whose column the model requires",
		},
	} {
		message := boot(t, halogen.NewPanel("admin", everyone).Resources(couriers(), seals(), crates(c.build)))
		if !strings.Contains(message, "the admin panel's crates resource") || !strings.Contains(message, c.want) {
			t.Errorf("the boot error doesn't say %q:\n%s", c.want, message)
		}
	}
}

func TestAPanelRefusesALayoutOverARelatedRecordWhereNoPolicyCanDecideIt(t *testing.T) {
	sealed := func(p *crate) []form.Component {
		return []form.Component{form.NewGroup().Relationship(&p.Seal, motif)}
	}
	for want, resources := range map[string][]halogen.PanelResource[user]{
		"its seal relationship's layout writes a record of halogen_test.seal, which the panel has no resource of: take it out, run `laravel make:halogen-resource seal` and put it back beside that resource": {crates(sealed)},
		"its form edits the seal relationship's record, but the one modal of a simple resource can't follow each record's policy: give the resource its own create and edit pages, or edit the record in its own resource": {
			seals(), crates(sealed).Simple(),
		},
		"its form edits the seal relationship's record, but a relation manager's one modal can't follow each record's policy: edit it on the create and edit pages of the manager's own resource, or in the record's": {
			seals(), crates(sealed), couriers().RelationManagers(panels.NewRelationManager(func(c *courier) *[]crate { return &c.Crates }).
				Form(func(p *crate) *form.Form {
					return form.New(append([]form.Component{form.NewTextInput(&p.Name).Required()}, sealed(p)...)...)
				}).
				Table(func(p *crate) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })),
		},
	} {
		if message := boot(t, halogen.NewPanel("admin", everyone).Resources(resources...)); !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}
