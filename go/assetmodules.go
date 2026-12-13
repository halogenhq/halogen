package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"html"
	"html/template"
	"io/fs"
	"os"
	"runtime"
	"slices"
	"strings"
	"sync"
	"weak"

	"go.laravel.com"
	"go.laravel.com/view"
	"go.laravel.com/vite"

	"halogenhq.dev/halogen/schema"
)

// ModuleTarget is what an asset module's components are written for: a
// Renderer, whose modules a panel loads when that renderer draws it, or
// CustomElements, whose modules it loads on every renderer.
type ModuleTarget interface {
	ID() string
}

// RendererID names a renderer by its ID, such as react, as the target of a
// plugin's asset module, so that a plugin with a module for a renderer
// doesn't import the renderer's package:
//
//	halogen.NewEmbeddedAssetModule(halogen.RendererID("react"), "redirects", dist, "redirects.js")
//
// A panel loads the module when the renderer of that ID draws it, as it
// does a module whose target is the renderer's own value.
type RendererID string

// ID returns the renderer's ID.
func (id RendererID) ID() string {
	return string(id)
}

// AssetModule is an ES module that registers a host's or a plugin's
// components and pages with @halogenhq/core/registry, which the panel loads
// before its first page. The page's import map resolves Halogen's bare
// specifiers and the renderer's to the entries of its bundle, so the module
// is built with those left external and shares the panel's framework,
// Inertia router and registry.
//
// The panel loads the module, and each file that it imports by a relative
// path and those import in turn, at its content hash, and folds the hashes
// into its Inertia version, so that a deploy that changes any of them
// reloads the pages that browsers have open.
type AssetModule struct {
	target      ModuleTarget
	url         string
	namespace   string
	files       fs.FS
	path        string
	plugin      string
	components  []string
	pages       []string
	schema      int
	stylesheets []string
	// graph is the module's files and those it imports, the module's first,
	// as Register reads them.
	graph []moduleFile
}

// moduleFile is a file that an asset module is made of: its path in the
// directory that holds the module, and its content hash.
type moduleFile struct {
	path string
	hash string
}

// NewAssetModule returns the module at url, a path of the application's
// public directory such as /build/halogen-extensions.js, whose components
// are written for target: the panel's renderer, by its value or its
// RendererID, or CustomElements{}. The panel fails to boot when the public
// directory has no file there.
func NewAssetModule(target ModuleTarget, url string) *AssetModule {
	return &AssetModule{target: target, url: url}
}

// NewEmbeddedAssetModule returns the module at path of files, the bundle
// that a plugin embeds, whose components are written for target, a
// RendererID such as RendererID("react") or CustomElements{}. The panel
// serves the bundle's files at /vendor/<namespace>/, as a package's assets,
// so the module imports its chunks by relative paths. The panel fails to
// boot when namespace isn't a plain name of its own, outside Halogen's
// halogen and its renderers' halogen-<id>, and when files has no path.
func NewEmbeddedAssetModule(target ModuleTarget, namespace string, files fs.FS, path string) *AssetModule {
	return &AssetModule{target: target, namespace: namespace, files: files, path: path}
}

// Components lists the components that the module registers with
// registerHalogenComponent, or registerHalogenElement in a custom-element
// module: those of custom entries and widgets, and of render hooks.
func (m *AssetModule) Components(names ...string) *AssetModule {
	m.components = append(m.components, names...)

	return m
}

// Pages lists the page components that the module registers with
// registerHalogenPage, or registerHalogenElement in a custom-element module,
// those of custom pages.
func (m *AssetModule) Pages(names ...string) *AssetModule {
	m.pages = append(m.pages, names...)

	return m
}

// Schema lists the schema version that the module's bundle was built for,
// the version of the @halogenhq/core that built it. A plugin's module must
// list it, the same as the plugin's Schema; a host's module may, and then
// lists this Halogen's schema.VersionNumber.
func (m *AssetModule) Schema(version int) *AssetModule {
	m.schema = version

	return m
}

