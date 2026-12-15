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
		Sortable:   []string{"id", "title"},
		Searchable: []string{"title"},
		SearchMode: schema.SearchModeFullText,
		FullText:   []string{"title"},
		Groups:     []Group{{Name: "stage", Column: "stage"}},
	}
}

func orderOf(t *testing.T, d db.Dialect, query schema.TableQuery) []string {
	t.Helper()
	terms, _ := dispatches().order(d, query, "id", nil)
	order := make([]string, len(terms))
	for i, term := range terms {
		order[i] = term.sql + term.column
		if term.descending {
			order[i] += " desc"
		}
	}

	return order
}

func TestAFullTextSearchOrdersWhatItsIndexMissesByTheDefaultSort(t *testing.T) {
	search := "rust"
	const unscored = `case when "halogen_ranked"."halogen_ranked_score" is null then 1 else 0 end`
	score := "halogen_ranked.halogen_ranked_score"
	for _, c := range []struct {
		name    string
		dialect db.Dialect
		query   schema.TableQuery
		want    []string
	}{
		{
			"by relevance", db.Postgres, schema.TableQuery{Search: &search},
			[]string{unscored, score + " desc", "dispatches.stage", "dispatches.published_at desc", "id desc"},
		},
		{
			"by SQLite's rank, which is lower the more relevant", db.SQLite, schema.TableQuery{Search: &search},
			[]string{unscored, score, "dispatches.stage", "dispatches.published_at desc", "id desc"},
		},
		{
			"in a group", db.Postgres, schema.TableQuery{Search: &search, Group: &schema.SortLevel{Name: "stage", Descending: true}},
			[]string{
				"dispatches.stage desc", unscored, score + " desc",
				"dispatches.stage", "dispatches.published_at desc", "id desc",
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

func TestOnlyAFullTextSearchReadsScores(t *testing.T) {
	search, optional := "rust", "the of"
	table := dispatches()
	if _, scores := table.order(db.Postgres, schema.TableQuery{Search: &search}, "id", nil); scores == nil {
		t.Error("a full-text search reads no scores")
	}
	if _, scores := table.order(db.MySQL, schema.TableQuery{Search: &optional}, "id", nil); scores == nil {
		t.Error("a search of words that MySQL's index may hold reads no scores")
	}
	table.SearchMode = schema.SearchModeContains
	if _, scores := table.order(db.Postgres, schema.TableQuery{Search: &search}, "id", nil); scores != nil {
		t.Error("a search of what the columns contain reads scores")
	}
}

func TestASearchReadsEachIndexAlone(t *testing.T) {
	searched := dispatches().Searched()
	index := []match{{clause: "in the index"}}
	writer, key := match{column: "dispatches.user_id"}, match{column: "dispatches.id"}

	t.Run("the index alone", func(t *testing.T) {
		for _, elsewhere := range [][][]match{{nil}, {{writer}, nil}} {
			found := searched.found([][]match{index}, elsewhere)
			if len(found) != 1 || found[0].clause != "in the index" {
				t.Errorf("a word found nowhere else searches %+v", found)
			}
		}
	})
	t.Run("the keys of each", func(t *testing.T) {
		found := searched.found([][]match{index}, [][]match{{writer, key}})
		if _, ok := found[0].values.(*db.Query); len(found) != 1 || found[0].column != "dispatches.id" || !ok {
			t.Errorf("a writer's name searches %+v", found)
		}
	})
	t.Run("every word of a writer's name", func(t *testing.T) {
		found := searched.found(nil, [][]match{{writer}, {writer}})
		if len(found) != 2 || found[0].column != "dispatches.user_id" || found[1].column != "dispatches.user_id" {
			t.Errorf("a name of two words searches %+v", found)
		}
	})
	t.Run("nothing", func(t *testing.T) {
		if found := searched.found(nil, [][]match{nil}); len(found) != 1 || found[0].clause != "1 = 0" {
			t.Errorf("words that nothing holds search %+v", found)
		}
	})
}
