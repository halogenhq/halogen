package events

import (
	"net/http"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// address is a venue in Hanoi, as the form holds it.
func address() map[string]any {
	return map[string]any{"address": "12 Hang Bai, Hoan Kiem", "city": "Hanoi", "country_code": "VN"}
}

func TestLocateOnMapPinsTheAddressThatOpenStreetMapFinds(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	// The postcode and the city read as one control on the envelope.
	moderator.Get("/admin/forge/venues/create").AssertOK().
		AssertProp("resource.form.components.2.children.1.component", "FusedGroup").
		AssertProp("resource.form.components.2.children.3.component", "Actions").
		AssertProp("resource.form.components.2.children.3.actions.0.name", "locate-on-map").
		AssertProp("formActions.locate-on-map", map[string]any{})

	geocoder := httpclienttest.New(client).Respond("nominatim.openstreetmap.org/*", httpclienttest.JSON([]map[string]string{
		{"lat": "21.0245", "lon": "105.8532", "display_name": "12 Hàng Bài, Hoàn Kiếm, Hà Nội"},
	}))
	halogentest.ResourceAt("/admin/forge/venues").FormAction("locate-on-map", address()).Send(t, moderator).
		AssertSet("latitude", 21.0245).
		AssertSet("longitude", 105.8532)
	geocoder.AssertSent(func(req *httpclienttest.Request) bool {
		return req.Method == http.MethodGet &&
			strings.HasPrefix(req.URL, admin.Nominatim) &&
			strings.Contains(req.URL, "street=12+Hang+Bai%2C+Hoan+Kiem") &&
			strings.Contains(req.URL, "city=Hanoi") &&
			strings.Contains(req.URL, "countrycodes=vn") &&
			strings.Contains(req.URL, "format=jsonv2") &&
			strings.Contains(req.URL, "limit=1") &&
			strings.HasPrefix(req.Header.Get("User-Agent"), "The Forge (")
	})
}

func TestLocateOnMapLeavesThePinWhenOpenStreetMapFindsNothing(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	pinned := room(t, client, "The pinned loft", 40)
	if err := model.Update(client.Context(), &pinned, db.Values{"latitude": 21.0, "longitude": 105.8}); err != nil {
		t.Fatal(err)
	}
	venues := halogentest.ResourceAt("/admin/forge/venues")

	geocoder := httpclienttest.New(client).Respond("nominatim.openstreetmap.org/*", httpclienttest.JSON([]any{}))
	venues.FormAction("locate-on-map", address()).Record(pinned.ID).Send(t, moderator).
		AssertNotSet("latitude").
		AssertNotSet("longitude").
		AssertNotification(schema.StatusWarning, "OpenStreetMap không biết địa chỉ này. Tự đặt ghim trên bản đồ.")

	// No street, so nothing to search for.
	venues.FormAction("locate-on-map", map[string]any{"city": "Hanoi"}).Send(t, moderator).Response.AssertUnprocessable()
	geocoder.AssertSentCount(1)

	venues.FormAction("locate-on-map", address()).Send(t, tests.As(t, client, models.RoleViewer)).Response.AssertForbidden()
	geocoder.AssertSentCount(1)
}

