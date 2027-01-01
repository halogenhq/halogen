// Package webhooks is the Webhooks plugin of Halogen panels, over Spatie's
// laravel-webhook-server-go and laravel-webhook-client-go: the addresses that
// receive the application's events, each delivery with its tries, and the
// calls that the application receives.
//
// The application's user says who sees the webhooks and who changes them,
// through User, and the panel adds the plugin with the events that it sends:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		Plugins(webhooks.New[models.User]().
//			Event[events.PostPublished]().
//			Sender(webhooks.NewSender("mailer", mailer.Processor).Label("Mailer").EventAt("type")))
package webhooks

import (
	"context"
	"embed"
	"errors"
	"fmt"
	"io/fs"
	"net/http"
	"slices"
	"time"

	webhookserver "github.com/spatie/laravel-webhook-server-go"
	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/publicnetwork"

	"github.com/halogenhq/halogen-webhooks/go/migrations"
)

//go:embed lang/*.json
var langFiles embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var translations, _ = fs.Sub(langFiles, "lang")

// Plugin shows the panel's webhooks, under the sidebar group Webhooks.
type Plugin[U User] struct {
	placement     halogen.Placement
	settings      settings
	retention     time.Duration
	acrossTenants bool
	problems      []error
	// Opens the lists of the deliveries and the received calls. The plugin declares it once, since two declarations of
	// one name stop the panel's boot.
	viewCalls ability.Ability[U]
}

// What a job reads of the plugin, whatever the panel's user type.
type settings struct {
	events       []declaredEvent
	senders      []*Sender
	privateHosts []string
	tries        int
	// 0 keeps a webhook on however many of its deliveries fail.
	disableAfter int
	transport    http.RoundTripper
}

// New returns the plugin without events, which tries a delivery 5 times,
// turns a webhook off after 10 failures in a row and keeps the deliveries
// for 30 days.
func New[U User]() *Plugin[U] {
	p := &Plugin[U]{
		settings:  settings{tries: 5, disableAfter: 10},
		retention: 30 * 24 * time.Hour,
		viewCalls: ability.New(webhookCallPolicy, "view_any", View[U]()),
	}
	p.placement.NavigationGroup("Webhooks")

	return p
}

// Event offers the application's event E to the webhooks, which the plugin
// sends each time the application dispatches it.
func (p *Plugin[U]) Event[E Event]() *Plugin[U] {
	p.settings.events = append(p.settings.events, declare[E]())

	return p
}

// Sender shows the calls that the application receives from sender, and adds
// the Received calls page.
func (p *Plugin[U]) Sender(sender *Sender) *Plugin[U] {
	p.settings.senders = append(p.settings.senders, sender)

	return p
}

// PrivateHosts lets a webhook's address have one of hosts, which may be
// private and may use http, as an intranet's or a development machine's:
//
//	PrivateHosts("localhost")
func (p *Plugin[U]) PrivateHosts(hosts ...string) *Plugin[U] {
	p.settings.privateHosts = append(p.settings.privateHosts, hosts...)

	return p
}

// Tries tries a delivery tries times, 5 by default.
func (p *Plugin[U]) Tries(tries int) *Plugin[U] {
	if tries < 1 {
		p.problems = append(p.problems, errors.New("a webhook is tried at least once"))
	}
	p.settings.tries = tries

	return p
}

// DisableAfter turns a webhook off once failures deliveries in a row failed
// over at least a day, 10 by default.
func (p *Plugin[U]) DisableAfter(failures int) *Plugin[U] {
	if failures < 1 {
		p.problems = append(p.problems, errors.New("a webhook goes off after at least one failure: call WithoutDisabling to keep it on"))
	}
	p.settings.disableAfter = failures

	return p
}

// WithoutDisabling keeps a webhook on however many of its deliveries fail.
func (p *Plugin[U]) WithoutDisabling() *Plugin[U] {
	p.settings.disableAfter = 0

	return p
}

// Retention keeps the deliveries for retention, 30 days by default, until
// halogen:prune deletes them.
func (p *Plugin[U]) Retention(retention time.Duration) *Plugin[U] {
	if retention <= 0 {
		p.problems = append(p.problems, errors.New("the deliveries' retention isn't positive"))
	}
	p.retention = retention

	return p
}

// AcrossTenants shows the received calls in a panel with tenants, to every
// tenant that the policy lets see them, since Spatie's table names no
// tenant.
func (p *Plugin[U]) AcrossTenants() *Plugin[U] {
	p.acrossTenants = true

	return p
}

