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
	"halogenhq.dev/halogen/schema"
)

// lazyQuery is the query-string key that names, as a list, the records
// whose lazy columns' values a page asks for: the rows it shows that await
// them, as lazy[]=10263 or lazy[0]=10263.
const lazyQuery = "lazy"

// loadedAfterPage returns fn as the prop of a list's records, or of what
// goes with them: deferred, which the page asks for right after it paints,
// for a table that is lazily loaded, or else lazy.
func loadedAfterPage[T any](lazyLoaded bool, fn func(context.Context) (T, error)) *inertia.Prop {
	if lazyLoaded {
		return inertia.Defer(fn)
	}

	return inertia.Lazy(fn)
}

// lazyColumns is a resource whose table has lazy columns, whose values its
// list's page holds apart from its rows.
type lazyColumns interface {
	lazyColumns(ctx context.Context) ([]string, error)
	lazyStates(r *web.Request, query schema.TableQuery, keys []string) (map[string]schema.ResourceRecord, error)
}

// lazyColumns returns the names of the lazy columns that the user on ctx
// sees in the resource's table.
func (r *Resource[M, U]) lazyColumns(ctx context.Context) ([]string, error) {
	list, _, err := r.list.For(ctx)
	if err != nil {
		return nil, err
	}

	return list.LazyColumns(), nil
}

// lazyStates returns the values of the table's lazy columns, by the route
// key of each record and then by column name: those of the records whose
// route keys keys names among those that query keeps, or else of query's
// page.
func (r *Resource[M, U]) lazyStates(req *web.Request, query schema.TableQuery, keys []string) (map[string]schema.ResourceRecord, error) {
	list, withheld, err := r.list.For(req)
	if err != nil {
		return nil, err
	}
	var records []any
	if len(keys) == 0 {
		listing, err := r.Index(req, query)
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
		key, err := r.RouteKey(record)
		if err != nil {
			return nil, err
		}
		states[key] = list.LazyStates(record)
	}

	return states, nil
}

// lazyStatesProp returns the list's lazyStates prop, the values of its
// table's lazy columns on the page's records, or on the records whose
// route keys the query string's lazy list names, at most as many as a
// selection holds, as an optional prop that the page asks for as its rows
// show. Each answer adds its rows' values to those that the page holds. It
// returns nil for a table without lazy columns.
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

// lazyKeys returns the route keys that rawQuery's lazy list names, as
// lazy[]=a or lazy[0]=a, in order, at most limit of them.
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

// withoutLazy removes the table's lazy columns from the rows of records, a
// list's page, which receives their values apart from its rows.
func withoutLazy(records schema.Records, names []string) {
	var rows []schema.ResourceRecord
	switch {
	case records.Paginator != nil:
		rows = records.Paginator.Data
	case records.Simple != nil:
		rows = records.Simple.Data
	case records.Cursor != nil:
		rows = records.Cursor.Data
	}
	for _, row := range rows {
		for _, name := range names {
			delete(row, name)
		}
	}
}

// errLazyManager refuses a relation manager's table that loads its records
// after its page.
var errLazyManager = errors.New("its table can't load its records after its tab: a relation manager's tab loads them as it opens. Remove LazyLoaded()")

// managedLazyProblem refuses a relation manager's table that loads its
// records after its page, which the manager's tab does as it opens.
func (r *Resource[M, U]) managedLazyProblem() error {
	if deref(r.list.Schema.IsLazyLoaded) {
		return errLazyManager
	}

	return nil
}
