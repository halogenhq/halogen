package assistant

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"errors"
	"slices"
	"strings"
	"time"

	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/dialect"
)

// Conversations keeps the users' conversations with a panel's assistant in
// tables of the application's database, which halogen:install --assistant
// writes, beside the tokens that each user's steps spent. Each query filters
// by the owner and the place, and the texts are encrypted with the
// application's key.
type Conversations struct {
	conversations, messages, tokens string
}

// NewConversations returns the conversations kept in table, such as
// halogen_conversations. Their messages and the tokens that their steps spent
// are in the tables of the same name whose last word is singular and followed
// by _messages and _tokens, such as halogen_conversation_messages and
// halogen_conversation_tokens.
func NewConversations(table string) *Conversations {
	one := strings.TrimSuffix(table, "s")

	return &Conversations{conversations: table, messages: one + "_messages", tokens: one + "_tokens"}
}

// Conversation is a user's conversation in one place: a panel, or a
// panel's tenant.
type Conversation struct {
	ID    string
	Title string
	// RunningMessageID is the answer whose run goes on, or empty.
	RunningMessageID string
	LastMessageAt    time.Time
	// Status is the last answer's, as the contract writes it, while it runs
	// or awaits an approval, and empty else.
	Status string
}

// A run whose row nothing wrote for this long has ended with its process.
const heartbeat = 30 * time.Second

// StoredMessage is a message of a conversation as its row keeps it.
type StoredMessage struct {
	ID       string
	Position int
	// Role is user or assistant, and Status the answer's run, as the
	// contract writes them.
	Role, Status string
	// Parts are what the browser draws, and Steps what the provider needs
	// again.
	Parts, Steps              jsontext.Value
	InputTokens, OutputTokens int64
	CreatedAt, UpdatedAt      time.Time
}

type conversationRow struct {
	ID               string
	Title            crypt.Encrypted[string]
	RunningMessageID *string
	LastMessageAt    time.Time
}

type messageRow struct {
	ID           string
	Position     int
	Role, Status string
	Parts, Steps crypt.Encrypted[jsontext.Value]
	InputTokens  int64
	OutputTokens int64
	CreatedAt    time.Time
	UpdatedAt    time.Time
}

// HasTable reports whether the database on ctx has both tables.
func (c *Conversations) HasTable(ctx context.Context) (bool, error) {
	for _, table := range []string{c.conversations, c.messages} {
		if has, err := db.From(ctx).Schema().HasTable(ctx, table); err != nil || !has {
			return false, err
		}
	}

	return true, nil
}

func (c *Conversations) owned(user, place string) *db.Query {
	return db.Table(c.conversations).WhereEq("user_id", user).WhereEq("panel", place)
}

// List returns at most limit of user's conversations in place, the last one
// used first, after the conversation after unless it's empty, and the ID to
// continue after when there are more.
func (c *Conversations) List(ctx context.Context, user, place, after string, limit int) ([]Conversation, string, error) {
	query := c.owned(user, place)
	if after != "" {
		rows, err := c.owned(user, place).WhereEq("id", after).Limit(1).Get[conversationRow](ctx)
		if err != nil || len(rows) == 0 {
			return nil, "", err
		}
		last := rows[0]
		query = query.WhereGroup(func(q *db.Query) *db.Query {
			return q.Where("last_message_at", "<", last.LastMessageAt).OrWhereGroup(func(q *db.Query) *db.Query {
				return q.WhereEq("last_message_at", last.LastMessageAt).Where("id", "<", last.ID)
			})
		})
	}
	rows, err := query.OrderByDesc("last_message_at").OrderByDesc("id").Limit(limit + 1).Get[conversationRow](ctx)
	if err != nil {
		return nil, "", err
	}
	next := ""
	if len(rows) > limit {
		rows, next = rows[:limit], rows[limit-1].ID
	}
	conversations := make([]Conversation, len(rows))
	for i, row := range rows {
		conversations[i] = row.conversation()
	}

	return conversations, next, c.withStatus(ctx, conversations)
}

// withStatus gives each conversation its last answer's status while it runs
// or awaits an approval, which only the last answer may.
func (c *Conversations) withStatus(ctx context.Context, conversations []Conversation) error {
	ids := make([]string, len(conversations))
	for i, conversation := range conversations {
		ids[i] = conversation.ID
	}
	if len(ids) == 0 {
		return nil
	}
	open, err := db.Table(c.messages).WhereIn("conversation_id", ids).WhereIn("status", []string{"running", "awaitingApproval"}).
		Get[struct {
		ConversationID, Status string
		UpdatedAt              time.Time
	}](ctx)
	if err != nil {
		return err
	}
	for _, answer := range open {
		if answer.Status == "running" && date.Now(ctx).Sub(answer.UpdatedAt) > heartbeat {
			continue
		}
		for i := range conversations {
			if conversations[i].ID == answer.ConversationID {
				conversations[i].Status = answer.Status
			}
		}
	}

	return nil
}

