package table

import (
	"errors"
	"fmt"
	"slices"

	"halogenhq.dev/halogen/internal/bind"
)

// InfiniteScroll loads the next cursor page as the last row comes into view.
func (t *Table) InfiniteScroll() *Table {
	t.infiniteScroll = true
	return t.CursorPaginate()
}

// WithoutSplitSearchTerms matches the entire search in one column.
func (t *Table) WithoutSplitSearchTerms() *Table {
	t.wholeSearch = true
	return t
}

func (t *Table) cursorProblem(list *bind.Table) error {
	var problems []error
	if t.infiniteScroll && (t.lazyLoaded || !list.Cursor) {
		problems = append(problems, errors.New("InfiniteScroll needs cursor pages loaded with the list: remove LazyLoaded or SimplePaginate"))
	}
	if list.Cursor {
		for _, group := range list.Groups {
			if group.Nullable || group.Related != nil {
				problems = append(problems, fmt.Errorf("the table pages by cursor: group %s needs a non-null column on the record", group.Name))
			}
		}
		levels := slices.Clone(list.Schema.DefaultSortThen)
		if list.Schema.DefaultSort != nil {
			levels = append(levels, *list.Schema.DefaultSort)
		}
		for _, field := range levels {
			if slices.Contains(list.Nullable, field.Column) {
				problems = append(problems, fmt.Errorf("the table pages by cursor: the default sort by %s may hold NULL", field.Column))
			}
		}
	}
	return errors.Join(problems...)
}
