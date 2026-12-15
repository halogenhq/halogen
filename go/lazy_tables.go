package halogen

import (
	"context"
	"errors"
	"net/url"
	"slices"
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

type lazyColumns interface {
	lazyColumns(ctx context.Context) ([]string, error)
	lazyStates(r *web.Request, query schema.TableQuery, keys []string) (map[string]schema.ResourceRecord, error)
}

func (r *Resource[M, U]) lazyColumns(ctx context.Context) ([]string, error) {
	list, _, err := r.list.For(ctx)
	if err != nil {
		return nil, err
	}

	return list.LazyColumns(), nil
}

func (r *Resource[M, U]) lazyStates(req *web.Request, query schema.TableQuery, keys []string) (map[string]schema.ResourceRecord, error) {
	list, withheld, err := r.list.For(req)
	if err != nil {
		return nil, err
	}
	var records []any
	if len(keys) == 0 {
		listing, err := r.listRecords(req, query)
		if err != nil {
			return nil, err
		}
		records = listing.Rows
	} else {
		query.Sort = slices.DeleteFunc(slices.Clone(query.Sort), func(level schema.SortLevel) bool { return slices.Contains(withheld, level.Name) })
		filtered := r.aggregateQueries(req, list.Aggregates)
		builder, _, err := bind.List(req, r.trashScope(req, query).WhereIn(r.routeKey, keys), list, query, r.keyColumn, filtered)
		if err != nil {
			return nil, err
		}
		found, err := builder.Limit(len(keys)).Get(req)
		if err != nil {
			return nil, err
		}
		if err := r.loadAggregates(req, found, list.Aggregates, filtered); err != nil {
			return nil, err
		}
		for i := range found {
			records = append(records, &found[i])
		}
	}
	states := make(map[string]schema.ResourceRecord, len(records))
	for _, record := range records {
		key, err := r.routeKeyOf(record)
		if err != nil {
			return nil, err
		}
		states[key] = list.LazyStates(record)
	}

	return states, nil
}

// Each answer adds its rows' values to those that the page holds.
func (pg *resourcePages[U]) lazyStatesProp(r *web.Request, query schema.TableQuery, limit int64) (*inertia.Prop, error) {
	lazy, ok := pg.resource.(lazyColumns)
	if !ok {
		return nil, nil
	}
	names, err := lazy.lazyColumns(r)
	if err != nil || len(names) == 0 {
		return nil, err
	}
	keys := lazyKeys(r.URL.RawQuery, int(limit))

	return inertia.Optional(func(context.Context) (map[string]schema.ResourceRecord, error) {
		return lazy.lazyStates(r, query, keys)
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
func (r *Resource[M, U]) managedLazyProblem() error {
	if optional.Value(r.list.Schema.LazyLoaded) {
		return errLazyManager
	}

	return nil
}
