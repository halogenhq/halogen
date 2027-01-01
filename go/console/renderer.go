package console

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"go/token"
	"io/fs"
	"os"
	"path"
	"path/filepath"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/console"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bundle"
)

func panelRenderer(ctx context.Context, dir string) (halogen.Renderer, error) {
	var infos []halogen.PanelInfo
	for _, panel := range panelsOf(ctx) {
		infos = append(infos, panel.Info())
	}
	var chosen *halogen.PanelInfo
	for i, info := range infos {
		if info.ID == dir {
			chosen = &infos[i]
			break
		}
	}
	if chosen == nil && len(infos) == 1 {
		chosen = &infos[0]
	}
	switch {
	case chosen == nil && len(infos) == 0:
		return nil, console.Usagef("the generator writes for the panel's renderer: list the application's panels among its packages in bootstrap/app.go")
	case chosen == nil:
		return nil, console.Usagef("no panel's ID is %q: pass --dir with the ID of the panel to write for", dir)
	}

	return chosen.Renderer, nil
}

func rendererExpression(renderer halogen.Renderer) string {
	kind := reflect.TypeOf(renderer)
	for kind.Kind() == reflect.Pointer {
		kind = kind.Elem()
	}

	return path.Base(kind.PkgPath()) + ".New()"
}

func rendererImport(renderer halogen.Renderer) string {
	kind := reflect.TypeOf(renderer)
	for kind.Kind() == reflect.Pointer {
		kind = kind.Elem()
	}

	return kind.PkgPath()
}

func renderStub(stub string, values map[string]string) string {
	for key, value := range values {
		stub = strings.ReplaceAll(stub, "{{ "+key+" }}", value)
	}

	return stub
}

func rendererStubFile(renderer halogen.Renderer, name string) string {
	if strings.HasPrefix(name, "component.") || strings.HasPrefix(name, "page.") {
		return name + "." + renderer.Bundle().Extension + ".stub"
	}

	return name + ".stub"
}

func rendererStub(base string, renderer halogen.Renderer, name string) (string, error) {
	text, err := os.ReadFile(filepath.Join(base, stubsDir, rendererStubFile(renderer, name)))
	if err == nil {
		return string(text), nil
	}
	if !errors.Is(err, fs.ErrNotExist) {
		return "", err
	}
	stub, ok := renderer.Bundle().Stubs[name]
	if !ok {
		return "", fmt.Errorf("the renderer %s has no %s stub", renderer.Bundle().ID, name)
	}

	return stub, nil
}

func neutralStub(base, name string, values map[string]string) (string, error) {
	text, err := os.ReadFile(filepath.Join(base, stubsDir, name))
	if errors.Is(err, fs.ErrNotExist) {
		text, err = stubs.ReadFile("stubs/" + name)
	}
	if err != nil {
		return "", err
	}

	return renderStub(string(text), values), nil
}

type moduleBuild struct {
	entry, outDir, fileName, buildScript, watchScript string
}

// The panel's import map resolves the specifiers left external, so the build can't drift from it.
func viteConfig(base string, renderer halogen.Renderer, build moduleBuild) (string, error) {
	stub, err := rendererStub(base, renderer, "extensions.vite.config")
	if err != nil {
		return "", err
	}
	var external []string
	for _, module := range bundle.Modules {
		external = append(external, "'"+module.Specifier+"'")
	}
	for _, module := range renderer.Bundle().SharedModules {
		external = append(external, "'"+module.Specifier+"'")
	}

	return renderStub(stub, map[string]string{
		"external":     strings.Join(external, ", "),
		"entry":        build.entry,
		"out_dir":      build.outDir,
		"file_name":    build.fileName,
		"build_script": build.buildScript,
		"watch_script": build.watchScript,
	}), nil
}

func importedPackages(source string) []string {
	var packages []string
	for line := range strings.Lines(source) {
		if !strings.HasPrefix(line, "import ") {
			continue
		}
		at := strings.LastIndex(line, " from ")
		if at < 0 {
			continue
		}
		specifier := strings.Trim(strings.TrimSuffix(strings.TrimSpace(line[at+len(" from "):]), ";"), `'"`)
		if strings.HasPrefix(specifier, ".") || strings.HasPrefix(specifier, "node:") {
			continue
		}
		parts := 1
		if strings.HasPrefix(specifier, "@") {
			parts = 2
		}
		segments := strings.SplitN(specifier, "/", parts+1)
		packages = append(packages, strings.Join(segments[:min(parts, len(segments))], "/"))
	}

	return packages
}

