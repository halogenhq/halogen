// Package settings is the Settings plugin of Halogen panels: typed groups of
// settings in one table, behind the application's cache, with their secrets
// encrypted.
//
// A group is a struct of the application's with a Group method that names
// it. A schema page edits it through Store, and the application's code reads
// it with Load:
//
//	type PaymentSettings struct {
//		Provider string      `json:"provider"`
//		APIKey   form.Secret `json:"api_key"`
//	}
//
//	func (PaymentSettings) Group() string { return "payments" }
//
//	halogen.NewPage[PaymentSettings]("Payments", policies.ViewSettings).
//		Form(func(s *PaymentSettings) *form.Form {
//			return form.New(form.NewTextInput(&s.Provider), form.NewTextInput(&s.APIKey))
//		}).
//		Store(settings.Store[PaymentSettings, models.User]())
//
// The panel lists the plugin, which brings the table's migration:
//
//	halogen.NewPanel("admin", policies.ViewPanel).Plugins(settings.New[models.User]())
package settings

import (
	"strconv"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"github.com/halogenhq/halogen-settings/go/migrations"
)

// Plugin brings the table of the groups of settings to the application. A
// panel's schema pages name their groups' Store.
type Plugin[U auth.Authenticatable] struct{}

// New returns the plugin, which a panel lists with Plugins.
func New[U auth.Authenticatable]() *Plugin[U] {
	return &Plugin[U]{}
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "settings" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// Install adds the plugin's migrations to the application's, once for the
// application, whichever of its panels list the plugin.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Migrations(migrations.All...)

	return nil
}

// Register adds nothing to the panel, whose pages name their stores.
func (*Plugin[U]) Register(*halogen.Panel[U]) {}

// CheckUser is the user whom the plugin directory's check signs in.
type CheckUser struct{ ID int64 }

// AuthIdentifier returns the user's ID.
func (u CheckUser) AuthIdentifier() string { return strconv.FormatInt(u.ID, 10) }

// AuthPassword returns no password.
func (CheckUser) AuthPassword() string { return "" }