// Stylesheets lists the stylesheets that the page links with the module,
// after Halogen's own, so that their rules win over the panel's at equal
// specificity: paths of the public directory for a module of the public
// directory, such as /build/extensions.css, and paths of the bundle for an
// embedded one, such as redirects.css. Each loads at its content hash, which
// joins the panel's Inertia version. The panel fails to boot when one of
// them isn't there.
func (m *AssetModule) Stylesheets(paths ...string) *AssetModule {
	m.stylesheets = append(m.stylesheets, paths...)

	return m
}

// AssetModules loads modules before the first page of the panel's layout,
// each registering the components of the host's custom entries, widgets,
// render hooks and pages. A plugin's module is the plugin's: the panel
// leaves it out on a renderer that it isn't written for, and leaves out its
// custom-element modules on a renderer that it has a module of.
//
// The panel fails to boot when a module's file isn't there, when the host's
// module is written for another renderer than the panel's, when two modules
// that it loads list one name, and when a component that it renders is in
// none of the modules that it loads.
func (p *Panel[U]) AssetModules(modules ...*AssetModule) *Panel[U] {
	for _, module := range modules {
		if p.checks.plugin != nil {
			module.plugin = p.checks.plugin.id
		}
		for _, problem := range module.problems() {
			p.checks.problem(problem)
		}
		p.look.modules = append(p.look.modules, module)
	}

	return p
}

// isEmbedded reports whether the module is a file of a bundle that the
// panel serves under its namespace.
func (m *AssetModule) isEmbedded() bool {
	return m.files != nil
}

// servedNamespaces holds, for each application, the namespaces that its
// panels serve embedded modules under, with the plugin whose module took
// each, or "" for the host's. Registrar.Assets takes a namespace once per
// application, and panels that load one bundle serve it once.
var servedNamespaces sync.Map

type servedNamespace struct {
	app       weak.Pointer[laravel.Registrar]
	namespace string
}

// serve serves the embedded module's bundle under its namespace, unless a
// module of the same owner, the host or the same plugin, serves it already
// in the application. Another owner's is left to Registrar.Assets, which
// refuses a namespace that is taken.
func (m *AssetModule) serve(app *laravel.Registrar) {
	key := servedNamespace{app: weak.Make(app), namespace: m.namespace}
	owner, taken := servedNamespaces.LoadOrStore(key, m.plugin)
	if !taken {
		runtime.AddCleanup(app, func(key servedNamespace) { servedNamespaces.Delete(key) }, key)
	}
	if !taken || owner != m.plugin {
		app.Assets(m.namespace, m.files)
	}
}

// isCustomElements reports whether the module's components are custom
// elements.
func (m *AssetModule) isCustomElements() bool {
	_, ok := m.target.(CustomElements)

	return ok
}

// isOf reports whether the module is written for the renderer whose ID is
// renderer.
func (m *AssetModule) isOf(renderer string) bool {
	return !m.isCustomElements() && m.target.ID() == renderer
}

// isLoadedBy reports whether a panel that the renderer renderer draws loads
// the module, whose owner, a plugin, has a module of that renderer when
// hasRendererModule: a module of the renderer, and a custom-element module
// whose owner has none, since the two would register the same names.
func (m *AssetModule) isLoadedBy(renderer string, hasRendererModule bool) bool {
	if m.isCustomElements() {
		return !hasRendererModule
	}

	return m.isOf(renderer)
}

// name returns the module's name in the boot's problems: its URL, or its
// namespace and path.
func (m *AssetModule) name() string {
	if m.isEmbedded() {
		return m.namespace + "/" + m.path
	}

	return m.url
}

