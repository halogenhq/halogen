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
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// recordsThrottle is how long a list gathers the changes that arrive before
// it refreshes or counts them, so that a bulk action's burst refreshes it
// once.
const recordsThrottle = 2 * time.Second

// channelTenant is the segment of a channel's name that holds the tenant's
// segment, in the channels that the panel authorizes and in those that a
// list follows.
const channelTenant = "{tenant}"

// panelBroadcasting is whether the panel broadcasts, and the Reverb server
// that the browser connects to.
type panelBroadcasting struct {
	enabled bool
	// connection is the broadcast server that the browser connects to, which
	// Register reads from the application's configuration, nil without a
	// Reverb connection.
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

// register reads the broadcast connection that the browser connects to,
// from cfg, which is final once the panel registers.
func (b *panelBroadcasting) register(cfg *config.Config) {
	if b.enabled {
		b.connection = reverbConnection(cfg)
	}
}

// reverbConnection returns how the browser reaches the application's default
// broadcast connection, or nil when it isn't a Reverb server with a key.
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

// websocketOrigin returns the origin of the broadcast server that the
// browser connects to, such as ws://localhost:8080, which the panel's
// Content Security Policy allows in connect-src.
func websocketOrigin(connection *schema.Broadcasting) string {
	scheme := "ws"
	if connection.ForceTLS {
		scheme = "wss"
	}

	return scheme + "://" + net.JoinHostPort(connection.WsHost, strconv.Itoa(connection.WsPort))
}

// isConnected reports whether the browser connects to the panel's
// broadcasts, which its pages then follow.
func (b *panelBroadcasting) isConnected() bool {
	return b.connection != nil
}

// shell gives panel, as a member under base sees it, the broadcast
// connection.
func (b *panelBroadcasting) shell(panel *schema.Panel, member bool, base string) {
	if member && b.connection != nil {
		connection := *b.connection
		connection.AuthEndpoint = base + "/broadcasting/auth"
		panel.Broadcasting = &connection
	}
}

// liveTable makes the list of a panel that broadcasts live, with no poll
// while a Reverb connection reaches the browser, since a live list reloads
// on the writes that it follows, as a live widget does.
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
	tenant := deref(e.Tenant)
	channels := []broadcast.Channel{broadcast.Private(resourceChannel(e.Panel, tenant, e.Resource))}
	if record, ok := recordChannel(e.Panel, tenant, e.Resource, e.Key.String()); ok {
		channels = append(channels, broadcast.Private(record))
	}

	return channels
}

// resourceChannel returns the name of the resource slug's channel in the
// panel at path, under the tenant whose segment is tenant, "" for none,
// without its private- prefix: halogen.admin.posts, or halogen.admin.forge.posts
// under a tenant. A slug's / is written ;, as a cluster's resource's
// website;settings and a nested resource's meetups;6;agenda-items.
func resourceChannel(path, tenant, slug string) string {
	return "halogen." + panelSegment(path, tenant) + "." + channelSegment(slug)
}

// recordChannel returns the name of the channel of the record whose primary
// key is key, and false for a key that holds a dot, which the channel's
// authorization would read as two segments, or a character that a channel's
// name can't hold, such as a space.
func recordChannel(path, tenant, slug, key string) (string, bool) {
	name := resourceChannel(path, tenant, slug) + "." + key
	if key == "" || strings.Contains(key, ".") || broadcast.Private(name).Validate() != nil {
		return "", false
	}

	return name, true
}

// panelSegment returns the panel's part of its channels' names: its path
// without its slashes, admin for /admin, and root for a panel at /, after
// its domain and ; when path, as channelPath gives it, has one, as
// write.example.com;admin, then under a tenant the tenant's segment,
// admin.forge.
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

// channelSegment returns text as one segment of a channel's name, which dots
// separate: without its outer slashes, and with each inner one written ;,
// which no slug holds.
func channelSegment(text string) string {
	return strings.ReplaceAll(strings.Trim(text, "/"), "/", ";")
}

// wireKey returns key, a record's or a user's key as a write's event carries
// it, as the contract writes a key: an integer when its text is one.
func wireKey(key any) schema.RecordKey {
	text := fmt.Sprint(key)
	if n, err := strconv.ParseInt(text, 10, 64); err == nil {
		return schema.IntKey(n)
	}

	return schema.StringKey(text)
}

// recordListeners returns the listeners that broadcast a RecordsChanged for
// each of the panel's writes once it commits, under the tenant of the
// request that wrote it: the writes that the panel itself made, which the
// context of the request or the job that wrote them names, rather than
// another panel's.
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

// announce broadcasts the RecordsChanged of the panel's write of the record
// of resource whose primary key is key to every browser but the tab whose
// request wrote it. A broadcast that fails is reported, and the write, which
// committed, stands.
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

