package table_test

import (
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func TestAFullTextSearchReadsTheFoldedTextColumnsOfTheIndex(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	bound, err := table.New(
		table.NewTextColumn(&p.Name).Searchable(),
		table.NewTextColumn(&p.SKU).Searchable().WithoutSearchFolding(),
		table.NewTextColumn(&p.Stock).Searchable(),
	).Searchable(&p.Price).SearchMode(schema.SearchModeFullText).SearchLanguage("english_unaccent").SearchVector().BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	if bound.Schema.SearchMode != schema.SearchModeFullText || bound.SearchLanguage != "english_unaccent" {
		t.Errorf("the table searches in %q, %q", bound.Schema.SearchMode, bound.SearchLanguage)
	}
	if !slices.Equal(bound.FullText, []string{"name", "price"}) {
		t.Errorf("the full-text index covers %v", bound.FullText)
	}
	if searched := bound.Searched(); searched.Mode != schema.SearchModeFullText || !searched.Vector || searched.Table != "products" || searched.Key != "id" {
		t.Errorf("the search is %+v", searched)
	}
}

func TestAContainsSearchSendsNoMode(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	bound, err := table.New(table.NewTextColumn(&p.Name).Searchable()).SearchMode(schema.SearchModeContains).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	if bound.Schema.SearchMode != "" || bound.SearchMode != "" {
		t.Errorf("the table sends the mode %q", bound.Schema.SearchMode)
	}
}

func TestAFullTextSearchCantPageByCursor(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	_, err := table.New(table.NewTextColumn(&p.Name).Searchable()).SearchMode(schema.SearchModeFullText).CursorPaginate().BindTable(probe, "")
	if err == nil || !strings.Contains(err.Error(), "remove SearchMode(schema.SearchModeFullText) or CursorPaginate()") {
		t.Errorf("the table bound with %v", err)
	}
}

func TestAColumnSearchesOnItsOwnBesideOrOutsideTheTablesSearch(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	bound, err := table.New(
		table.NewTextColumn(&p.Name).SearchableIndividually(),
		table.NewTextColumn(&p.SKU).SearchableIndividually().WithoutGlobalSearch().WithoutSearchFolding(),
		table.NewTextColumn(&p.Stock).SearchableIndividually().WithoutGlobalSearch(),
	).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	if !slices.Equal(bound.Searchable, []string{"name"}) {
		t.Errorf("the table's search looks in %v", bound.Searchable)
	}
	for _, column := range bound.Schema.Columns {
		if string(column.Props["searchableIndividually"]) != "true" {
			t.Errorf("a column searches with the table alone: %v", column.Props)
		}
	}
	if string(bound.Schema.Columns[1].Props["searchable"]) != "false" {
		t.Errorf("the SKU column is in the table's search: %v", bound.Schema.Columns[1].Props)
	}
	if sku := bound.Individual["sku"]; !slices.Equal(sku.Columns, []string{"sku"}) || !slices.Equal(sku.Exact, []string{"sku"}) {
		t.Errorf("the SKU's own search is %+v", sku)
	}
	if stock := bound.Individual["stock"]; !slices.Equal(stock.Exact, []string{"stock"}) {
		t.Errorf("the stock's own search folds a number: %+v", stock)
	}
	if name := bound.Individual["name"]; len(name.Exact) > 0 {
		t.Errorf("the name's own search matches the exact text: %+v", name)
	}

	query := bind.ParseQuery("search_columns%5Bsku%5D=AB-1&search_columns%5Bprice%5D=9&search=x", &bound)
	if len(query.SearchColumns) != 1 || query.SearchColumns["sku"] != "AB-1" || query.Search == nil {
		t.Errorf("the query searches %v and %v", query.SearchColumns, query.Search)
	}
}