// targetName returns the name of the renderer that the module is written
// for, such as fixture (Fixture).
func (m *AssetModule) targetName() string {
	if _, ok := m.target.(RendererID); ok {
		return m.target.ID()
	}

	return fmt.Sprintf("%s (%s)", m.target.ID(), typeName(m.target))
}

// problems returns what keeps the module from loading: a URL that isn't a
// path of the public directory, or an embedded bundle that the panel can't
// serve.
func (m *AssetModule) problems() []error {
	switch {
	case m.target == nil:
		return []error{fmt.Errorf("the asset module %s has no target: give it the renderer it is written for, as halogen.RendererID(\"react\"), or halogen.CustomElements{}", m.name())}
	case !m.isCustomElements() && !IsPlainName(m.target.ID()):
		return []error{fmt.Errorf("the asset module %s is written for the renderer %q, which isn't a renderer's ID: name it as the renderer's package does, such as halogen.RendererID(\"react\")", m.name(), m.target.ID())}
	case !m.isEmbedded() && (!strings.HasPrefix(m.url, "/") || strings.HasPrefix(m.url, "//") || strings.ContainsAny(m.url, "?#")):
		return []error{fmt.Errorf("the asset module %q isn't a path of the public directory, such as /build/extensions.js, whose file the panel hashes: serve it from there, or embed it with NewEmbeddedAssetModule", m.url)}
	case m.isEmbedded() && (!IsPlainName(m.namespace) || m.namespace == "halogen" || strings.HasPrefix(m.namespace, "halogen-")):
		return []error{fmt.Errorf("the embedded asset module's namespace %q isn't a plain name of its own, such as redirects: name it after the plugin, outside Halogen's halogen and its renderers' halogen-<id>", m.namespace)}
	case m.isEmbedded() && !hasFile(m.files, m.path):
		return []error{fmt.Errorf("the embedded asset module %s isn't in its bundle: embed the directory that holds it", m.name())}
	}
	var problems []error
	for _, path := range m.stylesheets {
		if m.isEmbedded() && !hasFile(m.files, path) {
			problems = append(problems, fmt.Errorf("the asset module %s's stylesheet %s isn't in its bundle: embed the directory that holds it", m.name(), path))
		}
		if !m.isEmbedded() && (!strings.HasPrefix(path, "/") || strings.HasPrefix(path, "//") || strings.ContainsAny(path, "?#")) {
			problems = append(problems, fmt.Errorf("the asset module %s's stylesheet %q isn't a path of the public directory, such as /build/extensions.css", m.name(), path))
		}
	}

	return problems
}

// read reads the module's graph from public, the application's public
// directory, or its bundle, and fails when the module's file or a
// stylesheet of the public directory isn't there.
func (m *AssetModule) read(public string) error {
	files := m.files
	entry := m.path
	if !m.isEmbedded() {
		files, entry = os.DirFS(public), strings.TrimPrefix(m.url, "/")
		if !hasFile(files, entry) {
			return fmt.Errorf("the asset module %s isn't in the public directory, at %s: build it before the server starts", m.url, public+"/"+entry)
		}
		for _, path := range m.stylesheets {
			if !hasFile(files, strings.TrimPrefix(path, "/")) {
				return fmt.Errorf("the asset module %s's stylesheet %s isn't in the public directory, at %s: build it before the server starts", m.url, path, public+path)
			}
		}
	}
	m.graph = moduleGraph(entry, func(path string) ([]byte, bool) {
		content, err := fs.ReadFile(files, path)
		return content, err == nil
	})

	return nil
}

// version returns the hash of the module's files.
func (m *AssetModule) version() string {
	hashes := make([]string, len(m.graph))
	for i, file := range m.graph {
		hashes[i] = file.hash
	}

	return contentHash([]byte(strings.Join(hashes, ",")))
}

