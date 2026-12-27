// Package maps puts a place on a map in Halogen's panels: in a form, on a
// record's View page, in a list and in a filter.
//
// The place is in two columns of numbers. Name it once and use it wherever
// the resource shows it:
//
//	var place = maps.NewCoordinates(func(v *models.Venue) (latitude, longitude **float64) {
//		return &v.Latitude, &v.Longitude
//	}).Center(21.0285, 105.8542)
//
//	form.New(form.NewTextInput(&v.Name), place.Picker(v))
//	table.New(table.NewTextColumn(&v.Name), place.Column("place"))
//	entries.New(place.Entry("place"))
//
// The panel lists the plugin, whose maps come from OpenStreetMap's tile
// server unless Tiles names another:
//
//	halogen.NewPanel("admin", policies.ViewPanel).Plugins(maps.New[models.User]())
package maps

import (
	"context"
	"embed"
	"errors"
	"fmt"
	"io/fs"
	"regexp"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
)

//go:embed lang/*.json
var langFiles embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var translations, _ = fs.Sub(langFiles, "lang")

//go:embed dist
var dist embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var bundle, _ = fs.Sub(dist, "dist")

const (
	pickerComponent = "MapsPicker"
	entryComponent  = "MapsEntry"
)

// Plugin draws the maps of [Coordinates] in the panels whose users are U.
type Plugin[U auth.Authenticatable] struct {
	settings settings
	problems []error
}

type settings struct {
	tiles tiles
	link  string
}

var openStreetMap = settings{
	tiles: tiles{
		URL:         "https://tile.openstreetmap.org/{z}/{x}/{y}.png",
		Attribution: `&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors`,
	},
	link: "https://www.openstreetmap.org/?mlat={lat}&mlon={lng}#map=16/{lat}/{lng}",
}

type tiles struct {
	URL         string `json:"url"`
	Attribution string `json:"attribution"`
}

// New returns the plugin, with OpenStreetMap's tiles.
func New[U auth.Authenticatable]() *Plugin[U] {
	return &Plugin[U]{settings: openStreetMap}
}

// Tiles loads the maps from another tile server, whose host the panel's
// content security policy then allows. The browser reads url, with any key
// in it. The attribution is the credit that the server asks for, as HTML:
//
//	maps.New[models.User]().Tiles("https://tiles.example.com/{z}/{x}/{y}.png", "&copy; Example Maps")
func (p *Plugin[U]) Tiles(url, attribution string) *Plugin[U] {
	for _, part := range []string{"{z}", "{x}", "{y}"} {
		if !strings.Contains(url, part) {
			p.problems = append(p.problems, fmt.Errorf("the tiles' URL %q has no %s", url, part))
		}
	}
	if origin(url) == "" {
		p.problems = append(p.problems, fmt.Errorf("the tiles' URL %q needs https and one host, without a placeholder in it", url))
	}
	if strings.TrimSpace(attribution) == "" {
		p.problems = append(p.problems, errors.New("the tiles have no attribution: name whom the map credits, as the tile server asks"))
	}
	p.settings.tiles = tiles{URL: url, Attribution: attribution}

	return p
}

// Link sets where an entry and a column open a place:
//
//	maps.New[models.User]().Link("https://maps.example.com/?q={lat},{lng}")
func (p *Plugin[U]) Link(url string) *Plugin[U] {
	if !web.MatchString(url) || !strings.Contains(url, "{lat}") || !strings.Contains(url, "{lng}") {
		p.problems = append(p.problems, fmt.Errorf("the link %q needs http or https, {lat} and {lng}", url))
	}
	p.settings.link = url

	return p
}

var (
	web  = regexp.MustCompile(`^https?://`)
	host = regexp.MustCompile(`^(https://[A-Za-z0-9.-]+(?::[0-9]+)?)/`)
)

func origin(url string) string {
	if found := host.FindStringSubmatch(url); found != nil {
		return found[1]
	}

	return ""
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "maps" }

// Schema returns the version of the schema that the bundle in dist was
// built for, which its asset module lists too.
func (*Plugin[U]) Schema() int { return 1 }

// Install brings the application the plugin's translations, once, whichever
// of its panels list the plugin.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Translations(translations)

	return nil
}

// Register adds the maps' elements to panel, and the tiles' host to its
// content security policy.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	module := halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "maps-panel", bundle, "maps.js").
		Components(pickerComponent, entryComponent).
		Stylesheets("leaflet.css", "maps.css").
		Schema(1)
	panel.AssetModules(module)
	if allowed := origin(p.settings.tiles.URL); allowed != "" {
		panel.ContentSecurityPolicy(halogen.DirectiveImgSrc, allowed)
	}
}

// Boot reports what Tiles and Link refused.
func (p *Plugin[U]) Boot(*laravel.Registrar, halogen.PanelInfo) error {
	return errors.Join(p.problems...)
}

// configured is the panel's plugin, whatever the panel's user type.
type configured interface{ configured() settings }

func (p *Plugin[U]) configured() settings { return p.settings }

func settingsOf(ctx context.Context) settings {
	plugin, err := halogen.PluginOf[configured](ctx)
	if err != nil {
		return openStreetMap
	}

	return plugin.configured()
}
