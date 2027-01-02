package halogen

import (
	"context"
	"fmt"
	"net/http"
	"reflect"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/inertia"
	"go.laravel.com/pagination"
	"go.laravel.com/routing"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// As Filament's drawer loads.
const notificationsPerPage = 20

const notificationsCursor = "notifications"

const defaultPollingInterval = 30 * time.Second

// DatabaseNotificationStore keeps the users' notifications that the bell
// shows, which package databasenotifications implements over a table of the
// application's database. A user is their key as text. A store that is a
// laravel.Package, as that one is, registers with the panel that takes it.
//
// An application may implement one of its own. Halogen adds no method to it:
// what a later release asks of a store is an interface of its own, which a
// store may implement too.
type DatabaseNotificationStore interface {
	// Store stores message as one of user's notifications.
	Store(ctx context.Context, user string, message databasenotifications.Message) error
	// HasTable reports whether the database has the store's table.
	HasTable(ctx context.Context) (bool, error)
	// UnreadCount returns how many of user's notifications are unread.
	UnreadCount(ctx context.Context, user string) (int, error)
	// Page returns a page of user's notifications, newest first.
	Page(ctx context.Context, user string, page pagination.Page) (*pagination.CursorPaginator[schema.DatabaseNotification], error)
	// MarkRead marks user's notification id read, and reports whether it is
	// theirs.
	MarkRead(ctx context.Context, user, id string) (bool, error)
	// MarkUnread marks user's notification id unread, and reports whether it
	// is theirs.
	MarkUnread(ctx context.Context, user, id string) (bool, error)
	// Delete deletes user's notification id, and reports whether it was
	// theirs.
	Delete(ctx context.Context, user, id string) (bool, error)
	// MarkAllRead marks all of user's notifications read.
	MarkAllRead(ctx context.Context, user string) error
	// Clear deletes all of user's notifications.
	Clear(ctx context.Context, user string) error
}

type panelNotifications struct {
	store DatabaseNotificationStore
	// others are the users whose notifications the store keeps, where they aren't the panel's.
	others          reflect.Type
	pollingInterval time.Duration
	withoutPolling  bool
	position        schema.DatabaseNotificationsPosition
	toasts          schema.NotificationsPosition
}

// DatabaseNotifications shows the users' notifications that store keeps,
// such as databasenotifications.New("notifications"), which every panel that
// shows them takes the same: a bell with the count of the user's unread
// notifications, which opens a drawer of them, newest first, where the user
// marks each read or unread, removes it, or marks them all read and clears
// them. halogen.NewNotification("Export ready").SendToDatabase(ctx, user)
// then stores one. The bell reloads the count every 30 seconds unless
// DatabaseNotificationsPollingInterval sets another interval.
func (p *Panel[U]) DatabaseNotifications(store DatabaseNotificationStore) *Panel[U] {
	p.engine.checks.sets("DatabaseNotifications")
	p.engine.notifications.store = storeOrNone(store)

	return p
}

// DatabaseNotificationsPollingInterval sets how often the bell reloads the
// unread count of the users' notifications, 30 seconds unless set. The panel
// fails to register when interval is shorter than a millisecond.
func (p *Panel[U]) DatabaseNotificationsPollingInterval(interval time.Duration) *Panel[U] {
	p.engine.checks.sets("DatabaseNotificationsPollingInterval")
	p.engine.notifications.pollingInterval, p.engine.notifications.withoutPolling = interval, false

	return p
}

// WithoutDatabaseNotificationsPolling reloads the unread count of the users'
// notifications only with each page, never on a timer.
func (p *Panel[U]) WithoutDatabaseNotificationsPolling() *Panel[U] {
	p.engine.checks.setsBeside("WithoutDatabaseNotificationsPolling")
	p.engine.notifications.withoutPolling = true

	return p
}

// DatabaseNotificationsPosition sets where the bell of the users'
// notifications sits: in the header above the page, its place unless set,
// or in the sidebar, above the user menu.
func (p *Panel[U]) DatabaseNotificationsPosition(position schema.DatabaseNotificationsPosition) *Panel[U] {
	p.engine.checks.sets("DatabaseNotificationsPosition")
	p.engine.notifications.position = position

	return p
}

// NotificationsPosition sets where the toasts show: the top or bottom edge
// of the page, at its start, center or end, which follow the writing
// direction. They show at the bottom end unless set.
func (p *Panel[U]) NotificationsPosition(position schema.NotificationsPosition) *Panel[U] {
	p.engine.checks.sets("NotificationsPosition")
	p.engine.notifications.toasts = position

	return p
}

func (n *panelNotifications) problems(id string) []error {
	if !n.withoutPolling && n.pollingInterval != 0 && n.pollingInterval < time.Millisecond {
		return []error{fmt.Errorf("halogen: the %s panel's database notifications can't poll more often than every millisecond: give DatabaseNotificationsPollingInterval a longer interval", id)}
	}

	return nil
}

// isOn reports whether the panel shows and stores its users' notifications.
func (n *panelNotifications) isOn() bool {
	return n.store != nil && n.others == nil
}

func (n *panelNotifications) shell(panel *schema.Panel) {
	panel.NotificationsPosition = n.toasts
	if n.isOn() {
		bell := &schema.DatabaseNotifications{Position: bellPosition(panel, n.position)}
		if !n.withoutPolling {
			bell.PollingInterval = new(cmpInterval(n.pollingInterval).Milliseconds())
		}
		panel.DatabaseNotifications = bell
	}
}

func cmpInterval(interval time.Duration) time.Duration {
	if interval == 0 {
		return defaultPollingInterval
	}

	return interval
}

// The topbar holds the bell when no sidebar holds the navigation on a wide screen. It is the default, which stays out.
func bellPosition(panel *schema.Panel, position schema.DatabaseNotificationsPosition) schema.DatabaseNotificationsPosition {
	topbar := position != schema.DatabaseNotificationsPositionSidebar
	if !optional.Value(panel.WithoutTopbar) && (topbar || optional.Value(panel.TopNavigation) || optional.Value(panel.WithoutNavigation)) {
		return ""
	}

	return schema.DatabaseNotificationsPositionSidebar
}

// A count that fails is reported and null, since every page carries it and would fail with it.
func (n *panelNotifications) share(r *web.Request, props inertia.Props, kind reflect.Type, user string, connected bool) {
	if !n.isOn() {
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
	if connected {
		// A run that ends tells of itself alone, and its notification is among the unread ones.
		count.LiveOn(userChannel(r, kind, user), notificationBroadcast{}, queuedRunBroadcast{})
	}
	props["unreadDatabaseNotificationsCount"] = count
	page := r.PageNamed(notificationsCursor, notificationsPerPage)
	props["databaseNotifications"] = inertia.Optional(func(ctx context.Context) (*inertia.Prop, error) {
		notifications, err := store.Page(ctx, user, page)
		if err != nil {
			return nil, err
		}
		return inertia.Scroll(notificationPage{
			DatabaseNotificationPage: schema.DatabaseNotificationPage{Data: notifications.Items(), IconNodes: icons.Of(notifications.Items())},
			metadata:                 notifications.ScrollMetadata(),
		}), nil
	})
}

// The scroll prop's metadata carries the cursors.
type notificationPage struct {
	schema.DatabaseNotificationPage
	metadata pagination.ScrollMetadata
}

// ScrollMetadata returns the page's cursors.
func (p notificationPage) ScrollMetadata() pagination.ScrollMetadata {
	return p.metadata
}

type notificationBroadcast struct{}

// BroadcastOn returns no channel: the live prop names the user's.
func (notificationBroadcast) BroadcastOn() []broadcast.Channel {
	return nil
}

// BroadcastAs returns the name that a notification arrives under.
func (notificationBroadcast) BroadcastAs() string {
	return notificationEvent
}

func (p *panel) notificationRoutes(route *routing.Router) {
	if p.notifications.isOn() {
		route.Patch("/database-notifications", p.markAllNotificationsRead)
		route.Delete("/database-notifications", p.clearNotifications)
		route.Patch("/database-notifications/{id}", p.markNotification)
		route.Delete("/database-notifications/{id}", p.removeNotification)
	}
}

type notificationUpdate struct {
	Read *bool `json:"read"`
}

func (p *panel) markNotification(r *web.Request) *web.Response {
	var input notificationUpdate
	if err := r.ValidateInto(&input, validate.Worded(rule.Field(&input.Read, rule.Required))...); err != nil {
		return web.Fail(err)
	}
	mark := p.notifications.store.MarkUnread
	if *input.Read {
		mark = p.notifications.store.MarkRead
	}

	return p.notificationDone(mark(r, auth.ID(r), r.PathValue("id")))
}

func (p *panel) removeNotification(r *web.Request) *web.Response {
	return p.notificationDone(p.notifications.store.Delete(r, auth.ID(r), r.PathValue("id")))
}

func (p *panel) markAllNotificationsRead(r *web.Request) *web.Response {
	return p.notificationDone(true, p.notifications.store.MarkAllRead(r, auth.ID(r)))
}

func (p *panel) clearNotifications(r *web.Request) *web.Response {
	return p.notificationDone(true, p.notifications.store.Clear(r, auth.ID(r)))
}

func (p *panel) notificationDone(found bool, err error) *web.Response {
	switch {
	case err != nil:
		return web.Fail(err)
	case !found:
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}

	return web.Back()
}