// stylesheetHashes returns the content hashes of the module's
// stylesheets, as the page loads them.
func (m *AssetModule) stylesheetHashes(public string) []string {
	hashes := make([]string, 0, len(m.stylesheets))
	for _, path := range m.stylesheets {
		var content []byte
		if m.isEmbedded() {
			content, _ = fs.ReadFile(m.files, path)
		} else {
			content, _ = os.ReadFile(public + path)
		}
		hashes = append(hashes, contentHash(content))
	}

	return hashes
}

// importEntry is an entry of the page's import map: a URL, or a bare
// specifier, and the URL that the browser loads for it.
type importEntry struct {
	from string
	to   string
}

// load returns the module's URL with its version, the import map's entries
// that load each file it imports at its content hash, and its stylesheets'
// URLs, on the request ctx.
func (m *AssetModule) load(ctx context.Context, stylesheetHashes []string) (url string, imports []importEntry, stylesheets []string) {
	if m.isEmbedded() {
		// The vendor route serves each file at its own hash.
		for _, file := range m.graph[1:] {
			versioned := view.VendorAsset(ctx, m.namespace, file.path)
			plain, _, _ := strings.Cut(versioned, "?")
			imports = append(imports, importEntry{plain, versioned})
		}
		for _, path := range m.stylesheets {
			stylesheets = append(stylesheets, view.VendorAsset(ctx, m.namespace, path))
		}

		return view.VendorAsset(ctx, m.namespace, m.path), imports, stylesheets
	}
	for _, file := range m.graph[1:] {
		imports = append(imports, importEntry{"/" + file.path, "/" + file.path + "?id=" + file.hash})
	}
	for i, path := range m.stylesheets {
		stylesheets = append(stylesheets, path+"?id="+stylesheetHashes[i])
	}

	return m.url + "?id=" + m.version(), imports, stylesheets
}

// moduleGraph returns the files of the module at entry, a path that read
// reads, and of every file that it imports by a relative specifier and those
// import in turn, each once, the module's first. A file that it imports and
// read can't read is left out.
func moduleGraph(entry string, read func(path string) ([]byte, bool)) []moduleFile {
	var files []moduleFile
	queue := []string{entry}
	for len(queue) > 0 {
		path := queue[0]
		queue = queue[1:]
		if slices.ContainsFunc(files, func(file moduleFile) bool { return file.path == path }) {
			continue
		}
		content, ok := read(path)
		if !ok {
			continue
		}
		for _, specifier := range relativeImports(string(content)) {
			if resolved, ok := resolveImport(path, specifier); ok {
				queue = append(queue, resolved)
			}
		}
		files = append(files, moduleFile{path: path, hash: contentHash(content)})
	}

	return files
}

// relativeImports returns the relative specifiers, such as ./chunk.js, that
// the JavaScript code imports or exports from, or loads with import(): the
// string literals that start with ./ or ../ after from, import or import(,
// outside comments.
func relativeImports(code string) []string {
	var found []string
	for at := 0; at < len(code); {
		switch {
		case strings.HasPrefix(code[at:], "//"):
			end := strings.IndexByte(code[at:], '\n')
			if end < 0 {
				return found
			}
			at += end
		case strings.HasPrefix(code[at:], "/*"):
			end := strings.Index(code[at+2:], "*/")
			if end < 0 {
				return found
			}
			at += end + 4
		case code[at] == '\'' || code[at] == '"' || code[at] == '`':
			quote, end := code[at], at+1
			for end < len(code) && code[end] != quote {
				if code[end] == '\\' {
					end++
				}
				end++
			}
			literal := code[at+1 : min(end, len(code))]
			if (strings.HasPrefix(literal, "./") || strings.HasPrefix(literal, "../")) && !strings.Contains(literal, "${") && followsImport(code[:at]) {
				found = append(found, literal)
			}
			at = end + 1
		default:
			at++
		}
	}

	return found
}

