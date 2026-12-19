package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"html/template"
	"io/fs"
	"os"
	"slices"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/view"

	"halogenhq.dev/halogen/internal/assets"
	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/schema"
)

// ModuleTarget is what an asset module's components are written for: a
// renderer, by a value whose ID is the renderer's, such as its package's
// value or a RendererID, whose modules a panel loads when that renderer draws
// it, or CustomElements, whose modules it loads on every renderer.
type ModuleTarget interface {
	ID() string
}

// RendererID names a renderer by the ID that its package gives it, as the
// target of a plugin's asset module, so that a plugin with a module for a
// renderer doesn't import the renderer's package:
//
//	halogen.NewEmbeddedAssetModule(halogen.RendererID(id), "redirects", dist, "redirects.js")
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
// A module that Vite builds has the manifest of its build beside it,
// manifest.json in the directory that holds it (build.manifest:
// 'manifest.json', as the renderer's extensions.vite.config stub sets),
// whose chunks are named by their content hashes, as Vite names them unless
// its output says otherwise. The page loads the module at its content hash,
// as ?id=, and preloads the chunks that it imports statically. The panel
// serves a module of the public directory and its chunks itself, compressed
// once for every request, and the browser keeps them for good, the chunks by
// their names; the import map loads each chunk of an embedded module at its
// content hash, which the vendor route caches for good too. A hash of the
// module's file and of its manifest is part of the panel's Inertia version,
// so that a deploy that changes the module or a chunk reloads the pages that
// browsers have open. A module without a manifest is one file, versioned by
// its content: a file that it imports loads at its own URL.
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
	loaded      assets.Module
}

// NewAssetModule returns the module at url, a path of the application's
// public directory such as /build/halogen-extensions/extensions.js, whose
// components are written for target: the panel's renderer, by its value or
// its RendererID, or CustomElements{}. The panel fails to boot when the
// public directory has no file there, and when the manifest beside it has no
// entry of it or names a chunk that isn't there.
func NewAssetModule(target ModuleTarget, url string) *AssetModule {
	return &AssetModule{target: target, url: url}
}

// NewEmbeddedAssetModule returns the module at path of files, the bundle
// that a plugin embeds, with the Vite manifest of its build beside the
// module when Vite builds it, whose components are written for target, a
// RendererID or CustomElements{}. The panel serves the bundle's files at
// /vendor/<namespace>/, as a package's assets, so the module imports its
// chunks by relative paths. The panel fails to boot when namespace isn't a
// plain name of its own, outside Halogen's halogen and its renderers'
// halogen-<id>, when files has no path, and when the manifest beside it has
// no entry of it or names a chunk that files lacks.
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
		if p.engine.checks.plugin != nil {
			module.plugin = p.engine.checks.plugin.id
		}
		for _, problem := range module.problems() {
			p.engine.checks.problem(problem)
		}
		p.engine.look.modules = append(p.engine.look.modules, module)
	}

	return p
}

func (m *AssetModule) isEmbedded() bool {
	return m.files != nil
}

// A namespace that another owner serves is left to Registrar.Assets, which refuses it.
func (m *AssetModule) serve(app *laravel.Registrar) {
	assets.Serve(app, m.namespace, m.plugin, m.files)
}

func (m *AssetModule) isCustomElements() bool {
	_, ok := m.target.(CustomElements)

	return ok
}

func (m *AssetModule) isOf(renderer string) bool {
	return !m.isCustomElements() && m.target.ID() == renderer
}

// A custom-element module stands down for its owner's module of the renderer, since both would register the same names.
func (m *AssetModule) isLoadedBy(renderer string, hasRendererModule bool) bool {
	if m.isCustomElements() {
		return !hasRendererModule
	}

	return m.isOf(renderer)
}

func (m *AssetModule) name() string {
	if m.isEmbedded() {
		return m.namespace + "/" + m.path
	}

	return m.url
}

