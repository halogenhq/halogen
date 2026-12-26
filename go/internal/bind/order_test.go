package bind

import (
	"reflect"
	"slices"
	"testing"
	"time"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/schema"
)

type dispatch struct {
	ID          int64      `json:"id"`
	Title       string     `json:"title"`
	Stage       string     `json:"stage"`
	PublishedAt *time.Time `json:"published_at"`
}

// Its searches find the titles in full, and the writers by name.
func dispatches() *Table {
	return &Table{
		Schema: schema.Table{
			DefaultSort:     &schema.DefaultSort{Column: "stage"},
			DefaultSortThen: []schema.DefaultSort{{Column: "published_at", Descending: true}},
		},
		Model:      reflect.TypeFor[dispatch](),
		Nullable:   []string{"published_at"},
		Sortable:   []string{"id", "title"},
		Searchable: []string{"title"},
		SearchMode: schema.SearchModeFullText,
		FullText:   []string{"title"},
		Groups:     []Group{{Name: "stage", Column: "stage"}},
		PageSizes:  []int{25},
	}
}

func orderOf(t *testing.T, d db.Dialect, query schema.TableQuery) []string {
	t.Helper()
	terms := dispatches().order(d, query, "id", Totals{})
	order := make([]string, len(terms))
	for i, term := range terms {
		order[i] = term.sql + term.column
		if term.descending {
			order[i] += " desc"
		}
		if term.nulls != "" {
			order[i] += " " + term.nulls
		}
	}

	return order
}

func TestAFullTextSearchOrdersWhatItsIndexMissesByTheDefaultSort(t *testing.T) {
	search := "rust"
	const score = `"halogen_ranked"."halogen_ranked_score"`
	for _, c := range []struct {
		name    string
		dialect db.Dialect
		query   schema.TableQuery
		want    []string
	}{
		{
			"by relevance", db.Postgres, schema.TableQuery{Search: &search},
			[]string{score + " desc nulls last", "dispatches.stage", `"dispatches"."published_at" desc nulls last`, "id desc"},
		},
		{
			"by SQLite's rank, which is lower the more relevant", db.SQLite, schema.TableQuery{Search: &search},
			[]string{score + " nulls last", "dispatches.stage", `"dispatches"."published_at" desc`, "id desc"},
		},
		{
			"in a group", db.Postgres, schema.TableQuery{Search: &search, Group: &schema.SortLevel{Name: "stage", Descending: true}},
			[]string{
				"dispatches.stage desc", score + " desc nulls last",
				"dispatches.stage", `"dispatches"."published_at" desc nulls last`, "id desc",
			},
		},
		{
			"by the sort that it asks for", db.Postgres,
			schema.TableQuery{Search: &search, Sort: []schema.SortLevel{{Name: "title", Descending: true}}},
			[]string{"dispatches.title desc", "id desc"},
		},
		{
			"without a search, by its group's direction", db.Postgres,
			schema.TableQuery{Group: &schema.SortLevel{Name: "stage", Descending: true}},
			[]string{"dispatches.stage desc", "id desc"},
		},
	} {
		t.Run(c.name, func(t *testing.T) {
			if got := orderOf(t, c.dialect, c.query); !slices.Equal(got, c.want) {
				t.Errorf("the list orders by\n%q, not\n%q", got, c.want)
			}
		})
	}
}

