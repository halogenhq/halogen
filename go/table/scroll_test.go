package table_test

import (
	"testing"

	"halogenhq.dev/halogen/table"
)

func TestInfiniteScrollRequiresAStableCursor(t *testing.T) {
	for name, apply := range map[string]func(*story, *table.Table) *table.Table{
		"nullable group": func(s *story, l *table.Table) *table.Table { return l.Groups(table.NewDateGroup(&s.PublishedAt)) },
		"nullable second sort": func(s *story, l *table.Table) *table.Table {
			return l.DefaultSortBy(table.NewSort(&s.Title, table.SortDirectionAsc), table.NewSort(&s.Fee, table.SortDirectionDesc))
		},
	} {
		if _, err := bindTable(t, func(s *story) *table.Table {
			return apply(s, table.New(table.NewTextColumn(&s.Title)).InfiniteScroll())
		}); err == nil {
			t.Errorf("accepted %s", name)
		}
	}
}

func TestAListThatScrollsInfinitelyLoadsItsFirstRecordsWithThePage(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).InfiniteScroll().LazyLoaded().CountLimit(100)
	})
	if err != nil {
		t.Fatal(err)
	}
	if bound.Schema.LazyLoaded != nil {
		t.Error("the list loads its records after its page")
	}
}
