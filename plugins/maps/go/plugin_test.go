package maps_test

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"os"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/numeric"
	"go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	maps "github.com/halogenhq/halogen-maps/go"
)

type user struct {
	ID int64 `json:"id"`
}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }

var ada, bao = user{ID: 1}, user{ID: 2}

type venue struct {
	ID            int64            `json:"id"`
	Name          string           `json:"name"`
	Latitude      *float64         `json:"latitude"`
	Longitude     *float64         `json:"longitude"`
	GateLatitude  *numeric.Decimal `json:"gate_latitude"`
	GateLongitude *numeric.Decimal `json:"gate_longitude"`
}

type near struct {
	Latitude  float64 `json:"latitude"`
	Longitude float64 `json:"longitude"`
}

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

func moveGate() auth.Ability[user] {
	return func(_ context.Context, u *user) error {
		if u.ID == ada.ID {
			return nil
		}
		return auth.Deny("Ada moves the gates")
	}
}

func placeOf() *maps.Coordinates[venue, *float64] {
	return maps.NewCoordinates(func(v *venue) (latitude, longitude **float64) { return &v.Latitude, &v.Longitude }).
		Center(21.0285, 105.8542).Zoom(12)
}

func gateOf() *maps.Coordinates[venue, *numeric.Decimal] {
	return maps.NewCoordinates(func(v *venue) (latitude, longitude **numeric.Decimal) { return &v.GateLatitude, &v.GateLongitude }).
		Label("Gate").EditableFor(moveGate)
}

func venues() *halogen.Resource[venue, user] {
	return halogen.For[user]().NewResource[venue]().
		Policy(halogen.Policy[venue, user]{
			ViewAny: everyone,
			View:    func(*venue) auth.Ability[user] { return everyone() },
			Create:  everyone,
			Update:  func(*venue) auth.Ability[user] { return everyone() },
			Delete:  func(*venue) auth.Ability[user] { return everyone() },
		}).
		Form(func(v *venue) *form.Form {
			return form.New(form.NewTextInput(&v.Name).Required(), placeOf().Picker(v), gateOf().Picker(v))
		}).
		Table(func(v *venue) *table.Table {
			return table.New(table.NewTextColumn(&v.Name), placeOf().Column("place"), gateOf().Column("gate")).
				Filters(table.NewFormQueryFilter("near", func(n *near) *form.Form {
					return form.New(
						maps.NewCoordinates(func(n *near) (latitude, longitude *float64) { return &n.Latitude, &n.Longitude }).Required().Picker(n),
					)
				}).QueryFunc(func(_ context.Context, query *model.Builder[venue], _ *user, n *near) (*model.Builder[venue], error) {
					return query.WhereGe("latitude", n.Latitude-1).WhereLe("latitude", n.Latitude+1), nil
				}))
		}).
		Infolist(func(*venue) *entries.Infolist { return entries.New(placeOf().Entry("place")) })
}

func panel(plugin *maps.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin).Resources(venues())
}

func newApp(t *testing.T, packages ...laravel.Package) *laraveltest.Client {
	t.Helper()

	return laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: packages,
		Migrations: []db.Migration{{Name: "2026_12_27_000001_create_venues_table", Run: func(ctx context.Context) error {
			return schema.Create(ctx, "venues", func(table *schema.Blueprint) {
				table.ID()
				table.String("name")
				table.Double("latitude").Nullable()
				table.Double("longitude").Nullable()
				table.Decimal("gate_latitude", 10, 6).Nullable()
				table.Decimal("gate_longitude", 10, 6).Nullable()
			})
		}}},
	},
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	)
}

func newVenue(t *testing.T, ctx context.Context, held venue) venue {
	t.Helper()
	if err := model.Create(ctx, &held); err != nil {
		t.Fatal(err)
	}

	return held
}

func key(id int64) string { return strconv.FormatInt(id, 10) }

func componentSchema(t *testing.T, name string) []byte {
	t.Helper()
	described, err := os.ReadFile("resources/js/halogen/" + name + ".schema.json")
	if err != nil {
		t.Fatal(err)
	}

	return described
}

func TestThePluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, panel(maps.New[user]()), "maps", os.DirFS("resources/js/halogen"))
}

