package console

import (
	"context"
	"flag"
	"fmt"
	"go/token"
	"os"
	"path"
	"path/filepath"

	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/date"
)

// Install is halogen:install, which writes the application's admin panel
// for its models.User, drawn by the renderer package that --renderer names,
// and the test that it boots, each once, and with --notifications the
// users' notifications that the panel's bell shows and their table's
// migration.
type Install struct {
	dir           string
	renderer      string
	notifications bool
}

// Name returns the command's name.
func (*Install) Name() string { return "halogen:install" }

// Description returns the command's summary.
func (*Install) Description() string { return "Create the admin panel" }

// Flags declares --dir, the panel's package directory, --renderer, the
// import path of the renderer's package, and --notifications.
func (i *Install) Flags(flags *flag.FlagSet) {
	flags.StringVar(&i.dir, "dir", panelDir, "The panel's package directory, which is also its path")
	flags.StringVar(&i.renderer, "renderer", "", "The import path of the renderer's package, whose New the panel draws with")
	flags.BoolVar(&i.notifications, "notifications", false, "Keep the users' notifications in the database, where the panel's bell reads them")
}

// Run writes the panel's package and says how to list it.
func (i *Install) Run(ctx context.Context, c *console.Console) error {
	if !token.IsIdentifier(i.dir) || token.IsKeyword(i.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", i.dir)
	}
	name := path.Base(i.renderer)
	if i.renderer == "" || !token.IsIdentifier(name) || token.IsKeyword(name) {
		return console.Usagef("--renderer names the import path of the renderer's package, which the application lists in its Packages")
	}
	base := config.From(ctx).App.BasePath
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	data := map[string]any{
		"Package":       i.dir,
		"ID":            i.dir,
		"Title":         panelDir,
		"Module":        module,
		"Renderer":      i.renderer,
		"RendererName":  name,
		"Notifications": i.notifications,
	}
	source, err := render(base, "panel.go.stub", data)
	if err != nil {
		return err
	}
	display := filepath.ToSlash(filepath.Join(i.dir, "panel.go"))
	created := create(filepath.Join(base, i.dir, "panel.go"), source)
	switch {
	case exists(created):
		c.Warnf("The panel is at `%s` already.", display)
		if i.notifications {
			c.Warnf("Show the notifications with `.DatabaseNotifications(Notifications)` in `%s`.", display)
		}
	case created != nil:
		return created
	default:
		c.Successf("Panel created at `%s`.", display)
	}
	if i.notifications {
		if err := i.installNotifications(ctx, c, base, data); err != nil {
			return err
		}
	}
	test := filepath.Join(i.dir, "panel_test.go")
	if err := write(base, test, "panel_test.go.stub", data); err == nil {
		c.Successf("Created `%s`, whose TestThePanelBoots fails on what would stop the panel from booting.", filepath.ToSlash(test))
	} else if !exists(err) {
		return err
	}
	if created != nil {
		return nil
	}
	// The console keeps standard input only when it's a terminal, and a test answers through its own reader.
	if _, ok := c.Input.(*os.File); ok {
		offerStar(ctx, c)
	}
	if i.notifications {
		c.Infof("List it with `Packages: []laravel.Package{%s.New(), %s.Notifications, %s.Panel()}` in `bootstrap/app.go`, then add a resource with `make:halogen-resource` and a user with `make:halogen-user`.", name, i.dir, i.dir)
	} else {
		c.Infof("List it with `Packages: []laravel.Package{%s.New(), %s.Panel()}` in `bootstrap/app.go`, then add a resource with `make:halogen-resource` and a user with `make:halogen-user`.", name, i.dir)
	}

	return nil
}

// installNotifications writes the panel's Notifications and the migration
// of their table, whose user_id takes the type of models.User's key.
func (i *Install) installNotifications(ctx context.Context, c *console.Console, base string, data map[string]any) error {
	notifications := filepath.Join(i.dir, "database_notifications.go")
	switch err := write(base, notifications, "database_notifications.go.stub", data); {
	case exists(err):
		c.Warnf("The notifications are at `%s` already.", filepath.ToSlash(notifications))
	case err != nil:
		return err
	default:
		c.Successf("Created `%s`.", filepath.ToSlash(notifications))
	}
	written, err := filepath.Glob(filepath.Join(base, "database", "migrations", "*_create_notifications_table.go"))
	if err != nil {
		return err
	}
	if len(written) > 0 {
		rel, err := filepath.Rel(base, written[0])
		if err != nil {
			return err
		}
		c.Warnf("The notifications' table has its migration at `%s` already.", filepath.ToSlash(rel))
		return nil
	}
	// A models package that doesn't parse leaves the key to the warning.
	models, _ := readModels(filepath.Join(base, "models"))
	key, err := userKey(models)
	if err != nil {
		return err
	}
	if key == "" {
		c.Warn("Can't read models.User's key, so the notifications' user_id is a ForeignID.")
		key = "ForeignID"
	}
	name := date.Now(ctx).UTC().Format("2006_01_02_150405") + "_create_notifications_table"
	migration := filepath.Join("database", "migrations", name+".go")
	if err := write(base, migration, "notifications_migration.go.stub", map[string]string{"UserKey": key}); err != nil {
		return err
	}
	c.Successf("Created `%s`. Add `{Name: %q, Run: createNotificationsTable}` to `All` in `database/migrations/migrations.go`, then run `migrate`.", filepath.ToSlash(migration), name)

	return nil
}

// userKey returns the Blueprint method of a column that references the key
// of models' User: ForeignID for an integer, String for a string, or ""
// when there's no User with an ID.
func userKey(models map[string]modelStruct) (string, error) {
	for _, field := range models["User"].fields {
		if field.column != "id" {
			continue
		}
		switch field.goType {
		case "int", "int16", "int32", "int64", "uint", "uint16", "uint32", "uint64":
			return "ForeignID", nil
		case "string":
			return "String", nil
		default:
			return "", fmt.Errorf("can't tell the column of models.User's %s key: write the notifications' migration by hand", field.goType)
		}
	}

	return "", nil
}
