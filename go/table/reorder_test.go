package table_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/table"
)

type slot struct {
	ID       int64  `json:"id"`
	Title    string `json:"title"`
	Position int32  `json:"position"`
}

func TestAReorderableTableListsItsRecordsByTheirPositionsAlone(t *testing.T) {
	for _, build := range []func(s *slot) *table.Table{
		func(s *slot) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).
				DefaultSortBy(table.NewSort(&s.Position, table.SortDirectionAsc), table.NewSort(&s.Title, table.SortDirectionAsc)).
				Reorderable(&s.Position)
		},
		func(s *slot) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).
				DefaultSortBy(table.NewSort(&s.Position, table.SortDirectionAsc)).
				Reorderable(&s.Position).
				ReorderDirection(table.SortDirectionDesc)
		},
	} {
		probe, s := bindProbe[slot]()
		if _, err := build(s).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), "it keeps its order in the position column, so it lists its records by it") {
			t.Errorf("the table binds with %v", err)
		}
	}
	probe, s := bindProbe[slot]()
	bound, err := table.New(table.NewTextColumn(&s.Title)).Paginated(5, 10).Reorderable(&s.Position).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	if sort := bound.Schema.DefaultSort; bound.Schema.WithoutPagination == nil || sort == nil || sort.Column != "position" || sort.Descending {
		t.Errorf("the table shows its order sorted by %+v", sort)
	}
	probe, s = bindProbe[slot]()
	bound, err = table.New(table.NewTextColumn(&s.Title)).Reorderable(&s.Position).ReorderDirection(table.SortDirectionDesc).
		BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	if bound.Reorder == nil || bound.Reorder.Column != "position" || bound.Reorder.Position(0, 3) != 3 || bound.Schema.Reorderable == nil {
		t.Errorf("the table keeps its order as %+v", bound.Reorder)
	}
}

// A package's tag keeps its order in a nullable column, which a reorder fills.
type label struct {
	ID          int64  `json:"id"`
	Name        string `json:"name"`
	OrderColumn *int64 `json:"order_column"`
}

func TestAReorderableTableKeepsItsOrderInANullableColumn(t *testing.T) {
	probe, l := bindProbe[label]()
	bound, err := table.New(table.NewTextColumn(&l.Name)).Reorderable(&l.OrderColumn).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	if bound.Reorder == nil || bound.Reorder.Column != "order_column" || bound.Reorder.Position(0, 3) != 1 {
		t.Errorf("the table keeps its order as %+v", bound.Reorder)
	}
}

func bindProbe[M any]() (*bind.Probe, *M) {
	return bind.NewProbe[M]()
}

func TestReorderRequiresAnUngroupedListOnOnePage(t *testing.T) {
	for _, page := range []func(*table.Table) *table.Table{(*table.Table).CursorPaginate, (*table.Table).InfiniteScroll} {
		probe, s := bindProbe[slot]()
		if _, err := page(table.New(table.NewTextColumn(&s.Title)).Reorderable(&s.Position)).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), "on one page") {
			t.Errorf("a reorder by cursor binds with %v", err)
		}
	}
	probe, s := bindProbe[slot]()
	if _, err := table.New(table.NewTextColumn(&s.Title)).Reorderable(&s.Position).Groups(table.NewGroup(&s.Title)).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), "grouped") {
		t.Errorf("grouped reorder: %v", err)
	}
}
