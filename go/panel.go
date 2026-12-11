package halogen

import (
	"context"
	"embed"
	"errors"
	"fmt"
	"html/template"
	"io/fs"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/routing"

	"halogenhq.dev/halogen/internal/bind"
)

//go:embed views
var views embed.FS

// Panel is a set of resources under one path, such as /admin, for the users
// of type U whom its access ability lets in. A panel is a Laravel package:
// list it in laravel.Options.Packages, beside its renderer.
type Panel[U auth.Authenticatable] struct {
	id                   string
	path                 string
	brandName            string
	loginField           string
	userName             func(user *U) string
	access               auth.Ability[U]
	renderer             Renderer
	resources            []AnyResource
	tenancy              tenancy[U]
	encryptHistory       bool
	databaseTransactions bool
	createPageRedirect   RedirectPage
	editPageRedirect     RedirectPage
	languages            languages[U]
	formDefaults         bind.FormDefaults

	// What Register sets up.
	web      *laravel.Middleware
	version  string
	preloads []string
}

// NewPanel returns the panel id, served at /id, which lets in the users whom
// access allows, such as a shop's team:
//
//	halogen.NewPanel("admin", policies.ViewPanel())
//
// A guest goes to the panel's login page, at /id/login, and a user whom
// access denies gets its denial.
func NewPanel[U auth.Authenticatable](id string, access auth.Ability[U]) *Panel[U] {
	return &Panel[U]{id: id, path: "/" + id, loginField: "email", access: access, encryptHistory: true}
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

// UserNameFunc sets the name that the panel shows of the signed-in user,
// which name gives, such as their name with their role:
//
//	panel.UserNameFunc(func(u *models.User) string { return u.Name + " (" + u.Role.Label() + ")" })
//
// Without it, the panel shows the user's name attribute, or else their
// login.
func (p *Panel[U]) UserNameFunc(name func(user *U) string) *Panel[U] {
	p.userName = name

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

// WithoutHistoryEncryption leaves the pages' state in the browser's history
// unencrypted. The panel encrypts it unless set, and clears it when the user
// logs out, so that the back button can't show a page of the panel to
// whoever uses the browser next.
func (p *Panel[U]) WithoutHistoryEncryption() *Panel[U] {
	p.encryptHistory = false

	return p
}

// DatabaseTransactions runs each of the resources' creates, saves and
// deletes in a database transaction, with its hooks and write events, so
// that a hook that fails rolls the write back. A save that sends its
// record's version runs in one whatever the panel sets, since it locks the
// record until it has written, and so does a create or a save that links
// records through a belongs-to-many field, so that a link that fails writes
// nothing.
func (p *Panel[U]) DatabaseTransactions() *Panel[U] {
	p.databaseTransactions = true

	return p
}

// ResourceCreatePageRedirect sets where every resource's create page goes
// once it creates a record, its edit page unless set. A resource's
// CreatePageRedirectFunc overrides it.
func (p *Panel[U]) ResourceCreatePageRedirect(page RedirectPage) *Panel[U] {
	p.createPageRedirect = page

	return p
}

// ResourceEditPageRedirect sets where every resource's edit page goes once
// it saves a record, the edit page unless set. A resource's
// EditPageRedirectFunc overrides it.
func (p *Panel[U]) ResourceEditPageRedirect(page RedirectPage) *Panel[U] {
	p.editPageRedirect = page

	return p
}

// FormDefaults sets the settings that the panel gives the fields of its
// forms, which a field's own setters override, such as pickers without
// seconds:
//
//	panel.FormDefaults(halogen.NewFormDefaults().WithoutSeconds())
//
// Each request gets its panel's, so a resource that two panels share takes
// each one's.
func (p *Panel[U]) FormDefaults(defaults *FormDefaults) *Panel[U] {
	p.formDefaults = defaults.settings

	return p
}

// FormDefaults are the settings that a panel's forms give their fields: a
// text field trims its value, a picker shows its seconds, and a field waits
// for the form's submit to be validated, unless they say otherwise.
type FormDefaults struct {
	settings bind.FormDefaults
}

// NewFormDefaults returns the settings that a panel has unless it sets
// others.
func NewFormDefaults() *FormDefaults {
	return &FormDefaults{}
}

// WithoutTrim keeps the whitespace at the start and end of a text field's
// value, unless the field's Trim trims it.
func (d *FormDefaults) WithoutTrim() *FormDefaults {
	d.settings.WithoutTrim = true

	return d
}

// WithoutSeconds leaves the seconds out of the date and time pickers, unless
// a picker's Seconds shows them.
func (d *FormDefaults) WithoutSeconds() *FormDefaults {
	d.settings.WithoutSeconds = true

	return d
}

// LiveValidation validates each field on the server once the user leaves
// it after changing it, unless the field's WithoutLiveValidation says
// otherwise.
func (d *FormDefaults) LiveValidation() *FormDefaults {
	d.settings.LiveValidation = true

	return d
}

// Register installs the panel in an application: its routes, under its own
// middleware stack, and its root view. It fails with every problem of the
// panel's configuration, such as a field that isn't a column of its
// resource's model or two resources with one slug, so that the application
// fails when it starts rather than on a request. Laravel may call it more
// than once, and each call sets the panel up the same way.
func (p *Panel[U]) Register(app *laravel.Registrar) error {
	problems := p.problems()
	for _, problem := range p.languages.boot() {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, problem))
	}
	if len(problems) > 0 {
		return errors.Join(problems...)
	}

	version, err := bundleVersion(p.renderer)
	if err != nil {
		return fmt.Errorf("halogen: the %s panel's renderer %s: %w", p.id, p.renderer.ID(), err)
	}
	preloads, err := entryImports(p.renderer)
	if err != nil {
		return fmt.Errorf("halogen: the %s panel's renderer %s: %w", p.id, p.renderer.ID(), err)
	}
	p.version, p.preloads = version, preloads
	if p.brandName == "" {
		p.brandName = app.Config().App.Name
	}

	files, err := fs.Sub(views, "views")
	if err != nil {
		return err
	}
	app.Views(p.viewNamespace(), files)
	app.ViewFuncs(func(context.Context) template.FuncMap { return template.FuncMap{"halogenShell": shellOf} })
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
	if p.tenancy != nil {
		if err := p.tenancy.boot(); err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, err))
		}
	}
	slugs := map[string]bool{}
	booted := map[AnyResource]bool{}
	for _, resource := range p.resources {
		slug := resource.Labels().Slug
		if err := resource.Boot(); err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource: %w", p.id, slug, err))
			continue
		}
		booted[resource] = true
		if slugs[slug] {
			problems = append(problems, fmt.Errorf("halogen: the %s panel has two resources with the slug %s: give one another with Slug", p.id, slug))
		}
		slugs[slug] = true
		if p.tenancy == nil {
			continue
		}
		if owned, ok := resource.(ResourceTenancy); !ok || !owned.HasTenantOwnership() {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource doesn't say which tenant owns its records: name the column that holds it with TenantOwnershipRelationship, or share them across tenants with WithoutTenantScope", p.id, slug))
		}
	}

	return append(problems, p.managerProblems(booted)...)
}

// managerProblems binds the relation managers of each resource that booted
// to the panel's resource of their related records, whose policy and scope
// bound them. A manager whose related resource didn't boot waits for it.
func (p *Panel[U]) managerProblems(booted map[AnyResource]bool) []error {
	var problems []error
	for _, resource := range p.resources {
		managed, ok := resource.(interface{ relationManagers() []registeredManager })
		if !ok || !booted[resource] {
			continue
		}
		for _, entry := range managed.relationManagers() {
			manager := entry.manager
			related, ok := p.resourceOf(manager.relatedModel())
			if !ok {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource's %s relation manager: the panel has no resource of %s, whose policy and scope bound the manager's records: register one", p.id, resource.Labels().Slug, manager.name(), manager.relatedModel().Name()))
				continue
			}
			if !booted[related] {
				continue
			}
			if err := manager.boot(related); err != nil {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource's %s relation manager: %w", p.id, resource.Labels().Slug, manager.name(), err))
			}
		}
	}

	return problems
}
