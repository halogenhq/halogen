package bind

import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/dialect"
)

func TestARelatedColumnsSortComparesItsTextInTheColumnsCollation(t *testing.T) {
	writer := RelatedColumn{Relation: "writer", Table: "users", Key: "id", Owner: "stories", ForeignKey: "writer_id", Column: "name", Text: true}
	table := &Table{Binary: []string{"writer__name"}, NullsFirst: []string{"writer__name"}}
	if o := table.relatedOrdering("writer__name", writer); !o.text || !o.binary || !o.nullsFirst {
		t.Errorf("the sort by the writer's name orders %+v", o)
	}
	if o := (&Table{}).relatedOrdering("writer__name", writer); !o.text || o.binary || o.nullsFirst {
		t.Errorf("a default sort by the writer's name orders %+v", o)
	}

	for _, c := range []struct {
		dialect db.Dialect
		binary  bool
		want    string
	}{
		{db.Postgres, true, `(select "halogen_related"."name" from "users" as "halogen_related" where "halogen_related"."id" = "stories"."writer_id") collate "C"`},
		{db.MySQL, true, "(select `halogen_related`.`name` from `users` as `halogen_related` where `halogen_related`.`id` = `stories`.`writer_id`) collate utf8mb4_bin"},
		{db.SQLite, false, `(select "halogen_related"."name" from "users" as "halogen_related" where "halogen_related"."id" = "stories"."writer_id") collate nocase`},
	} {
		if got := dialect.Collate(c.dialect, writer.valueSQL(c.dialect), c.binary); got != c.want {
			t.Errorf("%s, binary %v: %s, not %s", c.dialect, c.binary, got, c.want)
		}
	}
}
