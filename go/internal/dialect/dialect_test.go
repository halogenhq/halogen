package dialect_test

import (
	"slices"
	"strings"
	"testing"
	"time"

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

func TestEachEngineReadsALocalesTextOutOfAJSONColumnAsItsManualWordsIt(t *testing.T) {
	for d, want := range map[db.Dialect]string{
		db.Postgres: `("products"."summary" ->> 'pt-BR')`,
		db.MySQL:    "(case when json_type(json_extract(`products`.`summary`, '$.\"pt-BR\"')) <> 'NULL' then json_unquote(json_extract(`products`.`summary`, '$.\"pt-BR\"')) end)",
		db.SQLite:   `json_extract("products"."summary", '$."pt-BR"')`,
	} {
		if got := dialect.JSONText(d, "products.summary", "pt-BR"); got != want {
			t.Errorf("%s reads %s, not %s", d, got, want)
		}
	}
	text := dialect.JSONText(db.MySQL, "summary", "vi")
	if got, want := dialect.CollateJSONText(db.MySQL, text, false), text+" collate utf8mb4_0900_ai_ci"; got != want {
		t.Errorf("MySQL orders a translation's text as %s, not %s", got, want)
	}
	if got, want := dialect.Untranslated(db.SQLite, "summary", "vi"), `coalesce(trim(json_extract("summary", '$."vi"')), '') = ''`; got != want {
		t.Errorf("a missing translation is %s, not %s", got, want)
	}
	clause, value := dialect.ContainsText(db.Postgres, `("summary" ->> 'vi')`, "100%", true)
	if clause != `unaccent(("summary" ->> 'vi')) ilike unaccent(?) escape '!'` || value != "%100!%%" {
		t.Errorf("a translation's search is %s with %v", clause, value)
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
		{db.MySQL, true, "convert(`title` using utf8mb4) collate utf8mb4_0900_ai_ci like ? escape '!'", "%pho!_%"},
		{db.MariaDB, true, "convert(`title` using utf8mb4) collate utf8mb4_uca1400_ai_ci like ? escape '!'", "%pho!_%"},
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
	clause, value := dialect.Trigram(db.Postgres, "email", "lan_", true, dialect.Within)
	if want := `immutable_unaccent("email") ilike immutable_unaccent(?) escape '!'`; clause != want || value != "%lan!_%" {
		t.Errorf("PostgreSQL: %s with %v", clause, value)
	}
	for _, d := range []db.Dialect{db.MySQL, db.MariaDB, db.SQLite} {
		for _, folded := range []bool{true, false} {
			clause, value := dialect.Trigram(d, "email", "lan_", folded, dialect.Within)
			contains, pattern := dialect.Contains(d, "email", "lan_", folded)
			if clause != contains || value != pattern {
				t.Errorf("%s, folded %v: %s, not Contains' %s", d, folded, clause, contains)
			}
		}
	}
	if clause, _ := dialect.Trigram(db.Postgres, "code", "x", false, dialect.Within); !strings.HasPrefix(clause, "cast(") {
		t.Errorf("an exact match on PostgreSQL is %s", clause)
	}
}

func TestEachEngineHasAnEndOfItsOwnForTheRowsWithoutAValue(t *testing.T) {
	for d, places := range map[db.Dialect]bool{db.Postgres: true, db.SQLite: true, db.MySQL: false, db.MariaDB: false} {
		if up, down := dialect.NullsFirst(d, false), dialect.NullsFirst(d, true); up != (d != db.Postgres) || down != (d == db.Postgres) {
			t.Errorf("%s puts them first going up %v, and going down %v", d, up, down)
		}
		if dialect.PlacesNulls(d) != places {
			t.Errorf("%s takes nulls first and nulls last: %v", d, !places)
		}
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
		{db.MySQL, true, "convert(`title` using utf8mb4) collate utf8mb4_bin"},
		{db.MariaDB, true, "convert(`title` using utf8mb4) collate utf8mb4_bin"},
		{db.SQLite, false, `"title" collate nocase`},
		{db.SQLite, true, `"title"`},
	} {
		if got := dialect.Collated(c.dialect, "title", c.binary); got != c.want {
			t.Errorf("%s, binary %v: %s, not %s", c.dialect, c.binary, got, c.want)
		}
	}
}

func TestEachEngineKeysABucketByTheOffsetOfItsStretch(t *testing.T) {
	change := time.Date(2026, time.March, 8, 7, 0, 0, 0, time.UTC)
	winter, summer := dialect.Stretch{Until: change, Offset: -18000}, dialect.Stretch{Until: change.AddDate(0, 1, 0), Offset: -14400}
	for _, c := range []struct {
		dialect                   db.Dialect
		plain, shifted, byStretch string
	}{
		{
			db.Postgres, `to_char(at, 'YYYY-MM')`, `to_char(at + interval '-18000 seconds', 'YYYY-MM')`,
			`to_char(at + case when at < ? then interval '-18000 seconds' else interval '-14400 seconds' end, 'YYYY-MM')`,
		},
		{
			db.MySQL, `date_format(at, '%Y-%m')`, `date_format(at + interval (-18000) second, '%Y-%m')`,
			`date_format(at + interval (case when at < ? then -18000 else -14400 end) second, '%Y-%m')`,
		},
		{
			db.MariaDB, `date_format(at, '%Y-%m')`, `date_format(at + interval (-18000) second, '%Y-%m')`,
			`date_format(at + interval (case when at < ? then -18000 else -14400 end) second, '%Y-%m')`,
		},
		{
			db.SQLite, `strftime('%Y-%m', at)`, `strftime('%Y-%m', at, '-18000 seconds')`,
			`strftime('%Y-%m', at, case when at < ? then '-18000 seconds' else '-14400 seconds' end)`,
		},
	} {
		for _, k := range []struct {
			stretches []dialect.Stretch
			want      string
			args      []any
		}{{nil, c.plain, nil}, {[]dialect.Stretch{winter}, c.shifted, nil}, {[]dialect.Stretch{winter, summer}, c.byStretch, []any{change}}} {
			got, args := dialect.Bucket(c.dialect, schema.IntervalMonth, "at", k.stretches)
			if got != k.want || !slices.Equal(args, k.args) {
				t.Errorf("%s: %s with %v, not %s with %v", c.dialect, got, args, k.want, k.args)
			}
		}
	}
}

func TestABucketsKeyIsReadInUTC(t *testing.T) {
	start, err := dialect.ParseBucket(schema.IntervalHour, "2026-12-12 09")
	if err != nil || start.Hour() != 9 || start.Day() != 12 || start.Location().String() != "UTC" {
		t.Errorf("the hour's bucket starts at %v, %v", start, err)
	}
}

func TestAnUnsignedBoundPastAnInt64IsWholeWhereAColumnHoldsIt(t *testing.T) {
	for _, d := range []db.Dialect{db.MySQL, db.MariaDB} {
		if clause, ok := dialect.UnsignedWhole(d, "ledgers.total", ">="); !ok || clause != "`ledgers`.`total` >= cast(? as unsigned)" {
			t.Errorf("%s compares it by %q, %t", d, clause, ok)
		}
	}
	for _, d := range []db.Dialect{db.Postgres, db.SQLite} {
		if clause, ok := dialect.UnsignedWhole(d, "total", ">="); ok {
			t.Errorf("%s compares it by %q", d, clause)
		}
	}
}

func TestAMatchAtItsPlaceEscapesTheTermAsAContainedOneDoes(t *testing.T) {
	for _, c := range []struct {
		dialect db.Dialect
		folded  bool
		place   dialect.Place
		clause  string
		value   any
	}{
		{db.Postgres, true, dialect.Entirely, `unaccent(cast("name" as text)) ilike unaccent(?) escape '!'`, "50!%"},
		{db.MariaDB, true, dialect.AtStart, "convert(`name` using utf8mb4) collate utf8mb4_uca1400_ai_ci like ? escape '!'", "50!%%"},
		{db.SQLite, false, dialect.AtStart, `instr("name", ?) = 1`, "50%"},
		{db.SQLite, false, dialect.Entirely, `cast("name" as text) = ? collate binary`, "50%"},
	} {
		if clause, value := dialect.Matches(c.dialect, "name", "50%", c.folded, c.place); clause != c.clause || value != c.value {
			t.Errorf("%s matches by %s with %v, not %s with %v", c.dialect, clause, value, c.clause, c.value)
		}
	}
}
