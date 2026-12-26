// Package permissions is the Roles and permissions plugin of Halogen panels:
// Spatie's roles, through github.com/spatie/laravel-permission-go, which
// grant the abilities that a panel checks. A Roles page edits each role's
// abilities, the users resource gives and takes roles, and the panel denies
// an ability that none of the user's roles holds, while its policies still
// decide the rest:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Plugins(permissions.New[models.User]().NavigationGroup("Staff"))
//
// The holders of the super-admin role, named "super-admin" unless SuperAdmin
// names another, hold every ability, and the policies still decide. The
// plugin creates no role and gives none, so the application seeds the first
// super admin with Spatie's API.
//
// The plugin speaks English and Vietnamese, and the application's language
// files reword it or add a language.
package permissions

import (
	"context"
	"embed"
	"errors"
	"fmt"
	"io/fs"
	"strconv"
	"strings"

	spatie "github.com/spatie/laravel-permission-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"
)

//go:embed lang/*.json
var langFiles embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var translations, _ = fs.Sub(langFiles, "lang")

// Plugin keeps a panel's roles and answers its checks from them. Its setters
// hold what the application decides in code for one panel.
type Plugin[U auth.Authenticatable] struct {
	superAdmin string
	placement  halogen.Placement
	panel      *halogen.Panel[U]
	tenants    bool
}

// New returns the plugin, which a panel lists with Plugins.
func New[U auth.Authenticatable]() *Plugin[U] {
	return &Plugin[U]{superAdmin: "super-admin"}
}

// SuperAdmin names the role whose holders hold every ability, "super-admin"
// unless it names another: a role of the whole application, in the panel's
// guard, which only a super admin gives or edits, and which nobody renames or
// deletes.
func (p *Plugin[U]) SuperAdmin(name string) *Plugin[U] {
	p.superAdmin = name

	return p
}

// Cluster files the Roles page in the application's cluster, under its path
// and in its sub-navigation.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.placement.Cluster(cluster)

	return p
}

// NavigationGroup files the Roles page under the application's sidebar group
// labeled label.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](label T) *Plugin[U] {
	p.placement.NavigationGroup(label)

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "permissions" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// CheckSettings refuses a super-admin role without a name.
func (p *Plugin[U]) CheckSettings() error {
	if strings.TrimSpace(p.superAdmin) == "" {
		return errors.New("its SuperAdmin names no role: name the role whose holders hold every ability, such as super-admin")
	}

	return nil
}

// Install registers the plugin's translations and Spatie's package, with its
// tables' migration and its commands, once for the application. Spatie's team
// is the request's tenant, and its wildcards stay off: a panel's ability names
// aren't patterns, and a dot, a comma or a star in one would make a grant cover
// others.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Translations(translations)
	var wildcards bool
	err := spatie.New(func(config *spatie.Config) {
		config.TeamResolver = team
		config.Migrate = func(ctx context.Context) error { return createTables(ctx, config.Tables, config.Columns) }
		wildcards = config.Wildcard
	}).Register(app)
	if err != nil {
		return err
	}
	if wildcards {
		return errors.New("wildcard permissions are on, which would make one of Spatie's grants cover several of the panel's abilities: unset PERMISSION_WILDCARD")
	}

	return nil
}

// Boot refuses a panel with tenants whose roles Spatie's teams don't keep
// apart, which would show one tenant's roles to another.
func (p *Plugin[U]) Boot(app *laravel.Registrar, panel halogen.PanelInfo) error {
	p.tenants = panel.HasTenancy()
	if p.tenants && !app.Env().Bool("PERMISSION_TEAMS", false) {
		return fmt.Errorf("the %s panel has tenants, and Spatie's teams are off, which would share each tenant's roles with the others: set PERMISSION_TEAMS=true", panel.ID)
	}

	return nil
}

// Register adds the Roles page, the hook that answers the panel's checks from
// the user's roles, and the users resource's Roles actions, column and filter.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	p.panel = panel
	panel.
		Resources(p.roles()).
		AuthorizeFunc(p.answer).
		ResourcesFunc(p.addToUsers)
}

// CheckUser is the user whom the plugin directory's check signs in.
type CheckUser struct{ ID int64 }

// AuthIdentifier returns the user's key.
func (u CheckUser) AuthIdentifier() string { return strconv.FormatInt(u.ID, 10) }

// AuthPassword returns no password: the check signs in without one.
func (CheckUser) AuthPassword() string { return "" }

// AuthRememberToken returns no token.
func (CheckUser) AuthRememberToken() string { return "" }
