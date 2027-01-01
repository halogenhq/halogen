// Package discussions keeps the discussions of a panel's records and pages
// in a table of the application's database, and delivers their
// notifications: a store of halogen's messages, and the channel of Laravel's
// notifications that checks each reader's access again as the queue
// delivers it.
//
// Each panel that has discussions takes the value that New returns, beside its
// database notifications, and registers it once for the application:
//
//	halogen.NewPanel("admin", policies.ViewPanel).
//		DatabaseNotifications(databasenotifications.New("notifications")).
//		Discussions(discussions.New[models.User]("halogen_discussion_messages"))
//
// The table has the columns id, a ULID, panel, context_type, context_key,
// parent_id, a ULID or null, user_id, the author's key, which a deleted
// account nulls, body, the Markdown, mentions, the JSON array of the keys of
// the users it mentions, edited_at and deleted_at, which are null until the
// message is edited or deleted, and created_at. An answer of the assistant's
// has the ID of its question in answers_id, its status in answer_status and
// what the model read for it in answer_read, all null for a user's message,
// and the user who asked in user_id:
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
//		table.ULID("answers_id").Nullable()
//		table.String("answer_status").Length(16).Nullable()
//		table.JSON("answer_read").Nullable()
//		table.Timestamp("edited_at").Nullable()
//		table.Timestamp("deleted_at").Nullable()
//		table.Timestamp("created_at")
//		table.Index("panel", "context_type", "context_key", "id").
//			Name("halogen_discussion_messages_context_index")
//		table.Index("parent_id")
//	})
package discussions

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/notification"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/discussion"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/schema"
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

// Message is a message to write.
type Message struct {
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

// Answer is an answer of the assistant's to start.
type Answer struct {
	// Asker is the key of the user who asked.
	Asker string
	// Context is the discussion that it is in.
	Context ContextRef
	// Question is the ID of the message that asked.
	Question string
	// Thread is the ID of the message that opened the question's thread, or
	// the question's own.
	Thread string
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
	// Answers is the ID of the question that it answers, or "" for a user's
	// message. The author of an answer is the user who asked.
	Answers string
	// AnswerStatus is where an answer is. One that ran for ten minutes lost
	// its worker, so it reads as failed.
	AnswerStatus schema.DiscussionAnswerStatus
	// AnswerRead is what the model read for an answer that completed.
	AnswerRead *schema.DiscussionAnswerRead
}

// Discussions keeps the discussions of the panels whose users are U in a
// table of the application's database.
type Discussions[U auth.Authenticatable] struct {
	table  string
	search []string
}

// New returns the discussions kept in table, which each panel that has
// discussions takes with Discussions. The mention picker searches the users'
// name.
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
	if err := registry.For(app).Keep("the application's Packages", d); err != nil {
		return err
	}
	app.NotificationChannels(NewChannel())

	return nil
}

type row struct {
	ID        string
	ParentID  *string
	UserID    any
	Body      string
	Mentions  db.JSON[[]jsontext.Value]
	CreatedAt time.Time
	EditedAt  *time.Time
	DeletedAt *time.Time

	AnswersID    *string
	AnswerStatus *schema.DiscussionAnswerStatus
	AnswerRead   *db.JSON[schema.DiscussionAnswerRead]
}

func (d *Discussions[U]) in(context ContextRef) *db.Query {
	return db.Table(d.table).WhereEq("panel", context.Panel).WhereEq("context_type", context.ContextType).WhereEq("context_key", context.Key)
}

// Post writes message and returns its ID.
func (d *Discussions[U]) Post(ctx context.Context, message Message) (string, error) {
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
		"created_at":   dialect.Now(ctx),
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
	_, err := db.Table(d.table).WhereEq("id", id).Update(ctx, db.Values{"body": body, "mentions": db.NewJSON(mentions), "edited_at": dialect.Now(ctx)})

	return err
}

// Delete marks the message deleted.
func (d *Discussions[U]) Delete(ctx context.Context, id string) error {
	_, err := db.Table(d.table).WhereEq("id", id).Update(ctx, db.Values{"deleted_at": dialect.Now(ctx)})

	return err
}

// ForgetMessage deletes the message's row.
func (d *Discussions[U]) ForgetMessage(ctx context.Context, id string) error {
	_, err := db.Table(d.table).WhereEq("id", id).Delete(ctx)

	return err
}

// An answer that takes longer has lost its worker.
const longestAnswer = 10 * time.Minute

// StartAnswer writes an answer that runs and returns its ID.
func (d *Discussions[U]) StartAnswer(ctx context.Context, answer Answer) (string, error) {
	asker, err := userKey[U](answer.Asker)
	if err != nil {
		return "", err
	}
	id := str.ULID()
	// Two of one millisecond sort at random, and an answer comes after its question.
	for id <= answer.Question {
		id = str.ULID()
	}

	return id, db.Table(d.table).Insert(ctx, db.Values{
		"id":            id,
		"panel":         answer.Context.Panel,
		"context_type":  answer.Context.ContextType,
		"context_key":   answer.Context.Key,
		"parent_id":     answer.Thread,
		"user_id":       asker,
		"body":          "",
		"mentions":      db.NewJSON([]jsontext.Value{}),
		"created_at":    dialect.Now(ctx),
		"answers_id":    answer.Question,
		"answer_status": schema.DiscussionAnswerStatusRunning,
	})
}

func (d *Discussions[U]) running() *db.Query {
	return db.Table(d.table).WhereEq("answer_status", schema.DiscussionAnswerStatusRunning)
}