func TestTheElementsGetThePropsThatTheyRead(t *testing.T) {
	client := newApp(t, panel(maps.New[user]()))
	loft := newVenue(t, client.Context(), venue{Name: "Loft", Latitude: new(21.0245), Longitude: new(105.8532)})
	yard := newVenue(t, client.Context(), venue{Name: "Yard"})

	for _, path := range []string{"/admin/venues/create", "/admin/venues/" + key(loft.ID) + "/edit"} {
		page := client.ActingAs(&ada).Get(path).AssertOK()
		halogentest.AssertCustomProps(t, "MapsPicker", componentSchema(t, "maps-picker"), page.Prop[any]("resource"))
	}
	page := client.ActingAs(&ada).Get("/admin/venues/"+key(loft.ID)).AssertOK().
		AssertProp("record.place", map[string]any{"lat": 21.0245, "lng": 105.8532})
	halogentest.AssertCustomProps(t, "MapsEntry", componentSchema(t, "maps-entry"), page.Prop[any]("resource"))
	client.ActingAs(&ada).Get("/admin/venues/"+key(yard.ID)).AssertOK().AssertProp("record.place", nil)
}

func TestASaveWritesBothColumnsAndRefusesHalfAPlace(t *testing.T) {
	client := newApp(t, panel(maps.New[user]()))
	ctx := client.Context()
	loft := newVenue(t, ctx, venue{Name: "Loft", Latitude: new(21.0245), Longitude: new(105.8532)})
	save := func(latitude, longitude any) *webtest.Response {
		return client.ActingAs(&ada).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/venues/"+key(loft.ID), map[string]any{
			"name": "Loft", "latitude": latitude, "longitude": longitude, "gate_latitude": nil, "gate_longitude": nil,
		})
	}

	save(21.0, nil).AssertInvalid("longitude")
	save(90.5, 105.0).AssertInvalid("latitude")
	save(0, -180)
	if saved, err := model.Find[venue](ctx, loft.ID); err != nil || saved.Latitude == nil || *saved.Latitude != 0 || saved.Longitude == nil || *saved.Longitude != -180 {
		t.Errorf("the venue is at %v, %v: %v", saved.Latitude, saved.Longitude, err)
	}
	save(nil, nil)
	if saved, err := model.Find[venue](ctx, loft.ID); err != nil || saved.Latitude != nil || saved.Longitude != nil {
		t.Errorf("the venue is at %v, %v: %v", saved.Latitude, saved.Longitude, err)
	}
}

func TestAnAbilityKeepsThePlaceOfThoseWhoLackIt(t *testing.T) {
	client := newApp(t, panel(maps.New[user]()))
	ctx := client.Context()
	loft := newVenue(t, ctx, venue{Name: "Loft"})
	for _, test := range []struct {
		user *user
		want string
	}{{&bao, ""}, {&ada, "21.024500"}} {
		client.ActingAs(test.user).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/venues/"+key(loft.ID), map[string]any{
			"name": "Loft", "latitude": nil, "longitude": nil, "gate_latitude": "21.024500", "gate_longitude": "105.853200",
		})
		saved, err := model.Find[venue](ctx, loft.ID)
		if err != nil {
			t.Fatal(err)
		}
		if test.want == "" && saved.GateLatitude != nil || test.want != "" && (saved.GateLatitude == nil || !saved.GateLatitude.Equal(numeric.MustParse(test.want))) {
			t.Errorf("user %d leaves the gate at %v", test.user.ID, saved.GateLatitude)
		}
	}
}

func TestAColumnLinksEachPlaceAndAFilterTakesOne(t *testing.T) {
	client := newApp(t, panel(maps.New[user]()))
	ctx := client.Context()
	newVenue(t, ctx, venue{Name: "Loft", Latitude: new(21.0245), Longitude: new(105.8532)})
	newVenue(t, ctx, venue{Name: "Pier", Latitude: new(0.00001), Longitude: new(-0.5)})
	newVenue(t, ctx, venue{Name: "Yard"})

	page := client.ActingAs(&ada).Get("/admin/venues").AssertOK()
	var places []any
	for _, row := range page.Prop[[]map[string]any]("records.data") {
		places = append(places, row["place"])
	}
	if !slices.Equal(places, []any{"21.0245, 105.8532", "0.00001, -0.5", nil}) {
		t.Errorf("the places are %v", places)
	}
	rows, err := json.Marshal(page.Prop[any]("records.data"))
	if err != nil || !strings.Contains(string(rows), "https://www.openstreetmap.org/?mlat=0.00001&mlon=-0.5#map=16/0.00001/-0.5") {
		t.Errorf("the rows link to %s: %v", rows, err)
	}

	halogentest.ReadList(t, client.ActingAs(&ada).Get("/admin/venues?filter[near][latitude]=21.1&filter[near][longitude]=105.9").AssertOK()).
		AssertCountTableRecords(1)
}

