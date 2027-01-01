// Package documents is the Documents plugin of Halogen panels: PDF documents
// of the application's records, such as an order's invoice. Each is a declared
// type, with the actions that open it over the page, email it, make it again
// and join a selection's in one file, and a Documents page over the files that
// the plugin keeps. Spatie's package prints the application's views.
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Plugins(documents.New[models.User]().Document(Invoice{}))
//
//	// The orders' resource:
//	RecordActions(documents.NewOpenAction(Invoice{}), documents.NewEmailAction(Invoice{})).
//	ToolbarActions(documents.NewOpenBulkAction(Invoice{}))
//
// The application's user says who sees the Documents page, through User, and
// each document says who opens the one of a record, through its Authorize.
package documents

import (
	"context"
	"embed"
	"errors"
	"fmt"
	"io/fs"
	"slices"
	"time"

	pdf "github.com/spatie/laravel-pdf-go"
	laravel "go.laravel.com"
	"go.laravel.com/date"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"

	"github.com/halogenhq/halogen-documents/go/migrations"
)

//go:embed lang/*.json
var langFiles embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var translations, _ = fs.Sub(langFiles, "lang")

// Plugin is the application's documents in the panel, and the Documents page
// over the files that it keeps.
type Plugin[U User] struct {
	documents []registered
	problems  []error
	placement halogen.Placement
	configure []func(*pdf.Config)
	// viewAny opens the page and its list. The plugin declares it once, since
	// two declarations of one name stop the panel's boot.
	viewAny ability.Ability[U]
}

// registered is what the Documents page and halogen:prune know of a document,
// whose record's type they don't.
type registered struct {
	id        string
	label     i18n.Label
	retention time.Duration
	hasEmail  bool
	// email sends kept to recipient, and reports whether its record exists.
	email func(ctx context.Context, kept *KeptDocument, recipient, sentBy string) (bool, error)
}

// New returns the plugin. Chrome prints the documents, unless
// LARAVEL_PDF_DRIVER names another of Spatie's drivers or configure changes
// Spatie's settings:
//
//	documents.New[models.User](func(config *pdf.Config) {
//		config.Defaults = func(file *pdf.Builder) { file.Format(pdf.A4) }
//	})
//
// The first panel of the application that adds the plugin decides the
// settings.
func New[U User](configure ...func(*pdf.Config)) *Plugin[U] {
	return &Plugin[U]{configure: configure, viewAny: ability.New(owner, "view_any", View[U]())}
}

// Document names document on the Documents page, which then emails it, and has
// halogen:prune apply its Retention.
func (p *Plugin[U]) Document[M any](document Document[M, U]) *Plugin[U] {
	s, err := sourceOf(document)
	if err != nil {
		p.problems = append(p.problems, err)

		return p
	}
	d := s.definition
	if _, ok := p.document(d.id); ok {
		p.problems = append(p.problems, fmt.Errorf("documents: two documents have the ID %q", d.id))

		return p
	}
	p.documents = append(p.documents, registered{
		id: d.id, label: d.label, retention: d.retention, hasEmail: d.mail != nil,
		email: func(ctx context.Context, kept *KeptDocument, recipient, sentBy string) (bool, error) {
			record, err := recordOf[M](ctx, kept.RecordKey)
			if err != nil || record == nil {
				return false, err
			}

			return true, s.send(ctx, record, kept, recipient, &sentBy)
		},
	})

	return p
}

// Cluster files the Documents page in the application's cluster, under its path
// and in its sub-navigation.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.placement.Cluster(cluster)

	return p
}

// NavigationGroup files the Documents page under the application's sidebar
// group labeled label.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](label T) *Plugin[U] {
	p.placement.NavigationGroup(label)

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "documents" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// Install adds the plugin's tables and translations and Spatie's package to the
// application, once, whichever of its panels add the plugin. An application
// that lists Spatie's package itself keeps its settings.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	app.Translations(translations)
	app.Migrations(migrations.All...)
	app.Services(&settings{disk: app.Env().String("DOCUMENTS_DISK", "local")})
	// Spatie's own default runs Node. Its chrome driver runs the browser alone.
	byChrome := func(config *pdf.Config) { config.Driver = app.Env().String("LARAVEL_PDF_DRIVER", "chrome") }
	app.Packages(pdf.New(append([]func(*pdf.Config){byChrome}, p.configure...)...))

	return nil
}

// Register adds the Documents page where the application files it, and the prune
// of the documents that have a Retention.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.Resources(documentsResource(p.viewAny).Placement(&p.placement))
	expiring := slices.DeleteFunc(slices.Clone(p.documents), func(document registered) bool { return document.retention == 0 })
	if len(expiring) == 0 {
		return
	}
	panel.OnPrune("documents", func(ctx context.Context) (int64, error) {
		var deleted int64
		for _, document := range expiring {
			count, err := prune(ctx, document.id, date.Now(ctx).Add(-document.retention))
			deleted += count
			if err != nil {
				return deleted, err
			}
		}

		return deleted, nil
	})
}

// CheckSettings reports a document whose definition misses what it needs, and
// two of one ID.
func (p *Plugin[U]) CheckSettings() error { return errors.Join(p.problems...) }

func (p *Plugin[U]) document(id string) (registered, bool) {
	at := slices.IndexFunc(p.documents, func(document registered) bool { return document.id == id })
	if at < 0 {
		return registered{}, false
	}

	return p.documents[at], true
}

// options returns the documents' IDs and labels, for the page's filter.
func (p *Plugin[U]) options(ctx context.Context) []schema.SelectOption {
	options := make([]schema.SelectOption, len(p.documents))
	for i, document := range p.documents {
		options[i] = schema.SelectOption{Value: document.id, Label: document.label.Message(ctx)}
	}

	return options
}
