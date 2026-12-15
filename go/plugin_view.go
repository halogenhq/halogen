package halogen

import (
	"context"
	"fmt"
	"reflect"
	"runtime"
	"slices"
	"sync"
	"weak"

	laravel "go.laravel.com"
	"go.laravel.com/config"
)

// PanelInfo is what a plugin's Boot and the panel's OnBoot read of the
// panel, as its setters and its plugins made it, as Filament's
// Panel::getPath and Panel::hasPlugin.
type PanelInfo struct {
	ID   string
	Path string
	// Domain is the host that the panel answers on alone, such as
	// write.example.com, empty for a panel on every host.
	Domain    string
	BrandName string
	// Renderer is the renderer that draws the panel's pages, nil for none,
	// whose ID names it, as a plugin's asset module does, and whose stubs
	// the generators write the panel's components from.
	Renderer Renderer
	// Locale is the locale that the panel speaks unless its LocaleFunc picks
	// another, such as en.
	Locale string
	// Locales are the tags of the locales that the panel has messages for,
	// en among them.
	Locales []string
	// TenantModel is the type of the panel's tenants' model, nil in a panel
	// without tenants.
	TenantModel reflect.Type
	// Resources are the slugs and labels of the panel's resources, its
	// plugins' among them, in the order they were added.
	Resources []Labels
	// Plugins are the IDs of the panel's plugins, in the order they were
	// added.
	Plugins []string
}

// HasTenancy reports whether the panel's users work inside tenants.
func (info PanelInfo) HasTenancy() bool {
	return info.TenantModel != nil
}

// HasResource reports whether the panel has a resource whose slug is slug.
func (info PanelInfo) HasResource(slug string) bool {
	return slices.ContainsFunc(info.Resources, func(labels Labels) bool { return labels.Slug == slug })
}

// HasPlugin reports whether the panel added the plugin whose ID is id.
func (info PanelInfo) HasPlugin(id string) bool {
	return slices.Contains(info.Plugins, id)
}

// Info returns what a boot callback and the generators read of the panel,
// with its locales once Check has resolved them.
func (p *Panel[U]) Info() PanelInfo {
	info := PanelInfo{
		ID:        p.id,
		Path:      p.path,
		Domain:    p.serving.domain,
		BrandName: p.brandName,
		Renderer:  p.renderer,
		Locale:    p.languages.panelLocale,
		Resources: make([]Labels, len(p.resources)),
		Plugins:   p.PluginIDs(),
	}
	for i, resource := range p.resources {
		info.Resources[i] = resource.Labels()
	}
	if p.languages.translator != nil {
		info.Locales = p.languages.translator.Locales()
	}
	if p.tenancy != nil {
		info.TenantModel = p.tenancy.model()
	}

	return info
}

// PluginOf returns the plugin of type P that the panel of ctx's request
// added, the value its Plugins took, as Filament's Plugin::get(): a plugin's
// pages, handlers and render hooks read what the host set in code for their
// panel through it.
//
//	func (b board) Props(ctx context.Context, user *models.User, _ struct{}) (props, error) {
//		announcements, err := halogen.PluginOf[*announcements.Plugin](ctx)
//		if err != nil {
//			return props{}, err
//		}
//		return props{Limit: announcements.Limit()}, nil
//	}
//
// Outside a panel's request, such as in a job, it is the plugin of the first
// of the application's panels that registered with one. It fails when the
// request's panel, or without one every panel of the application, has no
// plugin of type P.
func PluginOf[P any](ctx context.Context) (P, error) {
	if panel, ok := ctx.Value(panelKey{}).(requestPanel); ok {
		if plugin, ok := pluginIn[P](panel.pluginValues()); ok {
			return plugin, nil
		}
		var none P

		return none, fmt.Errorf("halogen: the %s panel has no plugin of type %s", panel.panelID(), reflect.TypeFor[P]())
	}
	for _, panel := range registeredPanels(ctx) {
		if plugin, ok := pluginIn[P](panel.pluginValues()); ok {
			return plugin, nil
		}
	}
	var none P

	return none, fmt.Errorf("halogen: no panel of the application has a plugin of type %s", reflect.TypeFor[P]())
}

// pluginHolder is a panel of any user type, as PluginOf reads its plugins
// outside a request.
type pluginHolder interface {
	panelID() string
	pluginValues() []any
}

// panelOrder holds each application's panels in the order they registered,
// by the application's configuration, for PluginOf outside a request.
var panelOrder sync.Map

// orderedPanels is an application's panels, in the order they registered.
type orderedPanels struct {
	mu     sync.Mutex
	panels []pluginHolder
}

// rememberOrder records p as a panel of the application whose configuration
// is app, after those that registered before it, until the application is
// gone. Laravel may register the panel more than once, which keeps its
// place.
func (p *Panel[U]) rememberOrder(app *config.Config) {
	key := weak.Make(app)
	stored, loaded := panelOrder.LoadOrStore(key, &orderedPanels{})
	if !loaded {
		runtime.AddCleanup(app, func(key weak.Pointer[config.Config]) { panelOrder.Delete(key) }, key)
	}
	order := stored.(*orderedPanels)
	order.mu.Lock()
	defer order.mu.Unlock()
	if !slices.ContainsFunc(order.panels, func(panel pluginHolder) bool { return panel == pluginHolder(p) }) {
		order.panels = append(order.panels, p)
	}
}

// registeredPanels returns the panels of ctx's application, in the order
// they registered.
func registeredPanels(ctx context.Context) []pluginHolder {
	stored, ok := panelOrder.Load(weak.Make(config.From(ctx)))
	if !ok {
		return nil
	}
	order := stored.(*orderedPanels)
	order.mu.Lock()
	defer order.mu.Unlock()

	return slices.Clone(order.panels)
}

// installedPlugins holds, for each Registrar, the IDs of the plugins that a
// panel installed in it, so that a plugin that two panels add installs
// once, with the value of the first. Laravel registers the packages again
// with a fresh Registrar, as laravel.Migrations does, and each gets its
// install.
var installedPlugins sync.Map

type pluginInstall struct {
	app weak.Pointer[laravel.Registrar]
	id  string
}

// installPlugins runs the Install of each of the panel's plugins that no
// panel installed in app before it.
func (p *Panel[U]) installPlugins(app *laravel.Registrar) error {
	for _, plugin := range p.checks.plugins {
		installer, ok := plugin.value.(PluginInstaller)
		if !ok {
			continue
		}
		key := pluginInstall{app: weak.Make(app), id: plugin.id}
		if _, taken := installedPlugins.LoadOrStore(key, p.id); taken {
			continue
		}
		runtime.AddCleanup(app, func(key pluginInstall) { installedPlugins.Delete(key) }, key)
		if err := installer.Install(app); err != nil {
			return fmt.Errorf("halogen: the %s panel's %s plugin: %w", p.id, plugin.id, err)
		}
	}

	return nil
}
