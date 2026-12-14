package console

import (
	"bytes"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path"
	"path/filepath"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/console"

	"halogenhq.dev/halogen"
)

// panels returns the identity of each panel that the application lists in
// Commands, read when a command runs, after the panels' builders.
type panels func() []halogen.PanelInfo

// renderer returns the renderer of the panel whose ID is dir, or else of the
// application's only panel, which the generators write a component, a page,
// a plugin's module or a theme for.
func (list panels) renderer(dir string) (halogen.Renderer, error) {
	var infos []halogen.PanelInfo
	if list != nil {
		infos = list()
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
		return nil, console.Usagef("the generator writes for the panel's renderer: list the application's panels in console.Commands, as console.Commands[models.User](admin.Panel())")
	case chosen == nil:
		return nil, console.Usagef("no panel's ID is %q: pass --dir with the ID of the panel to write for", dir)
	case chosen.Renderer == nil:
		return nil, console.Usagef("the %s panel has no renderer: choose the one that draws it with Renderer", chosen.ID)
	}

	return chosen.Renderer, nil
}

// rendererExpression returns the Go expression that names renderer in the
// application's code: its package's constructor, New.
func rendererExpression(renderer halogen.Renderer) string {
	kind := reflect.TypeOf(renderer)
	for kind.Kind() == reflect.Pointer {
		kind = kind.Elem()
	}

	return path.Base(kind.PkgPath()) + ".New()"
}

// rendererImport returns the import path of renderer's package.
func rendererImport(renderer halogen.Renderer) string {
	kind := reflect.TypeOf(renderer)
	for kind.Kind() == reflect.Pointer {
		kind = kind.Elem()
	}

	return kind.PkgPath()
}

// renderStub replaces each {{ key }} of stub with its value, as Rust's
// generators fill a renderer's stubs, which Go's renderer packages share.
func renderStub(stub string, values map[string]string) string {
	for key, value := range values {
		stub = strings.ReplaceAll(stub, "{{ "+key+" }}", value)
	}

	return stub
}

// rendererStubFile is the file that halogen:stubs copies the renderer's stub
// name to: {name}.{extension}.stub for a component or a page, such as
// component.field.js.stub, and {name}.stub for the others.
func rendererStubFile(renderer halogen.Renderer, name string) string {
	if strings.HasPrefix(name, "component.") || strings.HasPrefix(name, "page.") {
		return name + "." + renderer.Bundle().Extension + ".stub"
	}

	return name + ".stub"
}

// rendererStub returns the renderer's stub name, such as component.field:
// the application's copy in stubs/halogen, or else the renderer's own.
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

// neutralStub returns Halogen's stub name that fills its {{ key }}
// placeholders, as a custom element's does: the application's copy in
// stubs/halogen, or else Halogen's own, filled with values.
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

// moduleBuild is where a Vite build of an asset module reads and writes,
// and the scripts that run it, which the renderer's extensions.vite.config
// stub fills in.
type moduleBuild struct {
	entry, outDir, fileName, buildScript, watchScript string
}

