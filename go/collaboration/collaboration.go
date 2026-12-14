// Package collaboration keeps the drafts of a panel's collaborative rich
// editors in a table of the application's database, one for each record's
// field, which holds the Yjs document's state with every update merged into
// it until a save takes it:
//
//	panel.CollaborationDrafts(collaboration.New("halogen_collaboration_drafts"))
//
// The table has the columns id, a ULID, panel, resource, record_key, the
// record's primary key as text, field, state, the document's state as
// bytes, version, which each write counts, and the timestamps, with one row
// per document:
//
//	schema.Create(ctx, "halogen_collaboration_drafts", func(table *schema.Blueprint) {
//		table.ULID("id").Primary()
//		table.String("panel").Length(64)
//		table.String("resource").Length(128)
//		table.String("record_key")
//		table.String("field")
//		table.Binary("state")
//		table.BigInteger("version")
//		table.Timestamps()
//		table.Unique("panel", "resource", "record_key", "field")
//		table.Index("panel", "updated_at")
//	})
//
// A binary column is a blob on MySQL and MariaDB, which holds 64 KB, and a
// long article's state with its history outgrows it: there the migration
// makes state a longblob.
package collaboration

import (
	"context"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/str"
)

// Document is one collaborative document: the field Field of the record
// whose primary key is Key, as text, which stays the same when a save
// changes its route key, of the resource Resource, its slug, of the panel at
// Panel.
type Document struct {
	Panel    string
	Resource string
	Key      string
	Field    string
}

// Draft is a document's stored draft: the Yjs document's state, as one
// update in Yjs's first encoding, and how many times it changed, which a
// replace checks so that no update is lost.
type Draft struct {
	State   []byte
	Version int64
}

// Drafts keeps the collaborative documents' drafts in a table of the
// application's database.
type Drafts struct {
	table string
}

// New returns the drafts kept in table.
func New(table string) *Drafts {
	return &Drafts{table: table}
}

// now is the time that a write stamps, to the connection's precision.
func now(ctx context.Context) time.Time {
	return date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision())
}

// of is the query of document's draft.
func (d *Drafts) of(document Document) *db.Query {
	return db.Table(d.table).
		WhereEq("panel", document.Panel).
		WhereEq("resource", document.Resource).
		WhereEq("record_key", document.Key).
		WhereEq("field", document.Field)
}

// row is a draft as the table keeps it.
type row struct {
	State   []byte
	Version int64
}

// Find returns the document's draft, or nil.
func (d *Drafts) Find(ctx context.Context, document Document) (*Draft, error) {
	rows, err := d.of(document).Select("state", "version").Get[row](ctx)
	if err != nil || len(rows) == 0 {
		return nil, err
	}

	return &Draft{State: rows[0].State, Version: rows[0].Version}, nil
}

// Create stores state as the document's first draft, unless it has one.
func (d *Drafts) Create(ctx context.Context, document Document, state []byte) (bool, error) {
	at := now(ctx)
	created, err := db.Table(d.table).InsertOrIgnore(ctx, db.Values{
		"id":         str.ULID(),
		"panel":      document.Panel,
		"resource":   document.Resource,
		"record_key": document.Key,
		"field":      document.Field,
		"state":      state,
		"version":    1,
		"created_at": at,
		"updated_at": at,
	})

	return created > 0, err
}

// Replace replaces the state of the document's draft at version with state,
// as the next version, unless another write changed it or it is gone.
func (d *Drafts) Replace(ctx context.Context, document Document, version int64, state []byte) (bool, error) {
	replaced, err := d.of(document).WhereEq("version", version).Update(ctx, db.Values{
		"state":      state,
		"version":    version + 1,
		"updated_at": now(ctx),
	})

	return replaced > 0, err
}

// Prune deletes the drafts of the panel at panel that no edit changed since
// before.
func (d *Drafts) Prune(ctx context.Context, panel string, before time.Time) (int64, error) {
	return db.Table(d.table).WhereEq("panel", panel).WhereLt("updated_at", before).Delete(ctx)
}

// HasTable reports whether the database on ctx has the drafts' table.
func (d *Drafts) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, d.table)
}