// followsImport reports whether code ends with the keyword from or import,
// or with import(.
func followsImport(code string) bool {
	code = strings.TrimRight(code, " \t\r\n")
	if trimmed, ok := strings.CutSuffix(code, "("); ok {
		code = strings.TrimRight(trimmed, " \t\r\n")
	}
	for _, keyword := range []string{"from", "import"} {
		before, ok := strings.CutSuffix(code, keyword)
		if !ok {
			continue
		}
		if before == "" {
			return true
		}
		if last := rune(before[len(before)-1]); !isWordRune(last) && last != '$' && last != '.' {
			return true
		}
	}

	return false
}

// resolveImport returns the path that the relative specifier names from the
// file at path, or false when it leaves the directory that holds the module.
func resolveImport(path, specifier string) (string, bool) {
	specifier, _, _ = strings.Cut(specifier, "?")
	specifier, _, _ = strings.Cut(specifier, "#")
	segments := strings.Split(path, "/")
	segments = segments[:len(segments)-1]
	for segment := range strings.SplitSeq(specifier, "/") {
		switch segment {
		case "", ".":
		case "..":
			if len(segments) == 0 {
				return "", false
			}
			segments = segments[:len(segments)-1]
		default:
			segments = append(segments, segment)
		}
	}

	return strings.Join(segments, "/"), true
}

// panelAssets is what the panel's pages load beside the renderer's bundle,
// as Register reads it once: the bundle's manifest, the asset modules that
// the panel loads with their stylesheets' hashes, the host's theme, and the
// Inertia version that folds the hashes of them all.
type panelAssets struct {
	bundle           *rendererBundle
	modules          []*AssetModule
	stylesheetHashes [][]string
	theme            string
	version          string
}

// loadedModules returns the asset modules that the panel loads on its
// renderer: those of the renderer, and the custom-element modules, but a
// plugin's when the plugin has a module of the renderer, whose components
// it stands in for. A plugin's module for another renderer is left out, and
// so is a host's, which fails the boot.
func (p *Panel[U]) loadedModules() []*AssetModule {
	if p.renderer == nil {
		return p.look.modules
	}
	renderer := p.renderer.ID()
	var loaded []*AssetModule
	for _, module := range p.look.modules {
		hasRendererModule := module.plugin != "" && slices.ContainsFunc(p.look.modules, func(other *AssetModule) bool {
			return other.plugin == module.plugin && other.isOf(renderer)
		})
		if module.isLoadedBy(renderer, hasRendererModule) {
			loaded = append(loaded, module)
		}
	}

	return loaded
}

// registerAssets reads the renderer's bundle and the asset modules that the
// panel loads, serves the embedded ones under their namespaces, and folds
// their hashes and the theme's into the panel's Inertia version.
func (p *Panel[U]) registerAssets(app *laravel.Registrar) error {
	bundle, err := readBundle(p.renderer)
	if err != nil {
		return fmt.Errorf("halogen: the %s panel's renderer %s: %w", p.id, p.renderer.ID(), err)
	}
	public := app.Config().App.PublicPath()
	assets := &panelAssets{bundle: bundle, modules: p.loadedModules()}
	if err := p.loadStylesheets(public); err != nil {
		return err
	}
	parts := append([]string{bundle.hash}, p.extensions.links...)
	themes, err := p.registerThemes(app)
	if err != nil {
		return err
	}
	parts = append(parts, themes...)
	if p.look.theme != "" {
		content, err := os.ReadFile(public + p.look.theme)
		if err != nil {
			return fmt.Errorf("halogen: the %s panel's theme %s isn't in the public directory, at %s: build it before the server starts", p.id, p.look.theme, public+p.look.theme)
		}
		hash := contentHash(content)
		assets.theme = p.look.theme + "?id=" + hash
		parts = append(parts, hash)
	}
	for _, module := range assets.modules {
		if err := module.read(public); err != nil {
			return fmt.Errorf("halogen: the %s panel: %w", p.id, err)
		}
		if module.isEmbedded() {
			module.serve(app)
		}
		hashes := module.stylesheetHashes(public)
		assets.stylesheetHashes = append(assets.stylesheetHashes, hashes)
		parts = append(parts, module.version())
		parts = append(parts, hashes...)
	}
	assets.version = bundle.hash
	if len(parts) > 1 {
		assets.version = contentHash([]byte(strings.Join(parts, ",")))
	}
	p.assets = assets
	p.version = assets.version

	return nil
}