func (m *AssetModule) targetName() string {
	if _, ok := m.target.(RendererID); ok {
		return m.target.ID()
	}

	return fmt.Sprintf("%s (%s)", m.target.ID(), typeName(m.target))
}

func (m *AssetModule) problems() []error {
	switch {
	case m.target == nil:
		return []error{fmt.Errorf("the asset module %s has no target: give it the renderer it is written for, by its RendererID, or halogen.CustomElements{}", m.name())}
	case !m.isCustomElements() && !bundle.IsPlainName(m.target.ID()):
		return []error{fmt.Errorf("the asset module %s is written for the renderer %q, which isn't a renderer's ID: name it by the ID that the renderer's package gives it", m.name(), m.target.ID())}
	case !m.isEmbedded() && (!strings.HasPrefix(m.url, "/") || strings.HasPrefix(m.url, "//") || strings.ContainsAny(m.url, "?#")):
		return []error{fmt.Errorf("the asset module %q isn't a path of the public directory, such as /build/extensions.js, whose file the panel hashes: serve it from there, or embed it with NewEmbeddedAssetModule", m.url)}
	case m.isEmbedded() && (!bundle.IsPlainName(m.namespace) || m.namespace == "halogen" || strings.HasPrefix(m.namespace, "halogen-")):
		return []error{fmt.Errorf("the embedded asset module's namespace %q isn't a plain name of its own, such as redirects: name it after the plugin, outside Halogen's halogen and its renderers' halogen-<id>", m.namespace)}
	case m.isEmbedded() && !bundle.HasFile(m.files, m.path):
		return []error{fmt.Errorf("the embedded asset module %s isn't in its bundle: embed the directory that holds it", m.name())}
	case m.isEmbedded():
		if _, err := assets.Read(m.files, m.path); err != nil {
			return []error{m.manifestProblem(err)}
		}
	}
	var problems []error
	for _, path := range m.stylesheets {
		if m.isEmbedded() && !bundle.HasFile(m.files, path) {
			problems = append(problems, fmt.Errorf("the asset module %s's stylesheet %s isn't in its bundle: embed the directory that holds it", m.name(), path))
		}
		if !m.isEmbedded() && (!strings.HasPrefix(path, "/") || strings.HasPrefix(path, "//") || strings.ContainsAny(path, "?#")) {
			problems = append(problems, fmt.Errorf("the asset module %s's stylesheet %q isn't a path of the public directory, such as /build/extensions.css", m.name(), path))
		}
	}

	return problems
}

func (m *AssetModule) manifestProblem(err error) error {
	return fmt.Errorf("the asset module %s %w: build it with the renderer's extensions.vite.config, which writes the module's own manifest beside it", m.name(), err)
}

func (m *AssetModule) read(public string) error {
	files := m.files
	entry := m.path
	if !m.isEmbedded() {
		files, entry = os.DirFS(public), strings.TrimPrefix(m.url, "/")
		if !bundle.HasFile(files, entry) {
			return fmt.Errorf("the asset module %s isn't in the public directory, at %s: build it before the server starts", m.url, public+"/"+entry)
		}
		for _, path := range m.stylesheets {
			if !bundle.HasFile(files, strings.TrimPrefix(path, "/")) {
				return fmt.Errorf("the asset module %s's stylesheet %s isn't in the public directory, at %s: build it before the server starts", m.url, path, public+path)
			}
		}
	}
	module, err := assets.Read(files, entry)
	if err != nil {
		return m.manifestProblem(err)
	}
	m.loaded = module

	return nil
}

func (m *AssetModule) stylesheetHashes(public string) []string {
	return assets.Hashes(m.stylesheets, func(path string) []byte {
		if m.isEmbedded() {
			content, _ := fs.ReadFile(m.files, path)
			return content
		}
		content, _ := os.ReadFile(public + path)
		return content
	})
}

