package dialect_test

import (
	"strings"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/schema"
)

func TestAPatternMatchesTheUsersTextLiterally(t *testing.T) {
	for term, want := range map[string]string{
		"rust":     "%rust%",
		"100%":     "%100!%%",
		"snake_ca": "%snake!_ca%",
		"wow!":     "%wow!!%",
	} {
		if got := dialect.Pattern(term); got != want {
			t.Errorf("the pattern of %q is %q, not %q", term, got, want)
		}
	}
}

func TestEachEngineFoldsCaseAndAccentsOrMatchesTheExactText(t *testing.T) {
	for _, c := range []struct {
		dialect db.Dialect
		folded  bool
		clause  string
		value   any
	}{
		{db.Postgres, true, `unaccent(cast("title" as text)) ilike unaccent(?) escape '!'`, "%pho!_%"},
		{db.Postgres, false, `cast("title" as text) like ? escape '!'`, "%pho!_%"},
		{db.MySQL, true, "`title` collate utf8mb4_0900_ai_ci like ? escape '!'", "%pho!_%"},
		{db.MariaDB, true, "`title` collate utf8mb4_uca1400_ai_ci like ? escape '!'", "%pho!_%"},
		{db.MySQL, false, "`title` like ? collate utf8mb4_bin escape '!'", "%pho!_%"},
		{db.MariaDB, false, "`title` like ? collate utf8mb4_bin escape '!'", "%pho!_%"},
		{db.SQLite, true, `"title" like ? escape '!'`, "%pho!_%"},
		{db.SQLite, false, `instr("title", ?) > 0`, "pho_"},
	} {
		clause, value := dialect.Contains(c.dialect, "title", "pho_", c.folded)
		if clause != c.clause || value != c.value {
			t.Errorf("%s, folded %v: %s with %v, not %s with %v", c.dialect, c.folded, clause, value, c.clause, c.value)
		}
	}
}

func TestATrigramSearchFoldsThroughTheIndexedFunctionOnPostgreSQLAlone(t *testing.T) {
	clause, value := dialect.Trigram(db.Postgres, "email", "lan_", true)
	if want := `immutable_unaccent("email") ilike immutable_unaccent(?) escape '!'`; clause != want || value != "%lan!_%" {
		t.Errorf("PostgreSQL: %s with %v", clause, value)
	}
	for _, d := range []db.Dialect{db.MySQL, db.MariaDB, db.SQLite} {
		for _, folded := range []bool{true, false} {
			clause, value := dialect.Trigram(d, "email", "lan_", folded)
			contains, pattern := dialect.Contains(d, "email", "lan_", folded)
			if clause != contains || value != pattern {
				t.Errorf("%s, folded %v: %s, not Contains' %s", d, folded, clause, contains)
			}
		}
	}
	if clause, _ := dialect.Trigram(db.Postgres, "code", "x", false); !strings.HasPrefix(clause, "cast(") {
		t.Errorf("an exact match on PostgreSQL is %s", clause)
	}
}

func TestTheNullsKeyPutsTheRecordsWithoutAValueLastOrFirst(t *testing.T) {
	if got, want := dialect.NullsKey(db.MySQL, "posts.published_at", false), "case when `posts`.`published_at` is null then 1 else 0 end"; got != want {
		t.Errorf("nulls last: %s, not %s", got, want)
	}
	if got, want := dialect.NullsKey(db.Postgres, "issues.sends", true), `case when "issues"."sends" is null then 0 else 1 end`; got != want {
		t.Errorf("nulls first: %s, not %s", got, want)
	}
}

func TestEachEngineSortsTextInItsCollation(t *testing.T) {
	for _, c := range []struct {
		dialect db.Dialect
		binary  bool
		want    string
	}{
		{db.Postgres, false, `"title"`},
		{db.Postgres, true, `"title" collate "C"`},
		{db.MySQL, false, "`title`"},
		{db.MySQL, true, "`title` collate utf8mb4_bin"},
		{db.MariaDB, true, "`title` collate utf8mb4_bin"},
		{db.SQLite, false, `"title" collate nocase`},
		{db.SQLite, true, `"title"`},
	} {
		if got := dialect.Collated(c.dialect, "title", c.binary); got != c.want {
			t.Errorf("%s, binary %v: %s, not %s", c.dialect, c.binary, got, c.want)
		}
	}
}

func TestEachEngineKeysABucketAsParseBucketReadsIt(t *testing.T) {
	for _, c := range []struct {
		dialect db.Dialect
		want    string
	}{
		{db.Postgres, `to_char(created_at, 'YYYY-MM')`},
		{db.MySQL, `date_format(created_at, '%Y-%m')`},
		{db.MariaDB, `date_format(created_at, '%Y-%m')`},
		{db.SQLite, `strftime('%Y-%m', created_at)`},
	} {
		if got := dialect.Bucket(c.dialect, schema.IntervalMonth, "created_at"); got != c.want {
			t.Errorf("%s: %s, not %s", c.dialect, got, c.want)
		}
	}
	start, err := dialect.ParseBucket(schema.IntervalHour, "2026-12-12 09")
	if err != nil || start.Hour() != 9 || start.Day() != 12 || start.Location().String() != "UTC" {
		t.Errorf("the hour's bucket starts at %v, %v", start, err)
	}
}