// Cluster files the pages in the application's cluster, under its path and in
// its sub-navigation.
func (p *Plugin[U]) Cluster(cluster *halogen.Cluster) *Plugin[U] {
	p.placement.Cluster(cluster)

	return p
}

// NavigationGroup files the pages under the application's sidebar group
// labeled label, in place of the plugin's.
func (p *Plugin[U]) NavigationGroup[T i18n.Words](label T) *Plugin[U] {
	p.placement.NavigationGroup(label)

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "webhooks" }

// Schema returns the version of the schema that the plugin was built for.
func (*Plugin[U]) Schema() int { return 1 }

// CheckSettings reports what the application's code sets wrong.
func (p *Plugin[U]) CheckSettings() error {
	problems := slices.Clone(p.problems)
	names := map[string]bool{ping: true}
	for _, event := range p.settings.events {
		if event.name == "" {
			problems = append(problems, errors.New("an event has no name: return one from its WebhookName"))
		} else if names[event.name] {
			problems = append(problems, fmt.Errorf("two events are named %q, or one as the test that the plugin sends: return a name of its own from each WebhookName", event.name))
		}
		names[event.name] = true
	}
	senders := map[string]bool{}
	for _, sender := range p.settings.senders {
		if senders[sender.name] {
			problems = append(problems, fmt.Errorf("two senders are named %q", sender.name))
		}
		senders[sender.name] = true
	}

	return errors.Join(problems...)
}

// Install adds the plugin's translations, tables and jobs, and Spatie's
// webhook server, once for the application. An application that lists
// Spatie's package itself keeps its own, and passes it [Configure].
func (*Plugin[U]) Install(app *laravel.Registrar) error {
	laravel.Builder[installed](app)
	app.Translations(translations)
	app.Migrations(migrations.All...)
	app.Packages(webhookserver.New(Configure))
	app.Jobs(SendEvent{})
	app.Listeners(
		laravel.Listen(func(ctx context.Context, e webhookserver.WebhookCallSucceededEvent) error {
			return recorded(ctx, recordTry(ctx, e.Result))
		}),
		laravel.Listen(func(ctx context.Context, e webhookserver.WebhookCallFailedEvent) error {
			return recorded(ctx, recordTry(ctx, e.Result))
		}),
		laravel.Listen(func(ctx context.Context, e webhookserver.FinalWebhookCallFailedEvent) error {
			return recorded(ctx, recordFailure(ctx, e.Result))
		}),
	)

	return nil
}

// Register adds the pages where the application files them, and deletes the
// old deliveries with the panel's Prune.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	deliveries := p.deliveriesResource().Placement(&p.placement)
	panel.Resources(p.endpointsResource(deliveries).Placement(&p.placement), deliveries)
	if len(p.settings.senders) > 0 {
		panel.Resources(p.receivedCallsResource().Placement(&p.placement))
	}
	panel.OnPrune("webhook deliveries", func(ctx context.Context) (int64, error) {
		return model.Query[Delivery]().WhereLt("created_at", date.Now(ctx).Add(-p.retention)).Delete(ctx)
	})
}

// Boot keeps the panel's settings for the jobs, and listens to its events.
func (p *Plugin[U]) Boot(app *laravel.Registrar, panel halogen.PanelInfo) error {
	if panel.HasTenancy() && len(p.settings.senders) > 0 && !p.acrossTenants {
		return errors.New("the panel has tenants, and the received calls belong to none: call AcrossTenants when whoever sees them may see every tenant's, or leave out the senders")
	}
	p.settings.transport = firstBytes{publicnetwork.Transport(p.settings.privateHosts...)}
	panels := laravel.Builder[installed](app)
	panels.add(panel.HasTenancy(), &p.settings)
	for _, event := range p.settings.events {
		// Two panels that declare the same event send it once.
		if !panels.listensTo[event.name] {
			panels.listensTo[event.name] = true
			app.Listeners(event.listener())
		}
	}

	return nil
}

func (s *settings) declares(event string) bool {
	return slices.ContainsFunc(s.events, func(declared declaredEvent) bool { return declared.name == event })
}

func (s *settings) labelOf(ctx context.Context, event string) string {
	if event == ping {
		return i18n.LabelOf("A test").Message(ctx)
	}
	for _, declared := range s.events {
		if declared.name == event {
			return i18n.LabelOf(declared.label).Message(ctx)
		}
	}

	return ""
}

func (s *settings) senderNamed(name string) *Sender {
	for _, sender := range s.senders {
		if sender.name == name {
			return sender
		}
	}

	return nil
}
