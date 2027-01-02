package halogen

import (
	"context"
	"fmt"
	"reflect"
	"slices"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/internal/users"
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
	// HasGuard is whether the application's own Guard logs the panel's users
	// in, and not Laravel's session guard.
	HasGuard bool
	// Locale is the locale that the panel speaks unless its LocaleFunc picks
	// another, such as en.
	Locale string
	// Locales are the tags of the locales that the panel has messages for,
	// including en and vi.
	Locales []string
	// ContentLocales are the languages that the panel's records are written
	// in, each ContentLocale that it names, the main one first.
	ContentLocales []ContentLocale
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

// ContentLocale is a language that a panel's records are written in, such as
// vi, whose label reads in each request's locale.
type ContentLocale struct {
	Code  string
	Label i18n.Label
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
	return p.engine.Info()
}

// URL returns the panel's address, as make:halogen-user prints it.
func (p *panel) URL(ctx context.Context) string {
	return safeurl.Address(config.From(ctx).App.URL, p.serving.domain, p.basePath())
}

func (p *panel) Info() PanelInfo {
	info := PanelInfo{
		ID:        p.id,
		Path:      p.path,
		Domain:    p.serving.domain,
		BrandName: p.brandName,
		Renderer:  p.renderer,
		HasGuard:  p.account.guard != nil,
		Locale:    p.languages.panelLocale,
		Resources: make([]Labels, len(p.resources)),
		Plugins:   p.pluginIDs(),
	}
	for i, resource := range p.resources {
		info.Resources[i] = resource.Labels()
	}
	if p.languages.translator != nil {
		info.Locales = p.languages.translator.Locales()
	}
	for _, locale := range p.languages.contentLocales {
		label := i18n.LabelOf(locale.label)
		if locale.labelKey != nil {
			label = *locale.labelKey
		}
		info.ContentLocales = append(info.ContentLocales, ContentLocale{Code: locale.code, Label: label})
	}
	if p.tenancy != nil {
		info.TenantModel = p.tenancy.model()
	}

	return info
}

// PluginOf returns the plugin of type P that the panel of ctx's request, or
// of the request that dispatched ctx's job, added, the value its Plugins
// took, as Filament's Plugin::get(): a plugin's pages, handlers, render
// hooks and jobs read what the host set in code for their panel through it.
//
//	func (b board) Props(ctx context.Context, user *models.User, _ struct{}) (props, error) {
//		announcements, err := halogen.PluginOf[*announcements.Plugin](ctx)
//		if err != nil {
//			return props{}, err
//		}
//		return props{Limit: announcements.Limit()}, nil
//	}
//
// Outside a panel's request and its jobs, such as in a command, it is the
// plugin of the first of the application's panels that registered with one.
// It fails when that panel, or without one every panel of the application,
// has no plugin of type P.
func PluginOf[P any](ctx context.Context) (P, error) {
	serving, err := servingPanel(ctx)
	if err != nil {
		var none P

		return none, err
	}
	if serving != nil {
		if plugin, ok := pluginIn[P](serving.pluginValues()); ok {
			return plugin, nil
		}
		var none P

		return none, fmt.Errorf("halogen: the %s panel has no plugin of type %s", serving.id, reflect.TypeFor[P]())
	}
	for _, other := range registry.From(ctx).All() {
		if registered, ok := other.(*panel); ok {
			if plugin, ok := pluginIn[P](registered.pluginValues()); ok {
				return plugin, nil
			}
		}
	}
	var none P

	return none, fmt.Errorf("halogen: no panel of the application has a plugin of type %s", reflect.TypeFor[P]())
}

// UserNameOf returns the name that the panel of ctx's request, or of the
// request that dispatched ctx's job, shows for user, as its user menu does:
// what its UserNameFunc gives, or else the user's name attribute, their login
// or their key. A plugin names the user who did something with it, such as
// who started a backup:
//
//	by, err := halogen.UserNameOf(ctx, user)
//
// Outside a panel's request and its jobs, it is the name that the first of
// the application's panels of users U shows. It fails when the request's
// panel, or without one every panel, has users of another type.
func UserNameOf[U auth.Authenticatable](ctx context.Context, user *U) (string, error) {
	serving, err := servingPanel(ctx)
	if err != nil {
		return "", err
	}
	if serving == nil {
		for _, other := range registry.From(ctx).All() {
			if registered, ok := other.(*panel); ok && registered.users.Type() == reflect.TypeFor[U]() {
				serving = registered

				break
			}
		}
	}
	if serving == nil || serving.users.Type() != reflect.TypeFor[U]() {
		return "", fmt.Errorf("halogen: no panel of users %s serves the request", reflect.TypeFor[U]())
	}
	shown, err := serving.panelUser(ctx, users.Held(user))
	if err != nil {
		return "", err
	}

	return shown.Name, nil
}

func (p *panel) installPlugins(app *laravel.Registrar) error {
	for _, plugin := range p.checks.plugins {
		installer, ok := plugin.value.(PluginInstaller)
		if !ok || !registry.For(app).Install(plugin.id) {
			continue
		}
		if err := installer.Install(app); err != nil {
			return fmt.Errorf("halogen: the %s panel's %s plugin: %w", p.id, plugin.id, err)
		}
	}

	return nil
}
