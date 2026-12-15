package fulltext

import (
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
	if got, want := MySQL(search), `+"rust release" +"notes" +"say hi"`; got != want {
		t.Errorf("MySQL = %s, want %s", got, want)
	}
}

func TestMySQLRequiresNoWordThatItsIndexLeavesOut(t *testing.T) {
	if got, want := MySQL([]string{"The", "go", "Phở", "release"}), `"The" "go" +"Phở" +"release"`; got != want {
		t.Errorf("MySQL = %s, want %s", got, want)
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
