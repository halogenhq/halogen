package discussions

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/dialect"
)

// Mutes keeps what users muted in the discussions, in a table of the
// application's database that halogen:install --discussions writes: a row for
// each thread that a user muted, by the ID of its first message, and a row
// without a thread for a user who turned the discussions' emails off. A panel
// takes it with DiscussionMutes.
type Mutes struct {
	table string
}

// NewMutes returns the mutes kept in table, such as
// "halogen_discussion_mutes", whose columns are id (a ULID), panel, user_id,
// thread_id (a ULID or null) and created_at, with a unique index over
// user_id, panel and thread_id.
func NewMutes(table string) *Mutes {
	return &Mutes{table: table}
}

// HasTable reports whether the database on ctx has the table.
func (m *Mutes) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, m.table)
}

// Mute mutes thread for user, or the emails when thread is "". Muting again
// changes nothing.
func (m *Mutes) Mute(ctx context.Context, user, panel, thread string) error {
	muted, err := m.IsMuted(ctx, user, panel, thread)
	if err != nil || muted {
		return err
	}
	row := db.Values{"id": str.ULID(), "panel": panel, "user_id": user, "thread_id": nil, "created_at": dialect.Now(ctx)}
	if thread != "" {
		row["thread_id"] = thread
	}
	_, err = db.Table(m.table).Upsert(ctx, []db.Values{row}, []string{"user_id", "panel", "thread_id"}, []string{"created_at"})

	return err
}

// Unmute takes the mute of thread back, or that of the emails when thread is
// "".
func (m *Mutes) Unmute(ctx context.Context, user, panel, thread string) error {
	_, err := m.of(user, panel, thread).Delete(ctx)

	return err
}

// ForgetUser deletes what user muted in every panel, and returns how many
// rows.
func (m *Mutes) ForgetUser(ctx context.Context, user string) (int64, error) {
	return db.Table(m.table).WhereEq("user_id", user).Delete(ctx)
}

// IsMuted reports whether user muted thread, or the emails when thread is "".
func (m *Mutes) IsMuted(ctx context.Context, user, panel, thread string) (bool, error) {
	return m.of(user, panel, thread).Exists(ctx)
}

// Muted returns those of threads that user muted.
func (m *Mutes) Muted(ctx context.Context, user, panel string, threads []string) ([]string, error) {
	if len(threads) == 0 {
		return nil, nil
	}

	return m.own(user, panel).WhereIn("thread_id", threads).Pluck[string](ctx, "thread_id")
}

func (m *Mutes) of(user, panel, thread string) *db.Query {
	if thread == "" {
		return m.own(user, panel).WhereNull("thread_id")
	}

	return m.own(user, panel).WhereEq("thread_id", thread)
}

func (m *Mutes) own(user, panel string) *db.Query {
	return db.Table(m.table).WhereEq("user_id", user).WhereEq("panel", panel)
}
