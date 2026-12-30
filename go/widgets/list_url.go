package widgets

import (
	"context"
	"fmt"
	"maps"
	"net/url"
	"slices"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// ListURL is the URL of a resource's list of the model M, with the tab and
// the filters that it opens with, which a stat leads to:
//
//	url, err := widgets.NewListURL(admin.Comments()).Tab("pending").URL(ctx)
type ListURL[M any] struct {
	resource any
	index    func(ctx context.Context) (string, error)
	pairs    [][2]string
	problems []error
}

// NewListURL returns the URL of resource's list, as it opens by default.
func NewListURL[M any](resource interface {
	IndexURL(ctx context.Context) (string, error)
	EditURL(ctx context.Context, record *M) (string, error)
}) *ListURL[M] {
	return &ListURL[M]{resource: resource, index: resource.IndexURL}
}

// Tab opens the list's tab name.
func (l *ListURL[M]) Tab(name string) *ListURL[M] {
	l.pairs = append(l.pairs, [2]string{"tab", name})

	return l
}

// Filter sets the list's filter on column, a pointer to the probe's field,
// to value: a text, a list of texts, or a schema.FilterValue for a filter
// of several fields.
func (l *ListURL[M]) Filter[V any](column func(m *M) *V, value any) *ListURL[M] {
	name, err := columnOf(column)
	if err != nil {
		l.problems = append(l.problems, fmt.Errorf("a list URL's filter: %w", err))
		return l
	}

	return l.FilterNamed(name, value)
}

// FilterNamed sets the list's filter name to value, for a filter named
// apart from a column, such as a query filter.
func (l *ListURL[M]) FilterNamed(name string, value any) *ListURL[M] {
	filter, err := filterValue(value)
	if err != nil {
		l.problems = append(l.problems, fmt.Errorf("a list URL's filter %s: %w", name, err))
		return l
	}
	l.pairs = append(l.pairs, queryPairs("filter["+name+"]", filter)...)

	return l
}

// URL returns the list's URL in the panel and the tenant of the request on
// ctx.
func (l *ListURL[M]) URL(ctx context.Context) (string, error) {
	if len(l.problems) > 0 {
		return "", l.problems[0]
	}
	index, err := l.index(ctx)
	if err != nil || len(l.pairs) == 0 {
		return index, err
	}
	query := make([]string, 0, len(l.pairs))
	for _, pair := range l.pairs {
		query = append(query, url.QueryEscape(pair[0])+"="+url.QueryEscape(pair[1]))
	}

	return index + "?" + strings.Join(query, "&"), nil
}

// listLink is a ListURL of any model, which a chart keeps until it knows who
// reads it.
type listLink interface {
	URL(ctx context.Context) (string, error)
	lists() any
}

func (l *ListURL[M]) lists() any { return l.resource }

// linkOf is nil for no list, where a nil *ListURL in an interface isn't.
func linkOf[M any](url *ListURL[M]) listLink {
	if url == nil {
		return nil
	}

	return url
}

func linkFunc[M any](url func(ctx context.Context, value string) (*ListURL[M], error)) func(ctx context.Context, value string) (listLink, error) {
	return func(ctx context.Context, value string) (listLink, error) {
		list, err := url(ctx, value)

		return linkOf(list), err
	}
}

func queryPairs(key string, value schema.FilterValue) [][2]string {
	switch {
	case value.Fields != nil:
		var pairs [][2]string
		for _, field := range slices.Sorted(maps.Keys(value.Fields)) {
			pairs = append(pairs, queryPairs(key+"["+field+"]", value.Fields[field])...)
		}
		return pairs
	case value.Values != nil:
		pairs := make([][2]string, 0, len(value.Values))
		for _, item := range value.Values {
			pairs = append(pairs, [2]string{key + "[]", item})
		}
		return pairs
	}

	return [][2]string{{key, value.Value}}
}
