// Package databasenotifications keeps the notifications that a user reads in
// a panel's notifications until they remove them: a channel of Laravel's
// notifications that stores halogen.Notification in a table of the
// application's database, and the reads and writes of the panel's bell.
//
// The application lists the value that New returns among its packages, once,
// before the panels, and each panel that shows the notifications takes the
// same value:
//
//	notifications := databasenotifications.New("notifications")
//
//	laravel.Options{
//		Packages: []laravel.Package{
//			notifications,
//			halogen.NewPanel("admin", policies.ViewPanel).
//				DatabaseNotifications(notifications),
//		},
//	}
//
// The table has the columns id, a ULID, user_id, the user's key, data, the
// notification as JSON, read_at, which is null while the notification is
// unread, and created_at:
//
//	schema.Create(ctx, "notifications", func(table *schema.Blueprint) {
//		table.ULID("id").Primary()
//		table.ForeignID("user_id").Constrained().CascadeOnDelete()
//		table.JSON("data")
//		table.Timestamp("read_at").Nullable()
//		table.Timestamp("created_at")
//		table.Index("user_id", "created_at", "id")
//		table.Index("user_id", "read_at")
//	})
package databasenotifications

import (
	"context"
	"errors"
	"fmt"
	"sync/atomic"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/notification"
	"go.laravel.com/pagination"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/schema"
)

// Channel is the name of the notification channel that stores the
// notifications.
const Channel = "halogen.database"

// Notifications keeps users' notifications in a table of the application's
// database.
type Notifications struct {
	table      string
	registered atomic.Bool
}

// New returns the notifications kept in table, which the application lists
// among its packages and each panel takes with DatabaseNotifications.
func New(table string) *Notifications {
	return &Notifications{table: table}
}

// Register adds the channel that stores a notification for each user it is
// sent to.
func (n *Notifications) Register(app *laravel.Registrar) error {
	if n.table == "" {
		return errors.New("databasenotifications: New takes the table that keeps the notifications, such as \"notifications\"")
	}
	app.NotificationChannels(notification.NewChannel(Channel, route, n.Store))
	n.registered.Store(true)

	return nil
}

// IsRegistered reports whether an application lists n among its packages,
// which a panel that takes n checks when it registers after it.
func (n *Notifications) IsRegistered() bool {
	return n.registered.Load()
}

// Message is a notification on its way to the user's notifications, which
// halogen.Notification gives Laravel's notifications.
type Message schema.Notification

// Validate fails when one of the notification's actions opens a URL that a
// notification may not open, such as javascript:alert(1), so that nothing is
// stored that could run script in the panel.
func (m Message) Validate() error {
	for _, action := range m.Actions {
		if action.URL != nil && !safeurl.IsSafe(*action.URL) {
			return fmt.Errorf("databasenotifications: the %s action of the notification %q opens %s: a notification's action opens a relative URL, or one whose scheme is http, https, mailto or tel", action.Name, m.Title, *action.URL)
		}
		if action.RunURL != nil && !safeurl.IsWeb(*action.RunURL) {
			return fmt.Errorf("databasenotifications: the %s action of the notification %q runs at %s: a notification's action runs at a relative URL, or one whose scheme is http or https", action.Name, m.Title, *action.RunURL)
		}
	}

	return nil
}

// route is where user receives the notifications: their key, which the
// queue keeps as text and the table's user_id column takes.
func route(user auth.Authenticatable) string {
	return user.AuthIdentifier()
}

// Store keeps message in the notifications of the user whose key is user,
// unread, at once: what the channel does as it delivers a notification, and
// a delivery that checked its user's access itself, as a discussion's does.
func (n *Notifications) Store(ctx context.Context, user string, message Message) error {
	return db.Table(n.table).Insert(ctx, db.Values{
		"id":         str.ULID(),
		"user_id":    user,
		"data":       db.NewJSON(schema.Notification(message)),
		"read_at":    nil,
		"created_at": n.now(ctx),
	})
}

// now is the time that a write stamps, to the connection's precision.
func (n *Notifications) now(ctx context.Context) time.Time {
	return date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision())
}

// mine is the query of user's notifications.
func (n *Notifications) mine(user string) *db.Query {
	return db.Table(n.table).WhereEq("user_id", user)
}

// HasTable reports whether the database on ctx has the table that keeps the
// notifications.
func (n *Notifications) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, n.table)
}

// UnreadCount returns how many of user's notifications are unread.
func (n *Notifications) UnreadCount(ctx context.Context, user string) (int, error) {
	return n.mine(user).WhereNull("read_at").Count(ctx)
}

// row is a notification as the table keeps it.
type row struct {
	ID        string
	Data      db.JSON[schema.Notification]
	ReadAt    *time.Time
	CreatedAt time.Time
}

// Page returns a page of user's notifications, newest first.
func (n *Notifications) Page(ctx context.Context, user string, page pagination.Page) (*pagination.CursorPaginator[schema.DatabaseNotification], error) {
	rows, err := n.mine(user).
		Select("id", "data", "read_at", "created_at").
		OrderByDesc("created_at").
		OrderByDesc("id").
		CursorPaginate[row](ctx, page)
	if err != nil {
		return nil, err
	}

	return rows.Map(func(r row) schema.DatabaseNotification {
		notification := schema.DatabaseNotification{
			ID:           r.ID,
			Notification: r.Data.V,
			CreatedAt:    r.CreatedAt.UTC().Format(time.RFC3339Nano),
		}
		if r.ReadAt != nil {
			notification.ReadAt = new(r.ReadAt.UTC().Format(time.RFC3339Nano))
		}
		return notification
	}), nil
}

// MarkRead marks user's notification id read, and reports whether they
// have it.
func (n *Notifications) MarkRead(ctx context.Context, user, id string) (bool, error) {
	return n.update(ctx, user, id, n.now(ctx))
}

// MarkUnread marks user's notification id unread, and reports whether they
// have it.
func (n *Notifications) MarkUnread(ctx context.Context, user, id string) (bool, error) {
	return n.update(ctx, user, id, nil)
}

// update sets the read_at of user's notification id.
func (n *Notifications) update(ctx context.Context, user, id string, readAt any) (bool, error) {
	rows, err := n.mine(user).WhereEq("id", id).Update(ctx, db.Values{"read_at": readAt})

	return rows > 0, err
}

// Delete removes user's notification id, and reports whether they had it.
func (n *Notifications) Delete(ctx context.Context, user, id string) (bool, error) {
	rows, err := n.mine(user).WhereEq("id", id).Delete(ctx)

	return rows > 0, err
}

// MarkAllRead marks every unread notification of user's read.
func (n *Notifications) MarkAllRead(ctx context.Context, user string) error {
	_, err := n.mine(user).WhereNull("read_at").Update(ctx, db.Values{"read_at": n.now(ctx)})

	return err
}

// Clear removes every notification of user's.
func (n *Notifications) Clear(ctx context.Context, user string) error {
	_, err := n.mine(user).Delete(ctx)

	return err
}
