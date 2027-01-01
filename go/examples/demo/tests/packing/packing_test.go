// Package packing exercises two ordered has-many repeaters. Neither the
// magazine nor Shop stores positions at both levels.
package packing

import (
	"cmp"
	"context"
	"net/http"
	"slices"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

type shipment struct {
	model.Model
	ID          int64     `json:"id"`
	Destination string    `json:"destination"`
	Parcels     []parcel  `json:"parcels,omitzero" model:"has_many"`
	Couriers    []courier `json:"couriers,omitzero" model:"belongs_to_many"`
}

type courier struct {
	model.Model
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

// Exported, as the repeater's items embed it.
type Trip struct {
	Leg string `json:"leg"`
}

type parcel struct {
	model.Model
	ID         int64  `json:"id"`
	ShipmentID int64  `json:"shipment_id"`
	Label      string `json:"label"`
	Position   int32  `json:"position"`
	Lines      []line `json:"lines,omitzero" model:"has_many"`
}

type line struct {
	model.Model
	ID       int64  `json:"id"`
	ParcelID int64  `json:"parcel_id"`
	Product  string `json:"product"`
	Position int32  `json:"position"`
}

func migrate(ctx context.Context) error {
	return cmp.Or(
		schema.Create(ctx, "shipments", func(t *schema.Blueprint) {
			t.ID()
			t.String("destination")
		}),
		schema.Create(ctx, "parcels", func(t *schema.Blueprint) {
			t.ID()
			t.ForeignID("shipment_id").Constrained()
			t.String("label")
			t.Integer("position")
		}),
		schema.Create(ctx, "lines", func(t *schema.Blueprint) {
			t.ID()
			t.ForeignID("parcel_id").Constrained()
			t.String("product")
			t.Integer("position")
		}),
		schema.Create(ctx, "couriers", func(t *schema.Blueprint) {
			t.ID()
			t.String("name")
		}),
		schema.Create(ctx, "courier_shipment", func(t *schema.Blueprint) {
			t.ForeignID("courier_id").Constrained()
			t.ForeignID("shipment_id").Constrained()
			t.String("leg")
		}),
	)
}

func policy[M any]() halogen.Policy[M, models.User] {
	anyone := func() auth.Ability[models.User] {
		return func(context.Context, *models.User) error { return nil }
	}
	each := func(*M) auth.Ability[models.User] { return anyone() }

	return halogen.Policy[M, models.User]{ViewAny: anyone, Create: anyone, Update: each, Delete: each}
}

func packing(saved func(context.Context, *line) error) laraveltest.Option {
	panels := halogen.For[models.User]()
	linePolicy := policy[line]()
	linePolicy.Create = func() auth.Ability[models.User] {
		return func(_ context.Context, user *models.User) error { return auth.Allow(user.Role != models.RoleModerator) }
	}
	linePolicy.Delete = func(record *line) auth.Ability[models.User] {
		return func(_ context.Context, user *models.User) error {
			return auth.Allow(record.Product != "Ink" || user.IsAdmin())
		}
	}
	lines := panels.NewResource[line]().WithoutCreatePage().Policy(linePolicy).
		Table(func(l *line) *table.Table { return table.New(table.NewTextColumn(&l.Product)) })
	parcels := panels.NewResource[parcel]().WithoutCreatePage().Policy(policy[parcel]()).
		Table(func(p *parcel) *table.Table { return table.New(table.NewTextColumn(&p.Label)) })
	shipments := panels.NewResource[shipment]().Policy(policy[shipment]()).
		Table(func(s *shipment) *table.Table { return table.New(table.NewTextColumn(&s.Destination)) }).
		Form(func(s *shipment) *form.Form {
			return form.New(
				form.NewTextInput(&s.Destination).Required(),
				form.NewHasManyRepeater(&s.Parcels).
					OrderColumn(func(p *parcel) *int32 { return &p.Position }).
					Schema(func(p *parcel) []form.Component {
						return []form.Component{
							form.NewTextInput(&p.Label).Required(),
							form.NewHasManyRepeater(&p.Lines).
								OrderColumn(func(l *line) *int32 { return &l.Position }).
								Schema(func(l *line) []form.Component {
									return []form.Component{form.NewTextInput(&l.Product).Required()}
								}).AfterCreate(saved).AfterSave(saved),
						}
					}),
				form.NewBelongsToManyRepeater(&s.Couriers, func(c *courier) *string { return &c.Name }).Schema(func(c *Trip) []form.Component {
					return []form.Component{form.NewTextInput(&c.Leg).Required()}
				}),
			)
		}).
		RecordActions(action.NewReplicateAction().
			CopiedItems(func(s *shipment) []any { return []any{&s.Parcels, &s.Couriers} }).
			MutateRecordDataFunc(func(data *form.FormData[shipment], _ *shipment) {
				copied := data.Record()
				copied.Parcels = slices.DeleteFunc(copied.Parcels, func(p parcel) bool { return p.Label == "Spare" })
			}))
	couriers := panels.NewResource[courier]().WithoutCreatePage().Policy(policy[courier]()).
		Table(func(c *courier) *table.Table { return table.New(table.NewTextColumn(&c.Name)) })
	panel := halogen.NewPanel("packing", policies.ViewPanel).Renderer(react.New()).WithoutErrorNotifications().Resources(shipments, parcels, lines, couriers)

	return laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, panel)
		options.Migrations = append(options.Migrations, db.Migration{Name: "2026_12_20_000001_create_packing_tables", Run: migrate})
	})
}

