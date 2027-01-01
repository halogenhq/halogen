// Package emailtexts lets a team word the emails that an application sends, in
// each language, from a Halogen panel.
//
// The application says which emails it sends: the tags that each fills, its
// default text and a sample. The mailable builds its message from its [Email],
// and the panel adds the plugin with it:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Plugins(emailtexts.New[models.User]().
//			Emails(mails.OrderShippedText).
//			Locale("en", "English").
//			Locale("vi", "Tiếng Việt"))
//
// Each email has a page of its texts, one a language, which shows the draft as
// the email and sends a test. The code's text goes out until the team changes
// it, and in place of a text that names a tag that is gone. [User] says who
// reads the texts, who changes them and who sends a test.
package emailtexts

import (
	"embed"
	"errors"
	"fmt"
	"io/fs"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"

	"github.com/halogenhq/halogen-email-texts/go/migrations"
)

var (
	//go:embed lang/*.json
	langFiles embed.FS
	//go:embed views
	viewFiles embed.FS
	//go:embed dist
	dist embed.FS

	// fs.Sub fails only on a path that isn't valid, which these are.
	translations, _ = fs.Sub(langFiles, "lang")
	views, _        = fs.Sub(viewFiles, "views")
	bundle, _       = fs.Sub(dist, "dist")
)

const previewComponent = "EmailTextsPreview"

// Plugin adds a page to the panel for the texts of each of its emails, in a
// cluster of its own unless the application names a place.
type Plugin[U User] struct {
	placement   halogen.Placement
	emails      []*declaration
	locales     []language
	tenantTexts bool
	// viewAny opens the pages. The plugin declares it once, since two
	// declarations of one name stop the panel's boot.
	viewAny ability.Ability[U]
}

// language is one that the emails go out in, by its tag and its own name.
type language struct {
	tag  string
	name i18n.Label
}

// New returns the plugin, which has no page until Emails names an email.
func New[U User]() *Plugin[U] {
	p := &Plugin[U]{viewAny: ability.New(owner, "view_any", View[U]())}
	p.placement.Cluster(halogen.NewCluster("Email texts").NavigationIcon(schema.IconMail))

	return p
}

// Emails adds the page of each email, in this order.
func (p *Plugin[U]) Emails(emails ...Declared) *Plugin[U] {
	for _, email := range emails {
		p.emails = append(p.emails, email.declared())
	}

	return p
}

// Locale adds a language that the emails go out in, by its tag and its own
// name, as in Locale("vi", "Tiếng Việt"). Without any, the texts are in the
// panel's ContentLocales, or in the languages that the panel speaks, each by its
// tag.
func (p *Plugin[U]) Locale[T i18n.Words](tag string, name T) *Plugin[U] {
	p.locales = append(p.locales, language{tag, i18n.LabelOf(name)})

	return p
}

// TenantTexts gives each of the panel's tenants texts of its own, over the
// application's, which then go out where a tenant has none. The mailable builds
// its message with [Email.TenantMessage].
func (p *Plugin[U]) TenantTexts() *Plugin[U] {
	p.tenantTexts = true

	return p
}

// Cluster files the pages in the application's cluster, under its path and in
// its sub-navigation.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.placement = halogen.Placement{}
	p.placement.Cluster(cluster)

	return p
}

// NavigationGroup files the pages under the application's sidebar group labeled
// label, out of the plugin's cluster.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](label T) *Plugin[U] {
	p.placement = halogen.Placement{}
	p.placement.NavigationGroup(label)

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "email-texts" }

// Schema returns the version of the schema that the bundle in dist was built
// for, which its asset module lists too.
func (*Plugin[U]) Schema() int { return 1 }

// CheckSettings refuses an email that lacks a part, and two of one name.
func (p *Plugin[U]) CheckSettings() error {
	var problems []error
	named := map[string]bool{}
	for _, email := range p.emails {
		problems = append(problems, email.problems()...)
		if named[email.name] {
			problems = append(problems, fmt.Errorf("two of its emails have the name %q: give each its own", email.name))
		}
		named[email.name] = true
	}

	return errors.Join(problems...)
}

// Install adds the plugin's table, translations and views, once for the
// application.
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	app.Migrations(migrations.All...)
	app.Translations(translations)
	app.Views(viewNamespace, views)

	return nil
}

// Register adds the emails' pages and the element that draws the preview.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "email-texts-panel", bundle, "email-texts.js").
		Components(previewComponent).
		Stylesheets("email-texts.css").
		Schema(1))
	for _, email := range p.emails {
		// CheckSettings refuses the rest.
		if len(email.problems()) == 0 {
			panel.Resources(p.resource(email))
		}
	}
}

// Boot refuses TenantTexts in a panel without tenants.
func (p *Plugin[U]) Boot(_ *laravel.Registrar, panel halogen.PanelInfo) error {
	if p.tenantTexts && !panel.HasTenancy() {
		return fmt.Errorf("its TenantTexts needs the %s panel to have tenants: add Tenant to the panel, or leave TenantTexts out", panel.ID)
	}
	if len(p.locales) == 0 {
		for _, locale := range panel.ContentLocales {
			p.locales = append(p.locales, language{locale.Code, locale.Label})
		}
	}
	if len(p.locales) == 0 {
		for _, tag := range panel.Locales {
			p.locales = append(p.locales, language{tag, i18n.LabelOf(tag)})
		}
	}

	return nil
}

// locale returns the language whose tag is tag, as the plugin spells it.
func (p *Plugin[U]) locale(tag string) (language, bool) {
	for _, locale := range p.locales {
		if isLocale(locale.tag, tag) {
			return locale, true
		}
	}

	return language{}, false
}