// Only the orders that an index of the engine can't hold say where the missing values go (D41).
func TestASortPutsTheMissingValuesWhereItAsksOnEachEngine(t *testing.T) {
	const name, quoted = `"posts"."sent_at"`, "`posts`.`sent_at`"
	for _, c := range []struct {
		dialect                db.Dialect
		descending, nullsFirst bool
		want                   []orderTerm
	}{
		{db.Postgres, true, false, []orderTerm{{sql: name, nullable: true, descending: true, nulls: "nulls last"}}},
		{db.Postgres, false, false, []orderTerm{{sql: name, nullable: true}}},
		{db.Postgres, false, true, []orderTerm{{sql: name, nullable: true, nulls: "nulls first"}}},
		{db.Postgres, true, true, []orderTerm{{sql: name, nullable: true, descending: true}}},
		{db.SQLite, true, false, []orderTerm{{sql: name, nullable: true, descending: true}}},
		{db.SQLite, false, false, []orderTerm{{sql: name, nullable: true, nulls: "nulls last"}}},
		{db.SQLite, false, true, []orderTerm{{sql: name, nullable: true}}},
		{db.SQLite, true, true, []orderTerm{{sql: name, nullable: true, descending: true, nulls: "nulls first"}}},
		{db.MySQL, true, false, []orderTerm{{sql: quoted, nullable: true, descending: true}}},
		{db.MySQL, false, false, []orderTerm{{sql: "(" + quoted + " is null)"}, {sql: quoted, nullable: true}}},
		{db.MariaDB, false, true, []orderTerm{{sql: quoted, nullable: true}}},
		{db.MariaDB, true, true, []orderTerm{{sql: "(" + quoted + " is null)", descending: true}, {sql: quoted, nullable: true, descending: true}}},
	} {
		got := columnTerms(c.dialect, "posts.sent_at", ordering{nullable: true, nullsFirst: c.nullsFirst}, c.descending)
		if !reflect.DeepEqual(got, c.want) {
			t.Errorf("%s, descending %v, nulls first %v: %+v, not %+v", c.dialect, c.descending, c.nullsFirst, got, c.want)
		}
	}
}

func TestASortComparesAnEnumAsTheDatabaseStoresIt(t *testing.T) {
	table := &Table{Text: []string{"title", "stage"}, Enums: []string{"stage"}, Binary: []string{"code"}}
	if o := table.ordering("stage", "stage"); o.text {
		t.Errorf("a sort by the stage collates it: %+v", o)
	}
	if o := table.ordering("title", "title"); !o.text || o.binary {
		t.Errorf("a sort by the title orders %+v", o)
	}
	if o := table.ordering("code", "stage"); !o.text || !o.binary {
		t.Errorf("a sort by code point orders %+v", o)
	}
}

func TestOnlyAFullTextSearchReadsScores(t *testing.T) {
	search, unindexed := "rust", "the of"
	table := dispatches()
	reads := func(d db.Dialect, search string) bool {
		_, scores := joined(db.Table("dispatches"), table.order(d, schema.TableQuery{Search: &search}, "id", Totals{}))
		return scores
	}
	if !reads(db.Postgres, search) {
		t.Error("a full-text search reads no scores")
	}
	if !reads(db.MySQL, search) || reads(db.MySQL, unindexed) {
		t.Error("a search on MySQL reads scores where its index holds a word, and only there")
	}
	table.SearchMode = schema.SearchModeContains
	if reads(db.Postgres, search) {
		t.Error("a search of what the columns contain reads scores")
	}
}

func TestASearchReadsEachIndexAlone(t *testing.T) {
	searched := dispatches().Searched()
	index := []match{{clause: "in the index"}}
	writer, key := match{column: "dispatches.user_id"}, match{column: "dispatches.id"}

	t.Run("the index alone", func(t *testing.T) {
		for _, elsewhere := range [][][]match{{nil}, {{writer}, nil}} {
			found, _ := searched.found(index, elsewhere, nil)
			if len(found) != 1 || found[0].clause != "in the index" {
				t.Errorf("a word found nowhere else searches %+v", found)
			}
		}
	})
	t.Run("the keys of each", func(t *testing.T) {
		found, _ := searched.found(index, [][]match{{writer, key}}, nil)
		if _, ok := found[0].values.(*db.Query); len(found) != 1 || found[0].column != "dispatches.id" || !ok {
			t.Errorf("a writer's name searches %+v", found)
		}
	})
	t.Run("every word of a writer's name", func(t *testing.T) {
		found, _ := searched.found(nil, [][]match{{writer}, {writer}}, nil)
		if len(found) != 2 || found[0].column != "dispatches.user_id" || found[1].column != "dispatches.user_id" {
			t.Errorf("a name of two words searches %+v", found)
		}
	})
	t.Run("nothing", func(t *testing.T) {
		if found, _ := searched.found(nil, [][]match{nil}, nil); len(found) != 1 || found[0].clause != "1 = 0" {
			t.Errorf("words that nothing holds search %+v", found)
		}
	})
}
