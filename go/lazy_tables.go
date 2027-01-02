package halogen

import (
	"context"
	"errors"
	"maps"
	"net/url"
	"strings"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// The rows that await their lazy columns' values, as lazy[]=10263 or lazy[0]=10263.
const lazyQuery = "lazy"

func loadedAfterPage[T any](lazyLoaded bool, fn func(context.Context) (T, error)) *inertia.Prop {
	if lazyLoaded {
		return inertia.Defer(fn)
	}

	return inertia.Lazy(fn)
}

func (r *resource) lazyColumns(ctx context.Context) ([]string, error) {
	table, err := r.tableFor(ctx)
	if err != nil {
		return nil, err
	}

	return table.list.LazyColumns(), nil
}

func (r *resource) lazyStates(req *web.Request, query schema.TableQuery, keys []string) (map[string]schema.ResourceRecord, error) {
	table, err := r.tableFor(req)
	if err != nil {
		return nil, err
	}
	list := table.list
	var records []any
	if len(keys) == 0 {
		listing, err := r.listRecords(req, query)
		if err != nil {
			return nil, err
		}
		records = listing.Rows
	} else {
		query = table.sorted(query)
		totals := r.totals(req, list.Aggregates)
		listing, err := bind.List(req, r.listScope(req, query).WhereIn(r.resolved.routeKey, keys), list, query, r.resolved.keyColumn, totals)
		if err != nil {
			return nil, err
		}
		found, err := listing.Get(req, 0, len(keys))
		if err != nil {
			return nil, err
		}
		if err := r.loadAggregates(req, found, list.Aggregates, totals.Values); err != nil {
			return nil, err
		}
		if err := r.keepShown(req, found, list.Relations(query)); err != nil {
			return nil, err
		}
		records = found
	}
	values, err := list.LazyStates(req, records)
	if err != nil {
		return nil, err
	}
	states := make(map[string]schema.ResourceRecord, len(records))
	for at, record := range records {
		key, err := r.routeKeyOf(record)
		if err != nil {
			return nil, err
		}
		states[key] = values[at]
	}

	return states, nil
}

func (r *resource) fillLoadedColumns(req *web.Request, listing recordList) error {
	table, err := r.tableFor(req)
	if err != nil {
		return err
	}

	return fillLoadedColumns(req, table.list, listing)
}

// fillLoadedColumns gives the rows of listing the values that a list's page asks for later.
func fillLoadedColumns(ctx context.Context, list *bind.Table, listing recordList) error {
	states, err := list.LoadedStates(ctx, listing.Rows)
	if err != nil {
		return err
	}
	for at, row := range recordRows(listing.Records) {
		maps.Copy(row, states[at])
	}

	return nil
}

// Each answer adds its rows' values to those that the page holds.
func (pg *resourcePages) lazyStatesProp(r *web.Request, query schema.TableQuery, limit int64) (*inertia.Prop, error) {
	names, err := pg.resource.lazyColumns(r)
	if err != nil || len(names) == 0 {
		return nil, err
	}
	keys := lazyKeys(r.URL.RawQuery, int(limit))

	return inertia.Optional(func(context.Context) (map[string]schema.ResourceRecord, error) {
		return pg.resource.lazyStates(r, query, keys)
	}).Merge(), nil
}

func lazyKeys(rawQuery string, limit int) []string {
	var keys []string
	for pair := range strings.SplitSeq(rawQuery, "&") {
		name, value, _ := strings.Cut(pair, "=")
		name, err := url.QueryUnescape(name)
		if err != nil {
			continue
		}
		index, ok := strings.CutPrefix(name, lazyQuery+"[")
		if !ok || !strings.HasSuffix(index, "]") {
			continue
		}
		key, err := url.QueryUnescape(value)
		if err != nil || key == "" {
			continue
		}
		if len(keys) == limit {
			break
		}
		keys = append(keys, key)
	}

	return keys
}

func withoutLazy(records schema.Records, names []string) {
	rows := recordRows(records)
	for _, row := range rows {
		for _, name := range names {
			delete(row, name)
		}
	}
}

var errLazyManager = errors.New("its table can't load its records after its tab: a relation manager's tab loads them as it opens. Remove LazyLoaded()")

// A relation manager's tab loads its table as it opens, so its table can't load later still.
func (r *resource) managedLazyProblem() error {
	if optional.Value(r.resolved.list.Schema.LazyLoaded) {
		return errLazyManager
	}

	return nil
}
