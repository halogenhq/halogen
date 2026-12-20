package table_test

import (
	"context"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"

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

// The index covers the supplier, which no table of the tests declares.
type indexed struct {
	ID       int64  `json:"id"`
	Name     string `json:"name" search:"text"`
	SKU      string `json:"sku" search:"prefix"`
	Supplier string `json:"supplier" search:"fulltext"`
	Stock    int    `json:"stock" search:"filterable"`
}

func TestAnEngineSearchTellsNothingOfAColumnThatTheUserMayNotSee(t *testing.T) {
	for name, c := range map[string]struct {
		build func(p *indexed) *table.Table
		// How an admin and anyone else search, and what the latter's search looks in.
		admin, other schema.SearchMode
		searched     []string
	}{
		"every column is everyone's": {
			func(p *indexed) *table.Table {
				return table.New(table.NewTextColumn(&p.Name).Searchable(), table.NewTextColumn(&p.SKU))
			},
			schema.SearchModeEngine, schema.SearchModeEngine, []string{"name"},
		},
		"a column outside the index is withheld": {
			func(p *indexed) *table.Table {
				return table.New(table.NewTextColumn(&p.Name).Searchable(), table.NewTextColumn(&p.Stock).VisibleFor(admins))
			},
			schema.SearchModeEngine, schema.SearchModeEngine, []string{"name"},
		},
		"an indexed column is withheld": {
			func(p *indexed) *table.Table {
				return table.New(table.NewTextColumn(&p.Name).Searchable(), table.NewTextColumn(&p.SKU).VisibleFor(admins))
			},
			schema.SearchModeEngine, schema.SearchModeContains, []string{"name"},
		},
		"a computed column of an indexed one is withheld": {
			func(p *indexed) *table.Table {
				return table.New(
					table.NewTextColumn(&p.Name).Searchable(),
					table.NewComputedTextColumn("code", func(_ context.Context, p *indexed) any { return p.SKU }).SearchableBy(&p.SKU, &p.Name).VisibleFor(admins),
				)
			},
			schema.SearchModeEngine, schema.SearchModeContains, []string{"name"},
		},
		"an indexed column is hidden from everyone": {
			func(p *indexed) *table.Table {
				return table.New(table.NewTextColumn(&p.Name).Searchable(), table.NewTextColumn(&p.SKU).Hidden())
			},
			schema.SearchModeContains, schema.SearchModeContains, []string{"name"},
		},
	} {
		t.Run(name, func(t *testing.T) {
			probe, p := bind.NewProbe[indexed]()
			bound, err := c.build(p).SearchMode(schema.SearchModeEngine).BindTable(probe, "")
			if err != nil {
				t.Fatal(err)
			}
			for admin, want := range map[bool]schema.SearchMode{true: c.admin, false: c.other} {
				list, withheld, err := bound.For(auth.WithUser(t.Context(), &member{ID: 1, Admin: admin}))
				if err != nil {
					t.Fatal(err)
				}
				if mode := list.Searched().Mode; mode != want {
					t.Errorf("admin=%v searches by %q, not %q", admin, mode, want)
				}
				sent := want
				if sent == schema.SearchModeContains {
					sent = ""
				}
				if declared := list.Withheld(withheld).Table(bound.Schema); declared.SearchMode != sent {
					t.Errorf("admin=%v receives the mode %q, not %q", admin, declared.SearchMode, sent)
				}
				if !admin && !slices.Equal(list.Searchable, c.searched) {
					t.Errorf("the search looks in %v, not in %v", list.Searchable, c.searched)
				}
			}
		})
	}
}

func TestAFullTextSearchReportsTheModeOfAUserWithoutAnIndexedColumn(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	bound, err := table.New(
		table.NewTextColumn(&p.Name).Searchable(),
		table.NewTextColumn(&p.SKU).Searchable().VisibleFor(admins),
	).SearchMode(schema.SearchModeFullText).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	for admin, want := range map[bool]schema.SearchMode{true: schema.SearchModeFullText, false: ""} {
		list, withheld, err := bound.For(auth.WithUser(t.Context(), &member{ID: 1, Admin: admin}))
		if err != nil {
			t.Fatal(err)
		}
		if declared := list.Withheld(withheld).Table(bound.Schema); declared.SearchMode != want {
			t.Errorf("admin=%v receives the mode %q, not %q", admin, declared.SearchMode, want)
		}
	}
}

func TestAnEngineSearchNeedsAModelWithSearchTags(t *testing.T) {
	probe, p := bind.NewProbe[product]()
	_, err := table.New(table.NewTextColumn(&p.Name).Searchable()).SearchMode(schema.SearchModeEngine).BindTable(probe, "")
	if want := "the table searches its model's search engine: search: table_test.product has no field that a search matches"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("want %q, got %v", want, err)
	}
}

type note struct {
	ID      int64  `json:"id"`
	ShelfID int64  `json:"shelf_id"`
	Body    string `json:"body"`
}

type tag struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type remark struct {
	ID             int64  `json:"id"`
	RemarkableID   int64  `json:"remarkable_id"`
	RemarkableType string `json:"remarkable_type"`
	Text           string `json:"text"`
}