func (m *AssetModule) publicFiles() []assets.PublicFile {
	files := []assets.PublicFile{{URL: m.url}}
	for _, chunk := range m.loaded.Chunks {
		files = append(files, assets.PublicFile{URL: "/" + chunk, NamedByContent: true})
	}
	for _, path := range m.stylesheets {
		files = append(files, assets.PublicFile{URL: path})
	}

	return files
}

func (m *AssetModule) load(ctx context.Context, stylesheetHashes []string, imports *assets.ImportMap) (urls, stylesheets []string) {
	if m.isEmbedded() {
		// The vendor route serves each file as immutable at its own hash only.
		urls = append(urls, view.VendorAsset(ctx, m.namespace, m.path))
		for _, chunk := range m.loaded.Chunks {
			versioned := view.VendorAsset(ctx, m.namespace, chunk)
			plain, _, _ := strings.Cut(versioned, "?")
			imports.Add(plain, versioned)
		}
		for _, chunk := range m.loaded.Preloads {
			urls = append(urls, view.VendorAsset(ctx, m.namespace, chunk))
		}
		for _, path := range m.stylesheets {
			stylesheets = append(stylesheets, view.VendorAsset(ctx, m.namespace, path))
		}

		return urls, stylesheets
	}
	// The chunks' names hold their content hashes, so each loads at its plain URL.
	urls = append(urls, assets.CurrentURL(ctx, m.url+"?id="+m.loaded.Hash))
	for _, chunk := range m.loaded.Preloads {
		urls = append(urls, "/"+chunk)
	}
	for i, path := range m.stylesheets {
		stylesheets = append(stylesheets, assets.CurrentURL(ctx, path+"?id="+stylesheetHashes[i]))
	}

	return urls, stylesheets
}

// version is the Inertia version, which folds the hashes of everything the panel loads.
type panelAssets struct {
	bundle           *bundle.Bundle
	modules          []*AssetModule
	stylesheetHashes [][]string
	theme            string
	version          string
	// The host's files, each with the hash that it had at the boot.
	hostFiles []string
}

func (p *panel) loadedModules() []*AssetModule {
	if p.renderer == nil {
		return p.look.modules
	}
	renderer := p.rendererBundle.ID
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

func (p *panel) registerAssets(app *laravel.Registrar) error {
	read, err := bundle.Read(p.rendererBundle.Assets, p.rendererBundle.Pages, p.rendererBundle.Extension)
	if err != nil {
		return fmt.Errorf("halogen: the %s panel's renderer %s: %w", p.id, p.rendererBundle.ID, err)
	}
	public := app.Config().App.PublicPath()
	loaded := &panelAssets{bundle: read, modules: p.loadedModules()}
	if err := p.loadStylesheets(public); err != nil {
		return err
	}
	var served []assets.PublicFile
	for _, path := range p.extensions.stylesheets {
		if strings.HasPrefix(path, "/") {
			served = append(served, assets.PublicFile{URL: path})
		}
	}
	loaded.hostFiles = slices.Clone(p.extensions.links)
	parts := append([]string{read.Hash()}, p.extensions.links...)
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
		hash := bundle.ContentHash(content)
		loaded.theme = p.look.theme + "?id=" + hash
		loaded.hostFiles = append(loaded.hostFiles, loaded.theme)
		parts = append(parts, hash)
		served = append(served, assets.PublicFile{URL: p.look.theme})
	}
	for _, module := range loaded.modules {
		if err := module.read(public); err != nil {
			return fmt.Errorf("halogen: the %s panel: %w", p.id, err)
		}
		hashes := module.stylesheetHashes(public)
		if module.isEmbedded() {
			module.serve(app)
		} else {
			served = append(served, module.publicFiles()...)
			loaded.hostFiles = append(loaded.hostFiles, module.url+"?id="+module.loaded.Hash)
			for i, path := range module.stylesheets {
				loaded.hostFiles = append(loaded.hostFiles, path+"?id="+hashes[i])
			}
		}
		loaded.stylesheetHashes = append(loaded.stylesheetHashes, hashes)
		parts = append(parts, module.loaded.Version)
		parts = append(parts, hashes...)
	}
	loaded.version = read.Hash()
	if len(parts) > 1 {
		loaded.version = bundle.ContentHash([]byte(strings.Join(parts, ",")))
	}
	p.assets = loaded
	p.version = loaded.version
	assets.ServePublic(app, served)

	return nil
}