// Find returns user's conversation id in place, and false when they have
// none of that ID there.
func (c *Conversations) Find(ctx context.Context, user, place, id string) (Conversation, bool, error) {
	rows, err := c.owned(user, place).WhereEq("id", id).Limit(1).Get[conversationRow](ctx)
	if err != nil || len(rows) == 0 {
		return Conversation{}, false, err
	}
	found := []Conversation{rows[0].conversation()}

	return found[0], true, c.withStatus(ctx, found)
}

// Messages returns the last limit messages of the conversation id, which the
// caller found as its owner's, in their order.
func (c *Conversations) Messages(ctx context.Context, id string, limit int) ([]StoredMessage, error) {
	rows, err := db.Table(c.messages).WhereEq("conversation_id", id).OrderByDesc("position").Limit(limit).Get[messageRow](ctx)
	if err != nil {
		return nil, err
	}
	messages := make([]StoredMessage, len(rows))
	for i, row := range rows {
		messages[len(rows)-1-i] = row.stored(ctx)
	}

	return messages, nil
}

// stored is the message that row keeps, whose run reads as interrupted once
// nothing wrote it for long.
func (row messageRow) stored(ctx context.Context) StoredMessage {
	status := row.Status
	if status == "running" && date.Now(ctx).Sub(row.UpdatedAt) > heartbeat {
		status = "interrupted"
	}

	return StoredMessage{
		ID: row.ID, Position: row.Position, Role: row.Role, Status: status, Parts: row.Parts.Value, Steps: row.Steps.Value,
		InputTokens: row.InputTokens, OutputTokens: row.OutputTokens, CreatedAt: row.CreatedAt, UpdatedAt: row.UpdatedAt,
	}
}

// Rename sets the title of user's conversation id in place, and reports
// whether they have it.
func (c *Conversations) Rename(ctx context.Context, user, place, id, title string) (bool, error) {
	changed, err := c.owned(user, place).WhereEq("id", id).Update(ctx, db.Values{
		"title": crypt.NewEncrypted(title), "updated_at": dialect.Now(ctx),
	})

	return changed > 0, err
}

// Delete removes user's conversation id in place with its messages, and
// reports whether they had it.
func (c *Conversations) Delete(ctx context.Context, user, place, id string) (bool, error) {
	var deleted int64
	err := db.Transaction(ctx, func(ctx context.Context) error {
		found, err := c.owned(user, place).WhereEq("id", id).Exists(ctx)
		if err != nil || !found {
			return err
		}
		if _, err := db.Table(c.messages).WhereEq("conversation_id", id).Delete(ctx); err != nil {
			return err
		}
		deleted, err = c.owned(user, place).WhereEq("id", id).Delete(ctx)

		return err
	})

	return deleted > 0, err
}

// ForgetUser deletes user's conversations in every place, with their messages
// and the count of the tokens that they spent, and returns how many rows.
func (c *Conversations) ForgetUser(ctx context.Context, user string) (int64, error) {
	var deleted int64
	err := db.Transaction(ctx, func(ctx context.Context) error {
		ids, err := db.Table(c.conversations).WhereEq("user_id", user).Pluck[string](ctx, "id")
		if err != nil {
			return err
		}
		for chunk := range slices.Chunk(ids, 500) {
			messages, err := db.Table(c.messages).WhereIn("conversation_id", chunk).Delete(ctx)
			if err != nil {
				return err
			}
			deleted += messages
		}
		for _, table := range []string{c.tokens, c.conversations} {
			rows, err := db.Table(table).WhereEq("user_id", user).Delete(ctx)
			if err != nil {
				return err
			}
			deleted += rows
		}

		return nil
	})

	return deleted, err
}

