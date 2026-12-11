package halogen

import (
	"embed"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io/fs"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/routing"

	"halogenhq.dev/halogen/lang"
)

//go:embed views
var views embed.FS

// Panel is a set of resources under one path, such as /admin, for the users
// of type U whom its access ability lets in. A panel is a Laravel package:
// list it in laravel.Options.Packages, beside its renderer.
type Panel[U auth.Authenticatable] struct {
	id         string
	path       string
	brandName  string
	loginField string
	access     auth.Ability[U]
	renderer   Renderer
	resources  []AnyResource

	// What Register sets up.
	web          *laravel.Middleware
	version      string
	translations map[string]string
}

// NewPanel returns the panel id, served at /id, which lets in the users whom
// access allows, such as a shop's team:
//
//	halogen.NewPanel("admin", policies.ViewPanel())
//
// A guest goes to the application's route named login, and a user whom
// access denies gets its denial.
func NewPanel[U auth.Authenticatable](id string, access auth.Ability[U]) *Panel[U] {
	return &Panel[U]{id: id, path: "/" + id, loginField: "email", access: access}
}

// Path serves the panel at path, such as /admin, in place of /id.
func (p *Panel[U]) Path(path string) *Panel[U] {
	p.path = "/" + strings.Trim(path, "/")

	return p
}

// BrandName sets the name at the top of the panel, which is the application's
// name, APP_NAME, unless set.
func (p *Panel[U]) BrandName(name string) *Panel[U] {
	p.brandName = name

	return p
}

// LoginField sets the user's attribute that they log in with, "email" unless
// set.
func (p *Panel[U]) LoginField(field string) *Panel[U] {
	p.loginField = field

	return p
}

// Renderer sets the renderer that draws the panel's pages: the value that a
// renderer's package constructs, which the application also lists as a
// package.
func (p *Panel[U]) Renderer(renderer Renderer) *Panel[U] {
	p.renderer = renderer

	return p
}

// Resources adds resources to the panel, in the order of its navigation.
func (p *Panel[U]) Resources(resources ...AnyResource) *Panel[U] {
	p.resources = append(p.resources, resources...)

	return p
}

// Register installs the panel in an application: its routes, under its own
// middleware stack, and its root view. It fails with every problem of the
// panel's configuration, such as a field that isn't a column of its
// resource's model or two resources with one slug, so that the application
// fails when it starts rather than on a request. Laravel may call it more
// than once, and each call sets the panel up the same way.
func (p *Panel[U]) Register(app *laravel.Registrar) error {
	if problems := p.problems(); len(problems) > 0 {
		return errors.Join(problems...)
	}

	version, err := bundleVersion(p.renderer)
	if err != nil {
		return fmt.Errorf("halogen: the %s panel's renderer %s: %w", p.id, p.renderer.ID(), err)
	}
	p.version = version
	if err := json.Unmarshal(lang.English(), &p.translations); err != nil {
		return fmt.Errorf("halogen: the en catalog: %w", err)
	}
	if p.brandName == "" {
		p.brandName = app.Config().App.Name
	}

	files, err := fs.Sub(views, "views")
	if err != nil {
		return err
	}
	app.Views(p.viewNamespace(), files)
	app.Middleware(func(m *laravel.Middleware) { p.web = m })
	app.Bare(func(route *routing.Router, _ *config.Config) { p.routes(route) })

	return nil
}

// viewNamespace returns the namespace of the panel's root view, one of each
// panel's, since a namespace is one package's.
func (p *Panel[U]) viewNamespace() string {
	return "halogen-" + p.id
}

// problems returns what keeps the panel from working as configured, each
// resource's included.
func (p *Panel[U]) problems() []error {
	var problems []error
	if !IsKebab(p.id) {
		problems = append(problems, fmt.Errorf("halogen: the panel's ID %q isn't in kebab case: use lowercase letters and digits between single dashes, such as admin", p.id))
	}
	if p.access == nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has no access ability: pass NewPanel the ability that lets its users in", p.id))
	}
	if p.renderer == nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has no renderer: set one with Renderer, and list the same renderer in the application's packages", p.id))
	}
	slugs := map[string]bool{}
	for _, resource := range p.resources {
		slug := resource.Labels().Slug
		if err := resource.Boot(); err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource: %w", p.id, slug, err))
			continue
		}
		if slugs[slug] {
			problems = append(problems, fmt.Errorf("halogen: the %s panel has two resources with the slug %s: give one another with Slug", p.id, slug))
		}
		slugs[slug] = true
	}

	return problems
}