// The custom-element module is a plain ES module, which no build needs.
const (
	extensionsEntry = "resources/js/halogen-extensions.ts"
	viteConfigFile  = "vite.halogen.config.ts"
	extensionsDir   = "public/build/halogen-extensions"
	extensionsURL   = "/build/halogen-extensions/extensions.js"
	elementsEntry   = "public/halogen/elements.js"
	elementsURL     = "/halogen/elements.js"
)

type assetModule struct {
	renderer halogen.Renderer
}

func (m assetModule) file(directory, kebab string) string {
	if m.renderer == nil {
		return path.Join("public/halogen", directory, kebab+".js")
	}

	return path.Join("resources/js/halogen", directory, kebab+"."+m.renderer.Bundle().Extension)
}

type registration struct {
	name, tag, file string
	page            bool
}

func (m assetModule) register(c *console.Console, base, dir string, entry registration) error {
	source, err := os.ReadFile(filepath.Join(base, m.entry()))
	switch {
	case errors.Is(err, fs.ErrNotExist):
		header, err := m.create(c, base)
		if err != nil {
			return err
		}
		source = []byte(header)
	case err != nil:
		return err
	case m.renderer != nil:
		if err := (packageScripts{scripts: [][2]string{{"types:halogen", typesCommand}}, packages: []string{typesPackage}}).write(c, base); err != nil {
			return err
		}
	}
	call := m.call(entry)
	if !bytes.Contains(source, []byte(call)) {
		text := registerIn(string(source), m.function(entry), call)
		if err := os.WriteFile(filepath.Join(base, m.entry()), []byte(text), 0o644); err != nil {
			return err
		}
		c.Successf("Registered %s in `%s`.", entry.name, m.entry())
	}

	return m.load(c, base, dir, entry)
}

// load adds the module to the panel in dir with the component or page, or the component or page to the module that the
// panel loads.
func (m assetModule) load(c *console.Console, base, dir string, entry registration) error {
	kind := "Components"
	if entry.page {
		kind = "Pages"
	}
	target, url := "halogen.CustomElements{}", elementsURL
	var imports []string
	if m.renderer != nil {
		target, url, imports = rendererExpression(m.renderer), extensionsURL, []string{rendererImport(m.renderer)}
	}
	holds := line{method: kind, item: strconv.Quote(entry.name)}
	module := line{method: "AssetModules", item: fmt.Sprintf("halogen.NewAssetModule(%s, %q)%s", target, url, holds.call()), imports: imports}
	file, isLoaded, err := moduleFile(base, dir, url)
	if err != nil {
		return err
	}
	listed, err := register(base, file, func(l *listing) bool {
		if isLoaded {
			return l.listInModule(url, kind, entry.name)
		}

		return l.list(isNewPanel, module)
	})
	switch {
	case err != nil:
		return err
	case listed:
		c.Successf("Listed %s in the %s of the panel's asset module in `%s`.", entry.name, kind, file)
	case isLoaded:
		c.Infof("List it with `%s` on the asset module `%s` in `%s`.", holds.call(), url, file)
	default:
		c.Infof("Load the module with `%s` on the panel.", module.call())
	}

	return nil
}

// moduleFile returns the file of the panel's package in dir that loads the asset module at url, or else the panel's.
func moduleFile(base, dir, url string) (file string, isLoaded bool, err error) {
	paths, err := filepath.Glob(filepath.Join(base, dir, "*.go"))
	if err != nil {
		return "", false, err
	}
	for _, name := range paths {
		if strings.HasSuffix(name, "_test.go") {
			continue
		}
		source, err := os.ReadFile(name)
		if err != nil {
			return "", false, err
		}
		if bytes.Contains(source, []byte(strconv.Quote(url))) {
			return path.Join(filepath.ToSlash(dir), filepath.Base(name)), true, nil
		}
	}

	return panelFile(dir), false, nil
}

const coreRegistry = "@halogenhq/core/registry"

// The function joins the import that the source has, or its own import after the others or the header's comments.
func registerIn(source, function, call string) string {
	lines := strings.Split(strings.TrimRight(source, "\n"), "\n")
	if len(lines) == 1 && lines[0] == "" {
		lines = nil
	}
	importsEnd := func() int {
		end := 0
		for i, line := range lines {
			if strings.HasPrefix(line, "import ") {
				end = i + 1
			}
		}
		if end > 0 {
			return end
		}
		for end < len(lines) && strings.HasPrefix(lines[end], "//") {
			end++
		}
		return end
	}
	from := "from '" + coreRegistry + "';"
	at := slices.IndexFunc(lines, func(line string) bool { return strings.HasSuffix(line, from) })
	if at >= 0 {
		_, names, _ := strings.Cut(lines[at], "{")
		names, _, _ = strings.Cut(names, "}")
		var listed []string
		for name := range strings.SplitSeq(names, ",") {
			if name = strings.TrimSpace(name); name != "" && !slices.Contains(listed, name) {
				listed = append(listed, name)
			}
		}
		if !slices.Contains(listed, function) {
			listed = append(listed, function)
		}
		slices.Sort(listed)
		lines[at] = "import { " + strings.Join(listed, ", ") + " } " + from
	} else {
		at = importsEnd()
		lines = slices.Insert(lines, at, "import { "+function+" } "+from)
	}
	if at := importsEnd(); at >= len(lines) || lines[at] != "" {
		lines = slices.Insert(lines, at, "")
	}
	lines = append(lines, call)

	return strings.Join(lines, "\n") + "\n"
}