// In debug mode a build may have rewritten one of the host's files since the boot, which an open page then loads with its
// next visit.
func (p *panel) currentVersion(ctx context.Context) string {
	version := p.version
	for _, file := range p.assets.hostFiles {
		if current := assets.CurrentURL(ctx, file); current != file {
			version = bundle.ContentHash([]byte(version + "," + current))
		}
	}

	return version
}

// isOnDemand reports whether the module loads only with the pages that show
// what it lists: a plugin's that lists what it registers. A host's, which may
// register icons and editor extensions too, and a plugin's that lists nothing
// load with every page.
func (m *AssetModule) isOnDemand() bool {
	return m.plugin != "" && (len(m.components) > 0 || len(m.pages) > 0)
}

func (m *AssetModule) loadsOn(shown pageShown) bool {
	return !m.isOnDemand() || slices.Contains(m.pages, shown.page) ||
		slices.ContainsFunc(m.components, func(name string) bool { return slices.Contains(shown.components, name) })
}

// pageShown is what a page shows that an asset module registers, as the
// renderer reads the page (modulesOf in core): its component, every component
// that its props name, and the components of the render hooks on it. The
// shared panel names every render hook, so only the hooks that the page shows
// count.
type pageShown struct {
	page       string
	components []string
}

func shownOn(component string, props map[string]any) pageShown {
	shown := pageShown{page: component}
	encoded, err := json.Marshal(props)
	if err != nil {
		return shown
	}
	var decoded any
	var page struct {
		Panel struct {
			RenderHooks []schema.RenderHookComponent `json:"renderHooks"`
		} `json:"panel"`
		Resource struct {
			Slug *string `json:"slug"`
		} `json:"resource"`
	}
	if json.Unmarshal(encoded, &decoded) != nil || json.Unmarshal(encoded, &page) != nil {
		return shown
	}
	if decoded, ok := decoded.(map[string]any); ok {
		for name, value := range decoded {
			if name != "panel" {
				walkNamedComponents(value, &shown.components)
			}
		}
	}
	for _, hook := range page.Panel.RenderHooks {
		isOnPage := len(hook.Pages) == 0 || slices.Contains(hook.Pages, schema.PageComponent(component))
		isOnResource := len(hook.Resources) == 0 || page.Resource.Slug != nil && slices.Contains(hook.Resources, *page.Resource.Slug)
		if isOnPage && isOnResource && !slices.Contains(shown.components, hook.Component) {
			shown.components = append(shown.components, hook.Component)
		}
	}

	return shown
}

// walkNamedComponents finds a field's component, a column's, a widget's and
// the others'. A built-in's name is no module's.
func walkNamedComponents(value any, found *[]string) {
	switch value := value.(type) {
	case map[string]any:
		if component, ok := value["component"].(string); ok && !slices.Contains(*found, component) {
			*found = append(*found, component)
		}
		for _, nested := range value {
			walkNamedComponents(nested, found)
		}
	case []any:
		for _, nested := range value {
			walkNamedComponents(nested, found)
		}
	}
}

