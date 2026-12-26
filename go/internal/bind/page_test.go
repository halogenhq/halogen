package bind

import (
	"context"
	"slices"
	"sync"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/rows"
)

// A list of records of which a page reads its windows, and how often it was counted.
type pagedRecords struct {
	records int
	mu      sync.Mutex
	counts  int
	windows []Window
}

func (l *pagedRecords) page(number int, total *int64, limit int, reverses bool) NumberedPage {
	return NumberedPage{
		Number: number, Size: 10, Total: total, CountLimit: limit, Reverses: reverses,
		Count: func(_ context.Context, limit int) (int, error) {
			l.mu.Lock()
			defer l.mu.Unlock()
			l.counts++
			if limit > 0 {
				return min(l.records, limit), nil
			}
			return l.records, nil
		},
		Read: func(_ context.Context, window Window) (int, error) {
			l.mu.Lock()
			defer l.mu.Unlock()
			l.windows = append(l.windows, window)
			return min(max(l.records-window.Offset, 0), window.Limit), nil
		},
	}
}

func TestAPageOfACountedList(t *testing.T) {
	for _, c := range []struct {
		name                  string
		records, page, limit  int
		total                 *int64
		oneWay                bool
		number, shown, counts int
		windows               []Window
	}{
		{name: "the first page", records: 100, page: 1, number: 1, shown: 100, counts: 1, windows: []Window{{Limit: 10}}},
		{name: "no page", records: 100, page: -3, number: 1, shown: 100, counts: 1, windows: []Window{{Limit: 10}}},
		{name: "an empty list", page: 1, number: 1, counts: 1, windows: []Window{{Limit: 10}}},
		{name: "the near half", records: 100, page: 5, number: 5, shown: 100, counts: 1, windows: []Window{{Offset: 40, Limit: 10}}},
		{name: "the far half", records: 100, page: 6, number: 6, shown: 100, counts: 1, windows: []Window{{Offset: 40, Limit: 10, FromEnd: true}}},
		{name: "the last page", records: 105, page: 11, number: 11, shown: 105, counts: 1, windows: []Window{{Limit: 5, FromEnd: true}}},
		{name: "a page past the last", records: 105, page: 50, number: 11, shown: 105, counts: 1, windows: []Window{{Limit: 5, FromEnd: true}}},
		{name: "an order of one way", records: 100, page: 10, oneWay: true, number: 10, shown: 100, counts: 1, windows: []Window{{Offset: 90, Limit: 10}}},
		{name: "a carried total", records: 100, page: 2, total: new(int64(100)), number: 2, shown: 100, windows: []Window{{Offset: 10, Limit: 10}}},
		{name: "a carried total in the far half", records: 100, page: 10, total: new(int64(100)), number: 10, shown: 100, counts: 1, windows: []Window{{Limit: 10, FromEnd: true}}},
		{name: "a total that the list no longer holds", records: 12, page: 2, total: new(int64(40)), number: 2, shown: 12, counts: 1, windows: []Window{{Offset: 10, Limit: 10}, {Limit: 2, FromEnd: true}}},
		{name: "below the limit", records: 30, page: 1, limit: 50, number: 1, shown: 30, counts: 1, windows: []Window{{Limit: 11}}},
		{name: "past the limit", records: 100, page: 1, limit: 50, number: 1, shown: 51, counts: 1, windows: []Window{{Limit: 11}}},
		{name: "a deep page past the limit", records: 100, page: 8, limit: 50, number: 8, shown: 81, counts: 1, windows: []Window{{Offset: 70, Limit: 11}}},
		{name: "the last page past the limit", records: 100, page: 10, limit: 50, total: new(int64(81)), number: 10, shown: 100, windows: []Window{{Offset: 90, Limit: 11}}},
		{name: "past the end below the limit", records: 30, page: 9, limit: 50, number: 3, shown: 30, counts: 2, windows: []Window{{Offset: 80, Limit: 11}, {Offset: 20, Limit: 10}}},
	} {
		t.Run(c.name, func(t *testing.T) {
			list := &pagedRecords{records: c.records}
			number, total, err := list.page(c.page, c.total, c.limit, !c.oneWay).Get(t.Context())
			if err != nil || number != c.number || total != c.shown {
				t.Errorf("the page is %d of a list of %d, %v", number, total, err)
			}
			if list.counts != c.counts {
				t.Errorf("the list was counted %d times, want %d", list.counts, c.counts)
			}
			if !slices.Equal(list.windows, c.windows) {
				t.Errorf("the page read %v, want %v", list.windows, c.windows)
			}
		})
	}
}

func TestAnOrderByColumnsAloneReadsFromItsEnd(t *testing.T) {
	terms := dispatches().order(db.Postgres, ParseQuery("", dispatches()), "id", Totals{})
	backward, ok := reversed(terms)
	if !ok {
		t.Fatal("the default order reads one way alone")
	}
	for i, term := range backward {
		if term.descending == terms[i].descending {
			t.Errorf("%s reads the same way from the end", term.sql+term.column)
		}
		if terms[i].nulls == "nulls last" && term.nulls != "nulls first" {
			t.Errorf("%s leaves the missing values at its end: %q", term.sql, term.nulls)
		}
	}
	for name, term := range map[string]orderTerm{
		"a count": {count: "Replies"}, "a group's labels": {column: "stage", values: []any{"draft"}},
		"a function": {named: func(query rows.Rows, _ bool) rows.Rows { return query }},
	} {
		if _, ok := reversed(append(slices.Clone(terms), term)); ok {
			t.Errorf("%s reads from its end", name)
		}
	}
}
