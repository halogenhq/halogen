package halogen

import (
	"context"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// records is where a resource's records live: the rows of its model's table,
// tableRecords, or what a record store keeps, *recordStore. The resource
// reads, writes and keys them through it, as the registration r that asks.
type records interface {
	findRecord(ctx context.Context, r *resource, key string) (any, error)
	// findLocked is findRecord, read again with its row locked in a
	// transaction where it has one.
	findLocked(ctx context.Context, r *resource, key string) (any, error)
	lockRecord(ctx context.Context, r *resource, record any) (any, error)
	listRecords(req *web.Request, r *resource, query schema.TableQuery) (recordList, error)
	// widgetRecords is the records that a table on another page shows, kept to
	// scope and to the first limit of them, where it has either, with what
	// sums them up.
	widgetRecords(req *web.Request, r *resource, scope *bind.Narrowing, query schema.TableQuery, limit int) (recordList, func() (*schema.TableSummaries, error), error)
	countTabs(ctx context.Context, r *resource) (map[string]int64, error)
	routeKeyOf(r *resource, record any) (string, error)
	keyOf(r *resource, record any) (any, error)
	createRecord(ctx context.Context, r *resource, w write) (any, error)
	updateRecord(ctx context.Context, r *resource, record any, w write) error
	deleteRecord(ctx context.Context, r *resource, record any) error
	// reach is what the Activity page links of the records of keys.
	reach(ctx context.Context, r *resource, keys []string) (map[string]reachedRecord, error)
	// versionOf is the record's own version, where its records keep one.
	versionOf(record any) (schema.RecordVersion, bool)
	// inDatabase is whether the records are rows of the database, which a
	// transaction holds and a query reaches.
	inDatabase() bool
}

// The rows of a resource's model's table.
type tableRecords struct{}

func (tableRecords) versionOf(any) (schema.RecordVersion, bool) { return schema.RecordVersion{}, false }

func (tableRecords) inDatabase() bool { return true }

// stored is the resource's record store, nil for a model's table.
func (r *resource) stored() *recordStore {
	store, _ := r.records.(*recordStore)

	return store
}

func (r *resource) isStored() bool {
	return r.stored() != nil
}