func (a *panelAssets) moduleSchemas(ctx context.Context) []schema.AssetModule {
	modules := make([]schema.AssetModule, 0, len(a.modules))
	for i, module := range a.modules {
		loaded, stylesheets := module.load(ctx, a.stylesheetHashes[i], &assets.ImportMap{})
		if !module.isOnDemand() {
			modules = append(modules, schema.AssetModule{URL: loaded[0]})
			continue
		}
		modules = append(modules, schema.AssetModule{URL: loaded[0], Components: module.components, Pages: module.pages, Stylesheets: stylesheets})
	}

	return modules
}

// head is the import map, which maps the chunks of every module, since a
// module that the page doesn't preload may load with a later response, the
// preloads of the modules that the page shows, and their stylesheets. The
// renderer links the stylesheets of a module that a later page loads before
// the meta that ends them, so that the panel's own still win.
func (a *panelAssets) head(ctx context.Context, renderer RendererBundle, shown pageShown) (modules template.HTML, stylesheets []string, hasOnDemand bool) {
	if len(a.modules) == 0 {
		return "", nil, false
	}
	var imports assets.ImportMap
	for _, shared := range renderer.modules() {
		imports.Add(shared.Specifier, view.VendorAsset(ctx, renderer.vendorNamespace(), shared.Entry))
	}
	var urls []string
	for i, module := range a.modules {
		loaded, links := module.load(ctx, a.stylesheetHashes[i], &imports)
		hasOnDemand = hasOnDemand || module.isOnDemand()
		if module.loadsOn(shown) {
			urls = append(urls, loaded...)
			stylesheets = append(stylesheets, links...)
		}
	}

	return imports.Head(ctx, urls), stylesheets, hasOnDemand
}

type renderedComponent struct {
	owner     string
	component string
	isPage    bool
	plugin    string
}

func (p *panel) renderedComponents(booted map[*resource]bool) []renderedComponent {
	var rendered []renderedComponent
	for i, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.resources }, i)
		owner := p.owner(resource.Labels().Slug+" resource", plugin)
		for _, component := range resource.hostComponents() {
			rendered = append(rendered, renderedComponent{owner, component, false, plugin})
		}
		for _, list := range resource.resolved.lensLists {
			for _, component := range hostComponentsOf(list.resolved.declared.Table) {
				rendered = append(rendered, renderedComponent{list.lensOwner(owner), component, false, plugin})
			}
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
		for _, component := range hostComponentsOf(page.declared) {
			rendered = append(rendered, renderedComponent{owner: p.owner(page.path()+" page", ""), component: component})
		}
	}
	rendered = append(rendered, p.renderedByManagersAndWidgets(booted)...)

	return rendered
}

func (m *AssetModule) lists(component string, isPage bool) bool {
	if isPage {
		return slices.Contains(m.pages, component)
	}

	return slices.Contains(m.components, component)
}

func (p *panel) moduleProblems(booted map[*resource]bool) []error {
	var problems []error
	for _, module := range p.look.modules {
		if module.plugin != "" {
			continue
		}
		if module.schema != 0 && module.schema != schema.VersionNumber {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's asset module %s lists schema version %d, but this Halogen's is version %d: rebuild it with the @halogenhq/core of this Halogen", p.id, module.name(), module.schema, schema.VersionNumber))
		}
		if p.renderer != nil && !module.isCustomElements() && !module.isOf(p.rendererBundle.ID) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's asset module %s is written for the renderer %s, but the panel's renderer is %s (%s): build it for the panel's renderer, or as custom elements", p.id, module.name(), module.targetName(), p.rendererBundle.ID, typeName(p.renderer)))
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

func (p *panel) pluginRenderProblems(rendered renderedComponent, method string) []error {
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
	renderer := p.rendererBundle.ID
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

func (p *panel) listedTwice(loaded []*AssetModule) []error {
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

func (p *panel) moduleOwner(module *AssetModule) string {
	if module.plugin != "" {
		return module.plugin + " plugin's asset module " + module.name()
	}

	return "asset module " + module.name()
}

func (r *resource) hostComponents() []string {
	return hostComponentsOf(r.resolved.declared)
}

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
