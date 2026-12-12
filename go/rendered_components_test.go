package halogen_test

import (
	"context"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

// shipmentMap is what a host's map of shipments draws.
type shipmentMap struct {
	Region string `json:"region"`
}

func (shipmentMap) Component() string { return "ShipmentMap" }

// shipments is a widget that a host's component draws.
type shipments struct{}

func (shipments) Content(context.Context, *widgets.Context[user, struct{}]) (*widgets.Custom[shipmentMap], error) {
	return widgets.NewCustom(shipmentMap{Region: "north"}), nil
}

func TestTheBootRefusesTheManagersAndWidgetsComponentsThatNoModuleLists(t *testing.T) {
	bookshelf := halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books }).
		Form(func(b *book) *form.Form { return form.New(form.NewCustomField(&b.Title, "SpineLabel")) }).
		Table(func(b *book) *table.Table { return table.New(table.NewCustomColumn(&b.Title, "SpineColumn")) })
	panel := halogen.NewPanel("admin", everyone()).Renderer(halogentest.NewFixtureRenderer()).
		Resources(shelves(bookshelf).HeaderWidgets(widgets.New(shipments{})), books()).
		Dashboards(halogen.NewDashboard[user, struct{}]("reports").Widgets(widgets.New(shipments{})))

	message := panel.Check().Error()
	for _, want := range []string{
		"the admin panel's shelves resource's books relation manager renders the component SpineLabel, which none of the panel's asset modules lists",
		"the admin panel's shelves resource's books relation manager renders the component SpineColumn, which none of the panel's asset modules lists",
		"the admin panel's shelves resource renders the component ShipmentMap, which none of the panel's asset modules lists",
		`the admin panel's dashboard at "/reports" renders the component ShipmentMap, which none of the panel's asset modules lists`,
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}