// Prune deletes the conversations of the panel at path, after its domain when
// it has one, whose last message is older than before, with their messages,
// and returns how many. With tenants, the conversations of each of the
// panel's tenants go too. nested are the places of the panels at a path under
// it, as /admin/desk is under /admin, whose conversations and their tenants'
// stay.
func (c *Conversations) Prune(ctx context.Context, path string, tenants bool, nested []string, before time.Time) (int64, error) {
	var pruned int64
	err := db.Transaction(ctx, func(ctx context.Context) error {
		// A LIKE pattern reads a place's _ and % as wildcards, so the rows that it finds are matched again exactly.
		rows, err := db.Table(c.conversations).Where("last_message_at", "<", before).WhereGroup(func(q *db.Query) *db.Query {
			q = q.WhereEq("panel", path)
			if tenants {
				q = q.OrWhere("panel", "like", path+"/%")
			}
			return q
		}).Get[placedRow](ctx)
		if err != nil {
			return err
		}
		var ids []string
		for _, row := range rows {
			if isPlaceOf(row.Panel, path, tenants, nested) {
				ids = append(ids, row.ID)
			}
		}
		if len(ids) == 0 {
			return nil
		}
		if _, err := db.Table(c.messages).WhereIn("conversation_id", ids).Delete(ctx); err != nil {
			return err
		}
		pruned, err = db.Table(c.conversations).WhereIn("id", ids).Delete(ctx)

		return err
	})

	return pruned, err
}

type placedRow struct {
	ID, Panel string
}

// isPlaceOf reports whether place is the panel's at path, or with tenants one of its tenants', and no place of a
// panel nested under it.
func isPlaceOf(place, path string, tenants bool, nested []string) bool {
	if place == path {
		return true
	}
	if !tenants || !strings.HasPrefix(place, path+"/") {
		return false
	}

	return !slices.ContainsFunc(nested, func(other string) bool { return place == other || strings.HasPrefix(place, other+"/") })
}

func (r conversationRow) conversation() Conversation {
	conversation := Conversation{ID: r.ID, Title: r.Title.Value, LastMessageAt: r.LastMessageAt}
	if r.RunningMessageID != nil {
		conversation.RunningMessageID = *r.RunningMessageID
	}

	return conversation
}

// Opened is a message that a run answers: the user's, and the answer that
// runs, at CreatedAt.
type Opened struct {
	ConversationID, MessageID, AnswerID string
	CreatedAt                           time.Time
	// Position is the answer's place in the conversation, after the user's
	// message.
	Position int
}

// Open starts user's conversation in place, titled title, with the user's
// message of parts and the answer that runs.
func (c *Conversations) Open(ctx context.Context, user, place, title string, parts jsontext.Value) (Opened, error) {
	opened := Opened{ConversationID: str.ULID(), MessageID: str.ULID(), AnswerID: str.ULID(), CreatedAt: dialect.Now(ctx), Position: 1}
	err := db.Transaction(ctx, func(ctx context.Context) error {
		if err := db.Table(c.conversations).Insert(ctx, db.Values{
			"id": opened.ConversationID, "user_id": user, "panel": place, "title": crypt.NewEncrypted(title),
			"running_message_id": opened.AnswerID, "last_message_at": opened.CreatedAt, "created_at": opened.CreatedAt, "updated_at": opened.CreatedAt,
		}); err != nil {
			return err
		}

		return c.insertMessages(ctx, opened, parts)
	})

	return opened, err
}

// Continue adds the user's message of parts and the answer that runs to the
// conversation id, and reports false when a run of it goes on. A run whose
// row nothing wrote for long gives way, and reads as interrupted. An answer
// whose proposals wait completes with what decline writes of it, in the same
// transaction, so that no proposal stays to approve.
func (c *Conversations) Continue(ctx context.Context, id string, parts jsontext.Value, decline func(StoredMessage) (Written, error)) (Opened, bool, error) {
	opened := Opened{ConversationID: id, MessageID: str.ULID(), AnswerID: str.ULID(), CreatedAt: dialect.Now(ctx)}
	admitted, err := db.TransactionValue(ctx, func(ctx context.Context) (bool, error) {
		taken, err := db.Table(c.conversations).WhereEq("id", id).WhereNull("running_message_id").
			Update(ctx, db.Values{"running_message_id": opened.AnswerID, "last_message_at": opened.CreatedAt, "updated_at": opened.CreatedAt})
		if err != nil {
			return false, err
		}
		if taken == 0 {
			if taken, err = c.takeOver(ctx, id, opened); err != nil || taken == 0 {
				return false, err
			}
		}
		waiting, err := db.Table(c.messages).WhereEq("conversation_id", id).WhereEq("status", "awaitingApproval").Get[messageRow](ctx)
		if err != nil {
			return false, err
		}
		for _, row := range waiting {
			written, err := decline(row.stored(ctx))
			if err != nil {
				return false, err
			}
			values := written.values(ctx)
			values["status"] = "completed"
			if _, err := db.Table(c.messages).WhereEq("id", row.ID).WhereEq("status", "awaitingApproval").Update(ctx, values); err != nil {
				return false, err
			}
		}
		positions, err := db.Table(c.messages).WhereEq("conversation_id", id).Pluck[int](ctx, "position")
		if err != nil {
			return false, err
		}
		next := 0
		for _, position := range positions {
			next = max(next, position+1)
		}

		opened.Position = next + 1

		return true, c.insertMessages(ctx, opened, parts)
	})

	return opened, admitted, err
}

