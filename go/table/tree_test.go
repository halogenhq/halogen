package table_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"
)

type rack struct {
	ID       int64  `json:"id"`
	Title    string `json:"title"`
	Aisle    string `json:"aisle"`
	Position int32  `json:"position"`
	UnderID  *int64 `json:"under_id"`
	StoreID  int64  `json:"store_id"`
	Under    *rack  `json:"under,omitzero" model:"belongs_to"`
	Store    *depot `json:"store,omitzero" model:"belongs_to"`
	Racks    []rack `json:"racks,omitzero" model:"has_many,foreign_key=under_id"`
}

type depot struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func TestATreeNamesWhatItLacks(t *testing.T) {
	shelves := func(s *rack) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).DefaultSort(&s.Position, table.SortDirectionAsc)
	}
	for _, test := range []struct {
		build func(s *rack) *table.Table
		want  []string
	}{
		{func(s *rack) *table.Table { return shelves(s).WithoutPagination().Tree(&s.Under).MaxDepth(3) }, nil},
		{func(s *rack) *table.Table { return shelves(s).MaxDepth(3) }, []string{"its MaxDepth counts the levels of a tree"}},
		{func(s *rack) *table.Table { return shelves(s).WithoutPagination().Tree(&s.Store) }, []string{"its Tree: rack's store isn't a belongs_to relationship of rack to itself"}},
		{func(s *rack) *table.Table {
			return shelves(s).Tree(&s.Under).MaxDepth(0).Groups(table.NewGroup(&s.Aisle)).ContentGrid(2).Tabs(table.NewTab("a")).
				Expand(entries.New(entries.NewTextEntry(&s.Aisle)))
		}, []string{"its MaxDepth(0) leaves no level", "its Tree needs every record on one page", "and a tab shows some of them", "and a group under its own heading", "and a card has none", "and Expand the row itself"}},
		{func(s *rack) *table.Table {
			return shelves(s).WithoutPagination().Tree(&s.Under).Reorderable(&s.Position).Board(table.NewBoard(&s.StoreID).Relationship(&s.Store, &s.Store.Name))
		}, []string{"and its Board in one order of its own"}},
	} {
		probe, s := bindProbe[rack]()
		bound, err := test.build(s).BindTable(probe, "")
		if len(test.want) == 0 {
			if err != nil || bound.Tree.Parent.Column != "under_id" || bound.Tree.MaxDepth != 3 || *bound.Schema.Tree.MaxDepth != 3 {
				t.Errorf("the table shows its records as %+v, %v", bound.Tree, err)
			}
			continue
		}
		for _, want := range test.want {
			if err == nil || !strings.Contains(err.Error(), want) {
				t.Errorf("the table binds with %v, without %q", err, want)
			}
		}
	}
}
