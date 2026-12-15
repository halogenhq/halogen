package halogen

import (
	"context"
	"fmt"
	"net/http"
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
	"halogenhq.dev/halogen/internal/optional"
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

// DatabaseNotificationStore keeps the users' notifications that the bell
// shows, which package databasenotifications implements over a table of the
// application's database. A user is their key as text.
type DatabaseNotificationStore interface {
	// IsRegistered reports whether the application lists the store among
	// its packages, which delivers the notifications that it stores.
	IsRegistered() bool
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

// panelNotifications is how the panel shows its users' notifications: the
// toasts' place and the bell and its store.
type panelNotifications struct {
	store           DatabaseNotificationStore
	pollingInterval time.Duration
	withoutPolling  bool
	position        schema.DatabaseNotificationsPosition
	toasts          schema.NotificationsPosition
}

// DatabaseNotifications shows the users' notifications that store keeps,
// such as the value of databasenotifications.New that the application also
// lists among its packages: a bell with the count of the user's unread
// notifications, which opens a drawer of them, newest first, where the user
// marks each read or unread, removes it, or marks them all read and clears
// them. halogen.NewNotification("Export ready").SendToDatabase(ctx, user)
// then stores one. The bell reloads the count every 30 seconds unless
// DatabaseNotificationsPollingInterval sets another interval.
func (p *Panel[U]) DatabaseNotifications(store DatabaseNotificationStore) *Panel[U] {
	p.checks.sets("DatabaseNotifications")
	p.notifications.store = storeOrNone(store)

	return p
}

// DatabaseNotificationsPollingInterval sets how often the bell reloads the
// unread count of the users' notifications, 30 seconds unless set. The panel
// fails to register when interval is shorter than a millisecond.
func (p *Panel[U]) DatabaseNotificationsPollingInterval(interval time.Duration) *Panel[U] {
	p.checks.sets("DatabaseNotificationsPollingInterval")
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
	p.checks.sets("DatabaseNotificationsPosition")
	p.notifications.position = position

	return p
}

// NotificationsPosition sets where the toasts show: the top or bottom edge
// of the page, at its start, center or end, which follow the writing
// direction. They show at the bottom end unless set.
func (p *Panel[U]) NotificationsPosition(position schema.NotificationsPosition) *Panel[U] {
	p.checks.sets("NotificationsPosition")
	p.notifications.toasts = position

	return p
}

// problems returns what keeps the notifications from showing as set.
func (n *panelNotifications) problems(id string) []error {
	if !n.withoutPolling && n.pollingInterval != 0 && n.pollingInterval < time.Millisecond {
		return []error{fmt.Errorf("halogen: the %s panel's database notifications can't poll more often than every millisecond: give DatabaseNotificationsPollingInterval a longer interval", id)}
	}

	return nil
}

// shell gives panel the bell and the toasts' place.
func (n *panelNotifications) shell(panel *schema.Panel) {
	panel.NotificationsPosition = n.toasts
	if n.store != nil {
		bell := &schema.DatabaseNotifications{Position: bellPosition(panel, n.position)}
		if !n.withoutPolling {
			bell.PollingInterval = new(cmpInterval(n.pollingInterval).Milliseconds())
		}
		panel.DatabaseNotifications = bell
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
	if !optional.Value(panel.WithoutTopbar) && (topbar || optional.Value(panel.TopNavigation) || optional.Value(panel.WithoutNavigation)) {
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
func (n *panelNotifications) share(r *web.Request, props inertia.Props, user string, connected bool) {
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
	if connected {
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
// member's notifications under route.
func (p *Panel[U]) notificationRoutes(route *routing.Router) {
	if p.notifications.store != nil {
		route.Patch("/database-notifications", p.markAllNotificationsRead)
		route.Delete("/database-notifications", p.clearNotifications)
		route.Patch("/database-notifications/{id}", p.markNotification)
		route.Delete("/database-notifications/{id}", p.removeNotification)
	}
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