// takeOver admits a message in place of a run that nothing wrote for long.
func (c *Conversations) takeOver(ctx context.Context, id string, opened Opened) (int64, error) {
	running, err := db.Table(c.conversations).WhereEq("id", id).Pluck[*string](ctx, "running_message_id")
	if err != nil || len(running) == 0 || running[0] == nil {
		return 0, err
	}
	stale, err := db.Table(c.messages).WhereEq("id", *running[0]).WhereEq("status", "running").
		Where("updated_at", "<", opened.CreatedAt.Add(-heartbeat)).Update(ctx, db.Values{"status": "interrupted"})
	if err != nil || stale == 0 {
		return 0, err
	}

	return db.Table(c.conversations).WhereEq("id", id).WhereEq("running_message_id", *running[0]).
		Update(ctx, db.Values{"running_message_id": opened.AnswerID, "last_message_at": opened.CreatedAt, "updated_at": opened.CreatedAt})
}

func (c *Conversations) insertMessages(ctx context.Context, opened Opened, parts jsontext.Value) error {
	empty := crypt.NewEncrypted(jsontext.Value("[]"))
	for _, message := range []db.Values{
		{"id": opened.MessageID, "position": opened.Position - 1, "role": "user", "status": "completed", "parts": crypt.NewEncrypted(parts)},
		{"id": opened.AnswerID, "position": opened.Position, "role": "assistant", "status": "running", "parts": empty},
	} {
		message["conversation_id"], message["steps"] = opened.ConversationID, crypt.NewEncrypted(jsontext.Value("{}"))
		message["input_tokens"], message["output_tokens"] = int64(0), int64(0)
		message["created_at"], message["updated_at"] = opened.CreatedAt, opened.CreatedAt
		if err := db.Table(c.messages).Insert(ctx, message); err != nil {
			return err
		}
	}

	return nil
}

// Message returns the message id of the conversation conversation, which the
// caller found as its owner's.
func (c *Conversations) Message(ctx context.Context, conversation, id string) (StoredMessage, bool, error) {
	rows, err := db.Table(c.messages).WhereEq("conversation_id", conversation).WhereEq("id", id).Limit(1).Get[messageRow](ctx)
	if err != nil || len(rows) == 0 {
		return StoredMessage{}, false, err
	}

	return rows[0].stored(ctx), true, nil
}

// ReplaceSteps keeps steps as the answer id's, on the condition that its
// status is still status, as when a later run empties what it read.
func (c *Conversations) ReplaceSteps(ctx context.Context, id, status string, steps jsontext.Value) error {
	_, err := db.Table(c.messages).WhereEq("id", id).WhereEq("status", status).Update(ctx, db.Values{"steps": crypt.NewEncrypted(steps), "updated_at": dialect.Now(ctx)})

	return err
}

// Written is what a run keeps of its answer.
type Written struct {
	Parts, Steps              jsontext.Value
	InputTokens, OutputTokens int64
}

// Write keeps what the answer id has written while it runs, and reports
// false when it no longer runs, as after Stop.
func (c *Conversations) Write(ctx context.Context, id string, written Written) (bool, error) {
	changed, err := db.Table(c.messages).WhereEq("id", id).WhereEq("status", "running").Update(ctx, written.values(ctx))

	return changed > 0, err
}

// Touch marks the answer id as alive while its run waits, and reports false
// when it no longer runs, as after Stop.
func (c *Conversations) Touch(ctx context.Context, id string) (bool, error) {
	changed, err := db.Table(c.messages).WhereEq("id", id).WhereEq("status", "running").Update(ctx, db.Values{"updated_at": dialect.Now(ctx)})

	return changed > 0, err
}