// moduleURLs returns the URLs of the asset modules that the page loads, as
// the panel prop's assetModules lists them.
func (a *panelAssets) moduleURLs(ctx context.Context) []string {
	urls := make([]string, 0, len(a.modules))
	for i, module := range a.modules {
		url, _, _ := module.load(ctx, a.stylesheetHashes[i])
		urls = append(urls, url)
	}

	return urls
}

// head returns the import map and the module preloads that the page loads
// the asset modules with, and the links of their stylesheets, or nothing
// for a panel without modules. The import map resolves Halogen's and the
// renderer's bare specifiers to the bundle's entries, and each file that a
// module imports to its URL at its content hash.
func (a *panelAssets) head(ctx context.Context, renderer Renderer) (modules template.HTML, stylesheets []string) {
	if len(a.modules) == 0 {
		return "", nil
	}
	imports := map[string]string{}
	var order []string
	add := func(from, to string) {
		if _, ok := imports[from]; !ok {
			order = append(order, from)
		}
		imports[from] = to
	}
	for _, shared := range slices.Concat(HalogenModules, renderer.SharedModules()) {
		add(shared.Specifier, view.VendorAsset(ctx, vendorNamespace(renderer), shared.Entry))
	}
	var urls []string
	for i, module := range a.modules {
		url, entries, links := module.load(ctx, a.stylesheetHashes[i])
		urls = append(urls, url)
		for _, entry := range entries {
			add(entry.from, entry.to)
		}
		stylesheets = append(stylesheets, links...)
	}
	var encoded strings.Builder
	encoded.WriteString(`{"imports":{`)
	for i, from := range order {
		if i > 0 {
			encoded.WriteByte(',')
		}
		key, _ := json.Marshal(from)
		value, _ := json.Marshal(imports[from])
		encoded.Write(key)
		encoded.WriteByte(':')
		encoded.Write(value)
	}
	encoded.WriteString(`}}`)
	nonce := ""
	if value := vite.CSPNonce(ctx); value != "" {
		nonce = ` nonce="` + html.EscapeString(value) + `"`
	}
	// A < would end the script early, and JSON reads < as <.
	head := `<script type="importmap"` + nonce + `>` + strings.ReplaceAll(encoded.String(), "<", `<`) + `</script>`
	for _, url := range urls {
		head += `<link rel="modulepreload" href="` + html.EscapeString(url) + `"` + nonce + `>`
	}

	return template.HTML(head), stylesheets //nolint:gosec // The import map's JSON escapes <, and the attributes are escaped.
}

// renderedComponent is a component that the panel renders, which an asset
// module that it loads must list: a resource's custom entry, a render
// hook's component or a custom page's.
type renderedComponent struct {
	owner     string
	component string
	isPage    bool
	plugin    string
}

