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
// pages and resources, make:halogen-dashboard, which writes a dashboard,
// make:halogen-widget, which writes a widget,
// make:halogen-component, which writes a field, column, entry, widget or
// render hook whose component is the application's own,
// make:halogen-plugin, which writes a plugin, in the application or as a
// module of its own, make:halogen-theme, which writes the panel's theme or
// a theme module, make:halogen-icon-set, which writes an icon set module,
// make:halogen-user, which creates a user whom a panel
// lets in, halogen:doctor, which checks the panels against the database
// and lists their plugins, halogen:ssr, which writes what Inertia's SSR
// server renders the panels with, halogen:prune, which deletes the
// panels' stale files, halogen:down and halogen:up, which hold the panels
// behind a maintenance page and bring them back, halogen:openapi, which
// writes the OpenAPI document of a panel's HTTP API, and halogen:lang, which
// adds Halogen's messages to a language file. A build with the tag halogen_dev_mcp has
// halogen:mcp too, which answers a coding agent. The application lists New,
// for its user type, among its packages beside its panels, whose renderers
// the generators write for, which halogen:doctor checks, halogen:ssr writes
// and halogen:prune cleans:
//
//	Packages: []laravel.Package{console.New[models.User](), admin.Panel()},
package console

import (
	"bufio"
	"bytes"
	"context"
	"embed"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"go/ast"
	"go/build"
	"go/format"
	"go/parser"
	"go/token"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"text/template"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/doctor"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/ssr"
)

//go:embed stubs
var stubs embed.FS

// Relative to the application's base path.
const panelDir = "admin"

// Console is the package of Halogen's commands, for an application whose
// users are U, which make:halogen-user creates.
type Console[U auth.Authenticatable] struct{}

// New returns Halogen's commands, which the application lists among its
// packages, once for its panels.
func New[U auth.Authenticatable]() *Console[U] {
	return &Console[U]{}
}

// Register adds the commands, which read the application's panels as they run.
func (*Console[U]) Register(app *laravel.Registrar) error {
	registry.For(app)
	app.Commands(
		&installCommand{users: bind.TableOf(reflect.TypeFor[U]())},
		&makePanelCommand{},
		&stubsCommand{},
		&makeResourceCommand{},
		&makeActionCommand{},
		&makeRelationManagerCommand{},
		&makeExporterCommand{},
		&makeImporterCommand{},
		&makePageCommand{},
		&makeClusterCommand{},
		&makeDashboardCommand{},
		&makeWidgetCommand{},
		&makeComponentCommand{},
		&makePluginCommand{},
		&makeThemeCommand{},
		&makeIconSetCommand{},
		&makeUserCommand[U]{},
		&doctorCommand{},
		&ssrCommand{},
		&pruneCommand{},
		&forgetUserCommand{},
		&downCommand{},
		&upCommand{},
		&openAPICommand{},
		&langCommand{},
	)
	app.Commands(developmentCommands()...)

	return nil
}

type panel interface {
	registry.Panel
	Info() halogen.PanelInfo
	URL(ctx context.Context) string
	Admits(ctx context.Context, user auth.Authenticatable) (bool, error)
	Checkup(ctx context.Context) (doctor.Report, error)
	ServerRendering(ctx context.Context) (ssr.Rendering, bool)
	Prune(ctx context.Context, deleted func(name string, count int64)) (int, error)
	ForgetUser(ctx context.Context, id string) ([]halogen.Forgotten, error)
	OpenAPIDocument(ctx context.Context) (jsontext.Value, bool, error)
}

func panelsOf(ctx context.Context) []panel {
	var panels []panel
	for _, registered := range registry.From(ctx).All() {
		if found, ok := registered.(panel); ok {
			panels = append(panels, found)
		}
	}

	return panels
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

// A file that a command has rendered and writes once it has everything.
type draft struct {
	file   string
	source []byte
}

func drafted(base, file, stub string, data any) (draft, error) {
	source, err := render(base, stub, data)

	return draft{file, source}, err
}

func (d draft) create(base string) error {
	err := create(filepath.Join(base, d.file), d.source)
	if exists(err) {
		return fmt.Errorf("`%s` is there already: %w", filepath.ToSlash(d.file), err)
	}

	return err
}

func (d draft) replace(base string) error {
	path := filepath.Join(base, d.file)
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		return err
	}

	return os.WriteFile(path, d.source, 0o644)
}

// fileStem returns the name, without .go, of the file that declares name. Go leaves a file that ends in _test or in a
// platform's name out of a build, such as ab_test.go, so that one ends in kind.
func fileStem(name, kind string) string {
	stem := str.Snake(name)
	elsewhere := build.Context{Compiler: "gc", OpenFile: func(string) (io.ReadCloser, error) {
		return io.NopCloser(strings.NewReader("package " + kind + "\n")), nil
	}}
	if built, err := elsewhere.MatchFile("", stem+".go"); err != nil || !built || strings.HasSuffix(stem, "_test") {
		stem += "_" + kind
	}

	return stem
}

// packageOf parses the files of the package at dir by their paths, without its tests.
func packageOf(dir string) (map[string]*ast.File, error) {
	paths, err := filepath.Glob(filepath.Join(dir, "*.go"))
	if err != nil {
		return nil, err
	}
	files := map[string]*ast.File{}
	for _, path := range paths {
		if strings.HasSuffix(path, "_test.go") {
			continue
		}
		if files[path], err = parser.ParseFile(token.NewFileSet(), path, nil, parser.SkipObjectResolution); err != nil {
			return nil, err
		}
	}

	return files, nil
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
