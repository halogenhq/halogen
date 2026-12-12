package halogen

import (
	"context"
	"fmt"
	"net"
	"net/http"
	"net/url"
	"strconv"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/config"
	"go.laravel.com/inertia"
	"go.laravel.com/pagination"
	"go.laravel.com/routing"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/schema"
)

// notificationsPerPage is how many notifications the drawer loads at a
// time, as Filament's drawer does.
const notificationsPerPage = 20

// notificationsCursor is the query parameter of the drawer's cursor, apart
// from the page's own.
const notificationsCursor = "notifications"

// defaultPollingInterval is how often the bell reloads the unread count
// unless the panel sets another interval.
const defaultPollingInterval = 30 * time.Second

// panelNotifications is how the panel shows its users' notifications: the
// toasts' place, the bell and its store, and the broadcasts that show a
// notification as it is sent.
type panelNotifications struct {
	store           *databasenotifications.Notifications
	pollingInterval time.Duration
	withoutPolling  bool
	position        schema.DatabaseNotificationsPosition
	toasts          schema.NotificationsPosition
	broadcasting    bool
	// connection is the broadcast server that the browser connects to, which
	// Register reads from the application's configuration.
	connection *schema.Broadcasting
}

// DatabaseNotifications shows the users' notifications that notifications
// keeps, the value of databasenotifications.New that the application also
// lists among its packages: a bell with the count of the user's unread
// notifications, which opens a drawer of them, newest first, where the user
// marks each read or unread, removes it, or marks them all read and clears
// them. halogen.NewNotification("Export ready").SendToDatabase(ctx, user)
// then stores one. The bell reloads the count every 30 seconds unless
// DatabaseNotificationsPollingInterval sets another interval.
func (p *Panel[U]) DatabaseNotifications(notifications *databasenotifications.Notifications) *Panel[U] {
	p.notifications.store = notifications

	return p
}

// DatabaseNotificationsPollingInterval sets how often the bell reloads the
// unread count of the users' notifications, 30 seconds unless set. The panel
// fails to register when interval is shorter than a millisecond.
func (p *Panel[U]) DatabaseNotificationsPollingInterval(interval time.Duration) *Panel[U] {
	p.notifications.pollingInterval, p.notifications.withoutPolling = interval, false

	return p
}

// WithoutDatabaseNotificationsPolling reloads the unread count of the users'
// notifications only with each page, never on a timer.
func (p *Panel[U]) WithoutDatabaseNotificationsPolling() *Panel[U] {
	p.notifications.withoutPolling = true

	return p
}

// DatabaseNotificationsPosition sets where the bell of the users'
// notifications sits: in the header above the page, its place unless set,
// or in the sidebar, above the user menu.
func (p *Panel[U]) DatabaseNotificationsPosition(position schema.DatabaseNotificationsPosition) *Panel[U] {
	p.notifications.position = position

	return p
}

// NotificationsPosition sets where the toasts show: the top or bottom edge
// of the page, at its start, center or end, which follow the writing
// direction. They show at the bottom end unless set.
func (p *Panel[U]) NotificationsPosition(position schema.NotificationsPosition) *Panel[U] {
	p.notifications.toasts = position

	return p
}

// Broadcasting shows each notification that Notification.Broadcast sends a
// user as a toast in each page of the panel that they have open, and
// refreshes the unread count of their notifications there, through the
// application's broadcast connection when it is Reverb's. The panel
// authorizes the user's private channel, halogen-user.{key}, at
// POST {path}/broadcasting/auth, and adds the Reverb server's origin to its
// Content Security Policy's connect-src. Without a Reverb connection, as
// with BROADCAST_CONNECTION=log, the bell polls instead.
func (p *Panel[U]) Broadcasting() *Panel[U] {
	p.notifications.broadcasting = true

	return p
}

// problems returns what keeps the notifications from showing as set.
func (n *panelNotifications) problems(id string) []error {
	if !n.withoutPolling && n.pollingInterval != 0 && n.pollingInterval < time.Millisecond {
		return []error{fmt.Errorf("halogen: the %s panel's database notifications can't poll more often than every millisecond: give DatabaseNotificationsPollingInterval a longer interval", id)}
	}

	return nil
}

