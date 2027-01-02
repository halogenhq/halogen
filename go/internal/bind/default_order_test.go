package bind

import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/schema"
)

func indexOf(d db.Dialect, parts ...orderPart) orderIndex {
	for i, part := range parts {
		parts[i] = newOrderPart(d, part.sql, part.descending)
	}

	return orderIndex{name: "dispatches_order", parts: parts}
}

func TestTheMissingIndexHoldsTheScopeTheOrderAndTheKey(t *testing.T) {
	for d, want := range map[db.Dialect]string{
		db.Postgres: "publication_id, stage, published_at desc nulls last, id desc",
		db.MySQL:    "publication_id, stage, published_at desc, id desc",
		db.MariaDB:  "publication_id, stage, published_at desc, id desc",
		db.SQLite:   "publication_id, stage, published_at desc, id desc",
	} {
		order := dispatches().defaultOrder(d, "id", "")
		order.indexes = []orderIndex{indexOf(d, orderPart{sql: "publication_id"}, orderPart{sql: "stage"})}
		if got := order.MissingIndex([]string{"publication_id"}); got != want {
			t.Errorf("%v misses %q, want %q", d, got, want)
		}
	}
}

func TestAnIndexIsReadForwardAndBackwardBehindTheScope(t *testing.T) {
	for _, d := range []db.Dialect{db.Postgres, db.MySQL, db.MariaDB, db.SQLite} {
		for _, c := range []struct {
			name                          string
			stage, publishedAt, key, read bool
		}{
			{name: "forward", publishedAt: true, key: true, read: true},
			{name: "backward", stage: true, read: true},
			{name: "another direction"},
		} {
			index := indexOf(d, orderPart{sql: "publication_id"}, orderPart{sql: "stage", descending: c.stage},
				orderPart{sql: "published_at", descending: c.publishedAt}, orderPart{sql: "id", descending: c.key})
			// The list puts the posts without a date last on every engine.
			index.parts[2].nullsFirst = !c.publishedAt
			order := dispatches().defaultOrder(d, "id", "")
			order.indexes = []orderIndex{index}
			if read := order.MissingIndex([]string{"publication_id"}) == ""; read != c.read {
				t.Errorf("%v reads the index %s: %v", d, c.name, read)
			}
			if order.MissingIndex([]string{"user_id"}) == "" {
				t.Errorf("%v reads the index of another scope", d)
			}
		}
	}
}

func TestAPartialIndexHoldsTheListThatKeepsToItsRows(t *testing.T) {
	order := dispatches().defaultOrder(db.Postgres, "id", "deleted_at")
	index := orderIndex{parts: order.terms}
	for predicate, read := range map[string]bool{"": true, "deleted_at is null": true, "archived_at is null": false} {
		index.predicate = predicate
		order.indexes = []orderIndex{index}
		if got := order.MissingIndex(nil) == ""; got != read {
			t.Errorf("the index where %q is read: %v", predicate, got)
		}
	}
}

func TestOnlyPostgreSQLNeedsTheKeyInAnIndex(t *testing.T) {
	table := dispatches()
	table.Schema.DefaultSortThen = nil
	for _, d := range []db.Dialect{db.Postgres, db.MySQL, db.MariaDB, db.SQLite} {
		order := table.defaultOrder(d, "id", "")
		order.indexes = []orderIndex{indexOf(d, orderPart{sql: "stage"})}
		if missing := order.MissingIndex(nil); (missing != "") != (d == db.Postgres) {
			t.Errorf("%v misses %q", d, missing)
		}
		order.indexes[0].unique = true
		if missing := order.MissingIndex(nil); missing != "" {
			t.Errorf("%v misses %q beside a unique index, which leaves no ties", d, missing)
		}
	}
}

func TestMariaDBIsAskedForNoIndexOnAnExpression(t *testing.T) {
	table := dispatches()
	table.Schema.DefaultSort, table.Schema.DefaultSortThen = &schema.DefaultSort{Column: "published_at"}, nil
	for d, want := range map[db.Dialect]string{
		db.Postgres: "published_at, id",
		db.MySQL:    "(published_at is null), published_at, id",
		db.MariaDB:  "",
		db.SQLite:   "published_at, id",
	} {
		if got := table.defaultOrder(d, "id", "").MissingIndex(nil); got != want {
			t.Errorf("%v misses %q, want %q", d, got, want)
		}
	}
}

func TestABinaryOrderIsSpelledAsTheQueryWritesIt(t *testing.T) {
	table := dispatches()
	table.Schema.DefaultSort, table.Schema.DefaultSortThen = &schema.DefaultSort{Column: "title"}, nil
	table.Text, table.Binary = []string{"title"}, []string{"title"}
	for d, want := range map[db.Dialect]string{
		db.Postgres: `(title collate "C"), id`,
		db.MySQL:    "(convert(title using utf8mb4) collate utf8mb4_bin), id",
	} {
		if got := table.defaultOrder(d, "id", "").MissingIndex(nil); got != want {
			t.Errorf("%v misses %q, want %q", d, got, want)
		}
	}
}

func TestTheKeysOwnOrderAndATotalsNeedNoIndex(t *testing.T) {
	byKey := dispatches()
	byKey.Schema.DefaultSort, byKey.Schema.DefaultSortThen = nil, nil
	byCount := dispatches()
	byCount.Schema.DefaultSort = &schema.DefaultSort{Column: "replies_count"}
	byCount.Counts = map[string]string{"replies_count": "Replies"}
	bySum := dispatches()
	bySum.Schema.DefaultSort = &schema.DefaultSort{Column: "replies_sum_words"}
	bySum.Aggregates = []Aggregate{{Fn: "sum", Column: "words", Field: Field{Column: "replies_sum_words"}}}
	for _, table := range []*Table{byKey, byCount, bySum} {
		if order := table.defaultOrder(db.Postgres, "id", ""); order != nil {
			t.Errorf("the order is %v", order.terms)
		}
	}
}
