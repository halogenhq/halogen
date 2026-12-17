// Package announcements holds the plugin that asks something of the
// application's user, of the Go edition's page "Package and publish a
// plugin" (docs/go/plugins/publish.md).
package announcements

//#region plugins/publish/7
import (
	"context"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/docs/plugins/publish/announcements/migrations"
)

// User is what the announcements need from the application's user.
type User interface {
	auth.Authenticatable
	// CanPublishAnnouncements reports whether the user may publish
	// announcements to the staff.
	CanPublishAnnouncements() bool
}

// Announcement is a message to the staff.
type Announcement struct {
	model.Model

	ID        int64     `json:"id"`
	Title     string    `json:"title"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

// ViewAny lets the whole team list the announcements.
func ViewAny[U User]() auth.Ability[U] {
	return func(context.Context, *U) error { return nil }
}

// Create lets the users who may publish add an announcement.
func Create[U User]() auth.Ability[U] {
	return func(_ context.Context, user *U) error {
		return auth.Allow((*user).CanPublishAnnouncements())
	}
}

// Update lets the users who may publish edit an announcement.
func Update[U User](*Announcement) auth.Ability[U] {
	return Create[U]()
}

// Delete lets the users who may publish delete an announcement.
func Delete[U User](*Announcement) auth.Ability[U] {
	return Create[U]()
}

// Announcements is the resource of the staff's announcements.
func Announcements[U User]() *halogen.Resource[Announcement, U] {
	return halogen.For[U]().NewResource[Announcement]().
		Policy(halogen.Policy[Announcement, U]{ViewAny: ViewAny[U], Create: Create[U], Update: Update[U], Delete: Delete[U]}).
		Form(func(a *Announcement) *form.Form {
			return form.New(form.NewTextInput(&a.Title).Required())
		}).
		Table(func(a *Announcement) *table.Table {
			return table.New(table.NewTextColumn(&a.Title).Searchable())
		})
}

// Plugin adds the announcements to the panels whose users are U.
type Plugin[U User] struct{}

// New returns the plugin, which a panel lists with Plugins.
func New[U User]() *Plugin[U] {
	return &Plugin[U]{}
}

// ID returns the plugin's ID.
func (*Plugin[U]) ID() string { return "announcements" }

// Schema returns the schema version that the plugin was written for.
func (*Plugin[U]) Schema() int { return 1 }

// Install adds the announcements' table to the application's migrations.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Migrations(migrations.All...)

	return nil
}

// Register adds the resource.
func (*Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.Resources(Announcements[U]())
}

//#endregion plugins/publish/7

//#region plugins/publish/directory-check

// CheckUser is the user whom the plugin directory's check signs in.
type CheckUser struct{ ID int64 }

// AuthIdentifier returns the user's key.
func (CheckUser) AuthIdentifier() string { return "1" }

// AuthPassword returns no password: the check signs in without one.
func (CheckUser) AuthPassword() string { return "" }

// AuthRememberToken returns no token.
func (CheckUser) AuthRememberToken() string { return "" }

// CanPublishAnnouncements lets the check's user publish.
func (CheckUser) CanPublishAnnouncements() bool { return true }

//#endregion plugins/publish/directory-check