func TestAShipmentKeepsTheKeysAndPositionsOfItsParcelsAndLines(t *testing.T) {
	type item struct {
		id       int64
		product  string
		position int32
	}
	var saved []item
	client := tests.New(t, packing(func(_ context.Context, record *line) error {
		saved = append(saved, item{record.ID, record.Product, record.Position})
		if record.Product == "Recalled" {
			return &web.Error{Status: http.StatusConflict}
		}

		return nil
	}))
	ctx := client.Context()
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	type fields = map[string]any
	const path = "/packing/shipments"
	admin.PostJSON(path, fields{
		"destination": "Hanoi",
		"parcels": []fields{
			{"label": "Desk", "lines": []fields{{"product": "Lamp"}, {"product": "Pen"}, {"product": "Pad"}}},
			{"label": "Books", "lines": []fields{{"product": "Atlas"}}},
			{"label": "Spare", "lines": []fields{{"product": "Ink"}}},
		},
	}).AssertFound()

	order, err := model.Query[shipment]().First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	parcels, err := model.Query[parcel]().WhereEq("shipment_id", order.ID).OrderBy("position").Get(ctx)
	if err != nil || len(parcels) != 3 {
		t.Fatalf("want three parcels, got %v, %v", parcels, err)
	}
	desk, books, spare := parcels[0], parcels[1], parcels[2]
	if desk.Position != 1 || books.Position != 2 || spare.Position != 3 {
		t.Fatalf("unexpected parcel positions %v", parcels)
	}
	lines := func(p parcel, count int) []line {
		t.Helper()
		records, err := model.Query[line]().WhereEq("parcel_id", p.ID).OrderBy("position").Get(ctx)
		if err != nil || len(records) != count {
			t.Fatalf("want %d lines for %s, got %v, %v", count, p.Label, records, err)
		}

		return records
	}
	items := lines(desk, 3)
	lamp, pen, pad := items[0], items[1], items[2]
	atlas, ink := lines(books, 1)[0], lines(spare, 1)[0]
	want := []item{{lamp.ID, "Lamp", 1}, {pen.ID, "Pen", 2}, {pad.ID, "Pad", 3}, {atlas.ID, "Atlas", 1}, {ink.ID, "Ink", 1}}
	if !slices.Equal(saved, want) {
		t.Fatalf("after create saw %v, want %v", saved, want)
	}

	url := path + "/" + strconv.FormatInt(order.ID, 10)
	repack := func(product string) fields {
		return fields{"destination": "Hue", "parcels": []fields{
			{"id": books.ID, "label": "Maps", "lines": []fields{{"id": atlas.ID, "product": "Atlas"}}},
			{"id": desk.ID, "label": "Desk", "lines": []fields{{"id": pen.ID, "product": "Pencil"}, {"id": lamp.ID, "product": product}}},
		}}
	}
	saved = nil
	admin.WithHeader("If-Match", "*").PatchJSON(url, repack("Recalled")).AssertConflict()
	if !slices.Equal(saved, []item{{pen.ID, "Pencil", 1}, {lamp.ID, "Recalled", 2}}) {
		t.Fatalf("the failing save reached %v", saved)
	}
	client.AssertDatabaseHas("shipments", db.Values{"id": order.ID, "destination": "Hanoi"})
	client.AssertDatabaseHas("parcels", db.Values{"id": books.ID, "label": "Books", "position": 2})
	client.AssertDatabaseHas("lines", db.Values{"id": pen.ID, "product": "Pen", "position": 2})
	client.AssertDatabaseHas("lines", db.Values{"id": lamp.ID, "product": "Lamp", "position": 1})

	// Removing Spare would delete Ink, the only line the editor must keep.
	tests.As(t, client, models.RoleEditor).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(url, repack("Lamp")).AssertForbidden()
	client.AssertDatabaseHas("parcels", db.Values{"id": spare.ID})
	client.AssertDatabaseHas("lines", db.Values{"id": ink.ID})
	client.AssertDatabaseHas("lines", db.Values{"id": pad.ID})
	client.AssertDatabaseHas("shipments", db.Values{"id": order.ID, "destination": "Hanoi"})

	saved = nil
	admin.WithHeader("If-Match", "*").PatchJSON(url, repack("Lamp")).AssertFound()
	if !slices.Equal(saved, []item{{pen.ID, "Pencil", 1}, {lamp.ID, "Lamp", 2}}) {
		t.Errorf("after save saw %v", saved)
	}
	client.AssertDatabaseHas("shipments", db.Values{"id": order.ID, "destination": "Hue"})
	client.AssertDatabaseHas("parcels", db.Values{"id": books.ID, "label": "Maps", "position": 1})
	client.AssertDatabaseHas("parcels", db.Values{"id": desk.ID, "position": 2})
	client.AssertDatabaseHas("lines", db.Values{"id": pen.ID, "parcel_id": desk.ID, "product": "Pencil", "position": 1})
	client.AssertDatabaseHas("lines", db.Values{"id": lamp.ID, "parcel_id": desk.ID, "position": 2})
	client.AssertDatabaseHas("lines", db.Values{"id": atlas.ID, "parcel_id": books.ID})
	client.AssertDatabaseMissing("lines", db.Values{"id": pad.ID})
	client.AssertDatabaseMissing("lines", db.Values{"id": ink.ID})
	client.AssertDatabaseMissing("parcels", db.Values{"id": spare.ID})
}

