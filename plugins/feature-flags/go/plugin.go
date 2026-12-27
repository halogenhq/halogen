// Package featureflags is the Feature flags plugin of Halogen panels: whom
// each flag that the application defines with Laravel's feature package is on
// for, and who turns it on and off.
//
// The application's user says who sees the flags and who changes them, through
// User, and the panel adds the plugin with the model that the flags are for:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Plugins(featureflags.New[models.User]().
//			FeatureScope(func(u *models.User) *string { return &u.Email }))
//
// It reads the framework's own table, changes values through the framework's
// own calls, and never checks a flag, which would store a value.
package featureflags

import (
	"embed"
	"errors"
	"fmt"
	"io/fs"

	laravel "go.laravel.com"
	"go.laravel.com/feature"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/i18n"
)

//go:embed lang/*.json
var langFiles embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var translations, _ = fs.Sub(langFiles, "lang")

// Plugin shows the application's feature flags in the panel, under the sidebar
// group Operations. Its setters hold what the application decides in code for
// one panel.
type Plugin[U User] struct {
	placement halogen.Placement
	scopes    []scope[U]
	// viewAny opens the pages. The plugin declares it once, since two
	// declarations of one name stop the panel's boot.
	viewAny ability.Ability[U]
}

// New returns the plugin, which changes the flags of the whole application
// alone until FeatureScope names a model.
func New[U User]() *Plugin[U] {
	p := &Plugin[U]{viewAny: ability.New(owner, "view_any", View[U]())}
	p.placement.NavigationGroup("Operations")

	return p
}

// FeatureScope turns flags on and off for a record of the model M, which the
// user finds by column. Call it once for each model that the application
// checks flags for. The panel needs a resource of the model:
//
//	FeatureScope(func(u *models.User) *string { return &u.Email })
func (p *Plugin[U]) FeatureScope[M, V any, S interface {
	*M
	feature.Scope
}](column func(m *M) *V) *Plugin[U] {
	p.scopes = append(p.scopes, &scopeOf[M, S, U]{column: columnOf(column)})

	return p
}

// Cluster files the page in the application's cluster, under its path and in
// its sub-navigation.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.placement.Cluster(cluster)

	return p
}

// NavigationGroup files the page under the application's sidebar group
// labeled label, in place of the plugin's.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](label T) *Plugin[U] {
	p.placement.NavigationGroup(label)

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "feature-flags" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// CheckSettings refuses a FeatureScope whose function returns no column of its
// model.
func (p *Plugin[U]) CheckSettings() error {
	var problems []error
	for _, scope := range p.scopes {
		if !scope.hasColumn() {
			problems = append(problems, fmt.Errorf("its FeatureScope finds a %s by no column: return a pointer to a field of the model that its table has", scope.model()))
		}
	}

	return errors.Join(problems...)
}

// Install adds the plugin's translations, once for the application.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Translations(translations)

	return nil
}

// Register adds the page of the flags and the table of their values.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.
		Resources(p.flagsResource().Placement(&p.placement), p.valuesResource()).
		ResourcesFunc(func(resource halogen.PanelResource[U], additions *halogen.ResourceAdditions[U]) *halogen.ResourceAdditions[U] {
			for _, scope := range p.scopes {
				scope.reads(resource)
			}

			return additions
		})
}

// Boot refuses a FeatureScope of a model that the panel has no resource of,
// whose policy says whom the user may find.
func (p *Plugin[U]) Boot(_ *laravel.Registrar, panel halogen.PanelInfo) error {
	for _, scope := range p.scopes {
		if !scope.hasResource() {
			return fmt.Errorf("its FeatureScope names %s, which no resource of the %s panel lists: add one, whose policy says whom the user may find", scope.model(), panel.ID)
		}
	}

	return nil
}
