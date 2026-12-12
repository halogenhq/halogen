// Package console holds Halogen's console commands: halogen:install, which
// scaffolds an application's admin panel, make:halogen-resource, which
// writes a resource over a model, make:halogen-action, which writes an
// action of its rows or its table's selection, make:halogen-relation-manager,
// which writes the manager of a model's relation, make:halogen-exporter and
// make:halogen-importer, which write a resource's export and import, and
// make:halogen-user, which creates a user who logs in to the panels. The
// application lists them in laravel.Options.Commands, once for its user
// type:
//
//	Commands: console.Commands[models.User](),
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
)

//go:embed stubs
var stubs embed.FS

// panelDir is where halogen:install writes the panel, make:halogen-resource
// its resources, make:halogen-action their actions and
// make:halogen-relation-manager their relation managers, relative to the
// application's base path, unless their --dir flag says otherwise.
const panelDir = "admin"

// Commands returns Halogen's commands for an application whose users are
// U, which the application lists in laravel.Options.Commands.
func Commands[U auth.Authenticatable]() []laravel.Command {
	return []laravel.Command{&Install{}, &MakeResource{}, &MakeAction{}, &MakeRelationManager{}, &MakeExporter{}, &MakeImporter{}, &MakeUser[U]{}, &MakeWidget{}}
}

// modulePath returns the module path that base's go.mod declares, which the
// generated files import the application's packages under.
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

// render renders the stub name with data as Go source, formatted as gofmt
// formats it.
func render(name string, data any) ([]byte, error) {
	stub, err := template.ParseFS(stubs, "stubs/"+name)
	if err != nil {
		return nil, err
	}
	var out bytes.Buffer
	if err := stub.Execute(&out, data); err != nil {
		return nil, err
	}
	source, err := format.Source(out.Bytes())
	if err != nil {
		return nil, fmt.Errorf("the %s stub doesn't render Go: %w", name, err)
	}

	return source, nil
}

// create writes data to a new file at path, with its directory. Its error
// matches [fs.ErrExist] when there's a file at path already, which a
// generator never overwrites.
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

// exists reports whether err says that a file is there already.
func exists(err error) bool {
	return errors.Is(err, fs.ErrExist)
}