// liveListener is a broadcast event that reloads a live prop, on the channel
// that the prop listens on.
type liveListener struct {
	channel broadcast.Channel
	event   broadcast.Event
}

// live returns prop made live on listeners, throttled: a change of one of
// the records that it shows reloads it.
func live(prop *inertia.Prop, listeners []liveListener) *inertia.Prop {
	for _, listener := range listeners {
		prop.LiveOn(listener.channel, listener.event)
	}

	return prop.Throttle(recordsThrottle)
}

// liveEventsOf returns the host's events that resource's list follows.
func liveEventsOf(resource AnyResource) []bind.LiveEvent {
	if followed, ok := resource.(interface{ liveEvents() []bind.LiveEvent }); ok {
		return followed.liveEvents()
	}

	return nil
}

// liveEvents returns the host's events that the resource's list follows,
// which its table's LiveOnChannel adds.
func (r *Resource[M, U]) liveEvents() []bind.LiveEvent {
	return r.list.LiveEvents
}

// resourceListeners returns the listeners of the props that follow
// resource's records, under the tenant of ctx's request, in a panel that
// the browser is connected to: the resource's channel, on which the panel's
// writes of its records arrive, and the channels of the host's events that
// its list follows.
func (p *Panel[U]) resourceListeners(ctx context.Context, resource AnyResource) []liveListener {
	return p.listenersAt(ctx, resource, resource.Labels().Slug)
}

// listenersAt returns resourceListeners' listeners of resource at slug,
// such as a nested resource's under one parent record, whose writes there
// arrive on its channel at that slug.
func (p *Panel[U]) listenersAt(ctx context.Context, resource AnyResource, slug string) []liveListener {
	if !p.broadcasting.isConnected() {
		return nil
	}
	tenant, _ := tenantOf(ctx)
	listeners := []liveListener{{broadcast.Private(resourceChannel(p.channelPath(), tenant.Segment, slug)), RecordsChanged{}}}
	for _, followed := range liveEventsOf(resource) {
		channel := strings.ReplaceAll(followed.Channel, channelTenant, tenant.Segment)
		listeners = append(listeners, liveListener{broadcast.Private(channel), followed.Event})
	}

	return listeners
}

