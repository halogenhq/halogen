// Package tags is the Tags plugin of Halogen panels: Spatie's tags, through
// github.com/spatie/laravel-tags-go, in a field that writes the tags of one
// type of a record, and a column and an entry that show their names.
//
// A model that carries tags keeps their field tagged db:"-", which the field
// takes, and Tags names one type of them:
//
//	type Meetup struct {
//		ID     int64         `json:"id"`
//		Title  string        `json:"title"`
//		Topics []tags.Choice `json:"topics" db:"-"`
//	}
//
//	topics := tags.OfType[models.Meetup]("topic").CreatesTagsFor(policies.CreateTopics)
//	form.New(topics.Input(&m.Topics).Label("Topics"))
//	table.New(topics.Column("topic_names"))
//	entries.New(topics.Entry("topic_names"))
//
// The panel lists the plugin, which brings Spatie's tables:
//
//	halogen.NewPanel("admin", policies.ViewPanel).Plugins(tags.New[models.User]())
package tags

import (
	"embed"
	"io/fs"
	"strconv"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	spatie "github.com/spatie/laravel-tags-go"
)

//go:embed dist
var dist embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var bundle, _ = fs.Sub(dist, "dist")

// Plugin brings Spatie's tables and the field's element.
type Plugin[U auth.Authenticatable] struct{}

// New returns the plugin, which a panel lists with Plugins.
func New[U auth.Authenticatable]() *Plugin[U] {
	return &Plugin[U]{}
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "halogen-tags" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// Install registers Spatie's package, with its tables' migrations, once for
// the application, whichever of its panels list the plugin.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	return spatie.New().Register(app)
}

// Register adds the module that draws the field.
func (*Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "halogen-tags", bundle, "halogen-tags.js").
		Components(component).
		Stylesheets("halogen-tags.css").
		Schema(1))
}

// CheckUser is the user whom the plugin directory's check signs in.
type CheckUser struct{ ID int64 }

// AuthIdentifier returns the user's ID.
func (u CheckUser) AuthIdentifier() string { return strconv.FormatInt(u.ID, 10) }

// AuthPassword returns no password.
func (CheckUser) AuthPassword() string { return "" }
