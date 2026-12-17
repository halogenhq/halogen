package table_test

import (
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/table"
)

func TestATextColumnSearchesItsExactTextAndSortsByCodePoint(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.Title).Searchable().Sortable(),
			table.NewTextColumn(&s.Status).Searchable().WithoutSearchFolding().Sortable().SortCollation(table.CollationBinary),
			table.NewTextColumn(&s.Words).Searchable().Sortable(),
			table.NewRelationshipTextColumn(&s.Writer, "name").Searchable().WithoutSearchFolding(),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	if !slices.Equal(bound.Exact, []string{"status", "words"}) || !slices.Equal(bound.Binary, []string{"status"}) {
		t.Errorf("the list matches %v exactly and sorts %v by code point", bound.Exact, bound.Binary)
	}
	if len(bound.SearchRelated) != 1 || !bound.SearchRelated[0].Exact || !bound.Related["writer__name"].Exact {
		t.Errorf("the writer's name matches %+v", bound.SearchRelated)
	}
	if !slices.Contains(bound.Nullable, "published_at") || slices.Contains(bound.Nullable, "title") {
		t.Errorf("the model's nullable columns are %v", bound.Nullable)
	}
	if !slices.Equal(bound.Text, []string{"title", "status"}) {
		t.Errorf("the model's text columns are %v", bound.Text)
	}
}

func TestARelatedRecordsColumnSortsInItsCollationAndPlacesItsNulls(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewRelationshipTextColumn(&s.Writer, "name").Sortable().SortCollation(table.CollationBinary).SortNulls(table.NullsFirst))
	})
	if err != nil {
		t.Fatal(err)
	}
	if !bound.Related["writer__name"].Text {
		t.Errorf("the writer's name isn't sorted as text: %+v", bound.Related["writer__name"])
	}
	if !slices.Equal(bound.Binary, []string{"writer__name"}) || !slices.Equal(bound.NullsFirst, []string{"writer__name"}) {
		t.Errorf("the list sorts %v by code point and %v with their nulls first", bound.Binary, bound.NullsFirst)
	}
}

func TestAColumnThatIsntTextRefusesTheTextsSearchAndSort(t *testing.T) {
	probe, s := bind.NewProbe[story]()
	for name, build := range map[string]*table.Table{
		"a number matched exactly":   table.New(table.NewTextColumn(&s.Words).WithoutSearchFolding()),
		"a number sorted by binary":  table.New(table.NewTextColumn(&s.Words).SortCollation(table.CollationBinary)),
		"a computed sort of numbers": table.New(table.NewComputedTextColumn("fee", func(s *story) any { return s.Fee }).SortableBy(&s.Words).SortCollation(table.CollationBinary)),
	} {
		_, err := build.BindTable(probe, "")
		if err == nil || !strings.Contains(err.Error(), "text alone: leave it off") {
			t.Errorf("a table with %s binds: %v", name, err)
		}
	}
}

func TestACursorRefusesASortByAColumnThatHoldsNull(t *testing.T) {
	probe, s := bind.NewProbe[story]()
	_, err := table.New(
		table.NewTextColumn(&s.Title).Sortable(),
		table.NewTextColumn(&s.PublishedAt).Sortable(),
		table.NewComputedTextColumn("pay", func(s *story) any { return s.Fee }).SortableBy(&s.Fee),
	).CursorPaginate().BindTable(probe, "")
	if err == nil {
		t.Fatal("a cursor sorts by a column that holds NULL")
	}
	for _, want := range []string{
		"the table pages by cursor, which can't sort by the published_at column, which may hold NULL: leave it unsortable, or page by number",
		"the table pages by cursor, which can't sort the pay column by fee, which may hold NULL: sort it by columns that hold none, or page by number",
	} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("the problems leave out %q: %v", want, err)
		}
	}
	if strings.Contains(err.Error(), "title") {
		t.Errorf("a cursor refuses a column that holds no NULL: %v", err)
	}
	if _, err := table.New(table.NewTextColumn(&s.PublishedAt).Sortable()).BindTable(probe, ""); err != nil {
		t.Errorf("a numbered page refuses a column that holds NULL: %v", err)
	}
}

type byline struct {
	ID       int64   `json:"id"`
	Title    string  `json:"title"`
	WriterID int64   `json:"writer_id"`
	Writer   *writer `json:"writer,omitzero" model:"belongs_to"`
}

func TestACursorSortsByARelatedColumnOnlyWhereNoneOfItsValuesIsNull(t *testing.T) {
	probe, b := bind.NewProbe[byline]()
	bound, err := table.New(table.NewRelationshipTextColumn(&b.Writer, "name").Sortable()).CursorPaginate().BindTable(probe, "")
	if err != nil {
		t.Fatalf("a cursor refuses the writer's name over a key that is never null: %v", err)
	}
	if related, ok := bound.Related["writer__name"]; !ok || related.Nullable {
		t.Errorf("the writer's name is %+v", related)
	}

	stories, s := bind.NewProbe[story]()
	_, err = table.New(table.NewRelationshipTextColumn(&s.Writer, "name").Sortable()).CursorPaginate().BindTable(stories, "")
	want := "the table pages by cursor, which can't sort by the writer__name column, a related record's that may have no value, where the foreign key or the related column may hold NULL: leave it unsortable, or page by number"
	if err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a cursor sorts by the writer's name over a key that may be null: %v", err)
	}
}