// viteConfig returns the renderer's Vite configuration of build, with the
// specifiers that the panel's import map resolves left external, Halogen's
// and the renderer's, so that the build can't drift from it.
func viteConfig(base string, renderer halogen.Renderer, build moduleBuild) (string, error) {
	stub, err := rendererStub(base, renderer, "extensions.vite.config")
	if err != nil {
		return "", err
	}
	var external []string
	for _, module := range append(append([]halogen.SharedModule{}, halogen.HalogenModules...), renderer.Bundle().SharedModules...) {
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

// importedPackages returns the npm packages that the module source imports,
// such as vite and @scope/plugin from import plugin from '@scope/plugin/sub',
// in their order, without relative paths and Node's own modules.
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

// The host's asset modules: the renderer's, which Vite builds from
// extensionsEntry with viteConfigFile into extensionsDir, a build directory
// of its own with its manifest, and loads at extensionsURL, and the
// custom-element module, a plain ES module that needs no build.
const (
	extensionsEntry = "resources/js/halogen-extensions.ts"
	viteConfigFile  = "vite.halogen.config.ts"
	extensionsDir   = "public/build/halogen-extensions"
	extensionsURL   = "/build/halogen-extensions/extensions.js"
	elementsEntry   = "public/halogen/elements.js"
	elementsURL     = "/halogen/elements.js"
	packageManifest = "package.json"
)

// assetModule is the host's module that registers a generated component or
// page: the one for renderer, or with renderer nil, the custom-element module.
type assetModule struct {
	renderer halogen.Renderer
}

// file returns the file of a component or page kebab in directory,
// components or pages.
func (m assetModule) file(directory, kebab string) string {
	if m.renderer == nil {
		return path.Join("public/halogen", directory, kebab+".js")
	}

	return path.Join("resources/js/halogen", directory, kebab+"."+m.renderer.Bundle().Extension)
}

// registration is what a generated component or page is to its asset
// module: the name it registers under, its custom element's tag, its file,
// and whether the module lists it among its pages.
type registration struct {
	name, tag, file string
	page            bool
}

// register registers a component or page in the module's entry, which it
// creates with what builds it when it's missing, and returns the line that
// loads the module in the panel with the component or page in its list.
func (m assetModule) register(c *console.Console, base string, entry registration) (string, error) {
	source, err := os.ReadFile(filepath.Join(base, m.entry()))
	switch {
	case errors.Is(err, fs.ErrNotExist):
		header, err := m.create(c, base)
		if err != nil {
			return "", err
		}
		source = []byte(header)
	case err != nil:
		return "", err
	}
	call := m.call(entry)
	if !bytes.Contains(source, []byte(call)) {
		text := registerIn(string(source), m.function(entry), call)
		if err := os.WriteFile(filepath.Join(base, m.entry()), []byte(text), 0o644); err != nil {
			return "", err
		}
		c.Successf("Registered %s in `%s`.", entry.name, m.entry())
	}
	list := "Components"
	if entry.page {
		list = "Pages"
	}
	target, url := "halogen.CustomElements{}", elementsURL
	if m.renderer != nil {
		target, url = rendererExpression(m.renderer), extensionsURL
	}

	return fmt.Sprintf(`.AssetModules(halogen.NewAssetModule(%s, %q).%s(%q))`, target, url, list, entry.name), nil
}

// registry is the module of the registry's functions, which the panel's
// import map resolves to its own.
const registry = "@halogenhq/core/registry"

// registerIn returns source with call, a call of the registry's function,
// at its end, and function among the names that it imports from the
// registry: added to the import that it has, or in an import of its own
// after its imports, or its header's comments.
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
	from := "from '" + registry + "';"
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

// entry returns the module's source file.
func (m assetModule) entry() string {
	if m.renderer == nil {
		return elementsEntry
	}

	return extensionsEntry
}

// function returns the registry's function that registers entry.
func (m assetModule) function(entry registration) string {
	switch {
	case m.renderer == nil:
		return "registerHalogenElement"
	case entry.page:
		return "registerHalogenPage"
	}

	return "registerHalogenComponent"
}

// call returns the module's line that registers entry, which loads its file
// the first time a page shows it. Vite resolves a renderer's component's
// extension, as the renderer's own imports leave it out.
func (m assetModule) call(entry registration) string {
	if m.renderer == nil {
		file := strings.TrimPrefix(entry.file, "public/halogen/")
		return fmt.Sprintf("registerHalogenElement('%s', '%s', () => import('./%s'));", entry.name, entry.tag, file)
	}
	file := strings.TrimSuffix(strings.TrimPrefix(entry.file, "resources/js/"), path.Ext(entry.file))

	return fmt.Sprintf("%s('%s', () => import('./%s'));", m.function(entry), entry.name, file)
}

// create returns the header of a new module. For the renderer's module, it
// writes the Vite configuration that builds it from the renderer's stub,
// with the panel's modules left external, and the scripts that run it.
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
	if err := addScripts(c, base, [][2]string{{"build:halogen", build}, {"watch:halogen", build + " --watch"}}); err != nil {
		return "", err
	}
	packages := append([]string{m.renderer.Bundle().Package}, importedPackages(config)...)
	c.Infof("Install the renderer's package and the build's, then build the module: `npm install --save-dev %s && npm run build:halogen`.", strings.Join(packages, " "))

	return "// Registers the application's components and pages with the panel, which loads the built module with\n" +
		"// AssetModules.\n", nil
}

// addScripts adds each script of scripts that package.json lacks, by name
// and command, creating package.json as an ES module package when there is
// none, in the indentation that the file has, with its members' order.
func addScripts(c *console.Console, base string, scripts [][2]string) error {
	file := filepath.Join(base, packageManifest)
	source, err := os.ReadFile(file)
	if errors.Is(err, fs.ErrNotExist) {
		source, err = []byte("{\n  \"private\": true,\n  \"type\": \"module\"\n}\n"), nil
	}
	if err != nil {
		return err
	}
	members, err := objectMembers(source)
	if err != nil {
		return fmt.Errorf("%s isn't a JSON object: %w", packageManifest, err)
	}
	at := -1
	for i, member := range members {
		if member.name == "scripts" {
			at = i
		}
	}
	var existing []objectMember
	if at >= 0 {
		if existing, err = objectMembers(members[at].value); err != nil {
			return fmt.Errorf("the scripts of %s aren't an object: %w", packageManifest, err)
		}
	}
	var added []string
	for _, script := range scripts {
		if !hasMember(existing, script[0]) {
			value, err := jsontext.AppendQuote(nil, script[1])
			if err != nil {
				return err
			}
			existing = append(existing, objectMember{name: script[0], value: value})
			added = append(added, script[0])
		}
	}
	if len(added) == 0 {
		return nil
	}
	encoded, err := encodeObject(existing, "")
	if err != nil {
		return err
	}
	if at >= 0 {
		members[at].value = encoded
	} else {
		members = append(members, objectMember{name: "scripts", value: encoded})
	}
	indent := "  "
	if lines := strings.SplitN(string(source), "\n", 3); len(lines) > 1 {
		if lead := lines[1][:len(lines[1])-len(strings.TrimLeft(lines[1], " \t"))]; lead != "" {
			indent = lead
		}
	}
	out, err := encodeObject(members, indent)
	if err != nil {
		return err
	}
	if err := os.WriteFile(file, append(out, '\n'), 0o644); err != nil {
		return err
	}
	c.Successf("Added %s to the scripts of %s.", strings.Join(added, " and "), packageManifest)

	return nil
}

// objectMember is a member of a JSON object, in its order.
type objectMember struct {
	name  string
	value jsontext.Value
}

// hasMember reports whether members has one named name.
func hasMember(members []objectMember, name string) bool {
	for _, member := range members {
		if member.name == name {
			return true
		}
	}

	return false
}

// objectMembers returns the members of the JSON object in data, in order.
func objectMembers(data []byte) ([]objectMember, error) {
	decoder := jsontext.NewDecoder(bytes.NewReader(data))
	if token, err := decoder.ReadToken(); err != nil || token.Kind() != '{' {
		return nil, errors.Join(errors.New("not an object"), err)
	}
	var members []objectMember
	for decoder.PeekKind() != '}' {
		token, err := decoder.ReadToken()
		if err != nil {
			return nil, err
		}
		// A token holds until the decoder's next read.
		name := token.String()
		value, err := decoder.ReadValue()
		if err != nil {
			return nil, err
		}
		members = append(members, objectMember{name: name, value: value.Clone()})
	}

	return members, nil
}

// encodeObject encodes members as a JSON object, indented by indent, or on
// one line with none.
func encodeObject(members []objectMember, indent string) (jsontext.Value, error) {
	var out bytes.Buffer
	options := []jsontext.Options{jsontext.SpaceAfterColon(true)}
	if indent != "" {
		options = append(options, jsontext.WithIndent(indent))
	}
	encoder := jsontext.NewEncoder(&out, options...)
	if err := encoder.WriteToken(jsontext.BeginObject); err != nil {
		return nil, err
	}
	for _, member := range members {
		if err := encoder.WriteToken(jsontext.String(member.name)); err != nil {
			return nil, err
		}
		if err := encoder.WriteValue(member.value); err != nil {
			return nil, err
		}
	}
	if err := encoder.WriteToken(jsontext.EndObject); err != nil {
		return nil, err
	}

	return jsontext.Value(bytes.TrimRight(out.Bytes(), "\n")), nil
}