func TestThePanelReadsItsOwnTilesAndAllowsTheirHostAlone(t *testing.T) {
	own := halogen.NewPanel("own", everyone).Renderer(react.New()).Resources(venues()).
		Plugins(maps.New[user]().Tiles("https://tiles.example.com:8443/{z}/{x}/{y}.png", "&copy; Example Maps").Link("https://maps.example.com/?q={lat},{lng}"))
	client := newApp(t, panel(maps.New[user]()), own)
	loft := newVenue(t, client.Context(), venue{Name: "Loft", Latitude: new(21.0245), Longitude: new(105.8532)})
	images := regexp.MustCompile(`img-src ([^;]*)`)

	for name, test := range map[string]struct{ host, other, link string }{
		"admin": {"https://tile.openstreetmap.org", "example.com", "https://www.openstreetmap.org/?mlat={lat}"},
		"own":   {"https://tiles.example.com:8443", "openstreetmap", "https://maps.example.com/?q={lat},{lng}"},
	} {
		page := client.ActingAs(&ada).Get("/" + name + "/venues/" + key(loft.ID)).AssertOK()
		allowed := images.FindString(page.Header.Get("Content-Security-Policy"))
		if !strings.Contains(allowed, test.host) || strings.Contains(allowed, test.other) {
			t.Errorf("the %s panel allows %q", name, allowed)
		}
		props, err := json.Marshal(page.Prop[any]("resource"))
		if err != nil || !strings.Contains(string(props), test.host) || !strings.Contains(string(props), test.link) {
			t.Errorf("the %s panel's maps get %s: %v", name, props, err)
		}
	}
}

func TestThePanelRefusesWhatNoMapCanShow(t *testing.T) {
	tiles := func(url, attribution string) *halogen.Panel[user] {
		return panel(maps.New[user]().Tiles(url, attribution))
	}
	picker := func(place *maps.Coordinates[venue, *float64]) *halogen.Panel[user] {
		return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(maps.New[user]()).
			Resources(venues().Form(func(v *venue) *form.Form { return form.New(place.Picker(v)) }))
	}
	for name, test := range map[string]struct {
		panel *halogen.Panel[user]
		want  string
	}{
		"tiles without a zoom":     {tiles("https://a.example.com/{x}/{y}.png", "© A"), "has no {z}"},
		"tiles over http":          {tiles("http://a.example.com/{z}/{x}/{y}.png", "© A"), "needs https and one host"},
		"tiles of several hosts":   {tiles("https://{s}.example.com/{z}/{x}/{y}.png", "© A"), "needs https and one host"},
		"tiles without a credit":   {tiles("https://a.example.com/{z}/{x}/{y}.png", " "), "name whom the map credits"},
		"a link without longitude": {panel(maps.New[user]().Link("https://a.example.com/{lat}")), "needs http or https, {lat} and {lng}"},
		"a link of a script":       {panel(maps.New[user]().Link("javascript:alert('{lat}{lng}')")), "needs http or https"},
		"a center off the world":   {picker(placeOf().Center(105.8542, 21.0285)), "is no place"},
		"a zoom past the tiles":    {picker(placeOf().Zoom(20)), "isn't between 0 and 19"},
		"a place in text": {halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(maps.New[user]()).
			Resources(venues().Form(func(v *venue) *form.Form {
				return form.New(maps.NewCoordinates(func(v *venue) (latitude, longitude *string) { return &v.Name, &v.Name }).Picker(v))
			})), "name"},
	} {
		t.Run(name, func(t *testing.T) {
			_, err := laravel.New(laravel.Options{Drivers: []db.Driver{sqlite.Driver}, Packages: []laravel.Package{test.panel}})
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the application boots with %v, which doesn't say %q", err, test.want)
			}
		})
	}
}

func TestTheWordsAreInVietnamese(t *testing.T) {
	source, err := os.ReadFile("coordinates.go")
	if err != nil {
		t.Fatal(err)
	}
	file, err := os.ReadFile("lang/vi.json")
	if err != nil {
		t.Fatal(err)
	}
	var words map[string]string
	if err := json.Unmarshal(file, &words); err != nil {
		t.Fatal(err)
	}
	for _, found := range regexp.MustCompile(`(?:LabelOf|Label|Placeholder)\("([^"]+)"\)`).FindAllStringSubmatch(string(source), -1) {
		if words[found[1]] == "" {
			t.Errorf("%q has no Vietnamese", found[1])
		}
	}
}
