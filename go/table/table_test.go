package table_test

import (
	"encoding/json/v2"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/table"
)

type product struct {
	ID    int64  `json:"id"`
	SKU   string `json:"sku"`
	Name  string `json:"name"`
	Stock int    `json:"stock"`
	Price string `json:"price"`
}

func TestATableSendsItsColumnsWithTheirPlacesOnACard(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	bound, err := table.New(
		table.NewTextColumn(&p.Name).Searchable().Sortable(),
		table.NewTextColumn(&p.SKU).Label("SKU").Searchable(),
		table.NewTextColumn(&p.Stock).Sortable(),
		table.NewTextColumn(&p.Price),
	).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}

	if !slices.Equal(bound.Searchable, []string{"name", "sku"}) || !slices.Equal(bound.Sortable, []string{"name", "stock"}) {
		t.Errorf("it searches %v and sorts %v", bound.Searchable, bound.Sortable)
	}
	got, err := json.Marshal(bound.Schema.Columns)
	if err != nil {
		t.Fatal(err)
	}
	want := `[` +
		`{"component":"TextColumn","name":"name","label":"Name","sortable":true,"searchable":true,"toggleable":false,"card":"title"},` +
		`{"component":"TextColumn","name":"sku","label":"SKU","sortable":false,"searchable":true,"toggleable":false,"card":"meta"},` +
		`{"component":"TextColumn","name":"stock","label":"Stock","sortable":true,"searchable":false,"toggleable":false,"card":"meta"},` +
		`{"component":"TextColumn","name":"price","label":"Price","sortable":false,"searchable":false,"toggleable":false}]`
	if !equalJSON(t, got, want) {
		t.Errorf("the columns are\n%s\nnot\n%s", got, want)
	}
	if bound.Schema.Searchable == nil || !*bound.Schema.Searchable {
		t.Error("a table with a searchable column isn't searchable")
	}
}

func TestATableRefusesAFieldThatIsntAColumn(t *testing.T) {
	probe, _ := bind.NewProbe[product]()
	elsewhere := product{}
	if _, err := table.New(table.NewTextColumn(&elsewhere.Name)).BindTable(probe, ""); err == nil {
		t.Error("a pointer outside the probe resolved")
	}
}

func TestATableSortsByItsDefaultLevelsInTurn(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	bound, err := table.New(table.NewTextColumn(&p.Name).Sortable()).
		DefaultSortBy(
			table.NewSort(&p.Stock, table.SortDirectionAsc),
			table.NewSort(&p.Price, table.SortDirectionDesc),
			table.NewSort(&p.Name, table.SortDirectionAsc),
		).
		BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}

	got, err := json.Marshal(bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	var sort struct {
		DefaultSort     any `json:"defaultSort"`
		DefaultSortThen any `json:"defaultSortThen"`
	}
	if err := json.Unmarshal(got, &sort, json.RejectUnknownMembers(false)); err != nil {
		t.Fatal(err)
	}
	levels, _ := json.Marshal(sort)
	want := `{"defaultSort":{"column":"stock","descending":false},` +
		`"defaultSortThen":[{"column":"price","descending":true},{"column":"name","descending":false}]}`
	if !equalJSON(t, levels, want) {
		t.Errorf("the default sort is\n%s\nnot\n%s", levels, want)
	}

	elsewhere := product{}
	_, err = table.New(table.NewTextColumn(&p.Name)).
		DefaultSortBy(table.NewSort(&p.Stock, table.SortDirectionAsc), table.NewSort(&elsewhere.Price, table.SortDirectionAsc)).
		BindTable(probe, "")
	if err == nil || !strings.Contains(err.Error(), "level 2") {
		t.Errorf("a level outside the probe fails with %v", err)
	}
}

func equalJSON(t *testing.T, got []byte, want string) bool {
	t.Helper()
	var a, b any
	if err := json.Unmarshal(got, &a); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal([]byte(want), &b); err != nil {
		t.Fatal(err)
	}
	x, _ := json.Marshal(a, json.Deterministic(true))
	y, _ := json.Marshal(b, json.Deterministic(true))

	return string(x) == string(y)
}