// renderedComponents returns the host's and the plugins' components that
// the panel renders, each with what renders it, for the resources that
// booted.
func (p *Panel[U]) renderedComponents(booted map[AnyResource]bool) []renderedComponent {
	var rendered []renderedComponent
	for i, resource := range p.resources {
		withComponents, ok := resource.(interface{ hostComponents() []string })
		if !booted[resource] || !ok {
			continue
		}
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.resources }, i)
		for _, component := range withComponents.hostComponents() {
			rendered = append(rendered, renderedComponent{p.owner(resource.Labels().Slug+" resource", plugin), component, false, plugin})
		}
	}
	for i, hook := range p.renderHooks {
		if strings.TrimSpace(hook.item.Component) == "" {
			continue
		}
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.hooks }, i)
		rendered = append(rendered, renderedComponent{p.owner(string(hook.item.Hook)+" render hook", plugin), hook.item.Component, false, plugin})
	}
	for i, page := range p.customPages {
		if strings.TrimSpace(page.component) == "" {
			continue
		}
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.pages }, i)
		rendered = append(rendered, renderedComponent{p.owner(page.slug+" page", plugin), page.component, true, plugin})
	}
	for _, page := range p.pages {
		if withComponents, ok := page.(interface{ hostComponents() []string }); ok {
			for _, component := range withComponents.hostComponents() {
				rendered = append(rendered, renderedComponent{owner: p.owner(page.pageSlug()+" page", ""), component: component})
			}
		}
	}
	rendered = append(rendered, p.renderedByManagersAndWidgets(booted)...)

	return rendered
}

// lists reports whether module lists component, as a page or a component.
func (m *AssetModule) lists(component string, isPage bool) bool {
	if isPage {
		return slices.Contains(m.pages, component)
	}

	return slices.Contains(m.components, component)
}

// moduleProblems returns what keeps the panel's asset modules from loading
// what it renders: a host's module for another renderer or of another
// schema version, a name that two modules list, a plugin's module that
// doesn't say its schema version, and a component that it renders and that
// no module it loads lists.
func (p *Panel[U]) moduleProblems(booted map[AnyResource]bool) []error {
	var problems []error
	for _, module := range p.look.modules {
		if module.plugin != "" {
			continue
		}
		if module.schema != 0 && module.schema != schema.VersionNumber {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's asset module %s lists schema version %d, but this Halogen's is version %d: rebuild it with the @halogenhq/core of this Halogen", p.id, module.name(), module.schema, schema.VersionNumber))
		}
		if p.renderer != nil && !module.isCustomElements() && !module.isOf(p.renderer.ID()) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's asset module %s is written for the renderer %s, but the panel's renderer is %s (%s): build it for the panel's renderer, or as custom elements", p.id, module.name(), module.targetName(), p.renderer.ID(), typeName(p.renderer)))
		}
	}
	for _, plugin := range p.checks.plugins {
		for _, module := range p.look.modules {
			if module.plugin != plugin.id {
				continue
			}
			switch module.schema {
			case schema.VersionNumber:
			case 0:
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s plugin's asset module %s doesn't say which schema version its bundle was built for: list it, as in Schema(%d)", p.id, plugin.id, module.name(), schema.VersionNumber))
			default:
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s plugin says its bundle was built for schema version %d, but its asset module %s lists version %d: rebuild the bundle with the @halogenhq/core of this Halogen, and set the plugin's Schema and the module's to its version", p.id, plugin.id, schema.VersionNumber, module.name(), module.schema))
			}
		}
	}
	loaded := p.loadedModules()
	if p.renderer != nil {
		problems = append(problems, p.listedTwice(loaded)...)
	}
	for _, rendered := range p.renderedComponents(booted) {
		method := "Components"
		if rendered.isPage {
			method = "Pages"
		}
		if rendered.plugin == "" {
			if !slices.ContainsFunc(loaded, func(module *AssetModule) bool { return module.lists(rendered.component, rendered.isPage) }) {
				problems = append(problems, fmt.Errorf("halogen: %s renders the component %s, which none of the panel's asset modules lists: register it in one, and list it, as in NewAssetModule(renderer, url).%s(%q)", rendered.owner, rendered.component, method, rendered.component))
			}
			continue
		}
		problems = append(problems, p.pluginRenderProblems(rendered, method)...)
	}

	return problems
}