func TestACopyTakesTheItemsThatItNamesWithTheOnesInThem(t *testing.T) {
	client := tests.New(t, packing(func(context.Context, *line) error { return nil }))
	ctx := client.Context()
	source := shipment{Destination: "Hanoi"}
	if err := model.Create(ctx, &source); err != nil {
		t.Fatal(err)
	}
	for position, label := range []string{"Desk", "Books", "Spare"} {
		packed := parcel{ShipmentID: source.ID, Label: label, Position: int32(position + 1)}
		if err := model.Create(ctx, &packed); err != nil {
			t.Fatal(err)
		}
		if err := model.Create(ctx, &line{ParcelID: packed.ID, Product: label + " line", Position: 1}); err != nil {
			t.Fatal(err)
		}
	}
	lan := courier{Name: "Lan"}
	if err := model.Create(ctx, &lan); err != nil {
		t.Fatal(err)
	}
	if err := model.AttachWith(ctx, &source, map[int64]db.Values{lan.ID: {"leg": "Port"}}, "couriers"); err != nil {
		t.Fatal(err)
	}
	url := "/packing/shipments/" + strconv.FormatInt(source.ID, 10)
	for _, copies := range []struct {
		role  models.Role
		lines []string
		toast string
	}{
		{models.RoleAdmin, []string{"Desk line", "Books line"}, ""},
		{models.RoleModerator, nil, "Not copied: Lines"},
	} {
		user := tests.As(t, client, copies.role)
		edit := halogentest.CallAction(user, url, "replicate", nil).AssertOK()
		if copies.toast == "" {
			edit.AssertFlashMissing("toasts.0.body")
		} else {
			edit.AssertFlash("toasts.0.body", copies.toast)
		}
		replica, err := model.Query[shipment]().With("parcels.lines").OrderByDesc("id").First(ctx)
		if err != nil || replica.ID == source.ID {
			t.Fatalf("the copy is %+v: %v", replica, err)
		}
		var labels, products []string
		for _, packed := range replica.Parcels {
			labels = append(labels, packed.Label)
			for _, held := range packed.Lines {
				products = append(products, held.Product)
			}
		}
		if !slices.Equal(labels, []string{"Desk", "Books"}) || !slices.Equal(products, copies.lines) {
			t.Errorf("the %s's copy holds %v with %v", copies.role, labels, products)
		}
		client.AssertDatabaseHas("courier_shipment", db.Values{"courier_id": lan.ID, "shipment_id": replica.ID, "leg": "Port"})
	}
	client.AssertDatabaseCount("lines", 5)
	client.AssertDatabaseHas("parcels", db.Values{"shipment_id": source.ID, "label": "Spare"})
}
