package halogen

import (
	"cmp"
	"context"
	"fmt"
	"net"
	"net/url"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/broadcast"
	"go.laravel.com/config"
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// A list gathers the changes that arrive for this long, so that a bulk action's burst refreshes it once.
const recordsThrottle = 2 * time.Second

const channelTenant = "{tenant}"

type panelBroadcasting struct {
	enabled bool
	// Nil without a Reverb connection.
	connection *schema.Broadcasting
}

// Broadcasting broadcasts the panel's writes to the other browsers that
// show what they changed: each of a resource's lists refreshes as its
// records change, behind a "N updated, Refresh" pill unless its table
// refreshes at once (table.Table.AutoRefresh), a record's edit form follows
// its saves and shows who else has the record open, and the navigation's
// badges and the widgets that follow a resource's records reload. Each
// notification that Notification.Broadcast sends a user shows as a toast in
// each page of the panel that they have open, and their queued runs'
// progress reloads as each job finishes.
//
// The panel's listeners broadcast a RecordsChanged once each write commits,
// to every browser but the tab that wrote it, through the application's
// default broadcast connection, Reverb's in production. Each page reloads
// what it shows under its user's own query scope and policy, so the
// broadcast carries IDs alone. The panel authorizes its private and presence
// channels at POST {path}/broadcasting/auth, and under a tenant at
// POST {path}/{tenant}/broadcasting/auth, behind its own middleware, and
// adds the Reverb server's origin to its Content Security Policy's
// connect-src. Without a Reverb connection, as with BROADCAST_CONNECTION=log,
// the pages poll as their tables, widgets and bell set, and their queued
// runs while one goes on.
func (p *Panel[U]) Broadcasting() *Panel[U] {
	p.broadcasting.enabled = true

	return p
}

// register runs once the panel registers, when cfg is final.
func (b *panelBroadcasting) register(cfg *config.Config) {
	if b.enabled {
		b.connection = reverbConnection(cfg)
	}
}

func reverbConnection(cfg *config.Config) *schema.Broadcasting {
	connection, ok := cfg.Broadcasting.Connections[cfg.Broadcasting.Connection]
	if !ok || connection.Driver != "reverb" || connection.Key == "" {
		return nil
	}
	server, err := url.Parse(connection.URL)
	if err != nil || server.Host == "" {
		return nil
	}
	forceTLS := server.Scheme == "https"
	port := 80
	if forceTLS {
		port = 443
	}
	if text := server.Port(); text != "" {
		if port, err = strconv.Atoi(text); err != nil {
			return nil
		}
	}

	return &schema.Broadcasting{Key: connection.Key, WsHost: server.Hostname(), WsPort: port, ForceTLS: forceTLS}
}

func websocketOrigin(connection *schema.Broadcasting) string {
	scheme := "ws"
	if connection.ForceTLS {
		scheme = "wss"
	}

	return scheme + "://" + net.JoinHostPort(connection.WsHost, strconv.Itoa(connection.WsPort))
}

func (b *panelBroadcasting) isConnected() bool {
	return b.connection != nil
}

func (b *panelBroadcasting) shell(panel *schema.Panel, member bool, base string) {
	if member && b.connection != nil {
		connection := *b.connection
		connection.AuthEndpoint = base + "/broadcasting/auth"
		panel.Broadcasting = &connection
	}
}

// A live list polls only while no Reverb connection reaches the browser.
func (b *panelBroadcasting) liveTable(table *schema.Table) {
	if !b.enabled {
		table.Live = nil
		return
	}
	if table.Live == nil {
		table.Live = &schema.Live{}
	}
	if b.isConnected() {
		table.PollingInterval, table.PollingToggle = nil, nil
	}
}

// RecordsChanged is the broadcast of a panel's write of a record of one of
// its resources: it created, updated or deleted the record, or ran an action
// on it. It carries IDs alone, the record's and its writer's, never its
// values, since everyone on the channel receives it, and each browser that
// shows the record reloads it under its user's policy.
//
// It broadcasts on the resource's channel, halogen.{panel}.{resource}, and
// on the record's, halogen.{panel}.{resource}.{key}, unless the record has
// no channel of its own, each under the write's tenant in a panel with
// tenants.
type RecordsChanged struct {
	// Panel is the panel's path, such as /admin, after its domain when it
	// has one, as write.example.com/admin.
	Panel string `json:"panel"`
	// Tenant is the segment of the tenant that the write was under, its slug
	// in the panel's URLs, such as forge, in a panel with tenants.
	Tenant *string `json:"tenant"`
	// Resource is the resource's slug, such as posts.
	Resource string `json:"resource"`
	// Key is the record's primary key.
	Key schema.RecordKey `json:"key"`
	// Actor is the key of the user who wrote it, by whom a form that has
	// the record open names them among those on its presence channel.
	Actor schema.RecordKey `json:"actor"`
	// Deleted is whether the write deleted the record, which a form that
	// edits it can no longer save.
	Deleted bool `json:"deleted"`
}

// BroadcastOn returns the resource's channel, and the record's when it has
// one.
func (e RecordsChanged) BroadcastOn() []broadcast.Channel {
	tenant := optional.Value(e.Tenant)
	channels := []broadcast.Channel{broadcast.Private(resourceChannel(e.Panel, tenant, e.Resource))}
	if record, ok := recordChannel(e.Panel, tenant, e.Resource, e.Key.String()); ok {
		channels = append(channels, broadcast.Private(record))
	}

	return channels
}

// A slug's / is written ;, as in halogen.admin.website;settings, since dots separate a channel's segments.
func resourceChannel(path, tenant, slug string) string {
	return "halogen." + panelSegment(path, tenant) + "." + channelSegment(slug)
}

// False for a key with a dot, which the authorization would read as two segments, or a character that no channel holds.
func recordChannel(path, tenant, slug, key string) (string, bool) {
	name := resourceChannel(path, tenant, slug) + "." + key
	if key == "" || strings.Contains(key, ".") || broadcast.Private(name).Validate() != nil {
		return "", false
	}

	return name, true
}

// panelSegment is admin for /admin, root for /, write.example.com;admin under a domain and admin.forge under a tenant.
func panelSegment(path, tenant string) string {
	domain, path, _ := strings.Cut(path, "/")
	panel := cmp.Or(channelSegment(path), "root")
	if domain != "" {
		panel = domain + ";" + panel
	}
	if tenant != "" {
		return panel + "." + tenant
	}

	return panel
}

func channelSegment(text string) string {
	return strings.ReplaceAll(strings.Trim(text, "/"), "/", ";")
}

func wireKey(key any) schema.RecordKey {
	text := fmt.Sprint(key)
	if n, err := strconv.ParseInt(text, 10, 64); err == nil {
		return schema.IntKey(n)
	}

	return schema.StringKey(text)
}

// The listeners take the panel from the context of the request or the job, so another panel's writes aren't announced.
func (p *Panel[U]) recordListeners() []laravel.Listener {
	return []laravel.Listener{
		laravel.Listen(func(ctx context.Context, e RecordCreated) error {
			return p.announce(ctx, e.Resource, e.Key, e.Actor, false)
		}),
		laravel.Listen(func(ctx context.Context, e RecordUpdated) error {
			return p.announce(ctx, e.Resource, e.Key, e.Actor, false)
		}),
		laravel.Listen(func(ctx context.Context, e RecordDeleted) error {
			return p.announce(ctx, e.Resource, e.Key, e.Actor, true)
		}),
		laravel.Listen(func(ctx context.Context, e ActionRan) error {
			return p.announce(ctx, e.Resource, e.Key, e.Actor, false)
		}),
		laravel.Listen(func(ctx context.Context, e BulkActionRan) error {
			return p.announce(ctx, e.Resource, e.Key, e.Actor, false)
		}),
	}
}

// A broadcast that fails is reported, and the write, which committed, stands.
func (p *Panel[U]) announce(ctx context.Context, resource string, key any, actor string, deleted bool) error {
	if ctx.Value(panelKey{}) != any(p) {
		return nil
	}
	changed := RecordsChanged{Panel: p.channelPath(), Resource: resource, Key: wireKey(key), Actor: wireKey(actor), Deleted: deleted}
	if tenant, ok := tenantOf(ctx); ok {
		changed.Tenant = &tenant.Segment
	}
	if err := broadcast.From(ctx).Event(broadcast.ToOthers(ctx), changed); err != nil {
		laravel.Report(ctx, err)
	}

	return nil
}

type liveListener struct {
	channel broadcast.Channel
	event   broadcast.Event
}

func live(prop *inertia.Prop, listeners []liveListener) *inertia.Prop {
	for _, listener := range listeners {
		prop.LiveOn(listener.channel, listener.event)
	}

	return prop.Throttle(recordsThrottle)
}

func (r *Resource[M, U]) liveEvents() []bind.LiveEvent {
	return r.list.LiveEvents
}

func (p *Panel[U]) resourceListeners(ctx context.Context, resource anyResource) []liveListener {
	return p.listenersAt(ctx, resource, resource.Labels().Slug)
}

func (p *Panel[U]) listenersAt(ctx context.Context, resource anyResource, slug string) []liveListener {
	if !p.broadcasting.isConnected() {
		return nil
	}
	tenant, _ := tenantOf(ctx)
	listeners := []liveListener{{broadcast.Private(resourceChannel(p.channelPath(), tenant.Segment, slug)), RecordsChanged{}}}
	for _, followed := range resource.liveEvents() {
		channel := strings.ReplaceAll(followed.Channel, channelTenant, tenant.Segment)
		listeners = append(listeners, liveListener{broadcast.Private(channel), followed.Event})
	}

	return listeners
}

func (p *Panel[U]) liveList(ctx context.Context, resource anyResource, page *pages.ResourcesIndex, infinite bool) {
	listeners := p.resourceListeners(ctx, resource)
	if len(listeners) == 0 {
		return
	}
	props := []*inertia.Prop{page.PageSummaries, page.AllSummaries, page.SearchCapped, page.TabCounts}
	// Inertia can't make the props that infinite scroll merges live.
	if !infinite {
		props = append(append(props, page.Records), rowProps(page)...)
	}
	for _, prop := range props {
		if prop != nil {
			live(prop, listeners)
		}
	}
}

// The channel is named by the primary key, as the write events are, since a save may change the route key.
func (p *Panel[U]) liveRecord(ctx context.Context, resource anyResource, record any, attributes schema.ResourceRecord) (*inertia.Prop, string, error) {
	if !p.broadcasting.isConnected() {
		return nil, "", nil
	}
	key, err := resource.recordKeyOf(record)
	if err != nil {
		return nil, "", err
	}
	tenant, _ := tenantOf(ctx)
	channel, ok := recordChannel(p.channelPath(), tenant.Segment, resource.Labels().Slug, fmt.Sprint(key))
	if !ok {
		return nil, "", nil
	}
	prop := inertia.Lazy(func(context.Context) (schema.ResourceRecord, error) { return attributes, nil })

	return prop.LiveOn(broadcast.Private(channel), RecordsChanged{}), channel, nil
}

func (p *Panel[U]) liveBadges(ctx context.Context, prop *inertia.Prop) (*inertia.Prop, error) {
	if !p.broadcasting.isConnected() {
		return prop, nil
	}
	var listeners []liveListener
	for _, resource := range p.resources {
		if !resource.hasNavigationBadge() || resource.navigationPlace().Without || resource.isNested() {
			continue
		}
		allowed, err := isAllowed(resource.authorizeViewAny(ctx))
		if err != nil {
			return nil, err
		}
		if allowed {
			listeners = append(listeners, p.resourceListeners(ctx, resource)...)
		}
	}
	if len(listeners) == 0 {
		return prop, nil
	}

	return live(prop, listeners), nil
}

func (p *Panel[U]) widgetListeners(ctx context.Context, widget bind.Widget) ([]liveListener, error) {
	if !p.broadcasting.isConnected() {
		return nil, nil
	}
	var listeners []liveListener
	for _, model := range append([]reflect.Type{widget.Model}, widget.Live...) {
		resource, ok := p.resourceOf(model)
		if model == nil || !ok || resource.isNested() {
			continue
		}
		allowed, err := isAllowed(resource.authorizeViewAny(ctx))
		if err != nil {
			return nil, err
		}
		if allowed {
			listeners = append(listeners, p.resourceListeners(ctx, resource)...)
		}
	}

	return listeners, nil
}

func (p *Panel[U]) liveChannelProblems(resource anyResource, owner string) []error {
	var problems []error
	for _, followed := range resource.liveEvents() {
		if problem := liveChannelProblem(followed.Channel, p.tenancy != nil); problem != "" {
			problems = append(problems, fmt.Errorf("halogen: %s's list follows the channel `%s`, %s", owner, followed.Channel, problem))
		}
	}

	return problems
}

func liveChannelProblem(channel string, hasTenants bool) string {
	if strings.HasPrefix(channel, "halogen.") || strings.HasPrefix(channel, "halogen-") {
		return "which is a name of the panel's own channels: give the event a channel outside `halogen.` and `halogen-`"
	}
	hasTenant := false
	for segment := range strings.SplitSeq(channel, ".") {
		name, opened := strings.CutPrefix(segment, "{")
		name, closed := strings.CutSuffix(name, "}")
		switch {
		case opened && closed && name == "tenant" && hasTenant:
			return "which holds `{tenant}` twice: keep one"
		case opened && closed && name == "tenant":
			hasTenant = true
		case opened && closed:
			return "whose `{" + name + "}` the list can't fill: name it with fixed segments and `{tenant}`"
		case broadcast.Public(segment).Validate() != nil:
			return "which isn't a channel's name: give it segments of ASCII letters, digits and `_ - = @ , ;`, joined by dots"
		}
	}
	switch {
	case hasTenants && !hasTenant:
		return "which every tenant's lists would share: add the tenant's segment, as `" + channel + ".{tenant}`"
	case !hasTenants && hasTenant:
		return "whose `{tenant}` a panel without tenants has none of: drop it"
	}

	return ""
}

func (p *Panel[U]) broadcastingRoutes(route *routing.Router) {
	if p.broadcasting.enabled {
		reading(route).Post("/broadcasting/auth", p.channels().Authorize)
	}
}

// With tenants, the endpoint under the tenant authorizes every channel but the user's, which holds no tenant.
func (p *Panel[U]) channels() *routing.Channels {
	channels := &routing.Channels{}
	tenant := ""
	if p.tenancy != nil {
		tenant = channelTenant
	}
	prefix := "halogen." + panelSegment(p.channelPath(), tenant)
	channels.Private[U](prefix+".{resource}", func(r *web.Request, _ *U) (bool, error) {
		if !isCurrentTenant(r) {
			return false, nil
		}
		resource, err := p.channelResource(r, r.PathValue("resource"))
		if err != nil {
			return false, err
		}
		if resource == nil {
			return p.mayFollowPageDiscussion(r, r.PathValue("resource"))
		}
		return isAllowed(resource.authorizeViewAny(r))
	})
	channels.Private[U](prefix+".{resource}.{key}", func(r *web.Request, _ *U) (bool, error) {
		return p.mayOpen(r)
	})
	channels.Presence[U](prefix+".{resource}.{key}", func(r *web.Request, user *U) (*broadcast.Member, error) {
		if allowed, err := p.mayOpen(r); !allowed || err != nil {
			return nil, err
		}
		shown, err := p.panelUser(user)
		if err != nil {
			return nil, err
		}
		member := schema.PresenceMember{ID: shown.ID, Name: shown.Name, AvatarURL: shown.AvatarURL}
		return &broadcast.Member{ID: (*user).AuthIdentifier(), Info: member}, nil
	})
	channels.Private[U]("halogen-user.{user}", func(r *web.Request, user *U) (bool, error) {
		return (*user).AuthIdentifier() == r.PathValue("user"), nil
	})
	channels.Private[U](collaborationChannel(p.channelPath(), tenant, "{resource}", "{key}", "{field}"), func(r *web.Request, _ *U) (bool, error) {
		return p.mayJoinChannel(r)
	})
	for _, channel := range p.followedChannels() {
		channels.Private[U](channel, func(r *web.Request, _ *U) (bool, error) {
			return p.mayFollow(r, channel)
		})
	}

	return channels
}

// The channel's {tenant} takes the place of the route's among r's path values.
func isCurrentTenant(r *web.Request) bool {
	tenant, _ := tenantOf(r)

	return r.PathValue("tenant") == tenant.Segment
}

// Binding a nested resource's segment, as meetups;6;agenda-items, is a 404 when the user can't view the parent record.
func (p *Panel[U]) channelResource(r *web.Request, segment string) (resourceFor[U], error) {
	for _, resource := range p.resources {
		if resource.isNested() {
			continue
		}
		parent := channelSegment(resource.Labels().Slug)
		if segment == parent {
			return resource, nil
		}
		rest, ok := strings.CutPrefix(segment, parent+";")
		if !ok {
			continue
		}
		key, child, ok := strings.Cut(rest, ";")
		if under := p.nestedChild(resource, child); ok && under != nil {
			return under.nestUnder(r, p.base(r), key)
		}
	}

	return nil, nil
}

func (p *Panel[U]) mayOpen(r *web.Request) (bool, error) {
	if !isCurrentTenant(r) {
		return false, nil
	}
	resource, err := p.channelResource(r, r.PathValue("resource"))
	if err != nil {
		return false, err
	}
	if resource == nil {
		return false, nil
	}
	record, err := resource.findByKey(r, r.PathValue("key"))
	if err != nil {
		return false, err
	}
	if allowed, err := isAllowed(resource.authorize(r, schema.RecordAbilityView, record)); allowed || err != nil {
		return allowed, err
	}

	return isAllowed(resource.authorize(r, schema.RecordAbilityUpdate, record))
}

func (r *Resource[M, U]) findByKey(ctx context.Context, key string) (any, error) {
	record, err := r.scoped(ctx).FromRouteBy(routeValue{ctx, key}, "record", r.keyColumn)
	if err != nil {
		return nil, err
	}

	return &record, nil
}

func (p *Panel[U]) followedChannels() []string {
	var channels []string
	for _, resource := range p.resources {
		for _, followed := range resource.liveEvents() {
			if !slices.Contains(channels, followed.Channel) {
				channels = append(channels, followed.Channel)
			}
		}
	}

	return channels
}

func (p *Panel[U]) mayFollow(r *web.Request, channel string) (bool, error) {
	if !isCurrentTenant(r) {
		return false, nil
	}
	for _, resource := range p.resources {
		if !slices.ContainsFunc(resource.liveEvents(), func(followed bind.LiveEvent) bool { return followed.Channel == channel }) {
			continue
		}
		if allowed, err := isAllowed(resource.authorizeViewAny(r)); allowed || err != nil {
			return allowed, err
		}
	}

	return false, nil
}
