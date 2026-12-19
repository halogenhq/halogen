package admin

import (
	"context"
	"net/http"
	"net/url"
	"strconv"
	"strings"

	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/httpclient"
	"go.laravel.com/rate"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// Nominatim is OpenStreetMap's geocoder, whose usage policy asks each app to
// name itself and to send one search a second at most:
// https://operations.osmfoundation.org/policies/nominatim/.
const Nominatim = "https://nominatim.openstreetmap.org/search"

// LocateOnMap puts a venue's pin where its address is, as OpenStreetMap finds
// it, so that organisers don't hunt for the place on the map. The form shows
// the pin at once, and the save writes it.
type LocateOnMap struct{}

// Definition allows ten searches a minute.
func (LocateOnMap) Definition(d *action.Definition[models.Venue, struct{}]) *action.Definition[models.Venue, struct{}] {
	return d.Label(newsroom.Words.Label("venues.locate_on_map")).RateLimit(rate.PerMinute(10))
}

// Authorize admits the staff who may create the venue, or edit it.
func (LocateOnMap) Authorize(ctx context.Context, user *models.User, venue *models.Venue) error {
	if venue == nil {
		return policies.CreateVenue()(ctx, user)
	}

	return policies.UpdateVenue(venue)(ctx, user)
}

// Handle asks the geocoder for its best match in the venue's country, and
// refuses a form that holds no street or city.
func (LocateOnMap) Handle(ctx context.Context, state *form.State, v *models.Venue, _ *models.User) (*action.Result, error) {
	street, _ := state.Get(&v.Address)
	city, _ := state.Get(&v.City)
	if strings.TrimSpace(street) == "" || strings.TrimSpace(city) == "" {
		return nil, web.Errorf(http.StatusUnprocessableEntity, "%s", newsroom.Words.Message(ctx, "venues.address_first"))
	}
	search := url.Values{"street": {street}, "city": {city}, "format": {"jsonv2"}, "limit": {"1"}}
	if postcode, _ := state.Get(&v.PostalCode); postcode != nil {
		search.Set("postalcode", *postcode)
	}
	if country, _ := state.Get(&v.CountryCode); country != "" {
		search.Set("countrycodes", strings.ToLower(country))
	}
	app := config.From(ctx).App
	response, err := httpclient.Header("User-Agent", app.Name+" ("+app.URL+")").
		AcceptJSON().
		Query(search).
		EnsureSuccessful().
		Get(ctx, Nominatim)
	if err != nil {
		return nil, web.Errorf(http.StatusServiceUnavailable, "%s", newsroom.Words.Message(ctx, "venues.map_unreachable"))
	}
	// The geocoder writes the coordinates as text.
	places, err := response.JSON[[]struct {
		Lat string `json:"lat"`
		Lon string `json:"lon"`
	}]()
	if err != nil {
		return nil, web.Errorf(http.StatusBadGateway, "%s", newsroom.Words.Message(ctx, "venues.map_unexpected"))
	}
	if len(places) > 0 {
		lat, latErr := strconv.ParseFloat(places[0].Lat, 64)
		lng, lngErr := strconv.ParseFloat(places[0].Lon, 64)
		if latErr == nil && lngErr == nil {
			state.Set(&v.Location, new(db.NewJSON(models.Location{Lat: lat, Lng: lng})))

			return action.None(), nil
		}
	}

	return action.Notify(halogen.NewNotification(newsroom.Words.Message(ctx, "venues.address_unknown")).Status(schema.StatusWarning)), nil
}
