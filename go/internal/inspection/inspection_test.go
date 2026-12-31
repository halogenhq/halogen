package inspection

import (
	"slices"
	"strings"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/doctor"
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
	}
}

func TestATableThatMatchesItsResourceHasNoFindings(t *testing.T) {
	if findings := posts().Findings(); len(findings) != 0 {
		t.Fatalf("the findings are %+v", findings)
	}
}

func TestAMissingTableIsTheOnlyFinding(t *testing.T) {
	inspection := posts()
	inspection.Columns = nil
	if findings := inspection.Findings(); !slices.Equal(findings, []doctor.Finding{doctor.Blocker("The table `posts` doesn't exist: run its migration.")}) {
		t.Fatalf("the findings are %+v", findings)
	}
}

func TestEachMismatchIsFound(t *testing.T) {
	inspection := posts()
	inspection.Columns = slices.DeleteFunc(inspection.Columns, func(column db.ColumnInfo) bool { return column.Name == "slug" })
	inspection.Columns[3].Nullable = true
	inspection.Columns[4].Nullable = false
	inspection.Unique = []string{"title"}
	inspection.Indexes = slices.DeleteFunc(inspection.Indexes, func(index db.IndexInfo) bool {
		return slices.Equal(index.Columns, []string{"publication_id", "title"})
	})

	want := []doctor.Finding{
		doctor.Blocker("`posts.slug` is missing, which the model reads."),
		doctor.Advice("`posts.title` allows `NULL`, but the model's field isn't a pointer, so a record with none fails to load."),
		doctor.Advice("`posts.published_at` is `NOT NULL` with no default, but the model's field is a pointer, so a save without a value fails."),
		doctor.Advice("`posts.title` is unique with no unique index on it alone or on `(publication_id, title)`, so two saves at once can both pass the check."),
	}
	if findings := inspection.Findings(); !slices.Equal(findings, want) {
		t.Fatalf("the findings are\n%+v", findings)
	}
}

func TestATextFieldOverAColumnWithALimitWantsOneToo(t *testing.T) {
	for typ, limit := range map[string]string{"varchar(255)": "255", "character varying(40)": "40", "character varying": "", "text": "", "numeric(8,2)": ""} {
		inspection := posts()
		inspection.Columns[3].Type = typ
		if findings := inspection.Findings(); len(findings) != 0 {
			t.Errorf("a field with a limit over %s has the findings %+v", typ, findings)
		}
		inspection.AnyLength = []string{"title"}
		var want []doctor.Finding
		if limit != "" {
			want = []doctor.Finding{doctor.Advice("`posts.title` holds " + limit + " characters, but its field has no MaxLength, so a save with a longer text fails.")}
		}
		if findings := inspection.Findings(); !slices.Equal(findings, want) {
			t.Errorf("over %s, the findings are %+v", typ, findings)
		}
	}
}

func TestWhatManyRowsMakeSlowIsAdvice(t *testing.T) {
	inspection := posts()
	inspection.OrderIndex = "publication_id, published_at desc, id desc"
	inspection.Sorted = append(inspection.Sorted, "slug", "featured")
	inspection.Indexes = slices.DeleteFunc(inspection.Indexes, func(index db.IndexInfo) bool { return index.Columns[0] == "user_id" })
	if findings := inspection.Findings(); len(findings) != 0 {
		t.Errorf("the findings are %+v", findings)
	}
	want := []string{
		"`posts.user_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.",
		"`posts.featured` sorts the list with no index on it after `publication_id`, so each sort reads the whole table.",
		"`posts` holds 100,000 rows or more with no index in the list's default order, so each page sorts the rows it matches: index `(publication_id, published_at desc, id desc)`.",
		"`posts.title` is searched in 100,000 rows or more, each of which a search reads: choose a SearchMode that reads an index.",
		"`posts` holds 100,000 rows or more, which each page of the list counts: CountLimit bounds the count, and SimplePaginate and CursorPaginate skip it.",
	}
	if advice := inspection.advice(); !slices.Equal(advice, want) {
		t.Errorf("the advice is\n%q", advice)
	}
}

func TestAResourceWithoutProjectionIsFound(t *testing.T) {
	inspection := posts()
	inspection.WholeRecords = true
	if got := inspection.Findings(); !slices.Equal(got, []doctor.Finding{doctor.Advice("WithoutProjection sends the pages whole records, every column a user may not see included.")}) {
		t.Errorf("the findings are %+v", got)
	}
}

func TestAMorphIsLookedUpByItsTypeAndItsKey(t *testing.T) {
	inspection := posts()
	inspection.MorphKeys = [][]string{{"lead_type", "lead_id"}}
	for _, indexed := range [][]string{{"lead_type", "lead_id"}, {"lead_id", "lead_type", "id"}} {
		inspection.Indexes = append(posts().Indexes, db.IndexInfo{Columns: indexed})
		if advice := lookups(inspection); len(advice) != 0 {
			t.Errorf("with an index on %v, the advice is %q", indexed, advice)
		}
	}
	inspection.Indexes = append(posts().Indexes, db.IndexInfo{Columns: []string{"lead_id", "title"}})
	want := []string{"`posts.lead_type, lead_id` is a relation's key with no index, which its relation managers, filters, counts and cascades look up."}
	if advice := lookups(inspection); !slices.Equal(advice, want) {
		t.Errorf("the advice is %q", advice)
	}
}

func lookups(inspection Resource) []string {
	return slices.DeleteFunc(inspection.advice(), func(advice string) bool { return !strings.Contains(advice, " is a relation's key with no index") })
}