type sticker struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type placed interface{ place() }

type shelf struct {
	ID       int64     `json:"id"`
	Title    string    `json:"title"`
	Notes    []note    `json:"notes,omitzero" model:"has_many"`
	Tags     []tag     `json:"tags,omitzero" model:"belongs_to_many"`
	Remarks  []remark  `json:"remarks,omitzero" model:"morph_many,name=remarkable"`
	Stickers []sticker `json:"stickers,omitzero" model:"morph_to_many,name=stickable"`
	Placed   placed    `json:"placed,omitzero" model:"morph_to"`
}

type aisle struct {
	ID      int64   `json:"id"`
	Name    string  `json:"name"`
	Shelves []shelf `json:"shelves,omitzero" model:"has_many"`
	Notes   []note  `json:"notes,omitzero" model:"has_many_through,through=shelves.notes"`
}

func TestASearchLooksThroughEveryRelationshipThatItCanReadInASubquery(t *testing.T) {
	probe, s := bind.NewProbe[shelf]()
	bound, err := table.New(
		table.NewTextColumn(&s.Title),
		table.NewRelationshipTextColumn(&s.Notes, "body").Searchable(),
	).Searchable(table.NewRelatedSearch(&s.Tags, "name")).BindTable(probe, "title")
	if err != nil {
		t.Fatal(err)
	}
	want := []bind.RelatedColumn{
		{Relation: "notes", Kind: "has_many", Table: "notes", Model: reflect.TypeFor[note](), Key: "shelf_id", Owner: "shelves", ForeignKey: "id", Column: "body", Text: true, Nullable: true},
		{Relation: "tags", Kind: "belongs_to_many", Table: "tags", Model: reflect.TypeFor[tag](), Key: "id", Owner: "shelves", ForeignKey: "id", Column: "name", Text: true, Join: bind.JoinTable{Table: "shelf_tag", Parent: "shelf_id", Related: "tag_id"}},
	}
	if !slices.Equal(bound.SearchRelated, want) {
		t.Errorf("the list searches %+v, want %+v", bound.SearchRelated, want)
	}

	probe, s = bind.NewProbe[shelf]()
	_, err = table.New(table.NewRelationshipTextColumn(&s.Notes, "body").Sortable()).BindTable(probe, "title")
	if err == nil || !strings.Contains(err.Error(), "the list sorts through a belongs_to alone: leave Sortable off") {
		t.Errorf("a sort through a has_many boots with %v", err)
	}
}

func TestASearchLooksThroughAPolymorphicOrAThroughRelationshipAsLaravelReadsIt(t *testing.T) {
	probe, s := bind.NewProbe[shelf]()
	bound, err := table.New(table.NewTextColumn(&s.Title)).
		Searchable(table.NewRelatedSearch(&s.Remarks, "text"), table.NewRelatedSearch(&s.Stickers, "name")).BindTable(probe, "title")
	if err != nil {
		t.Fatal(err)
	}
	want := []bind.RelatedColumn{
		{
			Relation: "remarks", Kind: "morph_many", Table: "remarks", Model: reflect.TypeFor[remark](), Key: "remarkable_id", Owner: "shelves", ForeignKey: "id", Column: "text", Text: true,
			RelatedMorph: bind.TypeColumn{Column: "remarkable_type", Name: "shelf"},
		},
		{
			Relation: "stickers", Kind: "morph_to_many", Table: "stickers", Model: reflect.TypeFor[sticker](), Key: "id", Owner: "shelves", ForeignKey: "id", Column: "name", Text: true,
			Join: bind.JoinTable{Table: "stickables", Parent: "stickable_id", Related: "sticker_id"}, JoinMorph: bind.TypeColumn{Column: "stickable_type", Name: "shelf"},
		},
	}
	if !slices.Equal(bound.SearchRelated, want) {
		t.Errorf("the list searches %+v, want %+v", bound.SearchRelated, want)
	}

	probe, a := bind.NewProbe[aisle]()
	bound, err = table.New(table.NewTextColumn(&a.Name)).Searchable(table.NewRelatedSearch(&a.Notes, "body")).BindTable(probe, "name")
	if err != nil {
		t.Fatal(err)
	}
	through := bind.RelatedColumn{
		Relation: "notes", Kind: "has_many_through", Table: "notes", Model: reflect.TypeFor[note](), Key: "shelf_id", Owner: "aisles", ForeignKey: "id", Column: "body", Text: true,
		Join: bind.JoinTable{Table: "shelves", Parent: "aisle_id", Related: "id"},
	}
	if !slices.Equal(bound.SearchRelated, []bind.RelatedColumn{through}) {
		t.Errorf("the list searches %+v, want %+v", bound.SearchRelated, through)
	}

	probe, s = bind.NewProbe[shelf]()
	_, err = table.New(table.NewTextColumn(&s.Title)).Searchable(table.NewRelatedSearch(&s.Placed, "name")).BindTable(probe, "title")
	if err == nil || !strings.Contains(err.Error(), "the placed relationship is a morph_to, which relates records of several models: search a relationship to one") {
		t.Errorf("a search through a morph_to boots with %v", err)
	}
}
