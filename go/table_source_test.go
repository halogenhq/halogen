package halogen_test

import (
	"context"
	"reflect"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type parcel struct {
	Code      string `json:"code"`
	Delay     int    `json:"delay"`
	Delivered bool   `json:"delivered"`
}

type carrier struct {
	capabilities halogen.SourceCapabilities
	asked        halogen.SourceQuery
	user         int
}

func (c *carrier) Capabilities() halogen.SourceCapabilities { return c.capabilities }
func (c *carrier) Records(_ context.Context, query halogen.SourceQuery, u *staffer) (halogen.SourcePage[parcel], error) {
	c.asked = query
	c.user = int(u.ID)
	return halogen.SourcePage[parcel]{Rows: []parcel{{Code: "A"}, {Code: "B"}}}, nil
}

func parcelKey(p *parcel) *string { return &p.Code }

func TestASourceRefusesUnsupportedTableOperationsAtBoot(t *testing.T) {
	source := halogen.NewSourceTable(&carrier{}, parcelKey, func(p *parcel) *table.Table {
		return table.New(table.NewTextColumn(&p.Code).Searchable(), table.NewTextColumn(&p.Delay).Sortable().Summarize(table.NewSum())).
			Filters(table.NewTernaryFilter(&p.Delivered))
	})
	access := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", access()).Renderer(halogentest.NewFixtureRenderer()).Pages(halogen.NewPage[struct{}, staffer]("Parcels", access).Table(source))
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
	if err == nil {
		t.Fatal("unsupported source accepted")
	}
	message := err.Error()
	for _, want := range []string{"sort by delay", "row key code", "cannot search", "filter delivered", "summarize delay"} {
		if !strings.Contains(message, want) {
			t.Errorf("missing %q in %s", want, message)
		}
	}
}

func TestASourceRefusesTheTablesThatOnlyAModelsQueryLists(t *testing.T) {
	capabilities := halogen.SourceCapabilities{Sortable: []string{"code", "delay"}}
	grouped := halogen.NewSourceTable(&carrier{capabilities: capabilities}, parcelKey, func(p *parcel) *table.Table {
		return table.New(table.NewTextColumn(&p.Code), table.NewTextColumn(&p.Delay)).Tabs(table.NewTab("late")).Groups(table.NewGroup(&p.Delivered))
	})
	ordered := halogen.NewSourceTable(&carrier{capabilities: capabilities}, parcelKey, func(p *parcel) *table.Table {
		return table.New(table.NewTextColumn(&p.Code), table.NewTextColumn(&p.Delay)).
			WithoutPagination().DefaultSortBy(table.NewSort(&p.Delay, table.SortDirectionAsc)).Reorderable(&p.Delay)
	})
	access := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", access()).Renderer(halogentest.NewFixtureRenderer()).
		Pages(halogen.NewPage[struct{}, staffer]("Parcels", access).Table(grouped), halogen.NewPage[struct{}, staffer]("Rounds", access).Table(ordered))
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
	if err == nil {
		t.Fatal("a source with tabs, groups and reordering boots")
	}
	for _, want := range []string{"the table has tabs, which narrow", "the table has groups, which order", "the table has Reorderable, which writes"} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("missing %q in %s", want, err)
		}
	}
}

func TestAPageGivesItsSourceTheVisibleQueryAndTheUser(t *testing.T) {
	c := &carrier{capabilities: halogen.SourceCapabilities{Sortable: []string{"code", "delay"}, Searchable: true, Filterable: []string{"delivered"}}}
	source := halogen.NewSourceTable(c, parcelKey, func(p *parcel) *table.Table {
		return table.New(table.NewTextColumn(&p.Code).Searchable(), table.NewTextColumn(&p.Delay).Sortable()).
			Filters(table.NewTernaryFilter(&p.Delivered)).Paginated(2, 5)
	})
	access := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", access()).Renderer(renderer).Pages(halogen.NewPage[struct{}, staffer]("Parcels", access).Table(source))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 7}) })
	page := browser.Get("/admin/parcels?page=9&table[page]=2&table[per_page]=8&table[sort]=-delay,delay,other&table[search]=%20express%20&table[filter][delivered]=1&table[filter][unknown]=x").AssertOK()
	halogentest.ReadFormPage(t, page)
	page.AssertProp("table.records.next_page_url", "?table[page]=3").AssertProp("table.records.prev_page_url", "?table[page]=1").AssertProp("table.resource.recordRouteKeyName", "code")
	want := []schema.SortLevel{{Name: "delay", Descending: true}, {Name: "code"}}
	if c.user != 7 || c.asked.Offset() != 2 || c.asked.Search != "express" || !reflect.DeepEqual(c.asked.Sort, want) || len(c.asked.Filters) != 1 || c.asked.Filters["delivered"].Value != "1" {
		t.Fatalf("user %d, query %+v", c.user, c.asked)
	}
}
