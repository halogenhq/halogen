// Package navigation runs the panels of the Go edition's page "Organize the
// navigation".
package navigation

import (
	"encoding/json/v2"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	badge "shop/docs/panels/navigation/badge"
	groups "shop/docs/panels/navigation/groups"
	items "shop/docs/panels/navigation/items"
	parent "shop/docs/panels/navigation/parent"
	parentitem "shop/docs/panels/navigation/parentitem"
	peruser "shop/docs/panels/navigation/peruser"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// complete adds what Shop's resources need beside the example's own.
func complete(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.DatabaseNotifications(shop.Notifications).Resources(shop.OrderItems(), shop.Tags())
}

// sidebar returns the navigation that user sees on panel's dashboard, as
// JSON.
func sidebar(t *testing.T, panel *halogen.Panel[models.User], staff bool) string {
	t.Helper()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = panel
	}))
	user := client.Create(factories.User)
	if staff {
		user = client.Create(factories.User.State(factories.Staff))
	}
	encoded, err := json.Marshal(client.ActingAs(&user).Get("/admin").AssertOK().Prop[any]("panel.navigation"), json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}

	return string(encoded)
}

func assertHolds(t *testing.T, navigation string, parts ...string) {
	t.Helper()
	for _, part := range parts {
		if !strings.Contains(navigation, part) {
			t.Errorf("the navigation doesn't hold %s:\n%s", part, navigation)
		}
	}
}

func TestTheGroupsFileTheResources(t *testing.T) {
	navigation := sidebar(t, complete(groups.Panel().Dashboards(shop.ShopDashboard())), false)
	assertHolds(t, navigation, `"collapsible":true`, `"label":"Catalog"`, `"label":"Sales"`)
}

func TestTheNewOrderLinkLeadsTheSalesGroup(t *testing.T) {
	navigation := sidebar(t, complete(items.Panel()), true)
	assertHolds(t, navigation, `"label":"New order","sort":0,"url":"http://example.com/admin/orders/create"`, `"label":"Storefront","shouldOpenUrlInNewTab":true,"url":"https://shop.example.com"`)
}

func TestTheOrdersCountTheirPendingOnes(t *testing.T) {
	halogentest.AssertPanelBoots(t, halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
		DatabaseNotifications(shop.Notifications).
		Resources(badge.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags()))
}

func TestTheCategoriesShowUnderTheProducts(t *testing.T) {
	products := shop.Products()
	declared := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
		Resources(products, parent.Categories(products), shop.Tags())
	assertHolds(t, sidebar(t, declared, false), `"activeIcon":"folder-open"`, `"children"`)
	assertHolds(t, sidebar(t, parentitem.Panel(), false), `"children"`)
}

func TestTheStaffGetTheirOwnNavigation(t *testing.T) {
	admins := sidebar(t, complete(peruser.Panel()), false)
	assertHolds(t, admins, `"label":"Sales"`, `"label":"Catalog"`, `"label":"Categories"`)
	staff := sidebar(t, complete(peruser.Panel()), true)
	if strings.Contains(staff, `"label":"Categories"`) || strings.Contains(staff, `"label":"Sales"`) {
		t.Errorf("the staff's navigation is the admins':\n%s", staff)
	}
}

func TestTheBootRefusesAnItemOfAnUnregisteredResourceAndAParentInAnotherGroup(t *testing.T) {
	products := shop.Products()
	for _, tc := range []struct {
		panel *halogen.Panel[models.User]
		want  string
	}{
		{
			halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(products, shop.Tags()).
				NavigationItems(navigation.NewResourceItem[models.User](shop.Categories())),
			"which the panel doesn't register: add it to the panel",
		},
		{
			halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
				Resources(products, parent.Categories(products).NavigationGroup("Shelves"), shop.Tags()),
			"which is in another group: give both one NavigationGroup",
		},
		{
			halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).TopNavigation().WithoutTopbar().WithoutNavigation(),
			"which leave its user menu no place",
		},
	} {
		err := tc.panel.Check()
		if err == nil || !strings.Contains(err.Error(), tc.want) {
			t.Errorf("the boot error %v doesn't say %q", err, tc.want)
		}
		t.Log(err)
	}
}
