package assistant

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"slices"
	"strings"
	"time"

	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/dialect"
)

// Screens keeps the screens that a panel's assistant composed and its users
// saved, in a table of the application's database that halogen:install
// --assistant writes. A screen keeps its queries alone, never data, and
// belongs to its owner and its place: a panel, or a panel's tenant. Its title
// and queries are encrypted with the application's key, as a conversation's
// messages are, since they come out of one and may name what it read.
type Screens struct {
	table string
}

// NewScreens returns the screens kept in table, such as halogen_screens.
func NewScreens(table string) *Screens {
	return &Screens{table: table}
}

// SavedScreen is a screen that a user keeps in one place.
type SavedScreen struct {
	ID string
	// UserID is the key of the user who saved it, as the table keeps it.
	UserID string
	Title  string
	// Screen is the screen as the assistant composed it: its queries.
	Screen jsontext.Value
	// Shared shows it to the place's other users, and Pinned lists it in the
	// sidebar: its owner's, and once shared, the team's.
	Shared, Pinned bool
	UpdatedAt      time.Time
}

// ScreenChanges is what a change of a screen sets: what it holds.
type ScreenChanges struct {
	Title          *string
	Shared, Pinned *bool
	Screen         jsontext.Value
}

type screenRow struct {
	ID        string
	UserID    string
	Title     crypt.Encrypted[string]
	Screen    crypt.Encrypted[jsontext.Value]
	Shared    bool
	Pinned    bool
	UpdatedAt time.Time
}

func (row screenRow) saved() SavedScreen {
	return SavedScreen{
		ID: row.ID, UserID: row.UserID, Title: row.Title.Value, Screen: row.Screen.Value, Shared: row.Shared, Pinned: row.Pinned,
		UpdatedAt: row.UpdatedAt,
	}
}

// HasTable reports whether the database on ctx has the table.
func (s *Screens) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, s.table)
}

// The screens in place that user may open: their own, and those that others shared there.
func (s *Screens) seen(user, place string) *db.Query {
	return db.Table(s.table).WhereEq("panel", place).WhereGroup(func(q *db.Query) *db.Query {
		return q.WhereEq("user_id", user).OrWhere("shared", "=", true)
	})
}

// List returns the screens in place that user saved, and those that others
// shared there.
func (s *Screens) List(ctx context.Context, user, place string) ([]SavedScreen, error) {
	rows, err := s.seen(user, place).Get[screenRow](ctx)
	if err != nil {
		return nil, err
	}
	screens := make([]SavedScreen, len(rows))
	for i, row := range rows {
		screens[i] = row.saved()
	}
	// The titles are encrypted, so they sort once read: a place's own and shared screens are few, each saved by hand.
	slices.SortFunc(screens, func(a, b SavedScreen) int {
		return cmp.Or(strings.Compare(a.Title, b.Title), strings.Compare(a.ID, b.ID))
	})

	return screens, nil
}

// Find returns the screen id in place that user saved, or that another
// shared there, and false for any other.
func (s *Screens) Find(ctx context.Context, user, place, id string) (SavedScreen, bool, error) {
	rows, err := s.seen(user, place).WhereEq("id", id).Limit(1).Get[screenRow](ctx)
	if err != nil || len(rows) == 0 {
		return SavedScreen{}, false, err
	}

	return rows[0].saved(), true, nil
}

// Save keeps screen as user's in place, titled title, unshared and
// unpinned, and returns it.
func (s *Screens) Save(ctx context.Context, user, place, title string, screen jsontext.Value) (SavedScreen, error) {
	at := dialect.Now(ctx)
	saved := SavedScreen{ID: str.ULID(), UserID: user, Title: title, Screen: screen, UpdatedAt: at}
	err := db.Table(s.table).Insert(ctx, db.Values{
		"id": saved.ID, "panel": place, "user_id": user, "title": crypt.NewEncrypted(title), "screen": crypt.NewEncrypted(screen),
		"shared": false, "pinned": false, "created_at": at, "updated_at": at,
	})

	return saved, err
}

// Change sets what changes holds of user's screen id in place, and reports
// whether they have it.
func (s *Screens) Change(ctx context.Context, user, place, id string, changes ScreenChanges) (bool, error) {
	values := db.Values{"updated_at": dialect.Now(ctx)}
	if changes.Title != nil {
		values["title"] = crypt.NewEncrypted(*changes.Title)
	}
	if changes.Shared != nil {
		values["shared"] = *changes.Shared
	}
	if changes.Pinned != nil {
		values["pinned"] = *changes.Pinned
	}
	if changes.Screen != nil {
		values["screen"] = crypt.NewEncrypted(changes.Screen)
	}
	changed, err := db.Table(s.table).WhereEq("panel", place).WhereEq("user_id", user).WhereEq("id", id).Update(ctx, values)

	return changed > 0, err
}

// ForgetUser deletes user's screens in every place, and returns how many.
func (s *Screens) ForgetUser(ctx context.Context, user string) (int64, error) {
	return db.Table(s.table).WhereEq("user_id", user).Delete(ctx)
}

// Delete removes user's screen id in place, and reports whether they had it.
func (s *Screens) Delete(ctx context.Context, user, place, id string) (bool, error) {
	deleted, err := db.Table(s.table).WhereEq("panel", place).WhereEq("user_id", user).WhereEq("id", id).Delete(ctx)

	return deleted > 0, err
}
