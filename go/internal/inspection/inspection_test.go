package inspection

import (
	"slices"
	"testing"

	"go.laravel.com/db"
)

func posts() Resource {
	return Resource{
		Table:        "posts",
		ModelColumns: []string{"id", "publication_id", "user_id", "title", "slug", "published_at", "featured"},
		Pointers:     []string{"published_at", "featured"},
		RelationKeys: []string{"user_id"},
		Written:      []string{"title", "slug", "published_at", "featured"},
		TenantKey:    "publication_id",
		Unique:       []string{"slug"},
		Sorted:       []string{"title", "published_at"},
		Searched:     []string{"title"},
		Counted:      true,
		Columns: []db.ColumnInfo{
			{Name: "id"}, {Name: "publication_id"}, {Name: "user_id"}, {Name: "title"}, {Name: "slug"},
			{Name: "published_at", Nullable: true}, {Name: "featured", Default: new("true")},
		},
		Indexes: []db.IndexInfo{
			{Columns: []string{"id"}, Primary: true},
			{Columns: []string{"publication_id", "slug"}, Unique: true},
			{Columns: []string{"publication_id", "title"}},
			{Columns: []string{"publication_id", "published_at"}},
			{Columns: []string{"user_id", "published_at"}},
		},
		ForeignKeys: []db.ForeignKeyInfo{{Columns: []string{"publication_id"}}},
		Rows:        10,
	}
}

func TestATableThatMatchesItsResourceHasNoFindings(t *testing.T) {
	if findings := posts().Findings(); len(findings) != 0 {
		t.Fatalf("the findings are %q", findings)
	}
}

func TestAMissingTableIsTheOnlyFinding(t *testing.T) {
	inspection := posts()
	inspection.Columns = nil
	if findings := inspection.Findings(); !slices.Equal(findings, []string{"The table `posts` doesn't exist: run its migration."}) {
		t.Fatalf("the findings are %q", findings)
	}
}

func TestEachMismatchIsFound(t *testing.T) {
	inspection := posts()
	inspection.Columns = slices.DeleteFunc(inspection.Columns, func(column db.ColumnInfo) bool { return column.Name == "slug" })
	inspection.Columns[3].Nullable = true
	inspection.Columns[4].Nullable = false
	inspection.Unique = []string{"title"}
	inspection.Indexes = slices.DeleteFunc(inspection.Indexes, func(index db.IndexInfo) bool {
		return index.Columns[0] == "user_id" || slices.Equal(index.Columns, []string{"publication_id", "title"})
	})
	inspection.Rows = Large
	inspection.OrderIndex = "publication_id, published_at desc, id desc"

	want := []string{
		"`posts.slug` is missing, which the model reads.",
		"`posts.title` allows `NULL`, but the model's field isn't a pointer, so a record with none fails to load.",
		"`posts.published_at` is `NOT NULL` with no default, but the model's field is a pointer, so a save without a value fails.",
		"`posts.title` is unique with no unique index on it alone or on `(publication_id, title)`, so two saves at once can both pass the check.",
		"`posts.user_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.",
		"`posts.title` sorts the list with no index on it after `publication_id`, so each sort reads the whole table.",
		"`posts` holds 100000 rows with no index in the list's default order, so each page sorts the rows it matches: index `(publication_id, published_at desc, id desc)`.",
		"`posts.title` is searched in 100000 rows, each of which a search reads: give it a trigram or full-text index.",
		"`posts` holds 100000 rows, which each page of the list counts: SimplePaginate or CursorPaginate skip the count.",
	}
	if findings := inspection.Findings(); !slices.Equal(findings, want) {
		t.Fatalf("the findings are\n%q", findings)
	}
}

func TestAResourceWithoutProjectionIsFound(t *testing.T) {
	inspection := posts()
	inspection.WholeRecords = true
	if got := inspection.Findings(); !slices.Equal(got, []string{"WithoutProjection sends the pages whole records, every column a user may not see included."}) {
		t.Errorf("the findings are %q", got)
	}
}

func TestAMorphIsLookedUpByItsTypeAndItsKey(t *testing.T) {
	inspection := posts()
	inspection.MorphKeys = [][]string{{"lead_type", "lead_id"}}
	for _, indexed := range [][]string{{"lead_type", "lead_id"}, {"lead_id", "lead_type", "id"}} {
		inspection.Indexes = append(posts().Indexes, db.IndexInfo{Columns: indexed})
		if findings := inspection.Findings(); len(findings) != 0 {
			t.Errorf("with an index on %v, the findings are %q", indexed, findings)
		}
	}
	inspection.Indexes = append(posts().Indexes, db.IndexInfo{Columns: []string{"lead_id", "title"}})
	want := []string{"`posts.lead_type, lead_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up."}
	if findings := inspection.Findings(); !slices.Equal(findings, want) {
		t.Errorf("the findings are %q", findings)
	}
}