// CompleteAnswer writes the answer id, and reports false where it no longer
// ran, as once the user stopped it.
func (d *Discussions[U]) CompleteAnswer(ctx context.Context, id, body string, read schema.DiscussionAnswerRead) (bool, error) {
	count, err := d.running().WhereEq("id", id).Update(ctx, db.Values{"body": body, "answer_status": schema.DiscussionAnswerStatusCompleted, "answer_read": db.NewJSON(read)})

	return count > 0, err
}

// FailAnswer marks the answer id failed, and reports false where it no
// longer ran.
func (d *Discussions[U]) FailAnswer(ctx context.Context, id string) (bool, error) {
	count, err := d.running().WhereEq("id", id).Update(ctx, db.Values{"answer_status": schema.DiscussionAnswerStatusFailed})

	return count > 0, err
}

// IsAnswering reports whether an answer runs in the context.
func (d *Discussions[U]) IsAnswering(ctx context.Context, context ContextRef) (bool, error) {
	return d.in(context).WhereEq("answer_status", schema.DiscussionAnswerStatusRunning).WhereGt("created_at", dialect.Now(ctx).Add(-longestAnswer)).Exists(ctx)
}

// An answer counts once it came.
func (d *Discussions[U]) finished(context ContextRef) *db.Query {
	return d.in(context).WhereNull("deleted_at").WhereGroup(func(q *db.Query) *db.Query {
		return q.WhereNull("answer_status").OrWhereEq("answer_status", schema.DiscussionAnswerStatusCompleted)
	})
}

// Latest returns the ID of the context's newest message that isn't
// deleted, an answer that runs or failed left out.
func (d *Discussions[U]) Latest(ctx context.Context, context ContextRef) (string, error) {
	ids, err := d.finished(context).OrderByDesc("id").Limit(1).Pluck[string](ctx, "id")
	if err != nil || len(ids) == 0 {
		return "", err
	}

	return ids[0], nil
}

// Unread returns how many of the others' messages and of the assistant's
// answers that aren't deleted came after the message seen.
func (d *Discussions[U]) Unread(ctx context.Context, context ContextRef, reader *U, seen string) (int64, error) {
	key, err := userKey[U]((*reader).AuthIdentifier())
	if err != nil {
		return 0, err
	}
	query := d.finished(context).WhereGroup(func(q *db.Query) *db.Query {
		answers := func(q *db.Query) *db.Query { return q.WhereNotNull("answer_status") }

		return q.WhereNull("user_id").OrWhereNe("user_id", key).OrWhereGroup(answers)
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

// ForgetUser empties the messages that user wrote and the answers that they
// asked for, takes them out of the mentions of the others, and returns how
// many messages it changed.
func (d *Discussions[U]) ForgetUser(ctx context.Context, user string) (int64, error) {
	changed, err := db.Table(d.table).WhereEq("user_id", user).Update(ctx, db.Values{
		"user_id": nil, "body": "", "mentions": db.NewJSON([]jsontext.Value{}), "deleted_at": dialect.Now(ctx),
	})
	if err != nil {
		return 0, err
	}
	after := ""
	for {
		mentioning, err := db.Table(d.table).WhereJSONContains("mentions", discussion.UserKey(user)).Where("id", ">", after).
			OrderBy("id").Limit(200).Get[row](ctx)
		if err != nil || len(mentioning) == 0 {
			return changed, err
		}
		for _, message := range mentioning {
			others := slices.DeleteFunc(message.Mentions.V, func(key jsontext.Value) bool { return discussion.MentionText(key) == user })
			rows, err := db.Table(d.table).WhereEq("id", message.ID).Update(ctx, db.Values{"mentions": db.NewJSON(others)})
			if err != nil {
				return changed, err
			}
			changed += rows
		}
		after = mentioning[len(mentioning)-1].ID
	}
}

// HasTable reports whether the database on ctx has the messages' table.
func (d *Discussions[U]) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, d.table)
}

// HasAnswerColumns reports whether the table has the columns of the
// assistant's answers.
func (d *Discussions[U]) HasAnswerColumns(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasColumns(ctx, d.table, "answers_id", "answer_status", "answer_read")
}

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
	lost := dialect.Now(ctx).Add(-longestAnswer)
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
		if message.AnswersID != nil && message.AnswerStatus != nil {
			stored[i].Answers, stored[i].AnswerStatus = *message.AnswersID, *message.AnswerStatus
			if stored[i].AnswerStatus == schema.DiscussionAnswerStatusRunning && !message.CreatedAt.After(lost) {
				stored[i].AnswerStatus = schema.DiscussionAnswerStatusFailed
			}
		}
		if message.AnswerRead != nil {
			stored[i].AnswerRead = &message.AnswerRead.V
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
		if value, err := bind.ParseKey(key, field.Type); err == nil && !slices.Contains(parsed, value) {
			parsed = append(parsed, value)
		}
	}

	return column, parsed, nil
}

func userKey[U any](identifier string) (any, error) {
	field, err := model.KeyField(reflect.TypeFor[U]())
	if err != nil {
		return nil, err
	}
	key, err := bind.ParseKey(identifier, field.Type)
	if err != nil {
		return nil, fmt.Errorf("discussions: the user's key %q isn't a %s: %w", identifier, field.Type, err)
	}

	return key, nil
}

func keyText(key any) string {
	if text, ok := key.([]byte); ok {
		return string(text)
	}

	return fmt.Sprint(key)
}
