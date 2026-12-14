// Package discussions keeps the discussions of a panel's records and pages
// in a table of the application's database, and delivers their
// notifications: a store of halogen's messages, and the channel of Laravel's
// notifications that checks each reader's access again as the queue
// delivers it.
//
// The application lists the value that New returns among its packages,
// once, before the panels, and each panel that has discussions takes the
// same value, beside its database notifications:
//
//	discussions := discussions.New[models.User]("halogen_discussion_messages")
//
//	laravel.Options{
//		Packages: []laravel.Package{
//			notifications,
//			discussions,
//			halogen.NewPanel("admin", policies.ViewPanel()).
//				DatabaseNotifications(notifications).
//				Discussions(discussions),
//		},
//	}
//
// The table has the columns id, a ULID, panel, context_type, context_key,
// parent_id, a ULID or null, user_id, the author's key, which a deleted
// account nulls, body, the Markdown, mentions, the JSON array of the keys of
// the users it mentions, edited_at and deleted_at, which are null until the
// message is edited or deleted, and created_at:
//
//	schema.Create(ctx, "halogen_discussion_messages", func(table *schema.Blueprint) {
//		table.ULID("id").Primary()
//		table.String("panel").Length(64)
//		table.String("context_type").Length(128)
//		table.String("context_key")
//		table.ULID("parent_id").Nullable()
//		table.ForeignID("user_id").Nullable().Constrained().NullOnDelete()
//		table.Text("body")
//		table.JSON("mentions")
//		table.Timestamp("edited_at").Nullable()
//		table.Timestamp("deleted_at").Nullable()
//		table.Timestamp("created_at")
//		table.Index("panel", "context_type", "context_key", "id")
//		table.Index("parent_id")
//	})
package discussions

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"sync/atomic"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/notification"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/discussion"
)

// ContextRef is the context of a discussion as the table keys it: the
// panel's path, its type, a resource's slug or a page's, and its key, a
// record's primary key as text, or for a page the key of the tenant that it
// is discussed under, empty without one.
type ContextRef struct {
	Panel       string
	ContextType string
	Key         string
}

// NewMessage is a message to write.
type NewMessage struct {
	// Author is the author's key.
	Author string
	// Context is the discussion that it is posted in.
	Context ContextRef
	// Parent is the message that it replies to, which is never a reply
	// itself, or "".
	Parent string
	// Body is the message's Markdown.
	Body string
	// Mentions is the keys of the users whom it mentions and who may read
	// the context.
	Mentions []jsontext.Value
}

// StoredMessage is a message as the store reads it, with its author while
// their account exists.
type StoredMessage[U any] struct {
	ID        string
	Parent    string
	Author    *U
	Body      string
	Mentions  []jsontext.Value
	CreatedAt time.Time
	EditedAt  *time.Time
	DeletedAt *time.Time
}

// Discussions keeps the discussions of the panels whose users are U in a
// table of the application's database.
type Discussions[U auth.Authenticatable] struct {
	table      string
	search     []string
	registered atomic.Bool
}

// New returns the discussions kept in table, which the application lists
// among its packages and each panel takes with Discussions. The mention
// picker searches the users' name.
func New[U auth.Authenticatable](table string) *Discussions[U] {
	return &Discussions[U]{table: table, search: []string{"name"}}
}

// Search sets the users' columns that the mention picker searches, such as
// "name" and "email", in place of their name.
func (d *Discussions[U]) Search(columns ...string) *Discussions[U] {
	d.search = columns

	return d
}

// NewChannel returns the channel of Laravel's notifications that delivers
// the discussions' notifications through their panel, which checks each
// reader's access again. Discussions registers it. An application that keeps
// its discussions in a halogen.DiscussionStore of its own registers it once,
// in its store's package or in laravel.Options.NotificationChannels.
func NewChannel() notification.Channel {
	return notification.NewChannel(discussion.Channel, func(user auth.Authenticatable) string { return user.AuthIdentifier() }, func(ctx context.Context, user string, d discussion.Delivery) error {
		return discussion.Deliver(ctx, user, d)
	})
}

// Register adds the channel that delivers the discussions' notifications.
func (d *Discussions[U]) Register(app *laravel.Registrar) error {
	if d.table == "" {
		return errors.New("discussions: New takes the table that keeps the messages, such as \"halogen_discussion_messages\"")
	}
	if len(d.search) == 0 {
		return errors.New("discussions: Search names at least one of the users' columns, such as \"name\"")
	}
	app.NotificationChannels(NewChannel())
	d.registered.Store(true)

	return nil
}

// IsRegistered reports whether an application lists d among its packages,
// which a panel that takes d checks when it registers after it.
func (d *Discussions[U]) IsRegistered() bool {
	return d.registered.Load()
}