// register reads the broadcast connection that the browser connects to,
// from cfg, which is final once the panel registers.
func (n *panelNotifications) register(cfg *config.Config) {
	if n.broadcasting {
		n.connection = reverbConnection(cfg)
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
// broadcasts.
func (n *panelNotifications) isConnected() bool {
	return n.connection != nil
}

// shell gives panel, as a member under base sees it, the bell, the toasts'
// place and the broadcast connection.
func (n *panelNotifications) shell(panel *schema.Panel, member bool, base string) {
	panel.NotificationsPosition = n.toasts
	if n.store != nil {
		bell := &schema.DatabaseNotifications{Position: bellPosition(panel, n.position)}
		if !n.withoutPolling {
			bell.PollingInterval = new(cmpInterval(n.pollingInterval).Milliseconds())
		}
		panel.DatabaseNotifications = bell
	}
	if member && n.connection != nil {
		connection := *n.connection
		connection.AuthEndpoint = base + "/broadcasting/auth"
		panel.Broadcasting = &connection
	}
}

// cmpInterval returns interval, or the default when it is unset.
func cmpInterval(interval time.Duration) time.Duration {
	if interval == 0 {
		return defaultPollingInterval
	}

	return interval
}

// bellPosition returns where the bell shows, which the panel puts at
// position: in the topbar when no sidebar holds the navigation on a wide
// screen, never without a topbar.
func bellPosition(panel *schema.Panel, position schema.DatabaseNotificationsPosition) schema.DatabaseNotificationsPosition {
	topbar := position != schema.DatabaseNotificationsPositionSidebar
	if !deref(panel.WithoutTopbar) && (topbar || deref(panel.TopNavigation) || deref(panel.WithoutNavigation)) {
		return schema.DatabaseNotificationsPositionTopbar
	}

	return schema.DatabaseNotificationsPositionSidebar
}

// share adds a member's unread count, which every full visit carries and a
// partial reload only when it asks, or a notification broadcast to them, and
// their notifications, which only the drawer asks for, a page at a time. A
// store that fails to count, as when its table is gone, is reported, and
// its count is null, which hides the bell: every page carries the count, so
// its failure would otherwise fail them all.
func (n *panelNotifications) share(r *web.Request, props inertia.Props, user string) {
	if n.store == nil {
		return
	}
	store := n.store
	count := inertia.Lazy(func(ctx context.Context) (*int, error) {
		unread, err := store.UnreadCount(ctx, user)
		if err != nil {
			laravel.Report(ctx, err)
			return nil, nil
		}
		return &unread, nil
	})
	if n.isConnected() {
		count.LiveOn(userChannel(user), notificationBroadcast{})
	}
	props["unreadDatabaseNotificationsCount"] = count
	page := r.PageNamed(notificationsCursor, notificationsPerPage)
	props["databaseNotifications"] = inertia.Optional(func(ctx context.Context) (*inertia.Prop, error) {
		notifications, err := store.Page(ctx, user, page)
		if err != nil {
			return nil, err
		}
		return inertia.Scroll(notificationPage{
			DatabaseNotificationPage: schema.DatabaseNotificationPage{Data: notifications.Items()},
			metadata:                 notifications.ScrollMetadata(),
		}), nil
	})
}

// notificationPage is a page of the drawer's notifications, whose cursors
// travel apart from it as the scroll prop's metadata.
type notificationPage struct {
	schema.DatabaseNotificationPage
	metadata pagination.ScrollMetadata
}

// ScrollMetadata returns the page's cursors.
func (p notificationPage) ScrollMetadata() pagination.ScrollMetadata {
	return p.metadata
}

// notificationBroadcast is the event that a notification broadcast to a user
// arrives as, which reloads their unread count.
type notificationBroadcast struct{}

// BroadcastOn returns no channel: the live prop names the user's.
func (notificationBroadcast) BroadcastOn() []broadcast.Channel {
	return nil
}

// BroadcastAs returns the name that a notification arrives under.
func (notificationBroadcast) BroadcastAs() string {
	return notificationEvent
}

// notificationRoutes registers the drawer's marks and removals of the
// member's notifications, and the authorization of the user's channel,
// under route.
func (p *Panel[U]) notificationRoutes(route *routing.Router) {
	if p.notifications.store != nil {
		route.Patch("/database-notifications", p.markAllNotificationsRead)
		route.Delete("/database-notifications", p.clearNotifications)
		route.Patch("/database-notifications/{id}", p.markNotification)
		route.Delete("/database-notifications/{id}", p.removeNotification)
	}
	p.broadcastingRoutes(route)
}

// broadcastingRoutes registers the authorization of the user's own channel,
// halogen-user.{key}, under route, in a panel that broadcasts.
func (p *Panel[U]) broadcastingRoutes(route *routing.Router) {
	if !p.notifications.broadcasting {
		return
	}
	channels := &routing.Channels{}
	channels.Private[U]("halogen-user.{user}", func(r *web.Request, user *U) (bool, error) {
		return (*user).AuthIdentifier() == r.PathValue("user"), nil
	})
	route.Post("/broadcasting/auth", channels.Authorize)
}

// notificationUpdate is the drawer's mark of one notification.
type notificationUpdate struct {
	Read *bool `json:"read"`
}

// markNotification marks one of the user's notifications read or unread:
// PATCH {panel}/database-notifications/{id} with { read }.
func (p *Panel[U]) markNotification(r *web.Request) *web.Response {
	var input notificationUpdate
	if err := r.ValidateInto(&input, rule.Field(&input.Read, rule.Required)); err != nil {
		return web.Fail(err)
	}
	mark := p.notifications.store.MarkUnread
	if *input.Read {
		mark = p.notifications.store.MarkRead
	}

	return p.notificationDone(mark(r, auth.ID(r), r.PathValue("id")))
}

// removeNotification removes one of the user's notifications:
// DELETE {panel}/database-notifications/{id}.
func (p *Panel[U]) removeNotification(r *web.Request) *web.Response {
	return p.notificationDone(p.notifications.store.Delete(r, auth.ID(r), r.PathValue("id")))
}

// markAllNotificationsRead marks all the user's notifications read:
// PATCH {panel}/database-notifications.
func (p *Panel[U]) markAllNotificationsRead(r *web.Request) *web.Response {
	return p.notificationDone(true, p.notifications.store.MarkAllRead(r, auth.ID(r)))
}

// clearNotifications removes all the user's notifications:
// DELETE {panel}/database-notifications.
func (p *Panel[U]) clearNotifications(r *web.Request) *web.Response {
	return p.notificationDone(true, p.notifications.store.Clear(r, auth.ID(r)))
}

// notificationDone goes back once a write of the user's notifications is
// done, and answers 404 for a notification that isn't theirs.
func (p *Panel[U]) notificationDone(found bool, err error) *web.Response {
	switch {
	case err != nil:
		return web.Fail(err)
	case !found:
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}

	return web.Back()
}