// End keeps the answer id's last writing with its status, which is
// completed, awaitingApproval or failed, and lets the conversation run again.
// It reports false when the answer no longer ran.
func (c *Conversations) End(ctx context.Context, conversation, id, status string, written Written) (bool, error) {
	return db.TransactionValue(ctx, func(ctx context.Context) (bool, error) {
		values := written.values(ctx)
		values["status"] = status
		changed, err := db.Table(c.messages).WhereEq("id", id).WhereEq("status", "running").Update(ctx, values)
		if err != nil || changed == 0 {
			return false, err
		}
		_, err = db.Table(c.conversations).WhereEq("id", conversation).WhereEq("running_message_id", id).
			Update(ctx, db.Values{"running_message_id": nil, "last_message_at": values["updated_at"], "updated_at": values["updated_at"]})

		return true, err
	})
}

// Stop ends the run of the conversation id, whose answer keeps what it wrote,
// and reports whether one ran.
func (c *Conversations) Stop(ctx context.Context, id string) (bool, error) {
	return db.TransactionValue(ctx, func(ctx context.Context) (bool, error) {
		running, err := db.Table(c.conversations).WhereEq("id", id).Pluck[*string](ctx, "running_message_id")
		if err != nil || len(running) == 0 || running[0] == nil {
			return false, err
		}
		changed, err := db.Table(c.messages).WhereEq("id", *running[0]).WhereEq("status", "running").
			Update(ctx, db.Values{"status": "stopped", "updated_at": dialect.Now(ctx)})
		if err != nil {
			return false, err
		}
		_, err = db.Table(c.conversations).WhereEq("id", id).WhereEq("running_message_id", *running[0]).
			Update(ctx, db.Values{"running_message_id": nil, "updated_at": dialect.Now(ctx)})

		return changed > 0, err
	})
}

// Resume takes the answer waiting, which awaits the user's approval, back to
// running, once, with the steps that the caller read of it: it reports false
// when it awaits nothing, or another request took it first, or a run of the
// conversation goes on, or its run went on to other proposals since the
// caller read it.
func (c *Conversations) Resume(ctx context.Context, conversation string, waiting StoredMessage) (bool, error) {
	resumed, err := db.TransactionValue(ctx, func(ctx context.Context) (bool, error) {
		taken, err := db.Table(c.conversations).WhereEq("id", conversation).WhereNull("running_message_id").
			Update(ctx, db.Values{"running_message_id": waiting.ID, "updated_at": dialect.Now(ctx)})
		if err != nil || taken == 0 {
			return false, err
		}
		// The claim holds the conversation's row until the transaction ends, so no other claim changes the answer
		// meanwhile.
		rows, err := db.Table(c.messages).WhereEq("conversation_id", conversation).WhereEq("id", waiting.ID).Limit(1).Get[messageRow](ctx)
		if err != nil {
			return false, err
		}
		if len(rows) == 0 || rows[0].Status != "awaitingApproval" || !bytes.Equal(rows[0].Steps.Value, waiting.Steps) {
			return false, errUnresumed
		}
		resumed, err := db.Table(c.messages).WhereEq("id", waiting.ID).WhereEq("status", "awaitingApproval").
			Update(ctx, db.Values{"status": "running", "updated_at": dialect.Now(ctx)})
		if err == nil && resumed == 0 {
			err = errUnresumed
		}

		return err == nil, err
	})
	if errors.Is(err, errUnresumed) {
		return false, nil
	}

	return resumed, err
}

// errUnresumed rolls back the claim of an answer that no longer waits as its caller read it.
var errUnresumed = errors.New("the answer no longer waits as it was read")

// Spend keeps the tokens that a step of user's read and wrote, which no
// deletion of a conversation takes back.
func (c *Conversations) Spend(ctx context.Context, user string, tokens int64) error {
	return db.Table(c.tokens).Insert(ctx, db.Values{"user_id": user, "tokens": tokens, "created_at": dialect.Now(ctx)})
}

// TokensSince returns the tokens of user's steps since since, in every place.
func (c *Conversations) TokensSince(ctx context.Context, user string, since time.Time) (int64, error) {
	return db.Table(c.tokens).WhereEq("user_id", user).Where("created_at", ">=", since).Sum[int64](ctx, "tokens")
}

// PruneSpent forgets the tokens spent before before, which no day's budget
// reads any more.
func (c *Conversations) PruneSpent(ctx context.Context, before time.Time) error {
	_, err := db.Table(c.tokens).Where("created_at", "<", before).Delete(ctx)

	return err
}

func (w Written) values(ctx context.Context) db.Values {
	return db.Values{
		"parts": crypt.NewEncrypted(w.Parts), "steps": crypt.NewEncrypted(w.Steps),
		"input_tokens": w.InputTokens, "output_tokens": w.OutputTokens, "updated_at": dialect.Now(ctx),
	}
}