// row is a message as the table keeps it.
type row struct {
	ID        string
	ParentID  *string
	UserID    any
	Body      string
	Mentions  db.JSON[[]jsontext.Value]
	CreatedAt time.Time
	EditedAt  *time.Time
	DeletedAt *time.Time
}

// now is the time that a write stamps, to the connection's precision.
func now(ctx context.Context) time.Time {
	return date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision())
}

// in is the query of the messages of context.
func (d *Discussions[U]) in(context ContextRef) *db.Query {
	return db.Table(d.table).WhereEq("panel", context.Panel).WhereEq("context_type", context.ContextType).WhereEq("context_key", context.Key)
}

// Post writes message and returns its ID.
func (d *Discussions[U]) Post(ctx context.Context, message NewMessage) (string, error) {
	author, err := userKey[U](message.Author)
	if err != nil {
		return "", err
	}
	mentions := message.Mentions
	if mentions == nil {
		mentions = []jsontext.Value{}
	}
	values := db.Values{
		"id":           str.ULID(),
		"panel":        message.Context.Panel,
		"context_type": message.Context.ContextType,
		"context_key":  message.Context.Key,
		"parent_id":    nil,
		"user_id":      author,
		"body":         message.Body,
		"mentions":     db.NewJSON(mentions),
		"created_at":   now(ctx),
	}
	if message.Parent != "" {
		values["parent_id"] = message.Parent
	}

	return values["id"].(string), db.Table(d.table).Insert(ctx, values)
}

// Page returns up to limit of the context's messages, newest first.
func (d *Discussions[U]) Page(ctx context.Context, context ContextRef, before string, limit int) ([]StoredMessage[U], error) {
	query := d.in(context)
	if before != "" {
		query = query.WhereLt("id", before)
	}
	rows, err := query.OrderByDesc("id").Limit(limit).Get[row](ctx)
	if err != nil {
		return nil, err
	}

	return d.stored(ctx, rows)
}

// Find returns the context's message id, deleted or not.
func (d *Discussions[U]) Find(ctx context.Context, context ContextRef, id string) (*StoredMessage[U], error) {
	rows, err := d.in(context).WhereEq("id", id).Get[row](ctx)
	if err != nil || len(rows) == 0 {
		return nil, err
	}
	stored, err := d.stored(ctx, rows)
	if err != nil {
		return nil, err
	}

	return &stored[0], nil
}

// Edit writes the message's new body and mentions, and when it was edited.
func (d *Discussions[U]) Edit(ctx context.Context, id, body string, mentions []jsontext.Value) error {
	if mentions == nil {
		mentions = []jsontext.Value{}
	}
	_, err := db.Table(d.table).WhereEq("id", id).Update(ctx, db.Values{"body": body, "mentions": db.NewJSON(mentions), "edited_at": now(ctx)})

	return err
}

// Delete marks the message deleted.
func (d *Discussions[U]) Delete(ctx context.Context, id string) error {
	_, err := db.Table(d.table).WhereEq("id", id).Update(ctx, db.Values{"deleted_at": now(ctx)})

	return err
}

// Latest returns the ID of the context's newest message that isn't
// deleted.
func (d *Discussions[U]) Latest(ctx context.Context, context ContextRef) (string, error) {
	ids, err := d.in(context).WhereNull("deleted_at").OrderByDesc("id").Limit(1).Pluck[string](ctx, "id")
	if err != nil || len(ids) == 0 {
		return "", err
	}

	return ids[0], nil
}

// Unread returns how many of the others' messages that aren't deleted came
// after the message seen.
func (d *Discussions[U]) Unread(ctx context.Context, context ContextRef, reader *U, seen string) (int64, error) {
	key, err := userKey[U]((*reader).AuthIdentifier())
	if err != nil {
		return 0, err
	}
	query := d.in(context).WhereNull("deleted_at").WhereGroup(func(q *db.Query) *db.Query {
		return q.WhereNull("user_id").OrWhere("user_id", "!=", key)
	})
	if seen != "" {
		query = query.WhereGt("id", seen)
	}
	count, err := query.Count(ctx)

	return int64(count), err
}

// Participants returns the authors of the thread whose accounts exist.
func (d *Discussions[U]) Participants(ctx context.Context, context ContextRef, thread string) ([]U, error) {
	authors, err := d.in(context).
		WhereGroup(func(q *db.Query) *db.Query { return q.WhereEq("id", thread).OrWhereEq("parent_id", thread) }).
		WhereNotNull("user_id").
		Distinct().
		Pluck[any](ctx, "user_id")
	if err != nil {
		return nil, err
	}
	keys := make([]string, len(authors))
	for i, author := range authors {
		keys[i] = keyText(author)
	}

	return d.Users(ctx, keys)
}

