package fulltext

import (
	"slices"
	"strings"
	"testing"

	"go.laravel.com/db"
)

func TestAFullTextQueryRequiresEachTermAsAPhrase(t *testing.T) {
	search := []string{"rust release", "notes", `say "hi"`, `""`}
	if got, want := Postgres(search), `"rust release" "notes" "say hi"`; got != want {
		t.Errorf("Postgres = %s, want %s", got, want)
	}
	if got, want := FTS5([]string{"title", "content"}, search), `{title content} : ("rust release" "notes" "say hi")`; got != want {
		t.Errorf("FTS5 = %s, want %s", got, want)
	}
	if got, unindexed := MySQL(search); got != `+"rust release" +"notes" +"say hi"` || len(unindexed) > 0 {
		t.Errorf("MySQL = %s and %q", got, unindexed)
	}
}

func TestMySQLLooksForTheTermsThatItsIndexLeavesOutInTheText(t *testing.T) {
	for _, c := range []struct {
		search    []string
		query     string
		unindexed []string
	}{
		{[]string{"The", "Phở", "release"}, `+"Phở" +"release"`, nil},
		{[]string{"go", "release"}, `+"release"`, []string{"go"}},
		{[]string{"rust", "1.92"}, `+"rust"`, []string{"1.92"}},
		{[]string{"in practice", "node.js"}, `+"in practice" +"node.js"`, nil},
		{[]string{"c++"}, "", []string{"c++"}},
		{[]string{"1.92"}, "", []string{"1.92"}},
		{[]string{"the", "go"}, "", []string{"go"}},
		{[]string{"la", "in the"}, "", []string{"la", "in the"}},
		{[]string{strings.Repeat("a", 85)}, "", []string{strings.Repeat("a", 85)}},
		{[]string{`""`}, "", nil},
	} {
		if query, unindexed := MySQL(c.search); query != c.query || !slices.Equal(unindexed, c.unindexed) {
			t.Errorf("MySQL(%q) = %s and %q, want %s and %q", c.search, query, unindexed, c.query, c.unindexed)
		}
	}
}

func TestFTS5MatchesNothingWithoutAColumnOrAWord(t *testing.T) {
	if got := FTS5(nil, []string{"rust"}); got != "" {
		t.Errorf("FTS5 without columns = %q", got)
	}
	if got := FTS5([]string{"title"}, []string{`""`}); got != "" {
		t.Errorf("FTS5 without words = %q", got)
	}
}

func TestAScoreReadsTheColumnsOfTheIndex(t *testing.T) {
	columns := []string{"posts.title", "posts.content"}
	for _, c := range []struct {
		dialect  db.Dialect
		language string
		want     string
	}{
		{db.Postgres, "", `ts_rank(to_tsvector('english', coalesce("posts"."title", '')) || to_tsvector('english', coalesce("posts"."content", '')), websearch_to_tsquery('english', ?))`},
		{db.Postgres, "simple", `ts_rank(to_tsvector('simple', coalesce("posts"."title", '')) || to_tsvector('simple', coalesce("posts"."content", '')), websearch_to_tsquery('simple', ?))`},
		{db.MySQL, "", "match (`posts`.`title`, `posts`.`content`) against (? in boolean mode)"},
	} {
		if got := Score(c.dialect, columns, c.language); got != c.want {
			t.Errorf("%s, %q: %s, not %s", c.dialect, c.language, got, c.want)
		}
	}
}

func TestAStoredVectorMatchesAndScoresWithoutParsingTheText(t *testing.T) {
	const query = `websearch_to_tsquery(cast(cast(? as text) as regconfig), ?)`
	if got, want := VectorMatch(db.Postgres, "posts"), `"posts"."search_vector" @@ `+query; got != want {
		t.Errorf("the match is %s, not %s", got, want)
	}
	if got, want := VectorScore(db.Postgres, "posts"), `ts_rank("posts"."search_vector", `+query+`)`; got != want {
		t.Errorf("the score is %s, not %s", got, want)
	}
}
