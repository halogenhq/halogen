package fulltext

import "testing"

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
