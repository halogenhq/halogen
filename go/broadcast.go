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
	"sync"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/config"
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/schema"
)

// A list gathers the changes that arrive for this long, so that a bulk action's burst refreshes it once.
const recordsThrottle = 2 * time.Second

const channelTenant = "{tenant}"

// The browsers reload their navigation's badges on it, each under its user's checks.
const navigationEvent = "halogen.navigation-badges"

const (
	eventRecords = 100
	// Reverb refuses a request over 10,000 bytes, which holds each record's channel and its key.
	eventBytes = 9_000
)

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
// and one for each hundred records of a run on many, to every browser but
// the tab that wrote them, through the application's default broadcast
// connection, Reverb's in production. Each page reloads what it shows under
// its user's own query scope and policy, so the broadcast carries IDs alone.
// A write of a resource that has a navigation badge also tells the panel's
// navigation channel, halogen-navigation.{panel}, with nothing in it: every
// badge of a page follows that one channel, and the page reloads them all
// under its user's own checks. The panel authorizes its private and presence channels at
// POST {path}/broadcasting/auth, and under a tenant at
// POST {path}/{tenant}/broadcasting/auth, behind its own middleware, and
// adds the Reverb server's origin to its Content Security Policy's
// connect-src. Without a Reverb connection, as with BROADCAST_CONNECTION=log,
// the pages poll as their tables, widgets and bell set, and their queued
// runs while one goes on.
func (p *Panel[U]) Broadcasting() *Panel[U] {
	p.engine.broadcasting.enabled = true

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

func (b *panelBroadcasting) connectionAt(base string) schema.Broadcasting {
	connection := *b.connection
	connection.AuthEndpoint = base + "/broadcasting/auth"

	return connection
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

// RecordsChanged is the broadcast of a panel's writes of records of one of
// its resources: it created, updated or deleted them, or ran an action on
// them. It carries IDs alone, the records' and their writer's, never their
// values, since everyone on the channel receives it, and each browser that
// shows one reloads it under its user's policy.
//
// A single write broadcasts its record at once. A bulk action's run, a chunk
// of an import and a reorder broadcast their records together, up to a
// hundred in each event, each record once.
//
// It broadcasts on the resource's channel, halogen.{panel}.{resource}, and
// on that of each record, halogen.{panel}.{resource}.{key}, unless the
// record has no channel of its own, each under the writes' tenant in a panel
// with tenants.
type RecordsChanged struct {
	// Panel is the panel's path, such as /admin, after its domain when it
	// has one, as write.example.com/admin.
	Panel string `json:"panel"`
	// Tenant is the segment of the tenant that the writes were under, its
	// slug in the panel's URLs, such as forge, in a panel with tenants.
	Tenant *string `json:"tenant"`
	// Resource is the resource's slug, such as posts.
	Resource string `json:"resource"`
	// Keys are the records' primary keys.
	Keys []schema.RecordKey `json:"keys"`
	// Actor is the key of the user who wrote them, by whom a form that has
	// a record open names them among those on its presence channel.
	Actor schema.RecordKey `json:"actor"`
	// Deleted is whether the writes deleted the records, which a form that
	// edits one can no longer save.
	Deleted bool `json:"deleted"`
}

// BroadcastOn returns the resource's channel, and that of each record that
// has one.
func (e RecordsChanged) BroadcastOn() []broadcast.Channel {
	channels := []broadcast.Channel{broadcast.Private(resourceChannel(e.Panel, optional.Value(e.Tenant), e.Resource))}
	for _, key := range e.Keys {
		if record, ok := e.recordChannel(key); ok {
			channels = append(channels, broadcast.Private(record))
		}
	}

	return channels
}

func (e RecordsChanged) recordChannel(key schema.RecordKey) (string, bool) {
	return recordChannel(e.Panel, optional.Value(e.Tenant), e.Resource, key.String())
}

// The record's part of Reverb's request, which holds the payload as text and so quotes its key twice.
func (e RecordsChanged) sizeOf(key schema.RecordKey) int {
	size := len(key.String()) + len(`\"\",`)
	if channel, ok := e.recordChannel(key); ok {
		size += len(channel) + len(`"private-",`)
	}

	return size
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
func (p *panel) recordListeners() []laravel.Listener {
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

func (p *panel) announce(ctx context.Context, resource string, key any, actor string, deleted bool) error {
	if ctx.Value(panelKey{}) != p {
		return nil
	}
	changed := RecordsChanged{Panel: p.channelPath(), Resource: resource, Keys: []schema.RecordKey{wireKey(key)}, Actor: wireKey(actor), Deleted: deleted}
	if tenant, ok := tenantOf(ctx); ok {
		changed.Tenant = &tenant.Segment
	}
	badges := p.countsInNavigation(resource)
	if run, ok := ctx.Value(gatheringKey{}).(*gathering); ok && run.add(changed, badges) {
		return nil
	}
	sendChanged(ctx, changed)
	if badges {
		sendNavigation(ctx, changed)
	}

	return nil
}

// Whether the resource's records count in a badge of the navigation, as liveBadges follows them.
func (p *panel) countsInNavigation(slug string) bool {
	for _, resource := range p.resources {
		if resource.Labels().Slug == slug {
			return resource.hasNavigationBadge() && !resource.navigationPlace().Without && !resource.isNested()
		}
	}

	return false
}

// A broadcast that fails is reported, and the writes, which committed, stand.
func sendChanged(ctx context.Context, changed RecordsChanged) {
	if err := broadcast.From(ctx).Event(broadcast.ToOthers(ctx), changed); err != nil {
		laravel.Report(ctx, err)
	}
}

// It names nothing, so that a user who can't see the resource learns no more than that a badge may have changed.
func sendNavigation(ctx context.Context, changed RecordsChanged) {
	channel := broadcast.Private(navigationChannel(changed.Panel, optional.Value(changed.Tenant)))
	if err := broadcast.Send(broadcast.ToOthers(ctx), channel, navigationEvent, map[string]any{}); err != nil {
		laravel.Report(ctx, err)
	}
}

// navigationChannel is halogen-navigation.admin, or halogen-navigation.admin.forge under a tenant.
func navigationChannel(path, tenant string) string {
	return "halogen-navigation." + panelSegment(path, tenant)
}

type navigationBroadcast struct{}

// BroadcastOn returns no channel: the live prop names the panel's navigation channel.
func (navigationBroadcast) BroadcastOn() []broadcast.Channel {
	return nil
}

// BroadcastAs returns the name that the event arrives under.
func (navigationBroadcast) BroadcastAs() string {
	return navigationEvent
}

type gatheringKey struct{}

type gathering struct {
	mu      sync.Mutex
	changes []RecordsChanged
	// Whether a write was of a resource that has a navigation badge.
	badges bool
	ended  bool
}

// The writes under the returned context are broadcast together by the returned function, which the run's caller defers.
func gather(ctx context.Context) (context.Context, func()) {
	if _, ok := ctx.Value(gatheringKey{}).(*gathering); ok {
		return ctx, func() {}
	}
	run := &gathering{}

	return context.WithValue(ctx, gatheringKey{}, run), func() {
		// What a run wrote before its browser left is told too.
		ctx := context.WithoutCancel(ctx)
		changes, badges := run.end()
		for _, event := range eventsOf(changes) {
			sendChanged(ctx, event)
		}
		if badges && len(changes) > 0 {
			sendNavigation(ctx, changes[0])
		}
	}
}

// False once the run has ended. A run is one user's, under one panel and tenant.
func (g *gathering) add(changed RecordsChanged, badges bool) bool {
	g.mu.Lock()
	defer g.mu.Unlock()
	if g.ended {
		return false
	}
	g.badges = g.badges || badges
	for i := range g.changes {
		if g.changes[i].Resource == changed.Resource && g.changes[i].Deleted == changed.Deleted {
			g.changes[i].Keys = append(g.changes[i].Keys, changed.Keys...)
			return true
		}
	}
	g.changes = append(g.changes, changed)

	return true
}

func (g *gathering) end() ([]RecordsChanged, bool) {
	g.mu.Lock()
	defer g.mu.Unlock()
	g.ended = true

	return g.changes, g.badges
}

// Each record is in one event: in a delete's, rather than that of the action that deleted it.
func eventsOf(changes []RecordsChanged) []RecordsChanged {
	type record struct {
		resource string
		key      schema.RecordKey
	}
	told := map[record]bool{}
	var events []RecordsChanged
	for _, deleted := range []bool{true, false} {
		for _, changed := range changes {
			if changed.Deleted != deleted {
				continue
			}
			event, size := changed, 0
			event.Keys = nil
			for _, key := range changed.Keys {
				if told[record{changed.Resource, key}] {
					continue
				}
				told[record{changed.Resource, key}] = true
				if len(event.Keys) == eventRecords || size+changed.sizeOf(key) > eventBytes {
					events = append(events, event)
					event.Keys, size = nil, 0
				}
				event.Keys, size = append(event.Keys, key), size+changed.sizeOf(key)
			}
			if len(event.Keys) > 0 {
				events = append(events, event)
			}
		}
	}

	return events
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

func (r *resource) liveEvents() []bind.LiveEvent {
	return r.resolved.list.LiveEvents
}

// What the resource's list and its lenses follow, which the same users open.
func (r *resource) followedEvents() []bind.LiveEvent {
	events := r.liveEvents()
	for _, list := range r.resolved.lensLists {
		events = slices.Concat(events, list.liveEvents())
	}

	return events
}

func (p *panel) resourceListeners(ctx context.Context, resource *resource) []liveListener {
	return p.listenersAt(ctx, resource, resource.Labels().Slug)
}

func (p *panel) listenersAt(ctx context.Context, resource *resource, slug string) []liveListener {
	if !p.broadcasting.isConnected() {
		return nil
	}
	tenant, _ := tenantOf(ctx)
	listeners := []liveListener{{broadcast.Private(resourceChannel(p.channelPath(), tenant.Segment, slug)), RecordsChanged{}}}

	return append(listeners, hostListeners(ctx, resource)...)
}

// The host's events that the resource's list follows, on the host's channels.
func hostListeners(ctx context.Context, resource *resource) []liveListener {
	tenant, _ := tenantOf(ctx)
	var listeners []liveListener
	for _, followed := range resource.liveEvents() {
		channel := strings.ReplaceAll(followed.Channel, channelTenant, tenant.Segment)
		listeners = append(listeners, liveListener{broadcast.Private(channel), followed.Event})
	}

	return listeners
}

func (p *panel) liveList(ctx context.Context, resource *resource, page *pages.ResourcesIndex, infinite bool) {
	listeners := p.resourceListeners(ctx, resource)
	if len(listeners) == 0 {
		return
	}
	props := []*inertia.Prop{page.PageSummaries, page.AllSummaries, page.SearchCapped, page.TabCounts, page.ActionBadges}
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
func (p *panel) liveRecord(ctx context.Context, resource *resource, record any, attributes schema.ResourceRecord) (*inertia.Prop, string, error) {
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

// Every badge follows the panel's navigation channel, which one authorization opens however many there are, and the
// host's channels of the resources' lists.
func (p *panel) liveBadges(ctx context.Context, prop *inertia.Prop) (*inertia.Prop, error) {
	if !p.broadcasting.isConnected() {
		return prop, nil
	}
	tenant, _ := tenantOf(ctx)
	var listeners []liveListener
	for _, resource := range p.resources {
		if !resource.hasNavigationBadge() || resource.navigationPlace().Without || resource.isNested() {
			continue
		}
		allowed, err := isAllowed(resource.authorizeViewAny(ctx))
		if err != nil {
			return nil, err
		}
		if !allowed {
			continue
		}
		if len(listeners) == 0 {
			listeners = append(listeners, liveListener{broadcast.Private(navigationChannel(p.channelPath(), tenant.Segment)), navigationBroadcast{}})
		}
		listeners = append(listeners, hostListeners(ctx, resource)...)
	}
	if len(listeners) == 0 {
		return prop, nil
	}

	return live(prop, listeners), nil
}

func (p *panel) widgetListeners(ctx context.Context, widget bind.Widget) ([]liveListener, error) {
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

func (p *panel) liveChannelProblems(resource *resource, owner string) []error {
	var problems []error
	if !p.withoutUI && !p.broadcasting.enabled {
		list := resource.resolved.list
		for _, follows := range []struct {
			isSet  bool
			setter string
		}{{list.Schema.Live != nil, "AutoRefresh"}, {len(list.LiveEvents) > 0, "LiveOnChannel"}} {
			if follows.isSet {
				problems = append(problems, fmt.Errorf("halogen: %s's list has %s, which follows the panel's broadcasts: add Broadcasting to the panel", owner, follows.setter))
			}
		}
	}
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

func (p *panel) broadcastingRoutes(route *routing.Router) {
	if p.broadcasting.enabled {
		reading(route).Post("/broadcasting/auth", p.channels().Authorize)
	}
}

// With tenants, the endpoint under the tenant authorizes every channel but the user's, which holds no tenant.
func (p *panel) channels() *routing.Channels {
	channels := &routing.Channels{}
	tenant := ""
	if p.tenancy != nil {
		tenant = channelTenant
	}
	prefix := "halogen." + panelSegment(p.channelPath(), tenant)
	p.users.Private(channels, prefix+".{resource}", func(r *web.Request, _ auth.Authenticatable) (bool, error) {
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
	p.users.Private(channels, prefix+".{resource}.{key}", func(r *web.Request, _ auth.Authenticatable) (bool, error) {
		return p.mayOpen(r)
	})
	p.users.Presence(channels, prefix+".{resource}.{key}", func(r *web.Request, user auth.Authenticatable) (*broadcast.Member, error) {
		if allowed, err := p.mayOpen(r); !allowed || err != nil {
			return nil, err
		}
		shown, err := p.panelUser(r, user)
		if err != nil {
			return nil, err
		}
		member := schema.PresenceMember{ID: shown.ID, Name: shown.Name, AvatarURL: shown.AvatarURL}
		return &broadcast.Member{ID: user.AuthIdentifier(), Info: member}, nil
	})
	for _, name := range []string{"halogen-user.{user}", "halogen-user.{type}.{user}"} {
		p.users.Private(channels, name, func(r *web.Request, user auth.Authenticatable) (bool, error) {
			return user.AuthIdentifier() == r.PathValue("user") && r.PathValue("type") == registry.From(r).UserType(p.users.Type()), nil
		})
	}
	// The endpoint admits the panel's users alone, under a tenant its members alone.
	p.users.Private(channels, navigationChannel(p.channelPath(), tenant), func(r *web.Request, _ auth.Authenticatable) (bool, error) {
		return isCurrentTenant(r), nil
	})
	p.users.Private(channels, collaborationChannel(p.channelPath(), tenant, "{resource}", "{key}", "{field}"), func(r *web.Request, _ auth.Authenticatable) (bool, error) {
		return p.mayJoinChannel(r)
	})
	for _, channel := range p.followedChannels() {
		p.users.Private(channels, channel, func(r *web.Request, _ auth.Authenticatable) (bool, error) {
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
func (p *panel) channelResource(r *web.Request, segment string) (*resource, error) {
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

func (p *panel) mayOpen(r *web.Request) (bool, error) {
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

func (r *resource) findByKey(ctx context.Context, key string) (any, error) {
	if store := r.stored(); store != nil {
		return store.findRecord(ctx, r, key)
	}

	return r.scoped(ctx).FromRouteBy(ctx, key, r.resolved.keyColumn)
}

func (p *panel) followedChannels() []string {
	var channels []string
	for _, resource := range p.resources {
		for _, followed := range resource.followedEvents() {
			if !slices.Contains(channels, followed.Channel) {
				channels = append(channels, followed.Channel)
			}
		}
	}

	return channels
}

func (p *panel) mayFollow(r *web.Request, channel string) (bool, error) {
	if !isCurrentTenant(r) {
		return false, nil
	}
	for _, resource := range p.resources {
		if !slices.ContainsFunc(resource.followedEvents(), func(followed bind.LiveEvent) bool { return followed.Channel == channel }) {
			continue
		}
		if allowed, err := isAllowed(resource.authorizeViewAny(r)); allowed || err != nil {
			return allowed, err
		}
	}

	return false, nil
}
