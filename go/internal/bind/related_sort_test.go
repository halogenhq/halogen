package bind

import (
	"reflect"
	"slices"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/schema"
)

func storiesByWriter() *Table {
	writer := RelatedColumn{Relation: "writer", Table: "users", Key: "id", Owner: "stories", ForeignKey: "writer_id", Column: "name", Text: true}

	return &Table{
		Related: map[string]RelatedColumn{"writer__name": writer},
		Groups:  []Group{{Name: "writer", Column: "writer_id", Related: &writer}},
	}
}

func TestARelatedColumnsSortComparesItsTextInTheColumnsCollation(t *testing.T) {
	table := storiesByWriter()
	if o := table.relatedOrdering("writer__name", table.Related["writer__name"]); !o.text || o.binary || o.nullsFirst {
		t.Errorf("a default sort by the writer's name orders %+v", o)
	}
	table.Binary, table.NullsFirst = []string{"writer__name"}, []string{"writer__name"}
	if o := table.relatedOrdering("writer__name", table.Related["writer__name"]); !o.text || !o.binary || !o.nullsFirst {
		t.Errorf("the sort by the writer's name orders %+v", o)
	}

	for _, c := range []struct {
		dialect db.Dialect
		binary  bool
		want    string
	}{
		{db.Postgres, true, `"writer__name"."halogen_related_value" collate "C"`},
		{db.MySQL, true, "convert(`writer__name`.`halogen_related_value` using utf8mb4) collate utf8mb4_bin"},
		{db.SQLite, false, `"writer__name"."halogen_related_value" collate nocase`},
	} {
		terms := relatedTerms(c.dialect, table.Related["writer__name"], "", ordering{text: true, binary: c.binary}, false)
		if len(terms) != 1 || terms[0].sql != c.want {
			t.Errorf("%s, binary %v: %+v, not %s", c.dialect, c.binary, terms, c.want)
		}
	}
}

// As in a list grouped by the writer and sorted by the writer's name.
func TestARelatedColumnIsJoinedOnceWhateverReadsIt(t *testing.T) {
	table := storiesByWriter()
	for _, d := range []db.Dialect{db.Postgres, db.MySQL, db.SQLite} {
		terms := relatedTerms(d, *table.Groups[0].Related, "", ordering{nullable: true, text: true}, true)
		terms = append(terms, table.sortTerms(d, schema.SortLevel{Name: "writer__name"}, "", Totals{})...)
		var joins []orderJoin
		for _, term := range terms {
			if len(term.joins) != 1 {
				t.Fatalf("%s orders by %+v, which reads no join", d, term)
			}
			joins = append(joins, orderJoin{alias: term.joins[0].alias, key: term.joins[0].key, column: term.joins[0].column})
		}
		joins = slices.Compact(joins)
		want := orderJoin{alias: "writer__name", key: "halogen_related_key", column: "stories.writer_id"}
		if len(joins) != 1 || joins[0] != want {
			t.Errorf("%s joins %+v, not %+v", d, joins, want)
		}
		if _, ok := joined(db.Table("stories"), terms); !ok {
			t.Errorf("%s joins nothing", d)
		}
	}
}

func TestAListByARelatedColumnAlsoReadsFromItsEnd(t *testing.T) {
	terms := relatedTerms(db.Postgres, storiesByWriter().Related["writer__name"], "", ordering{nullable: true}, true)
	backward, ok := reversed(terms)
	if !ok || backward[0].descending || backward[0].nulls != "nulls first" || !slices.Equal(backward[0].joins, terms[0].joins) {
		t.Errorf("the writers from the end are %+v", backward)
	}
}

// A cursor's framework pages by columns, so the term is the joined value's column, which the boot keeps from NULL.
func TestACursorSortsByARelatedColumnsJoinedValueAsAColumn(t *testing.T) {
	table := storiesByWriter()
	table.Cursor = true
	terms := table.sortTerms(db.MySQL, schema.SortLevel{Name: "writer__name", Descending: true}, "", Totals{})
	if len(terms) != 1 || terms[0].column != "writer__name.halogen_related_value" || terms[0].sql != "" || !terms[0].descending || len(terms[0].joins) != 1 {
		t.Fatalf("a cursor sorts by the writer's name with %+v", terms)
	}
	if _, ok := joined(db.Table("stories"), terms); !ok {
		t.Error("the cursor's keys join no writer")
	}
}

func paidWriters() *Table {
	posts := func(fn, column string, field reflect.Type) Aggregate {
		return Aggregate{
			Fn: fn, Column: column, Field: Field{Column: "posts_" + fn + "_" + column, Type: field},
			reach: RelatedColumn{Relation: "posts", Table: "posts", Key: "user_id", Owner: "users", ForeignKey: "id", Column: column},
		}
	}

	return &Table{Model: reflect.TypeFor[struct{}](), Aggregates: []Aggregate{
		posts("sum", "fee", reflect.TypeFor[*int64]()), posts("avg", "minutes", reflect.TypeFor[*float64]()), posts("max", "title", reflect.TypeFor[*string]()),
	}}
}

// A sum of nothing is 0. The other totals of nothing have no value, which comes last unless the column says otherwise.
func TestAListSortsByATotalOfItsRelatedRecords(t *testing.T) {
	table := paidWriters()
	for _, c := range []struct {
		dialect    db.Dialect
		name       string
		descending bool
		want       []orderTerm
	}{
		{db.Postgres, "posts_sum_fee", true, []orderTerm{{sql: `coalesce("posts_sum_fee"."halogen_related_value", 0)`, descending: true}}},
		{db.Postgres, "posts_avg_minutes", true, []orderTerm{{sql: `"posts_avg_minutes"."halogen_related_value"`, descending: true, nullable: true, nulls: "nulls last"}}},
		{db.SQLite, "posts_max_title", false, []orderTerm{{sql: `"posts_max_title"."halogen_related_value" collate nocase`, nullable: true, nulls: "nulls last"}}},
		{db.MySQL, "posts_avg_minutes", false, []orderTerm{
			{sql: "(`posts_avg_minutes`.`halogen_related_value` is null)"}, {sql: "`posts_avg_minutes`.`halogen_related_value`", nullable: true},
		}},
	} {
		related := map[string]*db.Query{c.name: db.Table("posts").WhereNull("deleted_at")}
		terms := table.sortTerms(c.dialect, schema.SortLevel{Name: c.name, Descending: c.descending}, "", Totals{Related: related})
		if _, ok := joined(db.Table("users"), terms); !ok || terms[0].joins[0].alias != c.name || terms[0].joins[0].column != "users.id" {
			t.Errorf("%s joins %+v", c.name, terms[0].joins)
		}
		for i := range terms {
			terms[i].joins = nil
		}
		if !reflect.DeepEqual(terms, c.want) {
			t.Errorf("%s by %s: %+v, not %+v", c.dialect, c.name, terms, c.want)
		}
	}
}