// liveList makes the props of resource's list that its records give live,
// throttled, in a panel that the browser is connected to.
func (p *Panel[U]) liveList(ctx context.Context, resource AnyResource, page *pages.ResourcesIndex, infinite bool) {
	listeners := p.resourceListeners(ctx, resource)
	if len(listeners) == 0 {
		return
	}
	props := []*inertia.Prop{page.Summaries, page.SearchCapped, page.TabCounts}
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

// liveRecord returns the edit page's record prop, attributes live on the
// channel of record, and the name of the record's presence channel, which
// the page's presence prop carries, in a panel that the browser is connected
// to, or nil for a record without a channel of its own. The channel is
// named by the primary key that the write events carry, rather than by the
// route key of the page's URL, which a save may change. The form reloads the
// record itself on each write that another browser makes, so the prop has
// no throttle.
func (p *Panel[U]) liveRecord(ctx context.Context, resource AnyResource, record any, attributes schema.ResourceRecord) (*inertia.Prop, string, error) {
	if !p.broadcasting.isConnected() {
		return nil, "", nil
	}
	key, err := resource.RecordKey(record)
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

// liveBadges returns prop, the navigation's badges, live on the channels of
// the resources whose badges the user on ctx may see, which a write of one
// of their records reloads, throttled, in place of the next page's reload.
func (p *Panel[U]) liveBadges(ctx context.Context, prop *inertia.Prop) (*inertia.Prop, error) {
	if !p.broadcasting.isConnected() {
		return prop, nil
	}
	var listeners []liveListener
	for _, resource := range p.resources {
		badged, ok := resource.(ResourceNavigationBadge)
		if !ok || !badged.HasNavigationBadge() || placeOf(resource).Without || parentOf(resource) != nil {
			continue
		}
		allowed, err := isAllowed(resource.AuthorizeViewAny(ctx))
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

// widgetListeners returns the listeners that reload widget's data in a
// panel that the browser is connected to: the channels of the resources of
// its table and of the models it is live on, among those whose records the
// user on ctx may list.
func (p *Panel[U]) widgetListeners(ctx context.Context, widget bind.Widget) ([]liveListener, error) {
	if !p.broadcasting.isConnected() {
		return nil, nil
	}
	var listeners []liveListener
	for _, model := range append([]reflect.Type{widget.Model}, widget.Live...) {
		resource, ok := p.resourceOf(model)
		if model == nil || !ok || parentOf(resource) != nil {
			continue
		}
		allowed, err := isAllowed(resource.AuthorizeViewAny(ctx))
		if err != nil {
			return nil, err
		}
		if allowed {
			listeners = append(listeners, p.resourceListeners(ctx, resource)...)
		}
	}

	return listeners, nil
}

// liveChannelProblems returns the channels of the host's events that
// resource's list follows and that the panel can't listen on.
func (p *Panel[U]) liveChannelProblems(resource AnyResource, owner string) []error {
	var problems []error
	for _, followed := range liveEventsOf(resource) {
		if problem := liveChannelProblem(followed.Channel, p.tenancy != nil); problem != "" {
			problems = append(problems, fmt.Errorf("halogen: %s's list follows the channel `%s`, %s", owner, followed.Channel, problem))
		}
	}

	return problems
}

// liveChannelProblem returns what keeps the panel from listening on channel,
// a list's LiveOnChannel's, in a panel with tenants when hasTenants, or "".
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

// broadcastingRoutes registers the authorization of the panel's channels
// under route, in a panel that broadcasts.
func (p *Panel[U]) broadcastingRoutes(route *routing.Router) {
	if p.broadcasting.enabled {
		route.Post("/broadcasting/auth", p.channels().Authorize)
	}
}

// channels returns the panel's channels and who may subscribe to each. In a
// panel with tenants, each channel but the user's holds its tenant's
// segment, which the endpoint under the tenant authorizes alone, so the
// panel's own endpoint authorizes the user's channel alone.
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
		return isAllowed(resource.AuthorizeViewAny(r))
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

// isCurrentTenant reports whether the channel that r authorizes is under the
// tenant that the endpoint's {path}/{tenant} identified, which the user
// belongs to, or under none in a panel without tenants. The channel's
// {tenant} takes the place of the route's among r's path values.
func isCurrentTenant(r *web.Request) bool {
	tenant, _ := tenantOf(r)

	return r.PathValue("tenant") == tenant.Segment
}

// channelResource returns the panel's resource whose segment of a channel's
// name is segment, or nil. A nested resource's segment names its parent
// record, as meetups;6;agenda-items, which binds it under that record, a
// 404 when the user can't view the record.
func (p *Panel[U]) channelResource(r *web.Request, segment string) (AnyResource, error) {
	for _, resource := range p.resources {
		if parentOf(resource) != nil {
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
		if under, isNested := p.nestedChild(resource, child).(nestedResource); ok && isNested {
			return under.nestUnder(r, p.base(r), key)
		}
	}

	return nil, nil
}

// mayOpen reports whether the user may subscribe to the channel of the
// record that r names by its primary key: when they may open its View page,
// or else its edit page, within their query scope.
func (p *Panel[U]) mayOpen(r *web.Request) (bool, error) {
	if !isCurrentTenant(r) {
		return false, nil
	}
	resource, err := p.channelResource(r, r.PathValue("resource"))
	if err != nil {
		return false, err
	}
	finds, ok := resource.(interface {
		findByKey(ctx context.Context, key string) (any, error)
	})
	if !ok {
		return false, nil
	}
	record, err := finds.findByKey(r, r.PathValue("key"))
	if err != nil {
		return false, err
	}
	if allowed, err := isAllowed(resource.Authorize(r, schema.RecordAbilityView, record)); allowed || err != nil {
		return allowed, err
	}

	return isAllowed(resource.Authorize(r, schema.RecordAbilityUpdate, record))
}

// findByKey reads the record whose primary key is key within the
// resource's scope, a 404 outside it.
func (r *Resource[M, U]) findByKey(ctx context.Context, key string) (any, error) {
	record, err := r.scoped(ctx).FromRouteBy(routeValue{ctx, key}, "record", r.keyColumn)
	if err != nil {
		return nil, err
	}

	return &record, nil
}

// followedChannels returns the channels of the host's events that the
// panel's lists follow, each once.
func (p *Panel[U]) followedChannels() []string {
	var channels []string
	for _, resource := range p.resources {
		for _, followed := range liveEventsOf(resource) {
			if !slices.Contains(channels, followed.Channel) {
				channels = append(channels, followed.Channel)
			}
		}
	}

	return channels
}

// mayFollow reports whether the user may subscribe to channel, a channel of
// the host's that lists follow: when the policy of a resource whose list
// follows it lets them list its records.
func (p *Panel[U]) mayFollow(r *web.Request, channel string) (bool, error) {
	if !isCurrentTenant(r) {
		return false, nil
	}
	for _, resource := range p.resources {
		if !slices.ContainsFunc(liveEventsOf(resource), func(followed bind.LiveEvent) bool { return followed.Channel == channel }) {
			continue
		}
		if allowed, err := isAllowed(resource.AuthorizeViewAny(r)); allowed || err != nil {
			return allowed, err
		}
	}

	return false, nil
}
