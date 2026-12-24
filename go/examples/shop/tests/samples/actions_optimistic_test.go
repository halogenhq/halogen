package samples

import (
	"context"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/bootstrap"
	"shop/database/factories"
	optimistic "shop/docs/actions/results/optimistic"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheRowsShowTheShipmentAtOnce(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		orders := ownActions(shop.Orders().
			RecordActions(action.NewRecordAction(optimistic.MarkAsShipped{}), action.NewRecordAction(optimistic.RefundOrder{})).
			ToolbarActions(action.NewBulkAction(optimistic.MarkSelectedAsShipped{})))
		products := shop.Products().RecordActions(action.NewRecordAction(optimistic.ToggleFeatured{}))
		panel := shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).
			Renderer(react.New()).
			DatabaseNotifications(shop.Notifications).
			Resources(orders, products, shop.Customers(), shop.OrderItems(), shop.Categories(), shop.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	admin := client.Create(factories.User)
	order := client.Create(factories.Order)
	list := client.ActingAs(&admin).Get("/admin/orders?search=" + order.Number).AssertOK()
	list.AssertProp("resource.table.recordActions.0.optimistic.status", "shipped")
	list.AssertProp("resource.table.recordActions.1.requiresVersion", true)
	list.AssertProp("resource.table.toolbarActions.0.optimistic.status", "shipped")

	catalog := client.ActingAs(&admin).Get("/admin/products?search=Aria").AssertOK()
	featured := halogentest.ReadList(t, catalog).RecordActionState("aria-wireless-headphones", "toggle-featured")
	if string(featured.Optimistic["featured"]) != "false" || featured.Version == nil {
		t.Fatalf("the featured headphones' toggle shows %v at version %v", featured.Optimistic, featured.Version)
	}
	stale := *featured.Version
	halogentest.CallActionAsShown(client.ActingAs(&admin).Client.From("/admin/products"), "/admin/products/aria-wireless-headphones", "toggle-featured", stale, nil).AssertRedirect("/admin/products")
	refused := halogentest.Toasts(t, halogentest.CallActionAsShown(client.ActingAs(&admin).Client.From("/admin/products"), "/admin/products/aria-wireless-headphones", "toggle-featured", stale, nil))
	if len(refused) != 1 || refused[0].Title != "The product has changed. Reload and try again." {
		t.Fatalf("a run on the stale row shows %+v", refused)
	}
}

func TestTheIneligibleActionsDontBoot(t *testing.T) {
	for want, r := range map[string]halogen.PanelResource[models.User]{
		"its record action 1: the add-note action has fields, whose errors keep its modal open, so it can't show its outcome at once: drop its Optimistic":                                                 ownActions(shop.Orders().RecordActions(action.NewRecordAction(withInput{}))),
		"its toolbar action 1: the action mark-selected-as-shipped runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo":                              ownActions(shop.Orders().ToolbarActions(action.NewBulkAction(queued{}))),
		"its toolbar action 1: the bulk action mark-selected-as-shipped runs on the selected records, which have no one row to read a patch from: give it the same patch for every record with Optimistic": ownActions(shop.Orders().ToolbarActions(action.NewBulkAction(bulkFunc{}))),
		"its list's header action 1: the sync-catalog action runs on no record, so it has no row to show its outcome in at once":                                                                           shop.Orders().IndexHeaderActions(action.NewResourceAction(syncCatalog{})),
		"its form: the form's component 1: shipping_country's suffix actions: action 1: the use-customer-country form action patches no row: it runs on the form's state, which its Handle changes, so drop its Optimistic": shop.Orders().Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.ShippingCountry).SuffixAction(action.NewFormAction(useCustomerCountry{})))
		}),
	} {
		options := bootstrap.Options()
		panel := shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(shop.Notifications).
			Resources(r, shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
		options.Packages = []laravel.Package{panel}
		_, err := laravel.New(options)
		want = "laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: " + want
		if err == nil || err.Error() != want {
			t.Errorf("expected %q, got %v", want, err)
		}
	}
}

type withInput struct{}

type note struct {
	Note string `json:"note"`
}

func (withInput) Definition(d *action.Definition[models.Order, note]) *action.Definition[models.Order, note] {
	return d.Name("add-note").Schema(func(in *note) []form.Component { return []form.Component{form.NewTextInput(&in.Note)} }).
		Optimistic(func(o *models.Order) *action.RowPatch {
			return action.NewRowPatch().Set(&o.Status, models.OrderStatusShipped)
		})
}
func (withInput) Authorize(context.Context, *models.User, *models.Order) error { return nil }
func (withInput) Handle(context.Context, *models.Order, *models.User, note) (*action.Result, error) {
	return nil, nil
}

type queued struct {
	optimistic.MarkSelectedAsShipped
}

func (queued) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return optimistic.MarkSelectedAsShipped{}.Definition(d).Name("mark-selected-as-shipped").Queued()
}

type bulkFunc struct {
	optimistic.MarkSelectedAsShipped
}

func (bulkFunc) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Name("mark-selected-as-shipped").OptimisticFunc(func(o *models.Order) *action.RowPatch {
		return action.NewRowPatch().Set(&o.Status, models.OrderStatusShipped)
	})
}

type syncCatalog struct{}

func (syncCatalog) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Optimistic(func(*struct{}) *action.RowPatch { return action.NewRowPatch() })
}
func (syncCatalog) Authorize(context.Context, *models.User) error { return nil }
func (syncCatalog) Handle(context.Context, *models.User, struct{}) (*action.Result, error) {
	return nil, nil
}

type useCustomerCountry struct{}

func (useCustomerCountry) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Optimistic(func(o *models.Order) *action.RowPatch {
		return action.NewRowPatch().Set(&o.Status, models.OrderStatusShipped)
	})
}
func (useCustomerCountry) Authorize(context.Context, *models.User, *models.Order) error { return nil }
func (useCustomerCountry) Handle(context.Context, *form.State, *models.Order, *models.User) (*action.Result, error) {
	return nil, nil
}