// Users returns the users whose keys keys holds.
func (d *Discussions[U]) Users(ctx context.Context, keys []string) ([]U, error) {
	column, parsed, err := userKeys[U](keys)
	if err != nil || len(parsed) == 0 {
		return nil, err
	}

	return model.Query[U]().WhereIn(column, parsed).Get(ctx)
}

// SearchUsers returns up to limit users whose searched columns contain
// search, whatever its case and accents, in the order of their keys.
func (d *Discussions[U]) SearchUsers(ctx context.Context, search string, limit int) ([]U, error) {
	column, err := bind.KeyColumn(reflect.TypeFor[U]())
	if err != nil {
		return nil, err
	}
	users := model.Query[U]()
	if search != "" {
		on := db.From(ctx).Dialect()
		users = users.WhereGroup(func(b *model.Builder[U]) *model.Builder[U] {
			for _, searched := range d.search {
				b = b.OrWhereRaw(dialect.Contains(on, searched, search, true))
			}
			return b
		})
	}

	return users.OrderBy(column).Limit(limit).Get(ctx)
}

// Keys returns the keys of the contexts of the type contextType that have
// messages, each once.
func (d *Discussions[U]) Keys(ctx context.Context, panel, contextType string) ([]string, error) {
	keys, err := db.Table(d.table).WhereEq("panel", panel).WhereEq("context_type", contextType).Distinct().Pluck[string](ctx, "context_key")
	slices.Sort(keys)

	return keys, err
}

// Forget deletes the messages of the contexts whose keys are keys.
func (d *Discussions[U]) Forget(ctx context.Context, panel, contextType string, keys []string) (int64, error) {
	if len(keys) == 0 {
		return 0, nil
	}

	return db.Table(d.table).WhereEq("panel", panel).WhereEq("context_type", contextType).WhereIn("context_key", keys).Delete(ctx)
}

// HasTable reports whether the database on ctx has the messages' table.
func (d *Discussions[U]) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, d.table)
}

// stored returns rows as the discussions read them, with their authors.
func (d *Discussions[U]) stored(ctx context.Context, rows []row) ([]StoredMessage[U], error) {
	var keys []string
	for _, message := range rows {
		if message.UserID != nil {
			keys = append(keys, keyText(message.UserID))
		}
	}
	authors, err := d.Users(ctx, keys)
	if err != nil {
		return nil, err
	}
	stored := make([]StoredMessage[U], len(rows))
	for i, message := range rows {
		stored[i] = StoredMessage[U]{
			ID:        message.ID,
			Body:      message.Body,
			Mentions:  message.Mentions.V,
			CreatedAt: message.CreatedAt,
			EditedAt:  message.EditedAt,
			DeletedAt: message.DeletedAt,
		}
		if message.ParentID != nil {
			stored[i].Parent = *message.ParentID
		}
		if message.UserID == nil {
			continue
		}
		author := keyText(message.UserID)
		if at := slices.IndexFunc(authors, func(user U) bool { return user.AuthIdentifier() == author }); at >= 0 {
			stored[i].Author = &authors[at]
		}
	}

	return stored, nil
}

// userKeys returns the column of U's key, and keys read as values of its
// type, without those that aren't one.
func userKeys[U any](keys []string) (string, []any, error) {
	t := reflect.TypeFor[U]()
	column, err := bind.KeyColumn(t)
	if err != nil {
		return "", nil, err
	}
	field, err := model.KeyField(t)
	if err != nil {
		return "", nil, err
	}
	var parsed []any
	for _, key := range keys {
		if value, ok := parseKey(field.Type, key); ok && !slices.Contains(parsed, value) {
			parsed = append(parsed, value)
		}
	}

	return column, parsed, nil
}

// userKey returns the key of the user whose auth identifier is identifier,
// as a value of U's key type.
func userKey[U any](identifier string) (any, error) {
	field, err := model.KeyField(reflect.TypeFor[U]())
	if err != nil {
		return nil, err
	}
	key, ok := parseKey(field.Type, identifier)
	if !ok {
		return nil, fmt.Errorf("discussions: the user's key %q isn't a %s", identifier, field.Type)
	}

	return key, nil
}

// parseKey returns text read as a value of the key type t.
func parseKey(t reflect.Type, text string) (any, bool) {
	value := reflect.New(t)
	if t.Kind() == reflect.String {
		value.Elem().SetString(text)
	} else if json.Unmarshal([]byte(text), value.Interface()) != nil {
		return nil, false
	}

	return value.Elem().Interface(), true
}

// keyText returns a key that the database read as text.
func keyText(key any) string {
	if text, ok := key.([]byte); ok {
		return string(text)
	}

	return fmt.Sprint(key)
}
