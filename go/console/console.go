// Package console holds Halogen's console commands: halogen:install, which
// scaffolds an application's admin panel, the test that it boots and the
// stores that keep their rows in the database, make:halogen-panel, which
// scaffolds another panel beside it, halogen:stubs, which copies the
// generators' templates, Halogen's and the renderer's, into the
// application, make:halogen-resource, which writes a resource over a model,
// make:halogen-action, which writes an action of its rows, its table's
// selection or a page's header, make:halogen-relation-manager, which writes
// the manager of a model's relation, make:halogen-exporter and
// make:halogen-importer, which write a resource's export and import,
// make:halogen-page, which writes a page, make:halogen-cluster, which groups
// pages and resources, make:halogen-widget, which writes a widget,
// make:halogen-component, which writes a field, column, entry, widget or
// render hook whose component is the application's own,
// make:halogen-plugin, which writes a plugin, in the application or as a
// module of its own, make:halogen-theme, which writes the panel's theme or
// a theme module, make:halogen-user, which creates a user who logs in to
// the panels, halogen:doctor, which checks the panels against the database
// and lists their plugins, halogen:ssr, which writes what Inertia's SSR
// server renders the panels with, and halogen:prune, which deletes the
// panels' stale files. A build with the tag halogen_dev_mcp has
// halogen:mcp too, which answers a coding agent. The application lists them in
// laravel.Options.Commands, once for its user type, with its panels, whose
// renderers the generators write for, which halogen:doctor checks,
// halogen:ssr writes and halogen:prune cleans:
//
//	Commands: console.Commands[models.User](admin.Panel()),
//
// rather than each panel registering them, since Laravel for Go refuses two
// packages' commands of one name, and an application may have several
// panels.
package console

import (
	"bufio"
	"bytes"
	"embed"
	"errors"
	"fmt"
	"go/format"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"text/template"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
)

//go:embed stubs
var stubs embed.FS

// Relative to the application's base path.
const panelDir = "admin"

// Commands returns Halogen's commands for an application whose users are
// U, which the application lists in laravel.Options.Commands, with panels,
// the panels that it lists in laravel.Options.Packages, which
// halogen:doctor checks, halogen:ssr writes and whose renderers the
// generators read.
func Commands[U auth.Authenticatable](panels ...*halogen.Panel[U]) []laravel.Command {
	infos := func() []halogen.PanelInfo {
		infos := make([]halogen.PanelInfo, 0, len(panels))
		for _, panel := range panels {
			infos = append(infos, panel.Info())
		}
		return infos
	}

	commands := []laravel.Command{
		&Install{},
		&MakePanel{},
		&Stubs{panels: infos},
		&MakeResource{},
		&MakeAction{},
		&MakeRelationManager{},
		&MakeExporter{},
		&MakeImporter{},
		&MakePage{panels: infos},
		&MakeCluster{},
		&MakeWidget{},
		&MakeComponent{panels: infos},
		&MakePlugin{panels: infos},
		&MakeTheme{panels: infos},
		&MakeUser[U]{},
		&Doctor[U]{panels: panels},
		&SSR[U]{panels: panels},
		&Prune[U]{panels: panels},
	}

	return append(commands, developmentCommands()...)
}

func modulePath(base string) (string, error) {
	data, err := os.ReadFile(filepath.Join(base, "go.mod"))
	if err != nil {
		return "", fmt.Errorf("the application's go.mod can't be read: %w", err)
	}
	lines := bufio.NewScanner(bytes.NewReader(data))
	for lines.Scan() {
		if path, ok := strings.CutPrefix(strings.TrimSpace(lines.Text()), "module "); ok {
			return strings.Trim(strings.TrimSpace(path), `"`), nil
		}
	}

	return "", errors.New("the application's go.mod declares no module")
}

const stubsDir = "stubs/halogen"

func render(base, name string, data any) ([]byte, error) {
	text, err := os.ReadFile(filepath.Join(base, stubsDir, name))
	if errors.Is(err, fs.ErrNotExist) {
		text, err = stubs.ReadFile("stubs/" + name)
	}
	if err != nil {
		return nil, err
	}
	stub, err := template.New(name).Parse(string(text))
	if err != nil {
		return nil, fmt.Errorf("the %s stub: %w", name, err)
	}
	var out bytes.Buffer
	if err := stub.Execute(&out, data); err != nil {
		return nil, err
	}
	if !strings.HasSuffix(name, ".go.stub") {
		return out.Bytes(), nil
	}
	source, err := format.Source(out.Bytes())
	if err != nil {
		return nil, fmt.Errorf("the %s stub doesn't render Go: %w", name, err)
	}

	return source, nil
}

func create(path string, data []byte) error {
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		return err
	}
	file, err := os.OpenFile(path, os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0o644)
	if err != nil {
		return err
	}
	_, err = file.Write(data)

	return errors.Join(err, file.Close())
}

func exists(err error) bool {
	return errors.Is(err, fs.ErrExist)
}