// pluginRenderProblems returns the problem of a plugin's component that none
// of the plugin's modules that the panel loads lists.
func (p *Panel[U]) pluginRenderProblems(rendered renderedComponent, method string) []error {
	var own []*AssetModule
	for _, module := range p.look.modules {
		if module.plugin == rendered.plugin {
			own = append(own, module)
		}
	}
	if p.renderer == nil {
		if slices.ContainsFunc(own, func(module *AssetModule) bool { return module.lists(rendered.component, rendered.isPage) }) {
			return nil
		}
		return []error{fmt.Errorf("halogen: %s renders the component %s, which none of the plugin's asset modules lists: register it in one, and list it, as in NewAssetModule(halogen.CustomElements{}, url).%s(%q)", rendered.owner, rendered.component, method, rendered.component)}
	}
	renderer := p.renderer.ID()
	hasRendererModule := slices.ContainsFunc(own, func(module *AssetModule) bool { return module.isOf(renderer) })
	if slices.ContainsFunc(own, func(module *AssetModule) bool {
		return module.isLoadedBy(renderer, hasRendererModule) && module.lists(rendered.component, rendered.isPage)
	}) {
		return nil
	}
	if hasRendererModule {
		return []error{fmt.Errorf("halogen: %s renders the component %s, which its asset modules for the renderer %s don't list: list it there, as in NewAssetModule(renderer, url).%s(%q), since a panel loads a plugin's custom-element modules only on a renderer that the plugin has no module of", rendered.owner, rendered.component, renderer, method, rendered.component)}
	}

	return []error{fmt.Errorf("halogen: %s renders the component %s, which none of the plugin's asset modules for the renderer %s or for custom elements lists: register it in one, and list it, as in NewAssetModule(renderer, url).%s(%q) or NewAssetModule(halogen.CustomElements{}, url).%s(%q)", rendered.owner, rendered.component, renderer, method, rendered.component, method, rendered.component)}
}

// listedTwice returns a problem for each name that two of the loaded
// modules list, which the page would register twice.
func (p *Panel[U]) listedTwice(loaded []*AssetModule) []error {
	var problems []error
	seen := map[string]*AssetModule{}
	for _, module := range loaded {
		for _, name := range slices.Concat(module.components, module.pages) {
			first, ok := seen[name]
			if !ok {
				seen[name] = module
				continue
			}
			if first != module {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s and %s both list %s, which the page loads and would register twice: list it in one of them", p.id, p.moduleOwner(first), p.moduleOwner(module), name))
			}
		}
	}

	return problems
}

// moduleOwner names module with the plugin that added it, if any.
func (p *Panel[U]) moduleOwner(module *AssetModule) string {
	if module.plugin != "" {
		return module.plugin + " plugin's asset module " + module.name()
	}

	return "asset module " + module.name()
}

// hostComponents returns the host's components that the resource's form,
// table and infolist render, each once.
func (r *Resource[M, U]) hostComponents() []string {
	return hostComponentsOf(r.declared)
}

// hostComponents returns the host's components that the page's form
// renders, each once.
func (pg *Page[D, U]) hostComponents() []string {
	return hostComponentsOf(pg.declared)
}

// hostComponentsOf returns the host's components that declared, a schema,
// renders, each once.
func hostComponentsOf(declared any) []string {
	encoded, err := json.Marshal(declared)
	if err != nil {
		return nil
	}
	var decoded any
	if err := json.Unmarshal(encoded, &decoded); err != nil {
		return nil
	}
	var found []string
	walkHostComponents(decoded, &found)

	return found
}

// walkHostComponents adds the component of each object of value that names
// a host's component, one with a custom kind, to found, each once.
func walkHostComponents(value any, found *[]string) {
	switch value := value.(type) {
	case map[string]any:
		component, isComponent := value["component"].(string)
		if _, isCustom := value["custom"].(string); isComponent && isCustom && !slices.Contains(*found, component) {
			*found = append(*found, component)
		}
		for _, nested := range value {
			walkHostComponents(nested, found)
		}
	case []any:
		for _, nested := range value {
			walkHostComponents(nested, found)
		}
	}
}