func (m assetModule) entry() string {
	if m.renderer == nil {
		return elementsEntry
	}

	return extensionsEntry
}

func (m assetModule) function(entry registration) string {
	switch {
	case m.renderer == nil:
		return "registerHalogenElement"
	case entry.page:
		return "registerHalogenPage"
	}

	return "registerHalogenComponent"
}

// Vite resolves the extension of a script alone, and TypeScript refuses a script's in an import.
func (m assetModule) call(entry registration) string {
	if m.renderer == nil {
		file := strings.TrimPrefix(entry.file, "public/halogen/")
		return fmt.Sprintf("registerHalogenElement('%s', '%s', () => import('./%s'));", entry.name, entry.tag, file)
	}
	file := strings.TrimPrefix(entry.file, "resources/js/")
	switch extension := path.Ext(file); extension {
	case ".js", ".jsx", ".ts", ".tsx":
		file = strings.TrimSuffix(file, extension)
	}

	return fmt.Sprintf("%s('%s', () => import('./%s'));", m.function(entry), entry.name, file)
}

// Custom elements need no build, so the application may have no package.json with the script.
func (m assetModule) typesCommand() string {
	if m.renderer == nil {
		return "npx --package " + typesPackage + " " + typesCommand
	}

	return "npm run types:halogen"
}

func (m assetModule) create(c *console.Console, base string) (string, error) {
	if m.renderer == nil {
		return "// Registers the application's components and pages written as custom elements, which every renderer\n" +
			"// hosts: a plain ES module that imports no framework and needs no build, which the panel loads with\n" +
			"// AssetModules.\n", nil
	}
	config, err := viteConfig(base, m.renderer, moduleBuild{
		entry:       extensionsEntry,
		outDir:      extensionsDir,
		fileName:    "extensions.js",
		buildScript: "build:halogen",
		watchScript: "watch:halogen",
	})
	if err != nil {
		return "", err
	}
	switch err := create(filepath.Join(base, viteConfigFile), []byte(config)); {
	case err == nil:
		c.Successf("Created `%s`.", viteConfigFile)
	case !exists(err):
		return "", err
	}
	build := "vite build --config " + viteConfigFile
	scripts := packageScripts{
		scripts:  [][2]string{{"build:halogen", build}, {"watch:halogen", build + " --watch"}, {"types:halogen", typesCommand}},
		build:    "build:halogen",
		packages: append(append([]string{m.renderer.Bundle().Package}, importedPackages(config)...), typesPackage),
	}
	if err := scripts.write(c, base); err != nil {
		return "", err
	}

	return "// Registers the application's components and pages with the panel, which loads the built module with\n" +
		"// AssetModules.\n", nil
}

// The renderers that Halogen ships, by the name that --renderer takes.
var renderers = []console.Item[string]{
	{Value: "react", Label: "React"},
	{Value: "vue", Label: "Vue"},
	{Value: "svelte", Label: "Svelte"},
}

const rendererUsage = "The renderer that draws the panel: react, vue, svelte or the import path of another's package"

// rendererPackage returns the import path of the renderer's package, whose New a new panel draws with, and asks for the
// renderer when --renderer doesn't name it.
func rendererPackage(ctx context.Context, c *console.Console, given string) (string, error) {
	if given == "" && c.Input == nil {
		return "", console.Usagef("name the renderer that draws the panel with --renderer: react, vue or svelte")
	}
	if given == "" {
		var err error
		given, err = c.Select(ctx, "Which renderer draws the panel?", renderers, console.Hint("They look the same. Your own components use the one you pick."))
		if err != nil {
			return "", err
		}
	}
	for _, renderer := range renderers {
		if given == renderer.Value {
			return "halogenhq.dev/halogen/" + given, nil
		}
	}
	if name := path.Base(given); !token.IsIdentifier(name) || token.IsKeyword(name) {
		return "", console.Usagef("--renderer %q is no renderer: pass react, vue or svelte, or the import path of a package whose New returns one", given)
	}

	return given, nil
}
